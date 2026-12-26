use crate::handle::{Positions, Shared};
use crate::index::Index;
use crate::iterable::next_or_throw;
use crate::repository::Repository;
use crate::sparse_checkout::{guard_index, IndexUse};
use crate::tree::Tree;
use crate::util::panic_message;
use crate::util::{bitflags_contain, reject_nul};
use napi::bindgen_prelude::*;
use napi::iterator::ScopedGenerator;
use napi_derive::napi;
use std::panic::{catch_unwind, AssertUnwindSafe};

#[napi]
#[repr(u32)]
/// - `DiffFlags.Binary` : File(s) treated as binary data.
/// - `DiffFlags.NotBinary` : File(s) treated as text data.
/// - `DiffFlags.ValidId` : `id` value is known correct.
/// - `DiffFlags.Exists` : File exists at this side of the delta.
pub enum DiffFlags {
  Binary = 1,
  NotBinary = 2,
  ValidId = 4,
  Exists = 8,
}

#[napi(catch_unwind)]
/// Check diff flags contains given flags.
///
/// @category Diff
/// @signature
/// ```ts
/// function diffFlagsContains(source: number, target: number): boolean;
/// ```
///
/// @param {number} source - Source flags.
/// @param {number} target - Target flags.
/// @returns Returns `true` is source flags contains target flags.
///
/// @example
/// ```ts
/// import { DiffDelta, DiffFlags, diffFlagsContains } from 'es-git';
///
/// const delta: DiffDelta;
/// console.assert(diffFlagsContains(delta.flags(), DiffFlags.Binary | DiffFlags.ValidId));
/// ```
pub fn diff_flags_contains(source: u32, target: u32) -> bool {
  bitflags_contain(
    git2::DiffFlags::from_bits_retain(source),
    git2::DiffFlags::from_bits_retain(target),
  )
}

#[napi(string_enum)]
/// - `Unmodified` : No changes.
/// - `Added` : Entry does not exist in an old version.
/// - `Deleted` : Entry does not exist in a new version.
/// - `Modified` : Entry content changed between old and new.
/// - `Renamed` : Entry was renamed between old and new.
/// - `Copied` : Entry was copied from another old entry.
/// - `Ignored` : Entry is ignored item in workdir.
/// - `Untracked` : Entry is untracked item in workdir.
/// - `Typechange` : Type of entry changed between old and new.
/// - `Unreadable` : Entry is unreadable.
/// - `Conflicted` : Entry in the index is conflicted.
pub enum DeltaType {
  Unmodified,
  Added,
  Deleted,
  Modified,
  Renamed,
  Copied,
  Ignored,
  Untracked,
  Typechange,
  Unreadable,
  Conflicted,
}

impl From<git2::Delta> for DeltaType {
  fn from(value: git2::Delta) -> Self {
    match value {
      git2::Delta::Unmodified => DeltaType::Unmodified,
      git2::Delta::Added => DeltaType::Added,
      git2::Delta::Deleted => DeltaType::Deleted,
      git2::Delta::Modified => DeltaType::Modified,
      git2::Delta::Renamed => DeltaType::Renamed,
      git2::Delta::Copied => DeltaType::Copied,
      git2::Delta::Ignored => DeltaType::Ignored,
      git2::Delta::Untracked => DeltaType::Untracked,
      git2::Delta::Typechange => DeltaType::Typechange,
      git2::Delta::Unreadable => DeltaType::Unreadable,
      git2::Delta::Conflicted => DeltaType::Conflicted,
    }
  }
}

impl From<DeltaType> for git2::Delta {
  fn from(value: DeltaType) -> Self {
    match value {
      DeltaType::Unmodified => git2::Delta::Unmodified,
      DeltaType::Added => git2::Delta::Added,
      DeltaType::Deleted => git2::Delta::Deleted,
      DeltaType::Modified => git2::Delta::Modified,
      DeltaType::Renamed => git2::Delta::Renamed,
      DeltaType::Copied => git2::Delta::Copied,
      DeltaType::Ignored => git2::Delta::Ignored,
      DeltaType::Untracked => git2::Delta::Untracked,
      DeltaType::Typechange => git2::Delta::Typechange,
      DeltaType::Unreadable => git2::Delta::Unreadable,
      DeltaType::Conflicted => git2::Delta::Conflicted,
    }
  }
}

#[napi(string_enum)]
#[derive(Default)]
/// Possible output formats for diff data.
///
/// - `Patch`: Full `git diff` (default)
/// - `PatchHeader` : Just the headers of the patch
/// - `Raw` : Like `git diff --raw` the headers of the patch
/// - `NameOnly` : Like `git diff --name-only`
/// - `NameStatus` : Like `git diff --name-status`
/// - `PatchId` : `git diff` as used by `git patch-id`
pub enum DiffFormat {
  #[default]
  Patch,
  PatchHeader,
  Raw,
  NameOnly,
  NameStatus,
  PatchId,
}

impl From<DiffFormat> for git2::DiffFormat {
  fn from(value: DiffFormat) -> Self {
    match value {
      DiffFormat::Patch => git2::DiffFormat::Patch,
      DiffFormat::PatchHeader => git2::DiffFormat::PatchHeader,
      DiffFormat::Raw => git2::DiffFormat::Raw,
      DiffFormat::NameOnly => git2::DiffFormat::NameOnly,
      DiffFormat::NameStatus => git2::DiffFormat::NameStatus,
      DiffFormat::PatchId => git2::DiffFormat::PatchId,
    }
  }
}

#[napi(object)]
pub struct DiffPrintOptions {
  pub format: Option<DiffFormat>,
}

