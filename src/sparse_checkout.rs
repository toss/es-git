use crate::checkout::CheckoutOptions;
use crate::handle::{Changing, Shared};
use crate::index::{file_checksum, has_checksum, loaded_checksum, same_entries, IndexChecksum, STAGE_MASK};
use crate::repository::Repository;
use crate::util::{reject_nul, to_repo_path};
use napi_derive::napi;
use std::borrow::Cow;
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::fs;
use std::io::{ErrorKind, Write};
use std::path::{Component, Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

const SKIP_WORKTREE: u16 = git2::IndexEntryExtendedFlag::SKIP_WORKTREE.bits();
const ASSUME_UNCHANGED: u16 = git2::IndexEntryFlag::VALID.bits();
const GITLINK_MODE: u32 = 0o160000;
const PATTERN_FILE: &str = "info/sparse-checkout";
const GLOB_SPECIAL: [char; 4] = ['*', '?', '[', '\\'];

#[napi(object)]
/// Returned by `sparseCheckoutSet()`, `sparseCheckoutAdd()` and `sparseCheckoutReapply()`.
///
/// @experimental
pub struct SparseCheckoutResult {
  /// Tracked files outside the sparse checkout that were left in the working
  /// directory because they have local modifications. They are not marked
  /// skip-worktree. Commit or discard the changes, then call
  /// `sparseCheckoutReapply()` to remove them. Also has files that are in
  /// the way of a directory to check out. Move them away, then call
  /// `sparseCheckoutReapply()` to check out the directory.
  ///
  /// A modified file that is inside the new sparse checkout is not listed. It
  /// stays as it is, and `statuses()` reports it.
  pub kept_paths: Vec<String>,
}

fn sparse_error(message: impl Into<String>) -> crate::Error {
  crate::Error::SparseCheckout(message.into())
}

fn non_cone_error() -> crate::Error {
  sparse_error("non-cone sparse checkout is not supported")
}

/// Proper ancestors of a `/`-separated path, shortest first: `a/b/c` yields `a`, `a/b`.
fn ancestors(path: &str) -> impl Iterator<Item = &str> {
  path.match_indices('/').filter_map(move |(i, _)| path.get(..i))
}

fn has_invalid_segment(dir: &str) -> bool {
  dir.split('/').any(|s| s.is_empty() || s == "." || s == "..")
}

fn normalize_directory(input: &str) -> crate::Result<String> {
  let invalid = |reason: &str| sparse_error(format!("invalid sparse checkout directory {input:?}: {reason}"));
  if input.starts_with('/') {
    return Err(invalid("must be relative to the repository root"));
  }
  if matches!(input.as_bytes(), [drive, b':'] | [drive, b':', b'/', ..] if drive.is_ascii_alphabetic()) {
    return Err(invalid("must be relative to the repository root"));
  }
  if input.contains('\\') {
    return Err(invalid("must use '/' as the path separator"));
  }
  if input.contains(['\0', '\n', '\r']) {
    return Err(invalid("must not contain control characters"));
  }
  let trimmed = input.trim_end_matches('/');
  if trimmed.is_empty() {
    return Err(invalid("must not be empty"));
  }
  if has_invalid_segment(trimmed) {
    return Err(invalid("must not contain empty, '.' or '..' segments"));
  }
  Ok(trimmed.to_string())
}

pub(crate) fn ensure_valid_directories(directories: &[String]) -> crate::Result<()> {
  directories
    .iter()
    .try_for_each(|dir| normalize_directory(dir).map(drop))
}

fn escape_pattern(dir: &str) -> String {
  let mut out = String::with_capacity(dir.len());
  for c in dir.chars() {
    if GLOB_SPECIAL.contains(&c) {
      out.push('\\');
    }
    out.push(c);
  }
  out
}

/// Parses `/dir/` from a cone pattern file. Returns `None` for anything git would not treat as a
/// cone directory pattern.
fn parse_cone_directory(line: &str) -> Option<String> {
  let inner = line.strip_prefix('/')?.strip_suffix('/')?;
  let mut dir = String::with_capacity(inner.len());
  let mut chars = inner.chars();
  while let Some(c) = chars.next() {
    match c {
      '\\' => dir.push(chars.next()?),
      '*' | '?' | '[' => return None,
      _ => dir.push(c),
    }
  }
  if dir.is_empty() || has_invalid_segment(&dir) {
    return None;
  }
  Some(dir)
}

/// The directories of a cone-mode sparse checkout.
///
/// `recursive` holds the directories checked out in full. `parents` holds the directories whose
/// direct files are checked out because they contain a recursive directory. Both map the form that is
/// compared to the one that was given.
#[derive(Debug, Default, Clone)]
struct Cone {
  ignore_case: bool,
  recursive: BTreeMap<String, String>,
  parents: BTreeMap<String, String>,
}

impl Cone {
  fn new(ignore_case: bool) -> Self {
    Self {
      ignore_case,
      ..Self::default()
    }
  }

  /// `ignore_case` is `core.ignoreCase` of the repository.
  fn from_directories(directories: &[String], ignore_case: bool) -> crate::Result<Self> {
    let mut cone = Self::new(ignore_case);
    cone.add_directories(directories)?;
    Ok(cone)
  }

  fn add_directories(&mut self, directories: &[String]) -> crate::Result<()> {
    for dir in directories {
      let dir = normalize_directory(dir)?;
      self.recursive.entry(self.key(&dir)).or_insert(dir);
    }
    self.normalize();
    Ok(())
  }

  /// git also ignores the case of ASCII letters only.
  fn key(&self, path: &str) -> String {
    if self.ignore_case {
      path.to_ascii_lowercase()
    } else {
      path.to_string()
    }
  }

  fn normalize(&mut self) {
    let recursive = std::mem::take(&mut self.recursive);
    self.recursive = recursive
      .iter()
      .filter(|(key, _)| !ancestors(key).any(|a| recursive.contains_key(a)))
      .map(|(key, dir)| (key.clone(), dir.clone()))
      .collect();
    let mut parents = std::mem::take(&mut self.parents);
    let implied = self
      .recursive
      .values()
      .chain(parents.values())
      .flat_map(|dir| ancestors(dir).map(str::to_string))
      .collect::<Vec<_>>();
    for dir in implied {
      parents.entry(self.key(&dir)).or_insert(dir);
    }
    parents.retain(|key, _| !self.is_recursive(key));
    self.parents = parents;
  }

  fn is_recursive(&self, key: &str) -> bool {
    self.recursive.contains_key(key) || ancestors(key).any(|a| self.recursive.contains_key(a))
  }

  fn includes(&self, path: &str) -> bool {
    match path.rsplit_once('/') {
      None => true,
      Some((dir, _)) => {
        let key = self.key(dir);
        self.parents.contains_key(&key) || self.is_recursive(&key)
      }
    }
  }

  fn parse(content: &str, ignore_case: bool) -> crate::Result<Self> {
    let mut lines = content
      .lines()
      .map(|line| line.trim_end_matches('\r'))
      .filter(|line| !line.is_empty() && !line.starts_with('#'))
      .peekable();
    if lines.next() != Some("/*") || lines.next() != Some("!/*/") {
      return Err(non_cone_error());
    }
    let mut cone = Self::new(ignore_case);
    while let Some(line) = lines.next() {
      let dir = parse_cone_directory(line).ok_or_else(non_cone_error)?;
      let negation = format!("!{line}*/");
      if lines.peek() == Some(&negation.as_str()) {
        lines.next();
        cone.parents.entry(cone.key(&dir)).or_insert(dir);
      } else {
        cone.recursive.entry(cone.key(&dir)).or_insert(dir);
      }
    }
    cone.normalize();
    Ok(cone)
  }

  /// Serializes the cone the way `git sparse-checkout set --cone` writes it.
  fn to_pattern_file(&self) -> String {
    let mut out = String::from("/*\n!/*/\n");
    for dir in self.parents.values() {
      let escaped = escape_pattern(dir);
      out.push_str(&format!("/{escaped}/\n!/{escaped}/*/\n"));
    }
    for dir in self.recursive.values() {
      out.push_str(&format!("/{}/\n", escape_pattern(dir)));
    }
    out
  }
}

fn config_bool(config: &git2::Config, name: &str) -> crate::Result<Option<bool>> {
  match config.get_bool(name) {
    Ok(value) => Ok(Some(value)),
    Err(e) if e.code() == git2::ErrorCode::NotFound => Ok(None),
    Err(e) => Err(e.into()),
  }
}

pub(crate) fn is_sparse_checkout(repo: &git2::Repository) -> crate::Result<bool> {
  Ok(config_bool(&sparse_config(repo)?, "core.sparseCheckout")?.unwrap_or(false))
}

fn ignores_case(repo: &git2::Repository) -> crate::Result<bool> {
  Ok(config_bool(&repo.config()?, "core.ignoreCase")?.unwrap_or(false))
}

/// The config of `repo` with its `config.worktree`, where git keeps `core.sparseCheckout`. libgit2 only loads that
/// file if the extension was enabled when the repository was opened.
fn sparse_config(repo: &git2::Repository) -> crate::Result<git2::Config> {
  let mut config = repo.config()?;
  if !config_bool(&config, "extensions.worktreeConfig")?.unwrap_or(false) {
    return Ok(config);
  }
  match config.open_level(git2::ConfigLevel::Worktree) {
    Err(e) if e.code() == git2::ErrorCode::NotFound => {
      config.add_file(&repo.path().join("config.worktree"), git2::ConfigLevel::Worktree, false)?;
    }
    level => drop(level?),
  }
  Ok(config)
}

/// Whether `repo` has a sparse checkout that takes effect. A setting without a pattern file, such as one from the
/// user's config, has none, in git either.
fn has_active_patterns(repo: &git2::Repository) -> crate::Result<bool> {
  match pattern_file_path(repo).try_exists() {
    Ok(false) => Ok(false),
    exists => Ok(is_sparse_checkout(repo)? && exists?),
  }
}

/// How an operation of libgit2 uses the index of its repository.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum IndexUse {
  /// Works on the index in memory, and may write it.
  InMemory,
  /// Reads the index again if its file has changed, which replaces its entries.
  Reloaded,
}

