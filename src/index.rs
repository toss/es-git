use crate::handle::{Parked, Positions, Shared};
use crate::iterable::next_or_throw;
use crate::repository::Repository;
use crate::sparse_checkout::{ensure_skip_bits_current, path_to_bytes, SkippedEntries};
use crate::sync_callback::{SyncCallback, PROCEED, SKIP};
use crate::util;
use chrono::{DateTime, Utc};
use napi::bindgen_prelude::*;
use napi::iterator::ScopedGenerator;
use napi_derive::napi;
use std::ffi::c_void;
use std::fs::File;
use std::io::{Read, Seek, SeekFrom};
use std::path::{Component, Path, PathBuf};

/// The bits of `git2::IndexEntry::flags` that hold the stage.
pub(crate) const STAGE_MASK: u16 = 0x3000;
pub(crate) const GITLINK_MODE: u32 = 0o160_000;

#[napi(object)]
/// A file recorded in the index.
///
/// `ctime`, `mtime`, `dev`, `ino`, `uid`, `gid` and `fileSize` are a copy of the file's
/// `stat` data from when it was staged or last refreshed. Git uses them to notice
/// changes without reading the file. They are not the current state of the file, and
/// are zero for entries not made from a file, such as the sides of a conflict.
pub struct IndexEntry {
  /// Time of the last change to the file's metadata, as recorded.
  pub ctime: DateTime<Utc>,
  /// Time of the last change to the file's content, as recorded.
  pub mtime: DateTime<Utc>,
  /// Device number, cut to 32 bits. es-git records 0 for ordinary files, while
  /// git records the device that holds the file.
  pub dev: u32,
  /// Inode number, cut to 32 bits.
  pub ino: u32,
  /// Type and permission: `0o100644` (file), `0o100755` (executable file),
  /// `0o120000` (symbolic link) or `0o160000` (submodule). Other permission bits are
  /// not stored.
  pub mode: u32,
  /// User ID of the file's owner.
  pub uid: u32,
  /// Group ID of the file's owner.
  pub gid: u32,
  /// Size in bytes, cut to 32 bits: wrong for files of 4 GiB or more.
  pub file_size: u32,
  /// ID(SHA1) of the staged blob. For a submodule, ID of its commit.
  pub id: String,
  /// Bit field. `(flags & 0x3000) >> 12` is the conflict stage: 0 normal, 1 ancestor,
  /// 2 ours, 3 theirs. `0x8000` is set by `git update-index --assume-unchanged`.
  pub flags: u16,
  /// Bit field. `0x4000` is set by `git update-index --skip-worktree` and `0x2000` by
  /// `git add --intent-to-add`.
  pub flags_extended: u16,
  /// The path of this index entry. Bytes that are not valid utf-8 are replaced
  /// with U+FFFD, so different entries can have the same `path`; use `pathBytes`
  /// to tell them apart.
  pub path: String,
  /// The path of this index entry as it is stored in the index. Regardless of the
  /// current platform, the directory separator is an ASCII forward slash
  /// (`0x2F`). There are no terminating or internal NUL characters, and no
  /// trailing slashes. Most of the time, paths will be valid utf-8 — but
  /// not always. For more information on the path storage format, see
  /// [these git docs](https://github.com/git/git/blob/a08a83db2bf27f015bec9a435f6d73e223c21c5e/Documentation/technical/index-format.txt#L107-L124).
  /// Note that libgit2 will take care of handling the prefix compression mentioned there.
  #[napi(ts_type = "Uint8Array")]
  pub path_bytes: Buffer,
}

impl TryFrom<git2::IndexEntry> for IndexEntry {
  type Error = crate::Error;

  fn try_from(value: git2::IndexEntry) -> std::result::Result<Self, Self::Error> {
    let ctime = DateTime::<Utc>::from_timestamp(value.ctime.seconds() as i64, value.ctime.nanoseconds())
      .ok_or(crate::Error::InvalidTime)?;
    let mtime = DateTime::<Utc>::from_timestamp(value.mtime.seconds() as i64, value.mtime.nanoseconds())
      .ok_or(crate::Error::InvalidTime)?;
    Ok(Self {
      ctime,
      mtime,
      dev: value.dev,
      ino: value.ino,
      mode: value.mode,
      uid: value.uid,
      gid: value.gid,
      file_size: value.file_size,
      id: value.id.to_string(),
      flags: value.flags,
      flags_extended: value.flags_extended,
      path: String::from_utf8_lossy(&value.path).into_owned(),
      path_bytes: Buffer::from(value.path),
    })
  }
}

#[napi(object)]
pub struct IndexOnMatchCallbackArgs {
  /// The path of entry.
  pub path: String,
  /// The patchspec that matched it.
  pub pathspec: String,
}

impl IndexOnMatchCallbackArgs {
  fn new(path: &Path, pathspec: &[u8]) -> Self {
    Self {
      path: path.to_string_lossy().into_owned(),
      pathspec: String::from_utf8_lossy(pathspec).into_owned(),
    }
  }
}