#[napi(object)]
pub struct DiffFindOptions {
  /// Look for renames?
  pub renames: Option<bool>,
  /// Consider old side of modified for renames?
  pub renames_from_rewrites: Option<bool>,
  /// Look for copies?
  pub copies: Option<bool>,
  /// Consider unmodified as copy sources?
  ///
  /// For this to work correctly, use `includeUnmodified` when the initial
  /// diff is being generated.
  pub copies_from_unmodified: Option<bool>,
  /// Mark significant rewrites for split.
  pub rewrites: Option<bool>,
  /// Actually split large rewrites into delete/add pairs
  pub break_rewrites: Option<bool>,
  /// Find renames/copies for untracked items in working directory.
  ///
  /// For this to work correctly use the `includeUntracked` option when the
  /// initial diff is being generated.
  pub for_untracked: Option<bool>,
  /// Turn on all finding features.
  pub all: Option<bool>,
  /// Measure similarity ignoring leading whitespace (default)
  pub ignore_leading_whitespace: Option<bool>,
  /// Measure similarity ignoring all whitespace
  pub ignore_whitespace: Option<bool>,
  /// Measure similarity including all data
  pub dont_ignore_whitespace: Option<bool>,
  /// Measure similarity only by comparing SHAs (fast and cheap)
  pub exact_match_only: Option<bool>,
  /// Do not break rewrites unless they contribute to a rename.
  ///
  /// Normally, `breakRewrites` and `rewrites` will measure the
  /// self-similarity of modified files and split the ones that have changed a
  /// lot into a delete/add pair. Then the sides of that pair will be
  /// considered candidates for rename and copy detection
  ///
  /// If you add this flag in and the split pair is not used for an actual
  /// rename or copy, then the modified record will be restored to a regular
  /// modified record instead of being split.
  pub break_rewrites_for_renames_only: Option<bool>,
  /// Remove any unmodified deltas after find_similar is done.
  ///
  /// Using `copiesFromUnmodified` to emulate the `--find-copies-harder`
  /// behavior requires building a diff with the `includeUnmodified` flag. If
  /// you do not want unmodified records in the final result, pas this flag to
  /// have them removed.
  pub remove_unmodified: Option<bool>,
  /// Similarity to consider a file renamed (default 50)
  pub rename_threshold: Option<u16>,
  /// Similarity of modified to be eligible rename source (default 50)
  pub rename_from_rewrite_threshold: Option<u16>,
  /// Similarity to consider a file copy (default 50)
  pub copy_threshold: Option<u16>,
  /// Similarity to split modify into delete/add pair (default 60)
  pub break_rewrite_threshold: Option<u16>,
  /// Maximum similarity sources to examine for a file (somewhat like
  /// git-diff's `-l` option or `diff.renameLimit` config)
  ///
  /// Defaults to 200
  pub rename_limit: Option<u32>,
}

impl From<DiffFindOptions> for git2::DiffFindOptions {
  fn from(value: DiffFindOptions) -> Self {
    let mut opts = git2::DiffFindOptions::default();
    if let Some(flag) = value.renames {
      opts.renames(flag);
    }
    if let Some(flag) = value.renames_from_rewrites {
      opts.renames_from_rewrites(flag);
    }
    if let Some(flag) = value.copies {
      opts.copies(flag);
    }
    if let Some(flag) = value.copies_from_unmodified {
      opts.copies_from_unmodified(flag);
    }
    if let Some(flag) = value.rewrites {
      opts.rewrites(flag);
    }
    if let Some(flag) = value.break_rewrites {
      opts.break_rewrites(flag);
    }
    if let Some(flag) = value.for_untracked {
      opts.for_untracked(flag);
    }
    if let Some(flag) = value.all {
      opts.all(flag);
    }
    if let Some(flag) = value.ignore_leading_whitespace {
      opts.ignore_leading_whitespace(flag);
    }
    if let Some(flag) = value.ignore_whitespace {
      opts.ignore_whitespace(flag);
    }
    if let Some(flag) = value.dont_ignore_whitespace {
      opts.dont_ignore_whitespace(flag);
    }
    if let Some(flag) = value.exact_match_only {
      opts.exact_match_only(flag);
    }
    if let Some(flag) = value.break_rewrites_for_renames_only {
      opts.break_rewrites_for_renames_only(flag);
    }
    if let Some(flag) = value.remove_unmodified {
      opts.remove_unmodified(flag);
    }
    if let Some(val) = value.rename_threshold {
      opts.rename_threshold(val);
    }
    if let Some(val) = value.rename_from_rewrite_threshold {
      opts.rename_from_rewrite_threshold(val);
    }
    if let Some(val) = value.copy_threshold {
      opts.copy_threshold(val);
    }
    if let Some(val) = value.break_rewrite_threshold {
      opts.break_rewrite_threshold(val);
    }
    if let Some(val) = value.rename_limit {
      opts.rename_limit(val as usize);
    }
    opts
  }
}

#[napi]
/// The diff object that contains all individual file deltas.
///
/// This is an opaque structure which will be allocated by one of the diff
/// generator functions on the `Repository` class (e.g. `diffTreeToTree`
/// or other `diff*` functions).
pub struct Diff {
  pub(crate) inner: Shared<git2::Diff<'static>>,
}

#[napi]
impl Diff {
  #[napi(catch_unwind)]
  /// Merge one diff into another.
  ///
  /// This merges items from the "from" list into the "self" list.  The
  /// resulting diff will have all items that appear in either list.
  /// If an item appears in both lists, then it will be "merged" to appear
  /// as if the old version was from the "onto" list and the new version
  /// is from the "from" list (with the exception that if the item has a
  /// pending DELETE in the middle, then it will show as deleted).
  ///
  /// @category Diff/Methods
  /// @signature
  /// ```ts
  /// class Diff {
  ///   merge(diff: Diff): void;
  /// }
  /// ```
  ///
  /// @param {Diff} diff - Another diff to merge.
  pub fn merge(&self, diff: &Diff) -> crate::Result<()> {
    self.inner.get_mut()?.merge(&*diff.inner.get()?)?;
    Ok(())
  }

