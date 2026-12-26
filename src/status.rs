use crate::diff::DiffDelta;
use crate::handle::{find_through_objects, Shared};
use crate::iterable::next_or_throw;
use crate::pathspec;
use crate::repository::Repository;
use crate::sparse_checkout::{find_entry, is_skipped, with_present_files};
use crate::util::{has_nul, reject_nul_in, to_repo_path};
use napi::bindgen_prelude::*;
use napi::iterator::ScopedGenerator;
use napi_derive::napi;
use std::path::Path;

#[napi(object)]
/// State of one path. `index*` fields compare `HEAD` with the index (staged changes),
/// `wt*` fields compare the index with the working directory (changes not staged).
/// Several can be `true` at once, for example for a file edited again after staging.
pub struct Status {
  /// The file is unchanged: every other field is `false`.
  pub current: bool,
  /// Staged as a new file: in the index, not in `HEAD`.
  pub index_new: bool,
  /// Staged with different content or a different executable bit than in `HEAD`.
  pub index_modified: bool,
  /// Staged as deleted: in `HEAD`, not in the index.
  pub index_deleted: bool,
  /// Staged under a new path. Only set with `renamesHeadToIndex`; without it, a rename
  /// is one `indexDeleted` entry and one `indexNew` entry.
  pub index_renamed: bool,
  /// Staged as a different type than in `HEAD`, such as a file replaced by a symbolic link.
  pub index_typechange: bool,
  /// Untracked: in the working directory, not in the index.
  pub wt_new: bool,
  /// Changed in the working directory since it was staged or committed.
  pub wt_modified: bool,
  /// In the index, missing from the working directory.
  pub wt_deleted: bool,
  /// Different type in the working directory than in the index, such as a file replaced
  /// by a symbolic link.
  pub wt_typechange: bool,
  /// Moved in the working directory without staging. Only set with
  /// `renamesIndexToWorkdir`; without it, a rename is one `wtDeleted` entry and one
  /// `wtNew` entry.
  pub wt_renamed: bool,
  /// File information (`stat`) could not be read. Only set with `includeUnreadable`. Lacking
  /// read permission on the file itself does not set it.
  pub wt_unreadable: bool,
  /// Untracked and matched by an ignore rule.
  pub ignored: bool,
  /// Has an unresolved merge conflict in the index.
  pub conflicted: bool,
}

impl From<git2::Status> for Status {
  fn from(value: git2::Status) -> Self {
    let current = value.is_empty();
    let index_new = value.contains(git2::Status::INDEX_NEW);
    let index_modified = value.contains(git2::Status::INDEX_MODIFIED);
    let index_deleted = value.contains(git2::Status::INDEX_DELETED);
    let index_renamed = value.contains(git2::Status::INDEX_RENAMED);
    let index_typechange = value.contains(git2::Status::INDEX_TYPECHANGE);
    let wt_new = value.contains(git2::Status::WT_NEW);
    let wt_modified = value.contains(git2::Status::WT_MODIFIED);
    let wt_deleted = value.contains(git2::Status::WT_DELETED);
    let wt_typechange = value.contains(git2::Status::WT_TYPECHANGE);
    let wt_renamed = value.contains(git2::Status::WT_RENAMED);
    let wt_unreadable = value.contains(git2::Status::WT_UNREADABLE);
    let ignored = value.contains(git2::Status::IGNORED);
    let conflicted = value.contains(git2::Status::CONFLICTED);
    Self {
      current,
      index_new,
      index_modified,
      index_deleted,
      index_renamed,
      index_typechange,
      wt_new,
      wt_modified,
      wt_deleted,
      wt_typechange,
      wt_renamed,
      wt_unreadable,
      ignored,
      conflicted,
    }
  }
}