/// The index of `repo`, for an operation that uses it like `index_use`. Every such operation that a sparse checkout
/// allows has to call this first. It fails if the operation would undo skip-worktree bits of another process, or drop
/// changes that are not saved yet.
///
/// Returns the index as the operation will see it, which is a copy if that differs from the index in memory. Changes
/// nothing, because the operation may still be refused.
pub(crate) fn guard_index(shared: &Shared<git2::Repository>, index_use: IndexUse) -> crate::Result<git2::Index> {
  let repo = shared.get()?;
  let index = repo.index()?;
  match index_use {
    IndexUse::InMemory => ensure_skip_bits_current(&repo, &index)?,
    IndexUse::Reloaded if was_ever_sparse(&repo) => return Ok(find_newer_index(shared)?.unwrap_or(index)),
    IndexUse::Reloaded => {}
  }
  Ok(index)
}

/// The index file, if reading the index again would replace its entries with other ones. Fails if that would drop
/// changes that are not saved yet.
fn find_newer_index(shared: &Shared<git2::Repository>) -> crate::Result<Option<git2::Index>> {
  let index = shared.get()?.index()?;
  let file = index.path().map(Path::to_path_buf);
  let Some(file) = file.filter(|x| !matches!(x.try_exists(), Ok(false))) else {
    return Ok(None);
  };
  let checksum = file_checksum(&file)?;
  if checksum == loaded_checksum(&index) {
    return Ok(None);
  }
  let saved = git2::Index::open(&file)?;
  if same_entries(&index, &saved) {
    return Ok(None);
  }
  if checksum == IndexChecksum::default() {
    return Err(unknown_changes_error());
  }
  if shared.has_unsaved_index()? {
    return Err(sparse_error(
      "another process changed the index, which also has unsaved changes; call `read(true)` on it first, which \
       discards them",
    ));
  }
  Ok(Some(saved))
}

/// Without a checksum in the file, libgit2 always reads it again.
fn unknown_changes_error() -> crate::Error {
  sparse_error(
    "the index has unsaved changes or was changed by another process; call `write()` on it, or `read(true)` to \
     discard its unsaved changes, first",
  )
}

/// git keeps the pattern file when it disables the sparse checkout.
fn was_ever_sparse(repo: &git2::Repository) -> bool {
  !matches!(pattern_file_path(repo).try_exists(), Ok(false))
}

/// Fails with a message naming `operation` when sparse checkout is enabled, because libgit2
/// ignores the skip-worktree bit when it updates the working directory.
pub(crate) fn ensure_not_sparse(repo: &git2::Repository, operation: &str) -> crate::Result<()> {
  if is_sparse_checkout(repo)? {
    return Err(sparse_error(format!(
      "{operation} is not supported in a sparse checkout; call sparseCheckoutDisable() first"
    )));
  }
  Ok(())
}

/// Fails if the submodule repository `repo` has a sparse checkout.
pub(crate) fn ensure_submodule_not_sparse(repo: &git2::Repository, operation: &str) -> crate::Result<()> {
  if has_active_patterns(repo)? {
    return ensure_not_sparse(repo, operation);
  }
  Ok(())
}

/// Fails if `target` adds or changes a file outside the sparse checkout, compared to HEAD: libgit2 creates the new ones,
/// and updates the changed ones that are in the working directory all the same. Also fails if `target` deletes such a file
/// that has staged changes, or has a file in place of a directory with such files, because libgit2 then drops their
/// entries. For a checkout without force or recreateMissing. `staged` is what [`guard_index`] returned.
pub(crate) fn ensure_checkout_stays_sparse(
  repo: &git2::Repository,
  staged: &git2::Index,
  target: &git2::Object<'_>,
  options: Option<&CheckoutOptions>,
  operation: &str,
) -> crate::Result<()> {
  let target = target.peel_to_tree()?;
  ensure_written_files_are_included(repo, staged, options, operation, |head| {
    repo.diff_tree_to_tree(head, Some(&target), None)
  })
}