  #[napi(catch_unwind)]
  /// Returns an iterator over the deltas in this diff.
  ///
  /// @category Diff/Methods
  /// @signature
  /// ```ts
  /// class Diff {
  ///   deltas(): Deltas;
  /// }
  /// ```
  ///
  /// @returns An iterator over the deltas in this diff.
  pub fn deltas(&self) -> crate::Result<Deltas> {
    Ok(Deltas {
      deltas: Positions::new(&self.inner, |diff| diff.deltas().len())?,
    })
  }

  #[napi(catch_unwind)]
  /// Check if deltas are sorted case sensitively or insensitively.
  ///
  /// @category Diff/Methods
  /// @signature
  /// ```ts
  /// class Diff {
  ///   isSortedIcase(): boolean;
  /// }
  /// ```
  ///
  /// @returns Returns `true` if deltas are sorted case insensitively.
  pub fn is_sorted_icase(&self) -> crate::Result<bool> {
    Ok(self.inner.get()?.is_sorted_icase())
  }

  #[napi(catch_unwind)]
  /// Accumulate diff statistics for all patches.
  ///
  /// @category Diff/Methods
  /// @signature
  /// ```ts
  /// class Diff {
  ///   stats(): DiffStats;
  /// }
  /// ```
  ///
  /// @returns Diff statistics for all patches.
  pub fn stats(&self) -> crate::Result<DiffStats> {
    Ok(DiffStats {
      inner: self.inner.get()?.stats()?,
    })
  }

  #[napi(catch_unwind)]
  /// Iterate over a diff generating formatted text output.
  ///
  /// The output follows `git diff`. For the `Patch` and `PatchId` formats, each
  /// content line is prefixed with its origin: `+` for an added line, `-` for a
  /// deleted line and a single space for a context line. File headers, hunk
  /// headers (`@@ ... @@`), binary notices and `\ No newline at end of file`
  /// markers are emitted as-is.
  ///
  /// Bytes that are not valid UTF-8, such as the contents of a Latin-1 or Shift-JIS
  /// file, are replaced with U+FFFD. No line is dropped, but the original bytes are
  /// lost, so such a patch may not apply.
  ///
  /// @category Diff/Methods
  /// @signature
  /// ```ts
  /// class Diff {
  ///   print(options?: DiffPrintOptions | null | undefined): string;
  /// }
  /// ```
  ///
  /// @param {DiffPrintOptions} [options] - Print options for diff.
  /// @returns Formatted text output. With the default `Patch` format, this is a unified patch like `git diff`.
  /// @throws If the diff cannot be generated, for example because a file changed or was removed after the diff was created.
  /// @example
  /// ```ts
  /// const diff = repo.diffIndexToWorkdir();
  /// console.log(diff.print());
  /// // diff --git a/A b/A
  /// // index f70f10e..784f93d 100644
  /// // --- a/A
  /// // +++ b/A
  /// // @@ -1 +1 @@
  /// // -A
  /// // +A modified
  /// ```
  pub fn print(&self, options: Option<DiffPrintOptions>) -> crate::Result<String> {
    let format = options.and_then(|x| x.format).unwrap_or_default();
    let mut output: Vec<u8> = vec![];
    self.inner.get()?.print(format.into(), |_delta, _hunk, line| {
      if let origin @ (' ' | '+' | '-') = line.origin() {
        output.push(origin as u8);
      }
      output.extend_from_slice(line.content());
      true
    })?;
    // Decoded once at the end so that a character split across callbacks stays intact.
    Ok(String::from_utf8_lossy(&output).into_owned())
  }

  #[napi(catch_unwind)]
  /// Transform a diff marking file renames, copies, etc.
  ///
  /// This modifies a diff in place, replacing old entries that look like
  /// renames or copies with new entries reflecting those changes. This also
  /// will, if requested, break modified files into add/remove pairs if the
  /// amount of change is above a threshold.
  ///
  /// @category Diff/Methods
  /// @signature
  /// ```ts
  /// class Diff {
  ///   findSimilar(options?: DiffFindOptions | null | undefined): void;
  /// }
  /// ```
  ///
  /// @param {DiffFindOptions} [options] - Options for finding diff.
  pub fn find_similar(&self, options: Option<DiffFindOptions>) -> crate::Result<()> {
    self
      .inner
      .get_mut()?
      .find_similar(options.map(git2::DiffFindOptions::from).as_mut())?;
    Ok(())
  }
}

#[napi]
/// A class describing a hunk of a diff.
pub struct DiffStats {
  pub(crate) inner: git2::DiffStats,
}

#[napi]
impl DiffStats {
  #[napi(getter, catch_unwind)]
  /// Get the total number of files changed in a diff.
  ///
  /// @category Diff/DiffStats
  /// @signature
  /// ```ts
  /// class DiffStats {
  ///   get filesChanged(): number;
  /// }
  /// ```
  ///
  /// @returns Total number of files changed in a diff.
  pub fn files_changed(&self) -> f64 {
    self.inner.files_changed() as f64
  }

  #[napi(getter, catch_unwind)]
  /// Get the total number of insertions in a diff
  ///
  /// @category Diff/DiffStats
  /// @signature
  /// ```ts
  /// class DiffStats {
  ///   get insertions(): number;
  /// }
  /// ```
  ///
  /// @returns Total number of insertions in a diff.
  pub fn insertions(&self) -> f64 {
    self.inner.insertions() as f64
  }