#[napi(string_enum)]
/// - `Index` : Only gives status based on HEAD to index comparison, not looking at
/// working directory changes.
/// - `Workdir` : Only gives status based on index to working directory comparison, not
/// comparing the index to the HEAD.
/// - `IndexAndWorkdir` : The default, this roughly matches `git status --porcelain` regarding
/// which files are included and in what order.
pub enum StatusShow {
  Index,
  Workdir,
  IndexAndWorkdir,
}

impl From<StatusShow> for git2::StatusShow {
  fn from(value: StatusShow) -> git2::StatusShow {
    match value {
      StatusShow::Index => git2::StatusShow::Index,
      StatusShow::Workdir => git2::StatusShow::Workdir,
      StatusShow::IndexAndWorkdir => git2::StatusShow::IndexAndWorkdir,
    }
  }
}

#[napi(object)]
/// Options for `Repository.statuses()`. With no options, or with every field
/// left out, the result is the same as `git status` with ignored files listed:
/// index and working directory, untracked files and the files inside untracked
/// directories, ignored files, no rename detection.
pub struct StatusOptions {
  /// Which comparisons to report: `Index` (HEAD to index only), `Workdir`
  /// (index to working directory only) or `IndexAndWorkdir`.
  /// Default: `IndexAndWorkdir`.
  pub show: Option<StatusShow>,
  /// Only report paths matching one of these fnmatch-style patterns, or with
  /// `disablePathspecMatch`, equal to one of these paths.
  /// Default: every path.
  pub pathspecs: Option<Vec<String>>,
  /// Report untracked files. Only applies when the working directory is shown.
  /// Default: `true`.
  pub include_untracked: Option<bool>,
  /// Report ignored files. Only applies when the working directory is shown.
  /// Default: `true`.
  pub include_ignored: Option<bool>,
  /// Report unmodified files too.
  /// Default: `false`.
  pub include_unmodified: Option<bool>,
  /// Skip submodules unless their type changed.
  /// Default: `false`.
  pub exclude_submodules: Option<bool>,
  /// Report each file inside an untracked directory instead of the directory
  /// alone (with a trailing slash).
  /// Default: `true`.
  pub recurse_untracked_dirs: Option<bool>,
  /// Treat `pathspecs` as literal paths instead of patterns.
  /// Default: `false`.
  pub disable_pathspec_match: Option<bool>,
  /// Report each file inside an ignored directory instead of the directory
  /// alone, like `git ls-files -o -i --exclude-standard`.
  /// Default: `false`.
  pub recurse_ignored_dirs: Option<bool>,
  /// Detect renames between HEAD and the index, reported as `indexRenamed`.
  /// Default: `false`.
  pub renames_head_to_index: Option<bool>,
  /// Detect renames between the index and the working directory, reported as
  /// `wtRenamed`. Default: `false`.
  pub renames_index_to_workdir: Option<bool>,
  /// Sort paths case-sensitively regardless of the file system.
  /// Cannot be combined with `sortCaseInsensitively`.
  /// Default: `false`, which sorts as the file system does.
  pub sort_case_sensitively: Option<bool>,
  /// Sort paths case-insensitively regardless of the file system.
  /// Cannot be combined with `sortCaseSensitively`.
  /// Default: `false`, which sorts as the file system does.
  pub sort_case_insensitively: Option<bool>,
  /// Let rename detection also consider files rewritten in place.
  /// Default: `false`.
  pub renames_from_rewrites: Option<bool>,
  /// Do not reload the index from disk when it changed outside this process.
  /// Cannot be combined with `updateIndex`.
  /// Default: `false`.
  pub no_refresh: Option<bool>,
  /// Write refreshed stat information for unchanged files back to the index
  /// file, which speeds up later calls. Cannot be combined with `noRefresh`. Has no
  /// effect while a file outside a sparse checkout is in the working directory.
  /// Default: `false`.
  pub update_index: Option<bool>,
  /// Report files whose information (`stat`) cannot be read, as `wtUnreadable`, instead
  /// of skipping them. This does not cover files that only lack read permission: if the
  /// content of one has to be compared, the call throws.
  /// Cannot be combined with `includeUnreadableAsUntracked`.
  /// Default: `false`.
  pub include_unreadable: Option<bool>,
  /// Report files whose information (`stat`) cannot be read as untracked (`wtNew`)
  /// instead of skipping them.
  /// Cannot be combined with `includeUnreadable`.
  /// Default: `false`.
  pub include_unreadable_as_untracked: Option<bool>,
  /// Similarity, from 0 to 100, at which a pair of files counts as a rename
  /// when rename detection is on. `0` uses the default.
  /// Default: `50`.
  pub rename_threshold: Option<u32>,
}