/// Like [`ensure_checkout_stays_sparse`], for a checkout of `index`.
pub(crate) fn ensure_index_checkout_stays_sparse(
  repo: &git2::Repository,
  staged: &git2::Index,
  index: &git2::Index,
  options: Option<&CheckoutOptions>,
  operation: &str,
) -> crate::Result<()> {
  ensure_written_files_are_included(repo, staged, options, operation, |head| {
    repo.diff_tree_to_index(head, Some(index), None)
  })
}

fn ensure_written_files_are_included<'repo>(
  repo: &'repo git2::Repository,
  index: &git2::Index,
  options: Option<&CheckoutOptions>,
  operation: &str,
  diff_head_to_target: impl FnOnce(Option<&git2::Tree<'repo>>) -> std::result::Result<git2::Diff<'repo>, git2::Error>,
) -> crate::Result<()> {
  let is_set = |get: fn(&CheckoutOptions) -> Option<bool>| options.and_then(get) == Some(true);
  if is_set(|x| x.dry_run) || !has_active_patterns(repo)? {
    return Ok(());
  }
  let head = match repo.head() {
    Ok(head) => Some(head.peel_to_tree()?),
    Err(e) if matches!(e.code(), git2::ErrorCode::UnbornBranch | git2::ErrorCode::NotFound) => None,
    Err(e) => return Err(e.into()),
  };
  let diff = diff_head_to_target(head.as_ref())?;
  let is_staged = |head: &git2::DiffFile<'_>| {
    let staged = head.path_bytes().and_then(|x| find_entry(index, x));
    staged.is_some_and(|x| x.id != head.id() || x.mode != u32::from(head.mode()))
  };
  let mut paths = diff
    .deltas()
    .filter(|delta| delta.status() != git2::Delta::Deleted || is_staged(&delta.old_file()))
    .filter_map(|delta| delta.new_file().path_bytes().map(<[u8]>::to_vec))
    .collect::<Vec<_>>();
  if let Some(path) = options.and_then(|x| x.path.as_deref()) {
    retain_matching(repo, &mut paths, path, is_set(|x| x.disable_pathspec_match))?;
  }
  ensure_leaves_excluded(
    repo,
    index,
    &paths,
    &format!("{operation} that adds, changes or replaces excluded files"),
  )
}

/// Keeps the paths that a checkout with this `path` option selects. The pathspec of a diff is no substitute: libgit2
/// always compares its case, but ignores case in a checkout with `core.ignoreCase`.
fn retain_matching(
  repo: &git2::Repository,
  paths: &mut Vec<Vec<u8>>,
  pathspec: &str,
  is_literal: bool,
) -> crate::Result<()> {
  let ignore_case = ignores_case(repo)?;
  if is_literal {
    let selected = path_key(to_repo_path(pathspec).trim_end_matches('/').as_bytes(), ignore_case);
    paths.retain(|path| {
      let rest = path_key(path, ignore_case);
      let rest = rest.strip_prefix(selected.as_slice());
      selected.is_empty() || rest.is_some_and(|x| x.is_empty() || x.starts_with(b"/"))
    });
    return Ok(());
  }
  let flags = match ignore_case {
    true => git2::PathspecFlags::IGNORE_CASE,
    false => git2::PathspecFlags::USE_CASE,
  };
  let pathspec = git2::Pathspec::new([reject_nul("path", pathspec)?])?;
  paths.retain(|path| {
    let path = bytes_to_path(path);
    // git2 panics on the others.
    !is_inside(&path) || pathspec.matches_path(&path, flags)
  });
  Ok(())
}

/// Fails if changing the files at `paths` would change a file outside the sparse checkout, or drop its entry in `index`.
fn ensure_leaves_excluded(
  repo: &git2::Repository,
  index: &git2::Index,
  paths: &[Vec<u8>],
  operation: &str,
) -> crate::Result<()> {
  if paths.is_empty() {
    return Ok(());
  }
  let skipped = SkippedEntries::new(index, ignores_case(repo)?);
  if paths.iter().any(|path| skipped.protects(path)) {
    return ensure_not_sparse(repo, operation);
  }
  let cone = read_cone(repo)?;
  if paths.iter().any(|path| !cone.includes(&String::from_utf8_lossy(path))) {
    return ensure_not_sparse(repo, operation);
  }
  Ok(())
}

/// Fails if `diff` touches a file outside the sparse checkout: libgit2 would write it, or change its index entry and
/// clear the skip-worktree bit, which makes the missing file look deleted. Also fails if `diff` adds a file in place of
/// an excluded directory or below an excluded file, because libgit2 then drops the entries that are in its way. Call
/// [`guard_index`] first.
pub(crate) fn ensure_diff_stays_sparse(repo: &git2::Repository, diff: &git2::Diff<'_>) -> crate::Result<()> {
  if !has_active_patterns(repo)? {
    return Ok(());
  }
  let paths = diff
    .deltas()
    .flat_map(|delta| [delta.old_file().path_bytes(), delta.new_file().path_bytes()].map(|x| x.map(<[u8]>::to_vec)))
    .flatten()
    .collect::<Vec<_>>();
  ensure_leaves_excluded(
    repo,
    &repo.index()?,
    &paths,
    "applying a diff that touches excluded files",
  )
}

/// The form in which libgit2 compares a path. It ignores the case of ASCII letters only.
fn path_key(path: &[u8], ignore_case: bool) -> Vec<u8> {
  match ignore_case {
    true => path.to_ascii_lowercase(),
    false => path.to_vec(),
  }
}

fn parent_dirs(path: &[u8]) -> impl Iterator<Item = &[u8]> {
  (0..path.len()).filter(|i| path[*i] == b'/').map(|i| &path[..i])
}

/// The entries with the skip-worktree bit, which are absent from the working directory on purpose.
pub(crate) struct SkippedEntries {
  ignore_case: bool,
  paths: HashSet<Vec<u8>>,
  dirs: HashSet<Vec<u8>>,
}

impl SkippedEntries {
  /// `ignore_case` is how `index` compares paths: `core.ignoreCase` for the index of a repository, `false` otherwise.
  pub(crate) fn new(index: &git2::Index, ignore_case: bool) -> Self {
    let paths = index
      .iter()
      .filter(is_skipped)
      .map(|entry| path_key(&entry.path, ignore_case))
      .collect::<HashSet<_>>();
    let dirs = paths.iter().flat_map(|x| parent_dirs(x).map(<[u8]>::to_vec)).collect();
    Self {
      ignore_case,
      paths,
      dirs,
    }
  }