  #[napi(getter, catch_unwind)]
  /// Get the total number of deletions in a diff
  ///
  /// @category Diff/DiffStats
  /// @signature
  /// ```ts
  /// class DiffStats {
  ///   get deletions(): number;
  /// }
  /// ```
  ///
  /// @returns Total number of deletions in a diff.
  pub fn deletions(&self) -> f64 {
    self.inner.deletions() as f64
  }
}

#[napi(iterator)]
/// An iterator over the diffs in a delta.
pub struct Deltas {
  deltas: Positions<git2::Diff<'static>>,
}

#[napi]
impl<'env> ScopedGenerator<'env> for Deltas {
  type Yield = DiffDelta;
  type Next = ();
  type Return = ();

  fn next(&mut self, env: &'env Env, _value: Option<Self::Next>) -> Option<Self::Yield> {
    next_or_throw(env, || {
      self.deltas.next(|diff, x| diff.get_delta(x).map(DiffDelta::from))
    })
  }
}

#[napi]
#[derive(Clone)]
/// Description of changes to one entry.
pub struct DiffDelta {
  flags: git2::DiffFlags,
  num_files: u16,
  status: git2::Delta,
  old_file: DiffFile,
  new_file: DiffFile,
}

// libgit2 frees a delta with its diff, and `merge` / `findSimilar` free it while the diff lives on,
// so a delta handed to JavaScript holds a copy.
impl From<git2::DiffDelta<'_>> for DiffDelta {
  fn from(delta: git2::DiffDelta<'_>) -> Self {
    Self {
      flags: delta.flags(),
      num_files: delta.nfiles(),
      status: delta.status(),
      old_file: DiffFile::from(delta.old_file()),
      new_file: DiffFile::from(delta.new_file()),
    }
  }
}

#[napi]
impl DiffDelta {
  #[napi(catch_unwind)]
  /// Returns the flags on the delta.
  ///
  /// @category Diff/DiffDelta
  /// @signature
  /// ```ts
  /// class DiffDelta {
  ///   flags(): number;
  /// }
  /// ```
  ///
  /// @returns The flags on the delta.
  ///
  /// @example
  /// ```ts
  /// import { DiffDelta, DiffFlags, diffFlagsContains } from 'es-git';
  ///
  /// const delta: DiffDelta;
  /// console.assert(diffFlagsContains(delta.flags(), DiffFlags.Binary | DiffFlags.ValidId));
  /// ```
  pub fn flags(&self) -> u32 {
    self.flags.bits()
  }

  #[napi(catch_unwind)]
  /// Returns the number of files in this delta.
  ///
  /// @category Diff/DiffDelta
  /// @signature
  /// ```ts
  /// class DiffDelta {
  ///   numFiles(): number;
  /// }
  /// ```
  ///
  /// @returns The number of files in this delta.
  pub fn num_files(&self) -> u32 {
    self.num_files as u32
  }

  #[napi(catch_unwind)]
  /// Returns the status of this entry.
  ///
  /// @category Diff/DiffDelta
  /// @signature
  /// ```ts
  /// class DiffDelta {
  ///   status(): DeltaType;
  /// }
  /// ```
  ///
  /// @returns The status of this entry.
  pub fn status(&self) -> DeltaType {
    self.status.into()
  }

  #[napi(catch_unwind)]
  /// Return the file which represents the "from" side of the diff.
  ///
  /// What side this means depends on the function that was used to generate
  /// the diff and will be documented on the function itself.
  ///
  /// @category Diff/DiffDelta
  /// @signature
  /// ```ts
  /// class DiffDelta {
  ///   oldFile(): DiffFile;
  /// }
  /// ```
  ///
  /// @returns The file which represents the "from" side of the diff.
  pub fn old_file(&self) -> DiffFile {
    self.old_file.clone()
  }

  #[napi(catch_unwind)]
  /// Return the file which represents the "to" side of the diff.
  ///
  /// What side this means depends on the function that was used to generate
  /// the diff and will be documented on the function itself.
  ///
  /// @category Diff/DiffDelta
  /// @signature
  /// ```ts
  /// class DiffDelta {
  ///   newFile(): DiffFile;
  /// }
  /// ```
  ///
  /// @returns The file which represents the "to" side of the diff.
  pub fn new_file(&self) -> DiffFile {
    self.new_file.clone()
  }
}

#[napi(string_enum)]
/// Valid modes for index and tree entries.
pub enum FileMode {
  Unreadable,
  Tree,
  Blob,
  BlobGroupWritable,
  BlobExecutable,
  Link,
  Commit,
}

impl From<git2::FileMode> for FileMode {
  fn from(value: git2::FileMode) -> Self {
    match value {
      git2::FileMode::Unreadable => FileMode::Unreadable,
      git2::FileMode::Tree => FileMode::Tree,
      git2::FileMode::Blob => FileMode::Blob,
      git2::FileMode::BlobGroupWritable => FileMode::BlobGroupWritable,
      git2::FileMode::BlobExecutable => FileMode::BlobExecutable,
      git2::FileMode::Link => FileMode::Link,
      git2::FileMode::Commit => FileMode::Commit,
    }
  }
}

impl From<FileMode> for git2::FileMode {
  fn from(value: FileMode) -> Self {
    match value {
      FileMode::Unreadable => git2::FileMode::Unreadable,
      FileMode::Tree => git2::FileMode::Tree,
      FileMode::Blob => git2::FileMode::Blob,
      FileMode::BlobGroupWritable => git2::FileMode::BlobGroupWritable,
      FileMode::BlobExecutable => git2::FileMode::BlobExecutable,
      FileMode::Link => git2::FileMode::Link,
      FileMode::Commit => git2::FileMode::Commit,
    }
  }
}

