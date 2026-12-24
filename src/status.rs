use crate::diff::DiffDelta;
use crate::repository::Repository;
use napi::bindgen_prelude::*;
use napi_derive::napi;
use std::path::Path;

#[napi(object)]
pub struct Status {
  pub current: bool,
  pub index_new: bool,
  pub index_modified: bool,
  pub index_deleted: bool,
  pub index_renamed: bool,
  pub index_typechange: bool,
  pub wt_new: bool,
  pub wt_modified: bool,
  pub wt_deleted: bool,
  pub wt_typechange: bool,
  pub wt_renamed: bool,
  pub wt_unreadable: bool,
  pub ignored: bool,
  pub conflicted: bool,
}

impl From<git2::Status> for Status {
  fn from(value: git2::Status) -> Self {
    let current = value.contains(git2::Status::CURRENT);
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
  /// file, which speeds up later calls. Cannot be combined with `noRefresh`.
  /// Default: `false`.
  pub update_index: Option<bool>,
  /// Report files that cannot be read, as `wtUnreadable`, instead of skipping them.
  /// Cannot be combined with `includeUnreadableAsUntracked`.
  /// Default: `false`.
  pub include_unreadable: Option<bool>,
  /// Report files that cannot be read as untracked (`wtNew`) instead of skipping them.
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
      for pathspec in pathspecs {
        opts.pathspec(&pathspec);
      }
    }
    if let Some(include_unmodified) = value.include_unmodified {
      opts.include_unmodified(include_unmodified);
    }
    if let Some(exclude_submodules) = value.exclude_submodules {
      opts.exclude_submodules(exclude_submodules);
    }
    if let Some(disable_pathspec_match) = value.disable_pathspec_match {
      opts.disable_pathspec_match(disable_pathspec_match);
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

fn is_skip_worktree(index: &git2::Index, path: &[u8]) -> bool {
  std::str::from_utf8(path)
    .ok()
    .and_then(|path| index.get_path(Path::new(path), 0))
    .is_some_and(|entry| entry.flags_extended & git2::IndexEntryExtendedFlag::SKIP_WORKTREE.bits() != 0)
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
/// Each instance appears as if it were a collection, having a length and
/// allowing indexing, as well as providing an iterator.
///
/// Files with the skip-worktree bit set that are missing from the working
/// directory, such as the files outside a sparse checkout, are not reported as
/// deleted, matching git.
pub struct Statuses {
  pub(crate) inner: SharedReference<Repository, git2::Statuses<'static>>,
  pub(crate) visible: Vec<VisibleStatus>,
}

#[napi]
impl Statuses {
  #[napi]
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
  pub fn get(&self, index: u32) -> Option<StatusEntry> {
    let visible = *self.visible.get(index as usize)?;
    visible.entry(&self.inner)
  }

  #[napi]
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
  pub fn len(&self) -> usize {
    self.visible.len()
  }

  #[napi]
  /// @category Status/Statuses
  /// @signature
  /// ```ts
  /// class Statuses {
  ///   isEmpty(): boolean;
  /// }
  /// ```
  ///
  /// @returns Return `true` if there is no status entry in this list.
  pub fn is_empty(&self) -> bool {
    self.visible.is_empty()
  }

  #[napi]
  /// Returns an iterator over the statuses in this list.
  pub fn iter(&self, this: Reference<Statuses>, env: Env) -> crate::Result<StatusesIter> {
    let inner = this.share_with(env, move |statuses| {
      let statuses: &'static Statuses = statuses;
      Ok(VisibleStatusIter {
        statuses: &statuses.inner,
        visible: statuses.visible.iter(),
      })
    })?;
    Ok(StatusesIter { inner })
  }
}

pub(crate) struct VisibleStatusIter {
  statuses: &'static git2::Statuses<'static>,
  visible: std::slice::Iter<'static, VisibleStatus>,
}

#[napi(iterator)]
pub struct StatusesIter {
  pub(crate) inner: SharedReference<Statuses, VisibleStatusIter>,
}

#[napi]
impl Generator for StatusesIter {
  type Yield = StatusEntry;
  type Next = ();
  type Return = ();

  fn next(&mut self, _value: Option<Self::Next>) -> Option<Self::Yield> {
    let visible = *self.inner.visible.next()?;
    visible.entry(self.inner.statuses)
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
  #[napi]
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

  #[napi]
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

  #[napi]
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

  #[napi]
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
  #[napi]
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
    Ok(self.inner.status_should_ignore(Path::new(&path))?)
  }

  #[napi]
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
    let status = self.inner.status_file(Path::new(&path))?;
    let (status, _) =
      hide_skip_worktree_deletion(status, || Ok(is_skip_worktree(&self.inner.index()?, path.as_bytes())))?;
    Ok(status.into())
  }

  #[napi]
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
  ///   findStatusFile(path: string): Status | null;
  /// }
  /// ```
  ///
  /// @param {string} path - A single file path.
  /// @returns The `Status` of this single file. If the status file does not exists, returns `null`.
  pub fn find_status_file(&self, path: String) -> Option<Status> {
    self.get_status_file(path).ok()
  }

  #[napi]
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
  pub fn statuses(
    &self,
    options: Option<StatusOptions>,
    this: Reference<Repository>,
    env: Env,
  ) -> crate::Result<Statuses> {
    let include_unmodified = options
      .as_ref()
      .and_then(|options| options.include_unmodified)
      .unwrap_or(false);
    let mut options = options.map(git2::StatusOptions::try_from).transpose()?;
    let inner = this.share_with(env, move |repo| {
      repo
        .inner
        .statuses(options.as_mut())
        .map_err(crate::Error::from)
        .map_err(|e| e.into())
    })?;
    let visible = visible_statuses(&self.inner, &inner, include_unmodified)?;
    Ok(Statuses { inner, visible })
  }
}