  /// The entries of `index`, which belongs to `repo`. Fails if another process has changed the sparse checkout since
  /// the index was read.
  pub(crate) fn of_repository(repo: &git2::Repository, index: &git2::Index) -> crate::Result<Self> {
    ensure_skip_bits_current(repo, index)?;
    Ok(Self::new(index, ignores_case(repo)?))
  }

  pub(crate) fn is_empty(&self) -> bool {
    self.paths.is_empty()
  }

  /// Whether `path` is one of the entries, or adding it would remove some: libgit2 lets a file replace the entries
  /// below it, and the entry of a file that is one of its directories.
  pub(crate) fn protects(&self, path: &[u8]) -> bool {
    let path = path_key(path.strip_suffix(b"/").unwrap_or(path), self.ignore_case);
    self.paths.contains(&path) || self.dirs.contains(&path) || parent_dirs(&path).any(|x| self.paths.contains(x))
  }
}

fn is_skipped(entry: &git2::IndexEntry) -> bool {
  entry.flags_extended & SKIP_WORKTREE != 0
}

/// Whether `entry` was staged from the file that is at its path now, as opposed to a file that was there before.
fn is_staged_from(entry: &git2::IndexEntry, file: &Path) -> bool {
  let Ok(meta) = file.symlink_metadata() else {
    return false;
  };
  // The entry of a submodule does not tell which of the two it is.
  if entry.mode == GITLINK_MODE {
    return false;
  }
  let modified = meta.modified().ok().and_then(|x| x.duration_since(UNIX_EPOCH).ok());
  let seconds = modified.and_then(|x| i32::try_from(x.as_secs()).ok());
  // The index keeps the lower 32 bits of the size.
  u64::from(entry.file_size) == meta.len() & u64::from(u32::MAX) && seconds.is_none_or(|x| x == entry.mtime.seconds())
}

/// Fails if the index file has other skip-worktree bits than `index`. The files of another process's sparse checkout
/// would otherwise look deleted, or its new files stay unseen.
///
/// Reading the index again here would drop changes that are not saved yet, which libgit2 does not tell apart.
pub(crate) fn ensure_skip_bits_current(repo: &git2::Repository, index: &git2::Index) -> crate::Result<()> {
  if !was_ever_sparse(repo) {
    return Ok(());
  }
  let (Some(workdir), Some(file)) = (repo.workdir(), index.path()) else {
    return Ok(());
  };
  if !file.try_exists()? {
    return Ok(());
  }
  let unconflicted = |index: &git2::Index| index.iter().filter(|x| x.flags & STAGE_MASK == 0).collect::<Vec<_>>();
  let saved = unconflicted(&git2::Index::open(file)?)
    .into_iter()
    .map(|x| (x.path.clone(), x))
    .collect::<HashMap<_, _>>();
  let mut real_dirs = HashMap::new();
  // Staging an excluded file that is back clears its bit until the index is written.
  let mut is_staged = |entry: &git2::IndexEntry, saved: &git2::IndexEntry| {
    let path = bytes_to_path(&entry.path);
    is_in_workdir(workdir, &path, &mut real_dirs)
      && ((entry.id, entry.mode) != (saved.id, saved.mode) || is_staged_from(entry, &workdir.join(&path)))
  };
  let is_stale = unconflicted(index).iter().any(|entry| {
    saved
      .get(&entry.path)
      .is_some_and(|saved| match (is_skipped(entry), is_skipped(saved)) {
        (true, false) => true,
        (false, true) => !is_staged(entry, saved),
        _ => false,
      })
  });
  if is_stale {
    return Err(sparse_error(
      "the sparse checkout was changed by another process; call `read(true)` on the index first, which discards its \
       unsaved changes",
    ));
  }
  Ok(())
}

/// The config file that holds `core.sparseCheckout`: `config.worktree` when the repository has
/// opted into per-worktree config, otherwise the repository config, which every linked worktree
/// shares and so cannot hold per-worktree state.
fn writable_config(repo: &git2::Repository) -> crate::Result<git2::Config> {
  let config = sparse_config(repo)?;
  if config_bool(&config, "extensions.worktreeConfig")?.unwrap_or(false) {
    return Ok(config.open_level(git2::ConfigLevel::Worktree)?);
  }
  if repo.is_worktree() || !repo.worktrees()?.is_empty() {
    return Err(sparse_error(
      "sparse checkout in a repository with linked worktrees requires extensions.worktreeConfig to be enabled",
    ));
  }
  Ok(config.open_level(git2::ConfigLevel::Local)?)
}

fn pattern_file_path(repo: &git2::Repository) -> PathBuf {
  repo.path().join(PATTERN_FILE)
}

fn read_cone(repo: &git2::Repository) -> crate::Result<Cone> {
  let config = sparse_config(repo)?;
  if !config_bool(&config, "core.sparseCheckout")?.unwrap_or(false) {
    return Err(sparse_error("sparse checkout is not enabled"));
  }
  if config_bool(&config, "core.sparseCheckoutCone")? == Some(false) {
    return Err(non_cone_error());
  }
  let path = pattern_file_path(repo);
  match fs::read_to_string(&path) {
    Ok(content) => Cone::parse(&content, ignores_case(repo)?),
    Err(e) if e.kind() == ErrorKind::NotFound => Err(sparse_error(format!(
      "sparse checkout is enabled but {} does not exist",
      path.display()
    ))),
    Err(e) => Err(e.into()),
  }
}

/// Replaces the pattern file in one step, under the same lock as git.
fn write_pattern_file(repo: &git2::Repository, cone: &Cone) -> crate::Result<()> {
  let path = pattern_file_path(repo);
  if let Some(dir) = path.parent() {
    fs::create_dir_all(dir)?;
  }
  let lock_path = path.with_extension("lock");
  let mut lock = fs::OpenOptions::new().write(true).create_new(true).open(&lock_path)?;
  let written = lock.write_all(cone.to_pattern_file().as_bytes());
  drop(lock);
  if let Err(e) = written.and_then(|()| fs::rename(&lock_path, &path)) {
    fs::remove_file(&lock_path)?;
    return Err(e.into());
  }
  Ok(())
}

#[cfg(unix)]
pub(crate) fn bytes_to_path(bytes: &[u8]) -> PathBuf {
  use std::os::unix::ffi::OsStrExt;
  PathBuf::from(std::ffi::OsStr::from_bytes(bytes))
}

#[cfg(not(unix))]
pub(crate) fn bytes_to_path(bytes: &[u8]) -> PathBuf {
  PathBuf::from(String::from_utf8_lossy(bytes).into_owned())
}

#[cfg(unix)]
pub(crate) fn path_to_bytes(path: &Path) -> Cow<'_, [u8]> {
  use std::os::unix::ffi::OsStrExt;
  Cow::Borrowed(path.as_os_str().as_bytes())
}

#[cfg(not(unix))]
pub(crate) fn path_to_bytes(path: &Path) -> Cow<'_, [u8]> {
  Cow::Owned(path.to_string_lossy().into_owned().into_bytes())
}