const MAX_RENAME_THRESHOLD: u16 = 100;

fn exclusive(options: [(&str, Option<bool>); 2]) -> crate::Result<()> {
  let [(a, a_set), (b, b_set)] = options;
  if a_set == Some(true) && b_set == Some(true) {
    return Err(
      Error::new(
        napi::Status::InvalidArg,
        format!("status options `{a}` and `{b}` cannot be combined"),
      )
      .into(),
    );
  }
  Ok(())
}

impl TryFrom<StatusOptions> for git2::StatusOptions {
  type Error = crate::Error;

  fn try_from(value: StatusOptions) -> crate::Result<Self> {
    exclusive([
      ("sortCaseSensitively", value.sort_case_sensitively),
      ("sortCaseInsensitively", value.sort_case_insensitively),
    ])?;
    exclusive([("noRefresh", value.no_refresh), ("updateIndex", value.update_index)])?;
    exclusive([
      ("includeUnreadable", value.include_unreadable),
      ("includeUnreadableAsUntracked", value.include_unreadable_as_untracked),
    ])?;
    let mut opts = git2::StatusOptions::new();
    opts.include_untracked(value.include_untracked.unwrap_or(true));
    opts.include_ignored(value.include_ignored.unwrap_or(true));
    opts.recurse_untracked_dirs(value.recurse_untracked_dirs.unwrap_or(true));
    if let Some(show) = value.show {
      opts.show(show.into());
    }
    if let Some(pathspecs) = value.pathspecs {
      let pathspecs = reject_nul_in("pathspecs", &pathspecs)?;
      let (patterns, is_literal) = pathspec::for_options(&pathspecs, value.disable_pathspec_match);
      opts.disable_pathspec_match(is_literal);
      for pattern in patterns {
        opts.pathspec(pattern);
      }
    }
    if let Some(include_unmodified) = value.include_unmodified {
      opts.include_unmodified(include_unmodified);
    }
    if let Some(exclude_submodules) = value.exclude_submodules {
      opts.exclude_submodules(exclude_submodules);
    }
    if let Some(recurse_ignored_dirs) = value.recurse_ignored_dirs {
      opts.recurse_ignored_dirs(recurse_ignored_dirs);
    }
    if let Some(renames_head_to_index) = value.renames_head_to_index {
      opts.renames_head_to_index(renames_head_to_index);
    }
    if let Some(renames_index_to_workdir) = value.renames_index_to_workdir {
      opts.renames_index_to_workdir(renames_index_to_workdir);
    }
    if let Some(sort_case_sensitively) = value.sort_case_sensitively {
      opts.sort_case_sensitively(sort_case_sensitively);
    }
    if let Some(sort_case_insensitively) = value.sort_case_insensitively {
      opts.sort_case_insensitively(sort_case_insensitively);
    }
    if let Some(renames_from_rewrites) = value.renames_from_rewrites {
      opts.renames_from_rewrites(renames_from_rewrites);
    }
    if let Some(no_refresh) = value.no_refresh {
      opts.no_refresh(no_refresh);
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
    if let Some(rename_threshold) = value.rename_threshold {
      let rename_threshold = u16::try_from(rename_threshold)
        .ok()
        .filter(|threshold| *threshold <= MAX_RENAME_THRESHOLD)
        .ok_or_else(|| {
          Error::new(
            napi::Status::InvalidArg,
            format!("status option `renameThreshold` must be between 0 and {MAX_RENAME_THRESHOLD}"),
          )
        })?;
      opts.rename_threshold(rename_threshold);
    }
    Ok(opts)
  }
}

/// What libgit2 lists without options.
fn default_options() -> git2::StatusOptions {
  let mut options = git2::StatusOptions::new();
  options
    .include_untracked(true)
    .include_ignored(true)
    .recurse_untracked_dirs(true);
  options
}

/// Like `Repository::status_file()`, but does not read the index again. `None` where that fails.
fn status_without_refresh(repo: &git2::Repository, path: &str) -> crate::Result<Option<git2::Status>> {
  if has_nul(path) {
    return Ok(None);
  }
  let mut options = default_options();
  options
    .recurse_ignored_dirs(true)
    .include_unmodified(true)
    .disable_pathspec_match(true)
    .no_refresh(true)
    .pathspec(path);
  let statuses = repo.statuses(Some(&mut options))?;
  let entry = statuses.get(0).filter(|_| statuses.len() == 1);
  Ok(
    entry
      .filter(|x| x.path_bytes().eq_ignore_ascii_case(path.as_bytes()))
      .map(|x| x.status()),
  )
}

fn is_skip_worktree(index: &git2::Index, path: &[u8]) -> bool {
  find_entry(index, path).is_some_and(|entry| is_skipped(&entry))
}

/// Removes the `WT_DELETED` libgit2 reports for skip-worktree entries that are missing from the
/// working directory (libgit2#5813). git treats them as unmodified.
fn hide_skip_worktree_deletion(
  status: git2::Status,
  is_skip_worktree: impl FnOnce() -> crate::Result<bool>,
) -> crate::Result<(git2::Status, bool)> {
  if status.contains(git2::Status::WT_DELETED) && is_skip_worktree()? {
    Ok((status - git2::Status::WT_DELETED, true))
  } else {
    Ok((status, false))
  }
}

/// The path of the entry in the index, which differs from `path_bytes()` for staged renames.
fn index_path<'a>(entry: &'a git2::StatusEntry) -> &'a [u8] {
  entry
    .index_to_workdir()
    .and_then(|delta| delta.old_file().path_bytes())
    .unwrap_or_else(|| entry.path_bytes())
}