/// Returns the patterns to use when a callback is told which pattern matched.
///
/// libgit2 skips patterns such as `""` and `"/"`, and with none left it selects
/// every file and reports a null pattern, which git2 dereferences. `"."`
/// selects every file too.
fn pathspecs_for_callback(mut pathspecs: Vec<String>) -> crate::Result<Vec<String>> {
  // libgit2 reads past the end of an empty pattern that comes with other patterns.
  pathspecs.retain(|pathspec| !pathspec.is_empty());
  let matches_probe = |specs: &[String]| -> crate::Result<bool> {
    Ok(git2::Pathspec::new(specs)?.matches_path(Path::new("a"), git2::PathspecFlags::DEFAULT))
  };
  // The first matching pattern decides, so a trailing exclusion of everything
  // changes the answer only when libgit2 kept no pattern before it.
  let with_exclusion = [pathspecs.as_slice(), &["!*".to_string()]].concat();
  if matches_probe(&pathspecs)? && !matches_probe(&with_exclusion)? {
    return Ok(vec![".".to_string()]);
  }
  Ok(pathspecs)
}

#[napi(object)]
pub struct IndexAddAllOptions {
  /// Files that are ignored will be skipped (unlike `addPath`). If a file is
  /// already tracked in the index, then it will be updated even if it is
  /// ignored. Pass the `force` flag to skip the checking of ignore rules.
  pub force: Option<bool>,
  /// The `pathspecs` are a list of file names or shell glob patterns that
  /// will matched against files in the repository's working directory. Each
  /// file that matches will be added to the index (either updating an
  /// existing entry or adding a new entry). You can disable glob expansion
  /// and force exact matching with the `disablePathspecMatch` flag.
  pub disable_pathspec_match: Option<bool>,
  /// To emulate `git add -A` and generate an error if the pathspec contains
  /// the exact path of an ignored file (when not using `force`), add the
  /// `checkPathspec` flag. This checks that each entry in `pathspecs`
  /// that is an exact match to a filename on disk is either not ignored or
  /// already in the index. If this check fails, the function will return
  /// an error.
  pub check_pathspec: Option<bool>,
  #[napi(ts_type = "(args: IndexOnMatchCallbackArgs) => number | 'skip' | 'stop' | null | void")]
  /// If you provide a callback function, it will be invoked on each matching
  /// item in the working directory immediately before it is added to /
  /// updated in the index. Return nothing, `null` or `0` to add the item, `'skip'` or
  /// a positive number to skip it, and `'stop'` to end the scan before it. A
  /// negative number ends the scan by throwing an error. Either way, items
  /// that were already handled stay changed in the index. Any other value
  /// throws a `TypeError`.
  pub on_match: Option<Function<'static, IndexOnMatchCallbackArgs, Unknown<'static>>>,
}

impl IndexAddAllOptions {
  /// libgit2 ignores its flag for literal pathspecs when it matches files, so `match_unskipped` does that instead.
  fn is_literal(&self) -> bool {
    self.disable_pathspec_match == Some(true)
  }

  fn checks_pathspec(&self) -> bool {
    self.check_pathspec == Some(true) && self.force != Some(true)
  }

  fn get_flag(&self) -> git2::IndexAddOption {
    if self.force == Some(true) {
      // libgit2 adds ignored files only if no other flag is set.
      git2::IndexAddOption::FORCE
    } else if self.checks_pathspec() && !self.is_literal() {
      git2::IndexAddOption::CHECK_PATHSPEC
    } else {
      git2::IndexAddOption::DEFAULT
    }
  }
}

#[napi(string_enum)]
#[derive(Default)]
/// - `Any` : Match any index stage. `getByPath()` returns the first entry of the path, `removePath()` removes all.
/// - `Normal` : A normal staged file in the index.
/// - `Ancestor` : The ancestor side of a conflict.
/// - `Ours` : The "ours" side of a conflict.
/// - `Theirs` : The "theirs" side of a conflict.
pub enum IndexStage {
  Any,
  #[default]
  Normal,
  Ancestor,
  Ours,
  Theirs,
}

impl IndexStage {
  /// `None` for `Any`: libgit2 has a number for it, but finds only one of the stages with it.
  fn number(self) -> Option<i32> {
    match self {
      IndexStage::Any => None,
      IndexStage::Normal => Some(0),
      IndexStage::Ancestor => Some(1),
      IndexStage::Ours => Some(2),
      IndexStage::Theirs => Some(3),
    }
  }
}

#[napi(object)]
pub struct IndexRemoveOptions {
  pub stage: Option<IndexStage>,
}

#[napi(object)]
pub struct IndexRemoveAllOptions {
  #[napi(ts_type = "(args: IndexOnMatchCallbackArgs) => number | 'skip' | 'stop' | null | void")]
  /// If you provide a callback function, it will be invoked on each matching
  /// item in the index immediately before it is removed. Return nothing, `null` or `0`
  /// to remove the item, `'skip'` or a positive number to skip it, and `'stop'`
  /// to end the scan before it. A negative number ends the scan by throwing an
  /// error. Either way, items that were already handled stay changed in the
  /// index. Any other value throws a `TypeError`.
  pub on_match: Option<Function<'static, IndexOnMatchCallbackArgs, Unknown<'static>>>,
}