fn modified_paths(repo: &git2::Repository) -> crate::Result<HashSet<Vec<u8>>> {
  let mut opts = git2::StatusOptions::new();
  opts
    .show(git2::StatusShow::Workdir)
    .include_untracked(false)
    .exclude_submodules(true);
  // A file that is in the working directory, but deleted according to libgit2, was replaced by a directory.
  let modified =
    git2::Status::WT_MODIFIED | git2::Status::WT_TYPECHANGE | git2::Status::WT_UNREADABLE | git2::Status::WT_DELETED;
  let statuses = repo.statuses(Some(&mut opts))?;
  Ok(
    statuses
      .iter()
      .filter(|entry| entry.status().intersects(modified))
      .map(|entry| entry.path_bytes().to_vec())
      .collect(),
  )
}

/// What tells whether a file was written since it was looked at.
#[derive(Clone, Copy, PartialEq, Eq)]
struct FileStamp {
  len: u64,
  modified: Option<SystemTime>,
  created: Option<SystemTime>,
  #[cfg(unix)]
  inode_and_change: (u64, i64, i64),
}

impl FileStamp {
  fn of(path: &Path) -> std::io::Result<Self> {
    #[cfg(unix)]
    use std::os::unix::fs::MetadataExt;
    let meta = path.symlink_metadata()?;
    Ok(Self {
      len: meta.len(),
      modified: meta.modified().ok(),
      created: meta.created().ok(),
      #[cfg(unix)]
      inode_and_change: (meta.ino(), meta.ctime(), meta.ctime_nsec()),
    })
  }
}

/// Deletes the files that still have their stamp, those of `dirs` that are empty, and the parent directories that this
/// empties. Returns the other files.
///
/// No system call deletes a file only if it is unchanged, so what is written between the last look and the deletion is
/// lost, as in git.
fn remove_files(workdir: &Path, files: Vec<(Vec<u8>, FileStamp)>, dirs: Vec<PathBuf>) -> crate::Result<Vec<Vec<u8>>> {
  let mut changed = Vec::new();
  let mut dirs = dirs
    .iter()
    .flat_map(|dir| dir.ancestors())
    .filter(|dir| !dir.as_os_str().is_empty())
    .map(Path::to_path_buf)
    .collect::<BTreeSet<_>>();
  for (bytes, stamp) in files {
    let path = bytes_to_path(&bytes);
    let file = workdir.join(&path);
    let removed = match FileStamp::of(&file) {
      Ok(current) if current != stamp => {
        changed.push(bytes);
        continue;
      }
      Ok(_) => fs::remove_file(&file),
      Err(e) => Err(e),
    };
    match removed {
      Err(e) if e.kind() != ErrorKind::NotFound => return Err(e.into()),
      _ => {}
    }
    dirs.extend(
      path
        .ancestors()
        .skip(1)
        .filter(|dir| !dir.as_os_str().is_empty())
        .map(Path::to_path_buf),
    );
  }
  let mut dirs = dirs.into_iter().collect::<Vec<_>>();
  dirs.sort_by_key(|dir| std::cmp::Reverse(dir.components().count()));
  for dir in dirs {
    match fs::remove_dir(workdir.join(dir)) {
      Ok(()) => {}
      Err(e) if matches!(e.kind(), ErrorKind::NotFound | ErrorKind::DirectoryNotEmpty) => {}
      Err(e) => return Err(e.into()),
    }
  }
  Ok(changed)
}

/// libgit2 status reports assume-unchanged and skip-worktree entries as unmodified without reading them, so
/// they are diffed again from a copy without these bits. The copy has no cached size or mtime, which makes
/// libgit2 hash each file through the repository's filters (core.autocrlf, attributes) as git does.
fn unchecked_changes<'a>(
  repo: &git2::Repository,
  entries: impl Iterator<Item = &'a git2::IndexEntry>,
) -> crate::Result<HashSet<Vec<u8>>> {
  let mut probe = git2::Index::new()?;
  let is_unchecked =
    |entry: &&git2::IndexEntry| entry.flags & ASSUME_UNCHANGED != 0 || entry.flags_extended & SKIP_WORKTREE != 0;
  for entry in entries.filter(is_unchecked) {
    probe.add(&git2::IndexEntry {
      ctime: git2::IndexTime::new(0, 0),
      mtime: git2::IndexTime::new(0, 0),
      dev: entry.dev,
      ino: entry.ino,
      mode: entry.mode,
      uid: entry.uid,
      gid: entry.gid,
      file_size: 0,
      id: entry.id,
      flags: entry.flags & !ASSUME_UNCHANGED,
      flags_extended: entry.flags_extended & !SKIP_WORKTREE,
      path: entry.path.clone(),
    })?;
  }
  if probe.is_empty() {
    return Ok(HashSet::new());
  }
  let mut opts = git2::DiffOptions::new();
  opts.include_typechange(true).include_unreadable(true);
  let diff = repo.diff_index_to_workdir(Some(&probe), Some(&mut opts))?;
  Ok(
    diff
      .deltas()
      .filter_map(|delta| delta.old_file().path_bytes().map(<[u8]>::to_vec))
      .collect(),
  )
}

/// Whether `path` leads to a place below the directory it is joined to. On Windows, the name of an entry can start with a
/// drive, such as `c:/file`.
fn is_inside(path: &Path) -> bool {
  path.components().all(|x| matches!(x, Component::Normal(_)))
}

/// The path of an entry below the working directory. `None` if no file there can have this name, as for some names on
/// Windows.
fn native_path(name: &[u8]) -> Option<PathBuf> {
  let path = bytes_to_path(name);
  let is_exact = path_to_bytes(&path) == name && (cfg!(unix) || !name.contains(&b'\\'));
  (is_exact && is_inside(&path)).then_some(path)
}

/// The entry that is not in conflict at `path`, which must be separated by forward slashes.
pub(crate) fn find_entry(index: &git2::Index, path: &[u8]) -> Option<git2::IndexEntry> {
  // git2 panics on a path that is not relative.
  if let Some(native) = native_path(path) {
    return index.get_path(&native, 0);
  }
  index.iter().find(|x| x.flags & STAGE_MASK == 0 && x.path == path)
}

/// Whether `path` exists in the working directory without going through a symlinked or
/// non-directory ancestor, so a removal can never reach outside the working directory.
fn is_in_workdir(workdir: &Path, path: &Path, real_dirs: &mut HashMap<PathBuf, bool>) -> bool {
  let ancestors_are_dirs = path
    .ancestors()
    .skip(1)
    .filter(|dir| !dir.as_os_str().is_empty())
    .all(|dir| {
      *real_dirs.entry(dir.to_path_buf()).or_insert_with(|| {
        workdir
          .join(dir)
          .symlink_metadata()
          .is_ok_and(|meta| meta.file_type().is_dir())
      })
    });
  is_inside(path) && ancestors_are_dirs && workdir.join(path).symlink_metadata().is_ok()
}