#[derive(Clone, Copy)]
pub(crate) struct VisibleStatus {
  position: usize,
  skip_worktree: bool,
}

impl VisibleStatus {
  fn entry(self, statuses: &git2::Statuses) -> Option<StatusEntry> {
    let mut entry = statuses.get(self.position).map(StatusEntry::from)?;
    if self.skip_worktree {
      entry.status -= git2::Status::WT_DELETED;
      entry.index_to_workdir = None;
    }
    Some(entry)
  }
}

fn visible_statuses(
  repo: &git2::Repository,
  statuses: &git2::Statuses,
  include_unmodified: bool,
) -> crate::Result<Vec<VisibleStatus>> {
  let mut index = None;
  let mut visible = Vec::with_capacity(statuses.len());
  for (position, entry) in statuses.iter().enumerate() {
    let (status, skip_worktree) = hide_skip_worktree_deletion(entry.status(), || {
      if index.is_none() {
        index = Some(repo.index()?);
      }
      Ok(
        index
          .as_ref()
          .is_some_and(|index| is_skip_worktree(index, index_path(&entry))),
      )
    })?;
    if skip_worktree && status.is_empty() && !include_unmodified {
      continue;
    }
    visible.push(VisibleStatus {
      position,
      skip_worktree,
    });
  }
  Ok(visible)
}

#[napi]
/// A container for a list of status information about a repository.
///
/// Iterate over it, or use `len()` and `get(index)`. It is not an array:
/// `statuses[0]` is `undefined`.
///
/// Files with the skip-worktree bit set that are missing from the working
/// directory, such as the files outside a sparse checkout, are not reported as
/// deleted, matching git.
pub struct Statuses {
  pub(crate) inner: Shared<git2::Statuses<'static>>,
  pub(crate) visible: Vec<VisibleStatus>,
}