#[napi]
/// Description of one side of a delta.
///
/// Although this is called a "file" it could represent a file, a symbolic
/// link, a submodule commit id, or even a tree (although that only happens if
/// you are tracking type changes or ignored/untracked directories).
#[derive(Clone)]
pub struct DiffFile {
  id: git2::Oid,
  path: Option<String>,
  size: u64,
  is_binary: bool,
  is_valid_id: bool,
  exists: bool,
  /// The message of git2's panic for a mode it does not know.
  mode: std::result::Result<git2::FileMode, String>,
}

impl From<git2::DiffFile<'_>> for DiffFile {
  fn from(file: git2::DiffFile<'_>) -> Self {
    Self {
      id: file.id(),
      // On Windows, `path()` panics if the name is not UTF-8.
      path: file.path_bytes().map(|x| String::from_utf8_lossy(x).into_owned()),
      size: file.size(),
      is_binary: file.is_binary(),
      is_valid_id: file.is_valid_id(),
      exists: file.exists(),
      mode: catch_unwind(AssertUnwindSafe(|| file.mode())).map_err(|panic| panic_message(panic.as_ref())),
    }
  }
}

#[napi]
impl DiffFile {
  #[napi(catch_unwind)]
  /// Returns the Oid of this item.
  ///
  /// If this entry represents an absent side of a diff (e.g. the `oldFile`
  /// of a `Added` delta), then the oid returned will be zeroes.
  ///
  /// @category Diff/DiffFile
  /// @signature
  /// ```ts
  /// class DiffFile {
  ///   id(): string;
  /// }
  /// ```
  ///
  /// @returns The Oid of this item.
  pub fn id(&self) -> String {
    self.id.to_string()
  }

  #[napi(catch_unwind)]
  /// Returns the path of the entry relative to the working directory of the
  /// repository.
  ///
  /// @category Diff/DiffFile
  /// @signature
  /// ```ts
  /// class DiffFile {
  ///   path(): string | null;
  /// }
  /// ```
  ///
  /// @returns Ths path of the entry relative to the working directory of the repository.
  pub fn path(&self) -> Option<String> {
    self.path.clone()
  }

  #[napi(catch_unwind)]
  /// Returns the size of this entry, in bytes.
  ///
  /// @category Diff/DiffFile
  /// @signature
  /// ```ts
  /// class DiffFile {
  ///   size(): number;
  /// }
  /// ```
  ///
  /// @returns The size of this entry, in bytes.
  pub fn size(&self) -> f64 {
    self.size as f64
  }

  #[napi(catch_unwind)]
  /// Returns `true` if file(s) are treated as binary data.
  ///
  /// @category Diff/DiffFile
  /// @signature
  /// ```ts
  /// class DiffFile {
  ///   isBinary(): boolean;
  /// }
  /// ```
  ///
  /// @returns Returns `true` if file(s) are treated as binary data.
  pub fn is_binary(&self) -> bool {
    self.is_binary
  }

  #[napi(catch_unwind)]
  /// Returns `true` if `id` value is known correct.
  ///
  /// @category Diff/DiffFile
  /// @signature
  /// ```ts
  /// class DiffFile {
  ///   isValidId(): boolean;
  /// }
  /// ```
  ///
  /// @returns Returns `true` if `id` value is known correct.
  pub fn is_valid_id(&self) -> bool {
    self.is_valid_id
  }

  #[napi(catch_unwind)]
  /// Returns `true` if file exists at this side of the delta.
  ///
  /// @category Diff/DiffFile
  /// @signature
  /// ```ts
  /// class DiffFile {
  ///   exists(): boolean;
  /// }
  /// ```
  ///
  /// @returns Returns `true` if file exists at this side of the delta.
  pub fn exists(&self) -> bool {
    self.exists
  }

  #[napi(catch_unwind)]
  /// Returns file mode.
  ///
  /// @category Diff/DiffFile
  /// @signature
  /// ```ts
  /// class DiffFile {
  ///   mode(): FileMode;
  /// }
  /// ```
  ///
  /// @returns
  pub fn mode(&self) -> napi::Result<FileMode> {
    self.mode.clone().map(FileMode::from).map_err(napi::Error::from_reason)
  }
}