/// Runs `read` with the skip-worktree bit cleared for the files that are in the working directory all the same, so
/// that libgit2 looks at them. git does this whenever it reads the index of a sparse checkout.
///
/// `refresh` first reads the index again if its file has changed, which `read` would otherwise do itself.
///
/// Leaves out files whose blob is missing, as in a partial clone, because libgit2 cannot change their entries.
///
/// `read` is told whether any bit is cleared, and must then neither write the index file nor let libgit2 read it again.
/// `index` is what `change_index()` returned, if the caller has called it.
pub(crate) fn with_present_files<T>(
  shared: &Shared<git2::Repository>,
  index: Option<Changing>,
  refresh: bool,
  read: impl FnOnce(bool) -> crate::Result<T>,
) -> crate::Result<T> {
  let repo = shared.get()?;
  let Some(workdir) = repo.workdir() else {
    return read(false);
  };
  if refresh {
    guard_index(shared, IndexUse::Reloaded)?;
  }
  if !has_active_patterns(&repo)? {
    return read(false);
  }
  let _index = match index {
    Some(index) => index,
    None => shared.change_index()?,
  };
  let mut index = repo.index()?;
  if refresh {
    index.read(false)?;
  }
  let odb = repo.odb()?;
  let mut real_dirs = HashMap::new();
  let present = index
    .iter()
    .filter(|entry| entry.flags_extended & SKIP_WORKTREE != 0 && entry.mode != GITLINK_MODE)
    .filter(|entry| is_in_workdir(workdir, &bytes_to_path(&entry.path), &mut real_dirs) && odb.exists(entry.id))
    .map(|entry| entry.path)
    .collect::<Vec<_>>();
  let result = present
    .iter()
    .try_for_each(|path| update_flags(&mut index, path, |flags| flags & !SKIP_WORKTREE))
    .and_then(|()| read(!present.is_empty()));
  for path in &present {
    update_flags(&mut index, path, |flags| flags | SKIP_WORKTREE)?;
  }
  result
}

/// The first ancestor of `path` that is not a directory, which a checkout of `path` would have to replace.
fn obstruction<'a>(workdir: &Path, path: &'a Path) -> Option<&'a Path> {
  let mut dirs = path.ancestors().skip(1).collect::<Vec<_>>();
  dirs.reverse();
  dirs
    .into_iter()
    .filter(|dir| !dir.as_os_str().is_empty())
    .map_while(|dir| Some((dir, workdir.join(dir).symlink_metadata().ok()?)))
    .find(|(_, meta)| !meta.file_type().is_dir())
    .map(|(dir, _)| dir)
}

fn update_flags(index: &mut git2::Index, path: &[u8], update: impl FnOnce(u16) -> u16) -> crate::Result<()> {
  if let Some(mut entry) = find_entry(index, path) {
    entry.flags_extended = update(entry.flags_extended);
    index.add(&entry)?;
  }
  Ok(())
}

/// Reads the index again if its file has changed. Keeps changes that are not saved yet otherwise.
///
/// libgit2 tells by the checksum in the file. Without one it always reads the file again, so this fails if that would
/// change an entry. Call [`find_newer_index`] first for an index that JavaScript can change.
fn read_if_changed(index: &mut git2::Index) -> crate::Result<()> {
  let file = index.path().map(Path::to_path_buf);
  if let Some(file) = file.filter(|x| !matches!(x.try_exists(), Ok(false))) {
    if !has_checksum(&file)? {
      if same_entries(index, &git2::Index::open(&file)?) {
        return Ok(());
      }
      return Err(unknown_changes_error());
    }
  }
  Ok(index.read(false)?)
}

/// The working directory and index of `repo`, if a sparse checkout can be changed there.
fn updatable_worktree(repo: &git2::Repository) -> crate::Result<(PathBuf, git2::Index)> {
  let workdir = repo
    .workdir()
    .ok_or_else(|| sparse_error("sparse checkout is not supported in a bare repository"))?
    .to_path_buf();
  let mut index = repo.index()?;
  read_if_changed(&mut index)?;
  if index.has_conflicts() {
    return Err(sparse_error(
      "cannot update the sparse checkout while the index has unresolved conflicts",
    ));
  }
  Ok((workdir, index))
}