#[napi]
impl Statuses {
  #[napi(catch_unwind)]
  /// Gets a status entry from this list at the specified index.
  ///
  /// @category Status/Statuses
  /// @signature
  /// ```ts
  /// class Statuses {
  ///   get(index: number): StatusEntry | null;
  /// }
  /// ```
  ///
  /// @param {number} index - Index of the status entry to get.
  /// @returns A status entry from this list at the specified index. Returns `null` if the status
  /// entry does not exist.
  pub fn get(&self, index: u32) -> crate::Result<Option<StatusEntry>> {
    let statuses = self.inner.get()?;
    Ok(self.visible.get(index as usize).and_then(|x| x.entry(&statuses)))
  }

  #[napi(catch_unwind)]
  /// Gets the count of status entries in this list.
  ///
  /// @category Status/Statuses
  /// @signature
  /// ```ts
  /// class Statuses {
  ///   len(): number;
  /// }
  /// ```
  ///
  /// @returns If there are no changes in status (according to the options given
  /// when the status list was created), this should return 0.
  pub fn len(&self) -> crate::Result<f64> {
    self.inner.get()?;
    Ok(self.visible.len() as f64)
  }

  #[napi(catch_unwind)]
  /// @category Status/Statuses
  /// @signature
  /// ```ts
  /// class Statuses {
  ///   isEmpty(): boolean;
  /// }
  /// ```
  ///
  /// @returns Return `true` if there is no status entry in this list.
  pub fn is_empty(&self) -> crate::Result<bool> {
    self.inner.get()?;
    Ok(self.visible.is_empty())
  }

  #[napi(catch_unwind)]
  /// Returns an iterator over the statuses in this list.
  pub fn iter(&self) -> crate::Result<StatusesIter> {
    self.inner.get()?;
    Ok(StatusesIter {
      statuses: self.inner.clone(),
      visible: self.visible.clone().into_iter(),
    })
  }
}

#[napi(iterator)]
pub struct StatusesIter {
  statuses: Shared<git2::Statuses<'static>>,
  visible: std::vec::IntoIter<VisibleStatus>,
}

#[napi]
impl<'env> ScopedGenerator<'env> for StatusesIter {
  type Yield = StatusEntry;
  type Next = ();
  type Return = ();

  fn next(&mut self, env: &'env Env, _value: Option<Self::Next>) -> Option<Self::Yield> {
    next_or_throw(env, || {
      let statuses = self.statuses.get()?;
      Ok(self.visible.next().and_then(|x| x.entry(&statuses)))
    })
  }
}

#[napi]
/// A structure representing an entry in the `Statuses` structure.
pub struct StatusEntry {
  path: Vec<u8>,
  status: git2::Status,
  head_to_index: Option<DiffDelta>,
  index_to_workdir: Option<DiffDelta>,
}

// libgit2 frees an entry with its status list, so an entry handed to JavaScript holds a copy.
impl From<git2::StatusEntry<'_>> for StatusEntry {
  fn from(entry: git2::StatusEntry<'_>) -> Self {
    Self {
      path: entry.path_bytes().to_vec(),
      status: entry.status(),
      head_to_index: entry.head_to_index().map(DiffDelta::from),
      index_to_workdir: entry.index_to_workdir().map(DiffDelta::from),
    }
  }
}

#[napi]
impl StatusEntry {
  #[napi(catch_unwind)]
  /// Access this entry's path name as a string.
  ///
  /// @category Status/StatusEntry
  /// @signature
  /// ```ts
  /// class StatusEntry {
  ///   path(): string;
  /// }
  /// ```
  ///
  /// @returns The path of this entry.
  pub fn path(&self) -> crate::Result<String> {
    let path = std::str::from_utf8(&self.path)?;
    Ok(path.to_string())
  }