#[napi(object)]
pub struct DiffOptions {
  /// Flag indicating whether the sides of the diff will be reversed.
  pub reverse: Option<bool>,
  /// Flag indicating whether ignored files are included.
  pub include_ignored: Option<bool>,
  /// Flag indicating whether ignored directories are traversed deeply or not.
  pub recurse_ignored_dirs: Option<bool>,
  /// Flag indicating whether untracked files are in the diff
  pub include_untracked: Option<bool>,
  /// Flag indicating whether untracked directories are traversed deeply or
  /// not.
  pub recurse_untracked_dirs: Option<bool>,
  /// Flag indicating whether unmodified files are in the diff.
  pub include_unmodified: Option<bool>,
  /// If enabled, then Typechange delta records are generated.
  pub include_typechange: Option<bool>,
  /// Event with `includeTypechange`, the tree returned generally shows a
  /// deleted blob. This flag correctly labels the tree transitions as a
  /// typechange record with the `newFile`'s mode set to tree.
  ///
  /// Note that the tree SHA will not be available.
  pub include_typechange_trees: Option<bool>,
  /// Flag indicating whether file mode changes are ignored.
  pub ignore_filemode: Option<bool>,
  /// Flag indicating whether all submodules should be treated as unmodified.
  pub ignore_submodules: Option<bool>,
  /// Flag indicating whether case insensitive filenames should be used.
  pub ignore_case: Option<bool>,
  /// If pathspecs are specified, this flag means that they should be applied
  /// as an exact match instead of a fnmatch pattern.
  pub disable_pathspec_match: Option<bool>,
  /// Disable updating the `binary` flag in delta records. This is useful when
  /// iterating over a diff if you don't need hunk and data callbacks and want
  /// to avoid having to load a file completely.
  pub skip_binary_check: Option<bool>,
  /// When diff finds an untracked directory, to match the behavior of core
  /// Git, it scans the contents for ignored and untracked files. If all
  /// contents are ignored, then the directory is ignored; if any contents are
  /// not ignored, then the directory is untracked. This is extra work that
  /// may not matter in many cases.
  ///
  /// This flag turns off that scan and immediately labels an untracked
  /// directory as untracked (changing the behavior to not match core git).
  pub enable_fast_untracked_dirs: Option<bool>,
  /// When diff finds a file in the working directory with stat information
  /// different from the index, but the OID ends up being the same, write the
  /// correct stat information into the index. Note: without this flag, diff
  /// will always leave the index untouched.
  pub update_index: Option<bool>,
  /// Include unreadable files in the diff
  pub include_unreadable: Option<bool>,
  /// Include unreadable files in the diff as untracked files
  pub include_unreadable_as_untracked: Option<bool>,
  /// Treat all files as text, disabling binary attributes and detection.
  pub force_text: Option<bool>,
  /// Treat all files as binary, disabling text diffs
  pub force_binary: Option<bool>,
  /// Ignore all whitespace
  pub ignore_whitespace: Option<bool>,
  /// Ignore changes in the amount of whitespace
  pub ignore_whitespace_change: Option<bool>,
  /// Ignore whitespace at the end of line
  pub ignore_whitespace_eol: Option<bool>,
  /// Ignore blank lines
  pub ignore_blank_lines: Option<bool>,
  /// When generating patch text, include the content of untracked files.
  ///
  /// This automatically turns on `includeUntracked` but it does not turn on
  /// `recurseUntrackedDirs`. Add that flag if you want the content of every
  /// single untracked file.
  pub show_untracked_content: Option<bool>,
  /// When generating output, include the names of unmodified files if they
  /// are included in the `Diff`. Normally these are skipped in the formats
  /// that list files (e.g. name-only, name-status, raw). Even with this these
  /// will not be included in the patch format.
  pub show_unmodified: Option<bool>,
  /// Use the "patience diff" algorithm
  pub patience: Option<bool>,
  /// Take extra time to find the minimal diff
  pub minimal: Option<bool>,
  /// Include the necessary deflate/delta information so that `git-apply` can
  /// apply given diff information to binary files.
  pub show_binary: Option<bool>,
  /// Use a heuristic that takes indentation and whitespace into account
  /// which generally can produce better diffs when dealing with ambiguous
  /// diff hunks.
  pub indent_heuristic: Option<bool>,
  /// Set the number of unchanged lines that define the boundary of a hunk
  /// (and to display before and after).
  ///
  /// The default value for this is 3.
  pub context_lines: Option<u32>,
  /// Set the maximum number of unchanged lines between hunk boundaries before
  /// the hunks will be merged into one.
  ///
  /// The default value for this is 0.
  pub interhunk_lines: Option<u32>,
  /// The default value for this is `core.abbrev` or 7 if unset.
  pub id_abbrev: Option<u16>,
  /// Maximum size (in bytes) above which a blob will be marked as binary
  /// automatically.
  ///
  /// A negative value will disable this entirely.
  ///
  /// The default value for this is 512MB.
  pub max_size: Option<i64>,
  /// The virtual "directory" to prefix old file names with in hunk headers.
  ///
  /// The default value for this is "a".
  pub old_prefix: Option<String>,
  /// The virtual "directory" to prefix new file names with in hunk headers.
  ///
  /// The default value for this is "b".
  pub new_prefix: Option<String>,
  /// Add to the array of paths/fnmatch patterns to constrain the diff.
  pub pathspecs: Option<Vec<String>>,
}

impl TryFrom<DiffOptions> for git2::DiffOptions {
  type Error = crate::Error;