/// Sets the skip-worktree bit on tracked files outside `cone` and clears it on the rest, checking out newly included
/// files and deleting newly excluded clean ones. Without a cone, includes every file.
///
/// Returns the paths that were left alone: excluded files with local modifications, and files in the way of a directory
/// to check out. The entries below such a directory stay excluded, so that applying the cone again checks them out.
fn update_worktree(repo: &git2::Repository, cone: Option<&Cone>) -> crate::Result<Vec<String>> {
  let (workdir, mut index) = updatable_worktree(repo)?;
  let odb = repo.odb()?;
  let mut kept = Vec::new();
  let mut real_dirs = HashMap::new();
  let mut present = HashMap::new();
  let mut include = Vec::new();
  let mut checkout_paths = Vec::new();
  let mut obstructions = BTreeSet::new();
  let mut exclude = Vec::new();
  let mut gitlinks = Vec::new();
  let mut new_submodule_dirs = Vec::new();
  let mut old_submodule_dirs = Vec::new();
  for mut entry in index.iter() {
    let skipped = entry.flags_extended & SKIP_WORKTREE != 0;
    let included = cone.is_none_or(|cone| cone.includes(&String::from_utf8_lossy(&entry.path)));
    if entry.mode == GITLINK_MODE {
      if included != skipped {
        continue;
      }
      // A submodule that is not checked out is an empty directory. Without it, the submodule looks deleted.
      let path = bytes_to_path(&entry.path);
      if included && native_path(&entry.path).is_none() {
        return Err(sparse_error(format!(
          "cannot check out the submodule {path:?}, because its directory cannot be created in the working directory"
        )));
      }
      if let Some(obstruction) = obstruction(&workdir, &path).filter(|_| included) {
        obstructions.insert(obstruction.to_string_lossy().replace('\\', "/"));
        continue;
      }
      let is_present = is_in_workdir(&workdir, &path, &mut real_dirs);
      if included && !is_present {
        new_submodule_dirs.push(path);
      } else if !included && is_present && workdir.join(&path).symlink_metadata()?.is_dir() {
        old_submodule_dirs.push(path);
      }
      entry.flags_extended ^= SKIP_WORKTREE;
      gitlinks.push(entry);
      continue;
    }
    if included {
      if skipped {
        let path = bytes_to_path(&entry.path);
        if let Some(obstruction) = obstruction(&workdir, &path) {
          obstructions.insert(obstruction.to_string_lossy().replace('\\', "/"));
          continue;
        }
        if !is_in_workdir(&workdir, &path, &mut real_dirs) {
          checkout_paths.push(entry.path.clone());
        }
        include.push(entry);
      }
      continue;
    }
    let path = bytes_to_path(&entry.path);
    let is_present = is_in_workdir(&workdir, &path, &mut real_dirs);
    if is_present && skipped && !odb.exists(entry.id) {
      // libgit2 cannot change this entry, and the file may be the only copy of its content.
      kept.push(String::from_utf8_lossy(&entry.path).into_owned());
      continue;
    }
    if is_present {
      // Taken before the content is compared, so that a change after that shows.
      present.insert(entry.path.clone(), FileStamp::of(&workdir.join(&path))?);
    }
    if is_present || !skipped {
      exclude.push(entry);
    }
  }
  if let Some(obstruction) = obstructions.first().filter(|_| cone.is_none()) {
    return Err(sparse_error(format!(
      "cannot check out every file while {obstruction:?} is in the way of a directory"
    )));
  }
  let old_flags = gitlinks
    .iter()
    .map(|entry| (entry.path.clone(), entry.flags_extended ^ SKIP_WORKTREE))
    .chain(
      include
        .iter()
        .chain(&exclude)
        .map(|entry| (entry.path.clone(), entry.flags_extended)),
    )
    .collect::<Vec<_>>();

  let mut modified = if present.is_empty() {
    HashSet::new()
  } else {
    modified_paths(repo)?
  };
  modified.extend(unchecked_changes(
    repo,
    exclude.iter().filter(|entry| present.contains_key(&entry.path)),
  )?);

  let mut removals = Vec::new();
  let apply = || -> crate::Result<()> {
    for dir in new_submodule_dirs {
      fs::create_dir_all(workdir.join(dir))?;
    }
    for entry in gitlinks {
      index.add(&entry)?;
    }
    for mut entry in include {
      entry.flags_extended &= !SKIP_WORKTREE;
      index.add(&entry)?;
    }
    for mut entry in exclude {
      if present.contains_key(&entry.path) && modified.contains(&entry.path) {
        kept.push(String::from_utf8_lossy(&entry.path).into_owned());
        entry.flags_extended &= !SKIP_WORKTREE;
        index.add(&entry)?;
        continue;
      }
      entry.flags_extended |= SKIP_WORKTREE;
      index.add(&entry)?;
      if let Some(stamp) = present.get(&entry.path) {
        removals.push((entry.path, *stamp));
      }
    }
    if checkout_paths.is_empty() {
      index.write()?;
      return Ok(());
    }
    let mut builder = git2::build::CheckoutBuilder::new();
    builder
      .safe()
      .recreate_missing(true)
      .overwrite_ignored(false)
      .disable_pathspec_match(true);
    for path in &checkout_paths {
      builder.path(path.as_slice());
    }
    repo.checkout_index(Some(&mut index), Some(&mut builder))?;
    Ok(())
  };
  if let Err(e) = apply() {
    // Reading the index again would also drop changes of the caller that are not saved yet.
    for (path, flags) in &old_flags {
      update_flags(&mut index, path, |_| *flags)?;
    }
    return Err(e);
  }
  let changed = remove_files(&workdir, removals, old_submodule_dirs)?;
  if !changed.is_empty() {
    for path in &changed {
      update_flags(&mut index, path, |flags| flags & !SKIP_WORKTREE)?;
    }
    index.write()?;
    kept.extend(changed.iter().map(|x| String::from_utf8_lossy(x).into_owned()));
  }
  kept.extend(obstructions);
  Ok(kept)
}

/// Changes files last: if any step fails, sparse checkout is either as before or enabled with the new patterns, and
/// applying the cone again finishes the work.
fn apply_cone(repo: &git2::Repository, cone: &Cone) -> crate::Result<SparseCheckoutResult> {
  use git2::RepositoryState::{ApplyMailboxOrRebase, Rebase, RebaseInteractive, RebaseMerge};
  if matches!(
    repo.state(),
    ApplyMailboxOrRebase | Rebase | RebaseInteractive | RebaseMerge
  ) {
    return Err(sparse_error(
      "cannot update the sparse checkout during a rebase, because continuing or aborting it does not respect it",
    ));
  }
  let mut config = writable_config(repo)?;
  updatable_worktree(repo)?;
  write_pattern_file(repo, cone)?;
  config.set_bool("core.sparseCheckoutCone", true)?;
  config.set_bool("core.sparseCheckout", true)?;
  let kept_paths = update_worktree(repo, Some(cone))?;
  Ok(SparseCheckoutResult { kept_paths })
}

/// Turns a clone made without checkout into a sparse checkout of `cone`.
pub(crate) fn setup_cloned_repository(repo: &git2::Repository, directories: &[String]) -> crate::Result<()> {
  let cone = Cone::from_directories(directories, ignores_case(repo)?)?;
  match repo.head() {
    Ok(head) => {
      let tree = head.peel_to_tree()?;
      let mut index = repo.index()?;
      index.read_tree(&tree)?;
      let entries = index.iter().collect::<Vec<_>>();
      for mut entry in entries {
        entry.flags_extended |= SKIP_WORKTREE;
        index.add(&entry)?;
      }
      index.write()?;
    }
    Err(e) if matches!(e.code(), git2::ErrorCode::UnbornBranch | git2::ErrorCode::NotFound) => {}
    Err(e) => return Err(e.into()),
  }
  apply_cone(repo, &cone)?;
  Ok(())
}

#[napi]
impl Repository {
  #[napi(catch_unwind)]
  /// Check out only the given directories, using a cone-mode sparse checkout.
  ///
  /// This is the equivalent of `git sparse-checkout set --cone <directories>`, and writes the
  /// same state: `core.sparseCheckout` and `core.sparseCheckoutCone` in the config,
  /// `info/sparse-checkout` in the git directory, and the skip-worktree bit on every index entry
  /// outside the cone. Files at the repository root, files directly inside each ancestor of a
  /// given directory, and everything under the given directories stay checked out.
  ///
  /// The config is written to `config.worktree` when `extensions.worktreeConfig` is enabled, and
  /// to the repository config otherwise. This method never enables the extension itself.
  ///
  /// Excluded files with local modifications stay in the working directory and are returned in
  /// `keptPaths`, like git does.
  ///
  /// @experimental
  ///
  /// @category Repository/Methods
  /// @signature
  /// ```ts
  /// class Repository {
  ///   sparseCheckoutSet(directories: string[]): SparseCheckoutResult;
  /// }
  /// ```
  ///
  /// @param {string[]} directories - Directories to check out, relative to the repository root
  /// and separated by `/`. Pass an empty array to check out only the files at the root.
  /// @returns Files that were left in the working directory because they have local
  /// modifications.
  /// @throws Throws if a directory is absolute, empty, contains a backslash, or contains `.` or
  /// `..` segments.
  /// @throws Throws if the repository is bare, the index has unresolved conflicts, or a rebase is in progress.
  /// @throws Throws if the repository has linked worktrees and `extensions.worktreeConfig` is
  /// not enabled.
  /// @throws Throws if git wrote the index with `index.skipHash` and the index has unsaved changes, or another process
  /// changed it. Call `write()` on the index, or `read(true)` to discard its unsaved changes, first.
  ///
  /// @example
  /// ```ts
  /// import { openRepository } from 'es-git';
  ///
  /// const repo = await openRepository('.');
  /// const { keptPaths } = repo.sparseCheckoutSet(['packages/app', 'packages/shared']);
  /// ```
  pub fn sparse_checkout_set(&self, directories: Vec<String>) -> crate::Result<SparseCheckoutResult> {
    let repo = self.inner.get()?;
    let _index = self.inner.change_index()?;
    find_newer_index(&self.inner)?;
    let cone = Cone::from_directories(&directories, ignores_case(&repo)?)?;
    apply_cone(&repo, &cone)
  }