  #[napi(catch_unwind)]
  /// Access the status for this file.
  ///
  /// @category Status/StatusEntry
  /// @signature
  /// ```ts
  /// class StatusEntry {
  ///   status(): Status;
  /// }
  /// ```
  ///
  /// @returns Status data for this entry.
  pub fn status(&self) -> Status {
    Status::from(self.status)
  }

  #[napi(catch_unwind)]
  /// Access detailed information about the differences between the file in
  /// `HEAD` and the file in the index.
  ///
  /// @category Status/StatusEntry
  /// @signature
  /// ```ts
  /// class StatusEntry {
  ///   headToIndex(): DiffDelta | null;
  /// }
  /// ```
  ///
  /// @returns The differences between the file in `HEAD` and the file in the index.
  pub fn head_to_index(&self) -> Option<DiffDelta> {
    self.head_to_index.clone()
  }

  #[napi(catch_unwind)]
  /// Access detailed information about the differences between the file in
  /// the index and the file in the working directory.
  ///
  /// @category Status/StatusEntry
  /// @signature
  /// ```ts
  /// class StatusEntry {
  ///   indexToWorkdir(): DiffDelta | null;
  /// }
  /// ```
  ///
  /// @returns Differences between the file in the index and the file in the working directory.
  pub fn index_to_workdir(&self) -> Option<DiffDelta> {
    self.index_to_workdir.clone()
  }
}

#[napi]
impl Repository {
  #[napi(catch_unwind)]
  /// Test if the ignore rules apply to a given file.
  ///
  /// This function checks the ignore rules to see if they would apply to the
  /// given file. This indicates if the file would be ignored regardless of
  /// whether the file is already in the index or committed to the repository.
  ///
  /// One way to think of this is if you were to do "git add ." on the
  /// directory containing the file, would it be added or not?
  ///
  /// @category Repository/Methods
  /// @signature
  /// ```ts
  /// class Repository {
  ///   statusShouldIgnore(path: string): boolean;
  /// }
  /// ```
  ///
  /// @param {string} path - A given file path.
  /// @returns Returns `true` if the ignore rules apply to a given file.
  pub fn status_should_ignore(&self, path: String) -> crate::Result<bool> {
    Ok(self.inner.get()?.status_should_ignore(Path::new(&path))?)
  }

  #[napi(catch_unwind)]
  /// Get file status for a single file.
  ///
  /// This tries to get status for the filename that you give. If no files
  /// match that name (in either the HEAD, index, or working directory), this
  /// returns NotFound.
  ///
  /// If the name matches multiple files (for example, if the path names a
  /// directory or if running on a case- insensitive filesystem and yet the
  /// HEAD has two entries that both match the path), then this returns
  /// Ambiguous because it cannot give correct results.
  ///
  /// This does not do any sort of rename detection. Renames require a set of
  /// targets and because of the path filtering, there is not enough
  /// information to check renames correctly. To check file status with rename
  /// detection, there is no choice but to do a full `statuses` and scan
  /// through looking for the path that you are interested in.
  ///
  /// A file with the skip-worktree bit set that is missing from the working
  /// directory, such as a file outside a sparse checkout, is not reported as
  /// deleted, matching git.
  ///
  /// @category Repository/Methods
  /// @signature
  /// ```ts
  /// class Repository {
  ///   getStatusFile(path: string): Status;
  /// }
  /// ```
  ///
  /// @param {string} path - A single file path.
  /// @returns The `Status` of this single file.
  /// @throws Throws error if the status file does not exist.
  pub fn get_status_file(&self, path: String) -> crate::Result<Status> {
    let path = to_repo_path(&path);
    let repo = self.inner.get()?;
    let status = with_present_files(&self.inner, None, true, |has_cleared_bits| {
      let status = has_cleared_bits
        .then(|| status_without_refresh(&repo, &path))
        .transpose()?;
      match status.flatten() {
        Some(status) => Ok(status),
        None => Ok(repo.status_file(Path::new(&*path))?),
      }
    })?;
    let (status, _) = hide_skip_worktree_deletion(status, || Ok(is_skip_worktree(&repo.index()?, path.as_bytes())))?;
    Ok(status.into())
  }