  fn try_from(value: DiffOptions) -> crate::Result<Self> {
    let mut opts = git2::DiffOptions::new();
    if let Some(reverse) = value.reverse {
      opts.reverse(reverse);
    }
    if let Some(include_ignored) = value.include_ignored {
      opts.include_ignored(include_ignored);
    }
    if let Some(recurse_ignored_dirs) = value.recurse_ignored_dirs {
      opts.recurse_ignored_dirs(recurse_ignored_dirs);
    }
    if let Some(include_untracked) = value.include_untracked {
      opts.include_untracked(include_untracked);
    }
    if let Some(recurse_untracked_dirs) = value.recurse_untracked_dirs {
      opts.recurse_untracked_dirs(recurse_untracked_dirs);
    }
    if let Some(include_unmodified) = value.include_unmodified {
      opts.include_unmodified(include_unmodified);
    }
    if let Some(include_typechange) = value.include_typechange {
      opts.include_typechange(include_typechange);
    }
    if let Some(include_typechange_trees) = value.include_typechange_trees {
      opts.include_typechange_trees(include_typechange_trees);
    }
    if let Some(ignore_filemode) = value.ignore_filemode {
      opts.ignore_filemode(ignore_filemode);
    }
    if let Some(ignore_submodules) = value.ignore_submodules {
      opts.ignore_submodules(ignore_submodules);
    }
    if let Some(ignore_case) = value.ignore_case {
      opts.ignore_case(ignore_case);
    }
    if let Some(disable_pathspec_match) = value.disable_pathspec_match {
      opts.disable_pathspec_match(disable_pathspec_match);
    }
    if let Some(skip_binary_check) = value.skip_binary_check {
      opts.skip_binary_check(skip_binary_check);
    }
    if let Some(enable_fast_untracked_dirs) = value.enable_fast_untracked_dirs {
      opts.enable_fast_untracked_dirs(enable_fast_untracked_dirs);
    }
    if let Some(update_index) = value.update_index {
      opts.update_index(update_index);
    }
    if let Some(include_unreadable) = value.include_unreadable {
      opts.include_unreadable(include_unreadable);
    }
    if let Some(include_unreadable_as_untracked) = value.include_unreadable_as_untracked {
      opts.include_unreadable_as_untracked(include_unreadable_as_untracked);
    }
    if let Some(force_text) = value.force_text {
      opts.force_text(force_text);
    }
    if let Some(force_binary) = value.force_binary {
      opts.force_binary(force_binary);
    }
    if let Some(ignore_whitespace) = value.ignore_whitespace {
      opts.ignore_whitespace(ignore_whitespace);
    }
    if let Some(ignore_whitespace_change) = value.ignore_whitespace_change {
      opts.ignore_whitespace_change(ignore_whitespace_change);
    }
    if let Some(ignore_whitespace_eol) = value.ignore_whitespace_eol {
      opts.ignore_whitespace_eol(ignore_whitespace_eol);
    }
    if let Some(ignore_blank_lines) = value.ignore_blank_lines {
      opts.ignore_blank_lines(ignore_blank_lines);
    }
    if let Some(show_untracked_content) = value.show_untracked_content {
      opts.show_untracked_content(show_untracked_content);
    }
    if let Some(show_unmodified) = value.show_unmodified {
      opts.show_unmodified(show_unmodified);
    }
    if let Some(patience) = value.patience {
      opts.patience(patience);
    }
    if let Some(minimal) = value.minimal {
      opts.minimal(minimal);
    }
    if let Some(show_binary) = value.show_binary {
      opts.show_binary(show_binary);
    }
    if let Some(indent_heuristic) = value.indent_heuristic {
      opts.indent_heuristic(indent_heuristic);
    }
    if let Some(context_lines) = value.context_lines {
      opts.context_lines(context_lines);
    }
    if let Some(interhunk_lines) = value.interhunk_lines {
      opts.interhunk_lines(interhunk_lines);
    }
    if let Some(id_abbrev) = value.id_abbrev {
      opts.id_abbrev(id_abbrev);
    }
    if let Some(max_size) = value.max_size {
      opts.max_size(max_size);
    }
    if let Some(old_prefix) = value.old_prefix {
      opts.old_prefix(reject_nul("oldPrefix", old_prefix)?);
    }
    if let Some(new_prefix) = value.new_prefix {
      opts.new_prefix(reject_nul("newPrefix", new_prefix)?);
    }
    if let Some(pathspecs) = value.pathspecs {
      for pathspec in pathspecs {
        opts.pathspec(reject_nul("pathspecs", pathspec)?);
      }
    }
    Ok(opts)
  }
}

#[napi]
impl Repository {
  #[napi(catch_unwind)]
  /// Create a diff with the difference between two tree objects.
  ///
  /// This is equivalent to `git diff <old-tree> <new-tree>`.
  ///
  /// @category Repository/Methods
  /// @signature
  /// ```ts
  /// class Repository {
  ///   diffTreeToTree(
  ///     oldTree?: Tree | null | undefined,
  ///     newTree?: Tree | null | undefined,
  ///     options?: DiffOptions | null | undefined,
  ///   ): Diff;
  /// }
  /// ```
  ///
  /// @param {Tree} [oldTree] - Tree used for the "oldFile" side of the delta. If you not pass,
  /// then an empty tree is used.
  /// @param {Tree} [newTree] - Tree used for the "newFile" side of the delta. If you not pass,
  /// then an empty tree is used.
  /// @param {DiffOptions} [options] - Describing options about how the diff should be executed.
  ///
  /// @returns {Diff} Diff between two tree objects.
  /// @throws Throws error if the `oldTree` and `newTree` is `null`.
  pub fn diff_tree_to_tree(
    &self,
    old_tree: Option<&Tree>,
    new_tree: Option<&Tree>,
    options: Option<DiffOptions>,
  ) -> crate::Result<Diff> {
    let mut opts = options
      .map(git2::DiffOptions::try_from)
      .transpose()?
      .unwrap_or_default();
    let old_tree = old_tree.map(|x| x.inner.get()).transpose()?;
    let new_tree = new_tree.map(|x| x.inner.get()).transpose()?;
    let inner = self
      .inner
      .derive(|repo| repo.diff_tree_to_tree(old_tree.as_deref(), new_tree.as_deref(), Some(&mut opts)))?;
    Ok(Diff { inner })
  }

  #[napi(catch_unwind)]
  /// Create a diff between two index objects.
  ///
  /// @category Repository/Methods
  /// @signature
  /// ```ts
  /// class Repository {
  ///   diffIndexToIndex(
  ///     oldIndex: Index,
  ///     newIndex: Index,
  ///     options?: DiffOptions | null | undefined,
  ///   ): Diff;
  /// }
  /// ```
  ///
  /// @param {Index} [oldIndex] - Index used for the "oldFile" side of the delta.
  /// @param {Index} [newIndex] - Index used for the "newFile" side of the delta.
  /// @param {DiffOptions} [options] - Describing options about how the diff should be executed.
  ///
  /// @returns {Diff} Diff between two index objects.
  pub fn diff_index_to_index(
    &self,
    old_index: &Index,
    new_index: &Index,
    options: Option<DiffOptions>,
  ) -> crate::Result<Diff> {
    let mut opts = options
      .map(git2::DiffOptions::try_from)
      .transpose()?
      .unwrap_or_default();
    let old_index = old_index.inner.get()?;
    let new_index = new_index.inner.get()?;
    let inner = self
      .inner
      .derive(|repo| repo.diff_index_to_index(&old_index, &new_index, Some(&mut opts)))?;
    Ok(Diff { inner })
  }