  #[napi(catch_unwind)]
  /// Add directories to the current cone-mode sparse checkout.
  ///
  /// This is the equivalent of `git sparse-checkout add <directories>`.
  ///
  /// @experimental
  ///
  /// @category Repository/Methods
  /// @signature
  /// ```ts
  /// class Repository {
  ///   sparseCheckoutAdd(directories: string[]): SparseCheckoutResult;
  /// }
  /// ```
  ///
  /// @param {string[]} directories - Directories to add, relative to the repository root and
  /// separated by `/`.
  /// @returns Files that were left in the working directory because they have local
  /// modifications.
  /// @throws Throws if sparse checkout is not enabled.
  /// @throws Throws "non-cone sparse checkout is not supported" if the existing sparse checkout
  /// is not in cone mode.
  /// @throws Throws for the same reasons as `sparseCheckoutSet()`.
  pub fn sparse_checkout_add(&self, directories: Vec<String>) -> crate::Result<SparseCheckoutResult> {
    let repo = self.inner.get()?;
    let _index = self.inner.change_index()?;
    find_newer_index(&self.inner)?;
    let mut cone = read_cone(&repo)?;
    cone.add_directories(&directories)?;
    apply_cone(&repo, &cone)
  }

  #[napi(catch_unwind)]
  /// Update the working directory and the skip-worktree bits to match the current sparse
  /// checkout patterns again.
  ///
  /// This is the equivalent of `git sparse-checkout reapply`. Use it to remove files that were
  /// kept because they had local modifications, once those changes are committed or discarded.
  ///
  /// @experimental
  ///
  /// @category Repository/Methods
  /// @signature
  /// ```ts
  /// class Repository {
  ///   sparseCheckoutReapply(): SparseCheckoutResult;
  /// }
  /// ```
  ///
  /// @returns Files that were left in the working directory because they have local
  /// modifications.
  /// @throws Throws if sparse checkout is not enabled.
  /// @throws Throws "non-cone sparse checkout is not supported" if the sparse checkout is not in
  /// cone mode.
  /// @throws Throws if the repository is bare, the index has unresolved conflicts, or a rebase is in progress.
  pub fn sparse_checkout_reapply(&self) -> crate::Result<SparseCheckoutResult> {
    let repo = self.inner.get()?;
    let _index = self.inner.change_index()?;
    find_newer_index(&self.inner)?;
    let cone = read_cone(&repo)?;
    apply_cone(&repo, &cone)
  }

  #[napi(catch_unwind)]
  /// Turn off sparse checkout and check out every file.
  ///
  /// This is the equivalent of `git sparse-checkout disable`: it clears the skip-worktree bit on
  /// every index entry, checks out the files that were excluded and sets `core.sparseCheckout`
  /// to `false`. The pattern file is left in place.
  ///
  /// @experimental
  ///
  /// @category Repository/Methods
  /// @signature
  /// ```ts
  /// class Repository {
  ///   sparseCheckoutDisable(): void;
  /// }
  /// ```
  ///
  /// @throws Throws if the repository is bare, the index has unresolved conflicts, or a file is in the way of a
  /// directory to check out.
  /// @throws Throws if the repository has linked worktrees and `extensions.worktreeConfig` is
  /// not enabled.
  pub fn sparse_checkout_disable(&self) -> crate::Result<()> {
    let repo = self.inner.get()?;
    let _index = self.inner.change_index()?;
    find_newer_index(&self.inner)?;
    let mut config = writable_config(&repo)?;
    update_worktree(&repo, None)?;
    config.set_bool("core.sparseCheckout", false)?;
    match config.remove("core.sparseCheckoutCone") {
      Ok(()) => Ok(()),
      Err(e) if e.code() == git2::ErrorCode::NotFound => Ok(()),
      Err(e) => Err(e.into()),
    }
  }

  #[napi(catch_unwind)]
  /// List the directories of the current cone-mode sparse checkout.
  ///
  /// This is the equivalent of `git sparse-checkout list`. Ancestor directories, whose direct
  /// files are checked out implicitly, are not listed.
  ///
  /// @experimental
  ///
  /// @category Repository/Methods
  /// @signature
  /// ```ts
  /// class Repository {
  ///   sparseCheckoutList(): string[];
  /// }
  /// ```
  ///
  /// @returns Directories checked out in full, sorted.
  /// @throws Throws if sparse checkout is not enabled.
  /// @throws Throws "non-cone sparse checkout is not supported" if the sparse checkout is not in
  /// cone mode.
  pub fn sparse_checkout_list(&self) -> crate::Result<Vec<String>> {
    Ok(read_cone(&*self.inner.get()?)?.recursive.into_values().collect())
  }

  #[napi(catch_unwind)]
  /// Check whether sparse checkout is enabled, that is whether `core.sparseCheckout` is `true`.
  ///
  /// @experimental
  ///
  /// @category Repository/Methods
  /// @signature
  /// ```ts
  /// class Repository {
  ///   isSparseCheckout(): boolean;
  /// }
  /// ```
  ///
  /// @returns `true` if sparse checkout is enabled, whether es-git or git set it up.
  pub fn is_sparse_checkout(&self) -> crate::Result<bool> {
    is_sparse_checkout(&*self.inner.get()?)
  }
}

#[cfg(test)]
mod tests {
  use super::{remove_files, FileStamp};

  #[test]
  fn a_file_written_after_it_was_checked_is_not_removed() -> Result<(), Box<dyn std::error::Error>> {
    let dir = std::env::temp_dir().join(format!("es-git-remove-files-{}", std::process::id()));
    std::fs::create_dir_all(dir.join("docs"))?;
    let write = |name: &str, content: &str| std::fs::write(dir.join(name), content);
    let stamped = |name: &str| Ok::<_, std::io::Error>((name.as_bytes().to_vec(), FileStamp::of(&dir.join(name))?));
    write("docs/clean", "content")?;
    write("docs/saved", "content")?;
    let files = vec![stamped("docs/clean")?, stamped("docs/saved")?];
    write("docs/saved", "content and more")?;

    let changed = remove_files(&dir, files, Vec::new())?;

    assert_eq!(changed, [b"docs/saved"]);
    assert!(!dir.join("docs/clean").exists());
    assert_eq!(std::fs::read_to_string(dir.join("docs/saved"))?, "content and more");
    std::fs::remove_dir_all(&dir)?;
    Ok(())
  }
}