  #[napi(catch_unwind)]
  /// Get file status for a single file.
  ///
  /// This tries to get status for the filename that you give. If no files
  /// match that name (in either the HEAD, index, or working directory), this
  /// returns `null`.
  ///
  /// If the name matches multiple files (for example, if the path names a
  /// directory or if running on a case- insensitive filesystem and yet the
  /// HEAD has two entries that both match the path), then this throws an
  /// `Ambiguous` error because it cannot give correct results.
  ///
  /// This does not do any sort of rename detection. Renames require a set of
  /// targets and because of the path filtering, there is not enough
  /// information to check renames correctly. To check file status with rename
  /// detection, there is no choice but to do a full `statuses` and scan
  /// through looking for the path that you are interested in.
  ///
  /// A file with the skip-worktree bit set that is missing from the working
  /// directory, such as a file outside a sparse checkout, is not reported as
  /// deleted, matching git.
  ///
  /// @category Repository/Methods
  /// @signature
  /// ```ts
  /// class Repository {
  ///   findStatusFile(path: string): Status | null;
  /// }
  /// ```
  ///
  /// @param {string} path - A single file path.
  /// @returns The `Status` of this single file. If the status file does not exists, returns `null`.
  /// @throws Throws the same error as `getStatusFile` for any other failure, such as a path that names
  /// a directory with files in it.
  pub fn find_status_file(&self, path: String) -> crate::Result<Option<Status>> {
    find_through_objects(self.get_status_file(path))
  }

  #[napi(catch_unwind)]
  /// Gather file status information and populate the returned structure.
  ///
  /// Note that if a pathspec is given in the options to filter the
  /// status, then the results from rename detection (if you enable it) may
  /// not be accurate. To do rename detection properly, this must be called
  /// with no pathspec so that all files can be considered.
  ///
  /// A file with the skip-worktree bit set that is missing from the working
  /// directory, such as a file outside a sparse checkout, is not reported as
  /// deleted, matching git.
  ///
  /// @category Repository/Methods
  /// @signature
  /// ```ts
  /// class Repository {
  ///   statuses(options?: StatusOptions | null): Statuses;
  /// }
  /// ```
  ///
  /// @param {StatusOptions} [options] - Which files to report and how. Without options, reports
  /// the index and working directory, including untracked and ignored files, without rename detection.
  /// @returns A container for a list of status information about a repository.
  /// @throws If two options that cannot be combined are both `true`, or `renameThreshold` is above 100.
  ///
  /// @example
  /// ```ts
  /// import { openRepository } from 'es-git';
  ///
  /// const repo = await openRepository('.');
  /// const statuses = repo.statuses({ includeIgnored: false, renamesHeadToIndex: true });
  /// for (const entry of statuses.iter()) {
  ///   console.log(entry.path(), entry.status());
  /// }
  /// ```
  pub fn statuses(&self, options: Option<StatusOptions>) -> crate::Result<Statuses> {
    let is_set = |get: fn(&StatusOptions) -> Option<bool>| options.as_ref().and_then(get) == Some(true);
    let refresh = !is_set(|x| x.no_refresh);
    let include_unmodified = is_set(|x| x.include_unmodified);
    let updates_index = is_set(|x| x.update_index);
    let mut options = options.map(git2::StatusOptions::try_from).transpose()?;
    let index = updates_index.then(|| self.inner.change_index()).transpose()?;
    let inner = with_present_files(&self.inner, index, refresh, |has_cleared_bits| {
      if has_cleared_bits {
        options
          .get_or_insert_with(default_options)
          .update_index(false)
          .no_refresh(true);
      }
      self.inner.derive(|repo| repo.statuses(options.as_mut()))
    })?;
    let visible = visible_statuses(&*self.inner.get()?, &*inner.get()?, include_unmodified)?;
    Ok(Statuses { inner, visible })
  }
}