#[napi(object)]
pub struct IndexUpdateAllOptions {
  #[napi(ts_type = "(args: IndexOnMatchCallbackArgs) => number | 'skip' | 'stop' | null | void")]
  /// If you provide a callback function, it will be invoked on each matching
  /// item in the index immediately before it is updated (either refreshed or
  /// removed depending on working directory state). Return nothing, `null` or `0` to
  /// update the item, `'skip'` or a positive number to skip it, and `'stop'` to
  /// end the scan before it. A negative number ends the scan by throwing an
  /// error. Either way, items that were already handled stay changed in the
  /// index. Any other value throws a `TypeError`.
  pub on_match: Option<Function<'static, IndexOnMatchCallbackArgs, Unknown<'static>>>,
}

pub(crate) type IndexChecksum = [u8; 20];

/// The checksum at the end of an index file.
pub(crate) fn file_checksum(index: &Path) -> std::io::Result<IndexChecksum> {
  const CHECKSUM_START: SeekFrom = SeekFrom::End(-20);
  let mut checksum = IndexChecksum::default();
  let mut file = File::open(index)?;
  file.seek(CHECKSUM_START)?;
  file.read_exact(&mut checksum)?;
  Ok(checksum)
}

/// git writes zeros in place of the checksum when `index.skipHash` is set.
pub(crate) fn has_checksum(index: &Path) -> std::io::Result<bool> {
  Ok(file_checksum(index)? != IndexChecksum::default())
}

/// The checksum of the content that `index` last read from its file or wrote to it. `read(false)` replaces the entries
/// if the file has another one.
pub(crate) fn loaded_checksum(index: &git2::Index) -> IndexChecksum {
  extern "C" {
    fn git_index_checksum(index: *mut c_void) -> *const IndexChecksum;
  }
  const { assert!(size_of::<git2::Index>() == size_of::<*mut c_void>()) };
  // SAFETY: the only field of `git2::Index` is its pointer to the `git_index`, which lives as long as `index`. libgit2
  // returns a pointer to the SHA-1 inside it.
  unsafe {
    let raw = *std::ptr::from_ref(index).cast::<*mut c_void>();
    *git_index_checksum(raw)
  }
}

type EntryContent = (Vec<u8>, git2::Oid, u32, u16, u16);

/// The version and entries of an index, without cached file stats, for a comparison.
///
/// Version 2 turns into 3 in the file, but not in memory, when an entry needs extended flags.
#[derive(PartialEq, Eq)]
pub(crate) struct IndexContent {
  version: u32,
  entries: Vec<EntryContent>,
}

impl IndexContent {
  pub(crate) fn of(index: &git2::Index) -> Self {
    Self {
      version: Self::version(index),
      entries: Self::entries(index).collect(),
    }
  }

  /// Whether `index`, which this content is from, still has it.
  pub(crate) fn is_still_in(&self, index: &git2::Index) -> bool {
    self.version == Self::version(index)
      && self.entries.len() == index.len()
      && Self::entries(index).zip(&self.entries).all(|(x, y)| x == *y)
  }

  fn version(index: &git2::Index) -> u32 {
    index.version().max(3)
  }

  fn entries(index: &git2::Index) -> impl Iterator<Item = EntryContent> + '_ {
    const ASSUME_UNCHANGED: u16 = 0x8000;
    const INTENT_TO_ADD_AND_SKIP_WORKTREE: u16 = 0x6000;
    let content = |x: git2::IndexEntry| {
      (
        x.path,
        x.id,
        x.mode,
        x.flags & (STAGE_MASK | ASSUME_UNCHANGED),
        x.flags_extended & INTENT_TO_ADD_AND_SKIP_WORKTREE,
      )
    };
    index.iter().map(content)
  }

  /// The index of a repository with `core.ignorecase` is ordered differently from one opened by its path.
  fn sorted(mut self) -> Self {
    self.entries.sort_unstable();
    self
  }
}

pub(crate) fn same_entries(a: &git2::Index, b: &git2::Index) -> bool {
  a.len() == b.len() && IndexContent::of(a).sorted() == IndexContent::of(b).sorted()
}