  #[napi(catch_unwind)]
  /// Create a diff between the repository index and the workdir directory.
  ///
  /// This matches the `git diff` command.  See the note below on
  /// `diffTreeToWorkdir` for a discussion of the difference between
  /// `git diff` and `git diff HEAD` and how to emulate a `git diff <treeish>`
  /// using libgit2.
  ///
  /// @category Repository/Methods
  /// @signature
  /// ```ts
  /// class Repository {
  ///   diffIndexToWorkdir(index?: Index | null | undefined, options?: DiffOptions | null | undefined): Diff;
  /// }
  /// ```
  ///
  /// @param {Index} [index] - Index used for the "oldFile" side of the delta. The working directory
  /// will be used for the "newFile" side of the delta.
  ///
  /// If not you pass, then the existing index of the repository  will be used. In this case,
  /// the index will be refreshed from disk (if it has changed) before the diff is generated.
  ///
  /// @param {DiffOptions} [options] - Describing options about how the diff should be executed.
  ///
  /// @returns {Diff} Diff between the repository index and the workdir directory.
  pub fn diff_index_to_workdir(&self, index: Option<&Index>, options: Option<DiffOptions>) -> crate::Result<Diff> {
    let updates_index = options.as_ref().is_some_and(|x| x.update_index == Some(true));
    let mut opts = options
      .map(git2::DiffOptions::try_from)
      .transpose()?
      .unwrap_or_default();
    let mut diff = |index: Option<&git2::Index>| {
      self
        .inner
        .derive(|repo| repo.diff_index_to_workdir(index, Some(&mut opts)))
    };
    let is_own_index = index.is_some_and(|x| x.inner.is_index_of(&self.inner));
    // libgit2 updates the index of this repository, whichever one it compares.
    let _index = (updates_index && !is_own_index)
      .then(|| self.inner.change_index())
      .transpose()?;
    match index {
      Some(index) if updates_index => index.ensure_skip_bits_current()?,
      Some(_) => {}
      None => drop(guard_index(&self.inner, IndexUse::Reloaded)?),
    }
    let inner = match index {
      Some(index) if updates_index => diff(Some(&*index.inner.get_mut()?))?,
      Some(index) => diff(Some(&*index.inner.get()?))?,
      None => diff(None)?,
    };
    Ok(Diff { inner })
  }

  #[napi(catch_unwind)]
  /// Create a diff between a tree and the working directory.
  ///
  /// The tree you provide will be used for the "oldFile" side of the delta,
  /// and the working directory will be used for the "newFile" side.
  ///
  /// This is not the same as `git diff <treeish>` or `git diff-index <treeish>`.
  /// Those commands use information from the index, whereas this
  /// function strictly returns the differences between the tree and the files
  /// in the working directory, regardless of the state of the index. Use
  /// `diffTreeToWorkdirWithIndex` to emulate those commands.
  ///
  /// To see difference between this and `diffTreeToWorkdirWithIndex`,
  /// consider the example of a staged file deletion where the file has then
  /// been put back into the working dir and further modified. The
  /// tree-to-workdir diff for that file is 'modified', but `git diff` would
  /// show status 'deleted' since there is a staged delete.
  ///
  /// @category Repository/Methods
  /// @signature
  /// ```ts
  /// class Repository {
  ///   diffTreeToWorkdir(oldTree?: Tree | null | undefined, options?: DiffOptions | null | undefined): Diff;
  /// }
  /// ```
  ///
  /// @param {Tree} [oldTree] - Tree used for the "oldFile" side of the delta. If you not pass,
  /// then an empty tree is used.
  ///
  /// @param {DiffOptions} [options] - Describing options about how the diff should be executed.
  ///
  /// @returns {Diff} Diff between a tree and the working directory.
  pub fn diff_tree_to_workdir(&self, old_tree: Option<&Tree>, options: Option<DiffOptions>) -> crate::Result<Diff> {
    let mut opts = options
      .map(git2::DiffOptions::try_from)
      .transpose()?
      .unwrap_or_default();
    let old_tree = old_tree.map(|x| x.inner.get()).transpose()?;
    let inner = self
      .inner
      .derive(|repo| repo.diff_tree_to_workdir(old_tree.as_deref(), Some(&mut opts)))?;
    Ok(Diff { inner })
  }

  #[napi(catch_unwind)]
  /// Create a diff between a tree and the working directory using index data
  /// to account for staged deletes, tracked files, etc.
  ///
  /// This emulates `git diff <tree>` by diffing the tree to the index and
  /// the index to the working directory and blending the results into a
  /// single diff that includes staged deleted, etc.
  ///
  /// @category Repository/Methods
  /// @signature
  /// ```ts
  /// class Repository {
  ///   diffTreeToWorkdirWithIndex(oldTree?: Tree | null | undefined, options?: DiffOptions | null | undefined): Diff;
  /// }
  /// ```
  ///
  /// @param {Tree} [oldTree] - Tree used for the "oldFile" side of the delta. If you not pass,
  /// then an empty tree is used.
  ///
  /// @param {DiffOptions} [options] - Describing options about how the diff should be executed.
  ///
  /// @returns {Diff} Diff between a tree and the working directory using index data to account for
  /// staged deletes, tracked files, etc.
  pub fn diff_tree_to_workdir_with_index(
    &self,
    old_tree: Option<&Tree>,
    options: Option<DiffOptions>,
  ) -> crate::Result<Diff> {
    let updates_index = options.as_ref().is_some_and(|x| x.update_index == Some(true));
    let mut opts = options
      .map(git2::DiffOptions::try_from)
      .transpose()?
      .unwrap_or_default();
    let old_tree = old_tree.map(|x| x.inner.get()).transpose()?;
    let _index = updates_index.then(|| self.inner.change_index()).transpose()?;
    guard_index(&self.inner, IndexUse::Reloaded)?;
    let inner = self
      .inner
      .derive(|repo| repo.diff_tree_to_workdir_with_index(old_tree.as_deref(), Some(&mut opts)))?;
    Ok(Diff { inner })
  }
}