/// Runs a libgit2 pathspec operation that passes over what `skip` protects, which it would otherwise remove from the
/// index, and asks `on_match` about every other path. `literal` replaces `pathspecs`.
fn match_unskipped(
  mut on_match: Option<&mut git2::IndexMatchedPath<'_>>,
  skip: &SkippedEntries,
  pathspecs: Vec<String>,
  literal: Option<Vec<LiteralPathspec>>,
  run: impl FnOnce(&[String], Option<&mut git2::IndexMatchedPath<'_>>) -> std::result::Result<(), git2::Error>,
) -> crate::Result<std::result::Result<(), git2::Error>> {
  if let Some(names) = literal.filter(|x| !x.is_empty()) {
    let mut callback = |path: &Path, _: &[u8]| {
      let Some(name) = names.iter().find(|x| x.matches(path)) else {
        return SKIP;
      };
      if skip.protects(&path_to_bytes(path)) {
        return SKIP;
      }
      on_match.as_mut().map_or(PROCEED, |x| x(path, name.given.as_bytes()))
    };
    let patterns: Vec<_> = names.iter().flat_map(LiteralPathspec::patterns).collect();
    // Without a pattern, libgit2 takes every path.
    if patterns.is_empty() {
      return Ok(Ok(()));
    }
    return Ok(run(&patterns, Some(&mut callback)));
  }
  if on_match.is_none() && skip.is_empty() {
    return Ok(run(&pathspecs, None));
  }
  let pathspecs = pathspecs_for_callback(pathspecs)?;
  let mut callback = |path: &Path, pathspec: &[u8]| {
    if skip.protects(&path_to_bytes(path)) {
      return SKIP;
    }
    on_match.as_mut().map_or(PROCEED, |x| x(path, pathspec))
  };
  Ok(run(&pathspecs, Some(&mut callback)))
}

/// The name of a file, or of a directory with all that is in it.
struct LiteralPathspec {
  given: String,
  /// Without `.` and `..`, so it is empty for the working directory itself.
  path: PathBuf,
  /// Whether it cannot be the name of a file.
  is_directory: bool,
}

impl LiteralPathspec {
  fn new(given: String) -> Self {
    let mut path = PathBuf::new();
    for component in Path::new(&given).components() {
      match component {
        Component::CurDir => {}
        Component::ParentDir if path.file_name().is_some() => {
          path.pop();
        }
        _ => path.push(component),
      }
    }
    let is_directory = matches!(given.rsplit(std::path::is_separator).next(), Some("" | "." | ".."));
    Self {
      given,
      path,
      is_directory,
    }
  }

  /// Patterns with which libgit2 finds at least every path that this name matches. They keep unrelated paths from the
  /// callback, because git2 panics on Windows when it passes one that is not UTF-8. There are none for a name outside
  /// the working directory.
  fn patterns(&self) -> Vec<String> {
    let is_special = |c: char| {
      matches!(c, '*' | '?' | '[' | '!' | '#' | ' ')
        || c.is_ascii_control()
        || (c == '\\' && !std::path::is_separator(c))
    };
    let path = self.path.to_string_lossy();
    if path.is_empty() {
      return vec!["*".to_string()];
    }
    if !util::starts_with_name(&self.path) {
      return vec![];
    }
    if !path.contains(is_special) {
      return vec![path.into_owned()];
    }
    let pattern = path.replace(is_special, "?");
    vec![format!("{pattern}/*"), pattern]
  }

  fn matches(&self, path: &Path) -> bool {
    // libgit2 gives a nested repository that is not in the index with a trailing slash.
    let is_file = path == self.path && !path_to_bytes(path).ends_with(b"/");
    path.starts_with(&self.path) && !(self.is_directory && is_file)
  }
}

#[napi]
/// A class to represent a git [index][1].
///
/// [1]: https://git-scm.com/book/en/Git-Internals-Git-Objects
pub struct Index {
  pub(crate) inner: Shared<git2::Index>,
}

#[napi]
impl Index {
  #[napi(catch_unwind)]
  /// Get index on-disk version.
  ///
  /// @category Index/Methods
  /// @signature
  /// ```ts
  /// class Index {
  ///   version(): number;
  /// }
  /// ```
  ///
  /// @returns Index on-disk version.
  /// Valid return values are 2, 3, or 4. If 3 is returned, an index
  /// with version 2 may be written instead, if the extension data in
  /// version 3 is not necessary.
  pub fn version(&self) -> crate::Result<u32> {
    Ok(self.inner.get()?.version())
  }

  #[napi(catch_unwind)]
  /// Set index on-disk version.
  ///
  /// @category Index/Methods
  /// @signature
  /// ```ts
  /// class Index {
  ///   setVersion(version: number): void;
  /// }
  /// ```
  ///
  /// @param {string} version - Version to set.
  /// Valid values are 2, 3, or 4. If 2 is given, git_index_write may
  /// write an index with version 3 instead, if necessary to accurately
  /// represent the index.
  pub fn set_version(&self, version: u32) -> crate::Result<()> {
    self
      .inner
      .change_entry(|| Ok(self.inner.get_mut()?.set_version(version)?))
  }

  #[napi(catch_unwind)]
  /// Get one of the entries in the index by its path.
  ///
  /// @category Index/Methods
  /// @signature
  /// ```ts
  /// class Index {
  ///   getByPath(path: string, stage?: IndexStage | null | undefined): IndexEntry | null;
  /// }
  /// ```
  ///
  /// @param {string} path - Path to lookup entry.
  /// @param {IndexStage} [stage] - Git index stage states.
  /// @returns Index entry for the path.
  /// @throws Throws an `InvalidTime` error if a time of the entry cannot be represented as a `Date`.
  pub fn get_by_path(&self, path: String, stage: Option<IndexStage>) -> crate::Result<Option<IndexEntry>> {
    let index = self.inner.get()?;
    // git2 panics on a path that no index entry can have.
    if !util::starts_with_name(Path::new(&path)) || util::has_nul(&path) {
      return Ok(None);
    }
    let path = Path::new(&path);
    let entry = match stage.unwrap_or_default().number() {
      Some(stage) => index.get_path(path, stage),
      None => first_entry(&index, path),
    };
    entry.map(IndexEntry::try_from).transpose()
  }

  #[napi(catch_unwind)]
  /// Add or update an index entry from a file on disk.
  ///
  /// This forces the file to be added to the index, not looking at gitignore
  /// rules.
  ///
  /// If this file currently is the result of a merge conflict, this file will
  /// no longer be marked as conflicting. The data about the conflict will be
  /// moved to the "resolve undo" (REUC) section.
  ///
  /// @category Index/Methods
  /// @signature
  /// ```ts
  /// class Index {
  ///   addPath(path: string): void;
  /// }
  /// ```
  ///
  /// @param {string} path - Relative file path to the repository's working directory and must be
  /// readable.
  ///
  /// @throws This method will fail in bare index instances.
  pub fn add_path(&self, path: String) -> crate::Result<()> {
    self
      .inner
      .change_entry(|| Ok(self.inner.get_mut()?.add_path(Path::new(&path))?))
  }

  #[napi(catch_unwind)]
  /// Add or update index entries matching files in the working directory.
  ///
  /// Entries with the skip-worktree bit set, such as the files outside a
  /// sparse checkout, are skipped and `onMatch` is not called for them.
  /// A file is also skipped if adding it would remove such an entry, for example
  /// a file `docs` while `docs/a.md` is excluded.
  ///
  /// @category Index/Methods
  /// @signature
  /// ```ts
  /// class Index {
  ///   addAll(pathspecs: string[], options?: IndexAddAllOptions | null | undefined): void;
  /// }
  /// ```
  ///
  /// @param {string[]} pathspecs - A List of file names of shell glob patterns that will matched
  /// against files in the repository's working directory. Each file that matches will be added
  /// to the index (either updating an existing entry or adding a new entry).
  /// @param {IndexAddAllOptions} [options] - Options for add or update index entries.
  ///
  /// @throws This method will fail in bare index instances.
  /// @throws Throws if another process changed the sparse checkout after the index was read. Call `read(true)` first,
  /// which discards unsaved changes.
  ///
  /// @example
  ///
  /// Emulate `git add *`:
  ///
  /// ```ts
  /// import { openRepository } from 'es-git';
  ///
  /// const repo = await openRepository('.');
  /// const index = repo.index();
  /// index.addAll(['*']);
  /// index.write();
  /// ```
  pub fn add_all(&self, env: Env, pathspecs: Vec<String>, options: Option<IndexAddAllOptions>) -> crate::Result<()> {
    let flag = options
      .as_ref()
      .map_or(git2::IndexAddOption::DEFAULT, IndexAddAllOptions::get_flag);
    let is_literal = options.as_ref().is_some_and(IndexAddAllOptions::is_literal);
    let checks_literal = is_literal && options.as_ref().is_some_and(IndexAddAllOptions::checks_pathspec);
    let on_match = options.and_then(|x| x.on_match);
    if is_literal {
      util::reject_nul_in("pathspecs", &pathspecs)?;
    }
    self.inner.change_entries(|| {
      let literal = is_literal.then(|| self.literal_pathspecs(&pathspecs)).transpose()?;
      if let Some(names) = literal.as_ref().filter(|_| checks_literal) {
        self.reject_ignored(names)?;
      }
      self.change_matches(env, on_match, pathspecs, literal, |index, pathspecs, cb| {
        index.add_all(pathspecs, flag, cb)
      })
    })
  }

  #[napi(catch_unwind)]
  /// Update the contents of an existing index object in memory by reading
  /// from the hard disk.
  ///
  /// @category Index/Methods
  /// @signature
  /// ```ts
  /// class Index {
  ///   read(force?: boolean | null | undefined): void;
  /// }
  /// ```
  ///
  /// @param {boolean} [force] - If force is `true`, this performs a "hard" read that discards
  /// in-memory changes and always reloads the on-disk index data. If there is no on-disk version,
  /// the index will be cleared.
  ///
  /// If force is `false`, this does a "soft" read that reloads the index data
  /// from disk only if it has changed since the last time it was loaded.
  /// Purely in-memory index data will be untouched. Be aware: if there are
  /// changes on disk, unwritten in-memory changes are discarded.
  pub fn read(&self, force: Option<bool>) -> crate::Result<()> {
    self.inner.get_mut()?.read(force.unwrap_or_default())?;
    Ok(())
  }

  #[napi(catch_unwind)]
  /// Write an existing index object from memory back to disk using an atomic
  /// file lock.
  ///
  /// @category Index/Methods
  /// @signature
  /// ```ts
  /// class Index {
  ///   write(): void;
  /// }
  /// ```
  ///
  /// @throws Throws if another process changed the sparse checkout after the index was read, because this would undo it.
  /// Call `read(true)` first, which discards unsaved changes.
  pub fn write(&self) -> crate::Result<()> {
    self.ensure_skip_bits_current()?;
    self.inner.get_mut()?.write()?;
    Ok(())
  }

  #[napi(catch_unwind)]
  /// Write the index as a tree.
  ///
  /// This method will scan the index and write a representation of its
  /// current state back to disk; it recursively creates tree objects for each
  /// of the subtrees stored in the index, but only returns the OID of the
  /// root tree. This is the OID that can be used e.g. to create a commit.
  ///
  /// The index instance cannot be bare, and needs to be associated to an
  /// existing repository. For an in-memory index, such as the result of
  /// `mergeTrees()` or `mergeCommits()`, use `writeTreeTo()`.
  ///
  /// The index must not contain any file in conflict.
  ///
  /// @category Index/Methods
  /// @signature
  /// ```ts
  /// class Index {
  ///   writeTree(): string;
  /// }
  /// ```
  pub fn write_tree(&self) -> crate::Result<String> {
    let id = self.inner.get_mut()?.write_tree().map(|x| x.to_string())?;
    Ok(id)
  }

  #[napi(catch_unwind)]
  /// Write the index as a tree to the given repository.
  ///
  /// This is the same as `writeTree()`, except that the tree objects are
  /// written to `repo`. The index does not need to be associated to a
  /// repository, so this also works for in-memory indexes, such as the
  /// result of `mergeTrees()` or `mergeCommits()`.
  ///
  /// The index must not contain any file in conflict.
  ///
  /// @category Index/Methods
  /// @signature
  /// ```ts
  /// class Index {
  ///   writeTreeTo(repo: Repository): string;
  /// }
  /// ```
  ///
  /// @param {Repository} repo - Repository to write the tree objects to.
  /// @returns Object ID (SHA1) of the root tree.
  /// @throws Throws error if the index has conflicts.
  ///
  /// @example
  /// ```ts
  /// import { openRepository } from 'es-git';
  ///
  /// const repo = await openRepository('.');
  /// const ours = repo.getCommit(repo.revparseSingle('main'));
  /// const theirs = repo.getCommit(repo.revparseSingle('feature'));
  ///
  /// const index = repo.mergeCommits(ours, theirs);
  /// if (!index.hasConflicts()) {
  ///   const tree = repo.getTree(index.writeTreeTo(repo));
  /// }
  /// ```
  pub fn write_tree_to(&self, repo: &Repository) -> crate::Result<String> {
    // An index caches the trees it has written and does not check that they exist in `repo`. A copy
    // of the entries has no such cache.
    let mut uncached = git2::Index::new()?;
    for entry in self.inner.get()?.iter() {
      uncached.add(&entry)?;
    }
    let id = uncached.write_tree_to(&*repo.inner.get()?).map(|x| x.to_string())?;
    Ok(id)
  }

  #[napi(catch_unwind)]
  /// Remove an index entry corresponding to a file on disk.
  ///
  /// If this file currently is the result of a merge conflict, this file will
  /// no longer be marked as conflicting. The data about the conflict will be
  /// moved to the "resolve undo" (REUC) section.
  ///
  /// @category Index/Methods
  /// @signature
  /// ```ts
  /// class Index {
  ///   removePath(path: string, options?: IndexRemoveOptions | null | undefined): void;
  /// }
  /// ```
  ///
  /// @param {string} path - Relative file path to the repository's working directory.
  /// @param {IndexRemoveOptions} options - Options for remove an index entry.
  pub fn remove_path(&self, path: String, options: Option<IndexRemoveOptions>) -> crate::Result<()> {
    self.inner.change_entry(|| {
      let mut index = self.inner.get_mut()?;
      match options.and_then(|x| x.stage).and_then(IndexStage::number) {
        Some(stage) => index.remove(Path::new(&path), stage)?,
        None => index.remove_path(Path::new(&path))?,
      }
      Ok(())
    })
  }

  #[napi(catch_unwind)]
  /// Remove all matching index entries.
  ///
  /// Entries with the skip-worktree bit set, such as the files outside a
  /// sparse checkout, are skipped and `onMatch` is not called for them.
  ///
  /// @category Index/Methods
  /// @signature
  /// ```ts
  /// class Index {
  ///   removeAll(pathspecs: string[], options?: IndexRemoveAllOptions | null | undefined): void;
  /// }
  /// ```
  ///
  /// @param {string[]} pathspecs - A List of file names of shell glob patterns that will matched
  /// against files in the repository's working directory
  /// @param {IndexRemoveAllOptions} options - Options for remove all matching index entry.
  /// @throws Throws if another process changed the sparse checkout after the index was read. Call `read(true)` first,
  /// which discards unsaved changes.
  pub fn remove_all(
    &self,
    env: Env,
    pathspecs: Vec<String>,
    options: Option<IndexRemoveAllOptions>,
  ) -> crate::Result<()> {
    self
      .inner
      .remove_entries(|| self.remove_unskipped(env, pathspecs, options.and_then(|x| x.on_match)))
  }

  #[napi(catch_unwind)]
  /// Update all index entries to match the working directory.
  ///
  /// This scans the existing index entries and synchronizes them with the
  /// working directory, deleting them if the corresponding working directory
  /// file no longer exists otherwise updating the information (including
  /// adding the latest version of file to the ODB if needed).
  ///
  /// Entries with the skip-worktree bit set, such as the files outside a
  /// sparse checkout, are skipped and `onMatch` is not called for them.
  ///
  /// @category Index/Methods
  /// @signature
  /// ```ts
  /// class Index {
  ///   updateAll(pathspecs: string[], options?: IndexUpdateAllOptions | null | undefined): void;
  /// }
  /// ```
  ///
  /// @param {string[]} pathspecs - A List of file names of shell glob patterns that will matched
  /// against files in the repository's working directory
  /// @param {IndexUpdateAllOptions} options - Options for update all matching index entry.
  ///
  /// @throws This method will fail in bare index instances.
  /// @throws Throws if another process changed the sparse checkout after the index was read. Call `read(true)` first,
  /// which discards unsaved changes.
  pub fn update_all(
    &self,
    env: Env,
    pathspecs: Vec<String>,
    options: Option<IndexUpdateAllOptions>,
  ) -> crate::Result<()> {
    let on_match = options.and_then(|x| x.on_match);
    self.inner.change_entries(|| {
      self.change_matches(env, on_match, pathspecs, None, |index, pathspecs, cb| {
        index.update_all(pathspecs, cb)
      })
    })
  }

  #[napi(catch_unwind)]
  /// Get the count of entries currently in the index.
  ///
  /// @category Index/Methods
  /// @signature
  /// ```ts
  /// class Index {
  ///   count(): number;
  /// }
  /// ```
  ///
  /// @returns The count of entries currently in the index.
  pub fn count(&self) -> crate::Result<u32> {
    Ok(crate::util::to_u32(self.inner.get()?.len()))
  }

  #[napi(catch_unwind)]
  /// Return `true` is there is no entry in the index.
  ///
  /// @category Index/Methods
  /// @signature
  /// ```ts
  /// class Index {
  ///   isEmpty(): boolean;
  /// }
  /// ```
  ///
  /// @returns Return `true` is there is no entry in the index.
  pub fn is_empty(&self) -> crate::Result<bool> {
    Ok(self.inner.get()?.is_empty())
  }

  #[napi(catch_unwind)]
  /// Get the full path to the index file on disk.
  ///
  /// @category Index/Methods
  /// @signature
  /// ```ts
  /// class Index {
  ///   path(): string | null;
  /// }
  /// ```
  ///
  /// @returns Returns `null` if this is an in-memory index.
  pub fn path(&self) -> crate::Result<Option<String>> {
    Ok(self.inner.get()?.path().map(util::path_to_string))
  }

  #[napi(catch_unwind)]
  /// Does this index have conflicts?
  ///
  /// @category Index/Methods
  /// @signature
  /// ```ts
  /// class Index {
  ///   hasConflicts(): boolean;
  /// }
  /// ```
  ///
  /// @returns Returns `true` if the index contains conflicts, `false` if it does not.
  pub fn has_conflicts(&self) -> crate::Result<bool> {
    Ok(self.inner.get()?.has_conflicts())
  }

  #[napi(catch_unwind)]
  /// Get an iterator over the entries in this index.
  ///
  /// @category Index/Methods
  /// @signature
  /// ```ts
  /// class Index {
  ///   entries(): IndexEntries;
  /// }
  /// ```
  ///
  /// @returns An iterator over the entries in this index.
  /// @throws The iterator throws an `InvalidTime` error at an entry whose time cannot be represented as a `Date`. To go on
  /// with the entries after it, loop over the same iterator again.
  pub fn entries(&self) -> crate::Result<IndexEntries> {
    Ok(IndexEntries {
      entries: Positions::new(&self.inner, git2::Index::len)?,
    })
  }
}

impl Index {
  /// Fails if writing the index would undo a change of the sparse checkout by another process, or while it is in use.
  pub(crate) fn ensure_skip_bits_current(&self) -> crate::Result<()> {
    let index = self.inner.get_mut()?;
    match self.inner.owner() {
      Some(repo) => ensure_skip_bits_current(&*repo.get()?, &index),
      None => Ok(()),
    }
  }

  /// The entries that a pathspec operation must leave alone. Fails while the index is in use.
  fn skipped_entries(&self) -> crate::Result<SkippedEntries> {
    let index = self.inner.get_mut()?;
    match self.inner.owner() {
      Some(repo) => SkippedEntries::of_repository(&*repo.get()?, &index),
      None => Ok(SkippedEntries::new(&index, false)),
    }
  }

  fn literal_pathspecs(&self, pathspecs: &[String]) -> crate::Result<Vec<LiteralPathspec>> {
    let mut names: Vec<_> = pathspecs
      .iter()
      .filter(|x| !x.is_empty())
      .cloned()
      .map(LiteralPathspec::new)
      .collect();
    let index = self.inner.get()?;
    for name in names
      .iter_mut()
      .filter(|x| x.is_directory && util::starts_with_name(&x.path))
    {
      // A submodule is a directory, but its entry has the path of the directory itself.
      let entry = index.get_path(&name.path, 0);
      name.is_directory = entry.is_none_or(|x| x.mode != u32::from(git2::FileMode::Commit));
    }
    Ok(names)
  }

  /// What `GIT_INDEX_ADD_CHECK_PATHSPEC` does, for names that libgit2 would read as patterns.
  fn reject_ignored(&self, names: &[LiteralPathspec]) -> crate::Result<()> {
    let Some(repo) = self.inner.owner() else { return Ok(()) };
    let repo = repo.get()?;
    let Some(workdir) = repo.workdir() else { return Ok(()) };
    let index = self.inner.get()?;
    for LiteralPathspec {
      given,
      path,
      is_directory,
    } in names
    {
      if !is_directory
        && util::starts_with_name(path)
        && index.get_path(path, 0).is_none()
        && workdir.join(path).is_file()
        && repo.is_path_ignored(path)?
      {
        return Err(
          git2::Error::new(
            git2::ErrorCode::InvalidSpec,
            git2::ErrorClass::Invalid,
            format!("pathspec contains ignored file '{given}'"),
          )
          .into(),
        );
      }
    }
    Ok(())
  }

  fn remove_unskipped(
    &self,
    env: Env,
    pathspecs: Vec<String>,
    on_match: Option<Function<'static, IndexOnMatchCallbackArgs, Unknown<'static>>>,
  ) -> crate::Result<()> {
    let skip = self.skipped_entries()?;
    let mut index = self.inner.get_mut()?;
    let Some(on_match) = on_match else {
      return Ok(match_unskipped(None, &skip, pathspecs, None, |pathspecs, cb| {
        index.remove_all(pathspecs, cb)
      })??);
    };
    let pathspecs = pathspecs_for_callback(pathspecs)?;
    let mut callback = SyncCallback::new(env, &on_match);
    // libgit2 reads the entry again after the callback returns, when the callback may have removed it.
    let mut matches = Vec::new();
    index.remove_all(
      &pathspecs,
      Some(&mut |path: &Path, pathspec: &[u8]| {
        if !skip.protects(&path_to_bytes(path)) {
          matches.push((path.to_path_buf(), pathspec.to_vec()));
        }
        SKIP
      }),
    )?;
    drop(index);
    let parked = self.inner.park()?;
    let result = remove_matches(env, &parked, &matches, &mut callback)?;
    callback.check(result)
  }

  /// Runs `git_index_add_all` or `git_index_update_all`, whose callback may use and change the index or close the
  /// repository: libgit2 first lists the files that differ and copies their paths, and then no longer needs the entries
  /// to stay in place. It reads each listed file only just before its callback, so changing a later file may make the
  /// call fail halfway. This does not hold for `git_index_remove_all`, which goes through the entries.
  fn change_matches(
    &self,
    env: Env,
    on_match: Option<Function<'static, IndexOnMatchCallbackArgs, Unknown<'static>>>,
    pathspecs: Vec<String>,
    literal: Option<Vec<LiteralPathspec>>,
    run: impl FnOnce(
      &mut git2::Index,
      &[String],
      Option<&mut git2::IndexMatchedPath<'_>>,
    ) -> std::result::Result<(), git2::Error>,
  ) -> crate::Result<()> {
    // The second handle does not check that the index is free.
    let skip = self.skipped_entries()?;
    let Some(on_match) = on_match else {
      let mut index = self.inner.get_mut()?;
      return Ok(match_unskipped(None, &skip, pathspecs, literal, |pathspecs, cb| {
        run(&mut index, pathspecs, cb)
      })??);
    };
    let mut callback = SyncCallback::new(env, &on_match);
    let mut on_match =
      |path: &Path, pathspec: &[u8]| callback.call_for_number(IndexOnMatchCallbackArgs::new(path, pathspec));
    let _parked = self.inner.park()?;
    let on_match: Option<&mut git2::IndexMatchedPath<'_>> = Some(&mut on_match);
    let result = match self.inner.second_handle()? {
      Some(mut index) => match_unskipped(on_match, &skip, pathspecs, literal, |x, cb| run(&mut index, x, cb))?,
      None => {
        let mut index = self.inner.get_mut()?;
        match_unskipped(on_match, &skip, pathspecs, literal, |x, cb| run(&mut index, x, cb))?
      }
    };
    callback.check(result)
  }
}

/// Removes the entries of `matches` that `callback` accepts. An entry that is gone by its turn is passed over.
///
/// The index is not in use while `callback` runs, so the callback may change it, or close the repository.
fn remove_matches(
  env: Env,
  index: &Parked<git2::Index>,
  matches: &[(PathBuf, Vec<u8>)],
  callback: &mut SyncCallback,
) -> crate::Result<std::result::Result<(), git2::Error>> {
  for (path, pathspec) in matches {
    if !index.with_mut(env, |x| first_entry(x, path).is_some())? {
      continue;
    }
    match callback.call_for_number(IndexOnMatchCallbackArgs::new(path, pathspec)) {
      PROCEED => {
        if let Err(e) = index.with_mut(env, |x| x.remove_path(path))? {
          return Ok(Err(e));
        }
      }
      answer if answer < 0 => {
        return Ok(Err(git2::Error::new(
          git2::ErrorCode::GenericError,
          git2::ErrorClass::Callback,
          format!("callback returned {answer}"),
        )))
      }
      _ => {}
    }
  }
  Ok(Ok(()))
}

/// The entry for `path` in the lowest stage that has one.
fn first_entry(index: &git2::Index, path: &Path) -> Option<git2::IndexEntry> {
  (0..=3).find_map(|stage| index.get_path(path, stage))
}

#[napi(iterator)]
/// An iterator over the entries in an index.
pub struct IndexEntries {
  entries: Positions<git2::Index>,
}

#[napi]
impl<'env> ScopedGenerator<'env> for IndexEntries {
  type Yield = IndexEntry;
  type Next = ();
  type Return = ();

  fn next(&mut self, env: &'env Env, _value: Option<Self::Next>) -> Option<Self::Yield> {
    next_or_throw(env, || {
      self
        .entries
        .next(|index, x| index.get(x).map(IndexEntry::try_from))?
        .transpose()
    })
  }
}

#[napi]
impl Repository {
  #[napi(catch_unwind)]
  /// Get the Index file for this repository.
  ///
  /// If a custom index has not been set, the default index for the repository
  /// will be returned (the one located in `.git/index`).
  ///
  /// @category Repository/Methods
  /// @signature
  /// ```ts
  /// class Repository {
  ///   index(): Index;
  /// }
  /// ```
  ///
  /// @returns The index file for this repository.
  pub fn index(&self) -> crate::Result<Index> {
    Ok(Index {
      inner: self.inner.index()?,
    })
  }
}
