use crate::repository::Repository;
use napi_derive::napi;
use std::collections::{BTreeSet, HashMap, HashSet};
use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

const SKIP_WORKTREE: u16 = git2::IndexEntryExtendedFlag::SKIP_WORKTREE.bits();
const ASSUME_UNCHANGED: u16 = git2::IndexEntryFlag::VALID.bits();
const GITLINK_MODE: u32 = 0o160000;
const PATTERN_FILE: &str = "info/sparse-checkout";
const GLOB_SPECIAL: [char; 4] = ['*', '?', '[', '\\'];

#[napi(object)]
/// Returned by `sparseCheckoutSet()`, `sparseCheckoutAdd()` and `sparseCheckoutReapply()`.
pub struct SparseCheckoutResult {
  /// Tracked files outside the sparse checkout that were left in the working
  /// directory because they have local modifications. They are not marked
  /// skip-worktree. Commit or discard the changes, then call
  /// `sparseCheckoutReapply()` to remove them.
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
/// direct files are checked out because they contain a recursive directory.
#[derive(Debug, Default, Clone)]
pub(crate) struct Cone {
  recursive: BTreeSet<String>,
  parents: BTreeSet<String>,
}

impl Cone {
  pub(crate) fn from_directories(directories: &[String]) -> crate::Result<Self> {
    let mut cone = Self::default();
    cone.add_directories(directories)?;
    Ok(cone)
  }

  fn add_directories(&mut self, directories: &[String]) -> crate::Result<()> {
    for dir in directories {
      self.recursive.insert(normalize_directory(dir)?);
    }
    self.normalize();
    Ok(())
  }

  fn normalize(&mut self) {
    let recursive = std::mem::take(&mut self.recursive);
    self.recursive = recursive
      .iter()
      .filter(|dir| !ancestors(dir).any(|a| recursive.contains(a)))
      .cloned()
      .collect();
    let mut parents = std::mem::take(&mut self.parents);
    let implied = self
      .recursive
      .iter()
      .chain(parents.iter())
      .flat_map(|dir| ancestors(dir).map(str::to_string))
      .collect::<Vec<_>>();
    parents.extend(implied);
    parents.retain(|dir| !self.is_recursive(dir));
    self.parents = parents;
  }

  fn is_recursive(&self, dir: &str) -> bool {
    self.recursive.contains(dir) || ancestors(dir).any(|a| self.recursive.contains(a))
  }

  pub(crate) fn includes(&self, path: &str) -> bool {
    match path.rsplit_once('/') {
      None => true,
      Some((dir, _)) => self.parents.contains(dir) || self.is_recursive(dir),
    }
  }

  fn parse(content: &str) -> crate::Result<Self> {
    let mut lines = content
      .lines()
      .map(|line| line.trim_end_matches('\r'))
      .filter(|line| !line.is_empty() && !line.starts_with('#'))
      .peekable();
    if lines.next() != Some("/*") || lines.next() != Some("!/*/") {
      return Err(non_cone_error());
    }
    let mut cone = Self::default();
    while let Some(line) = lines.next() {
      let dir = parse_cone_directory(line).ok_or_else(non_cone_error)?;
      let negation = format!("!{line}*/");
      if lines.peek() == Some(&negation.as_str()) {
        lines.next();
        cone.parents.insert(dir);
      } else {
        cone.recursive.insert(dir);
      }
    }
    cone.normalize();
    Ok(cone)
  }

  /// Serializes the cone the way `git sparse-checkout set --cone` writes it.
  fn to_pattern_file(&self) -> String {
    let mut out = String::from("/*\n!/*/\n");
    for dir in &self.parents {
      let escaped = escape_pattern(dir);
      out.push_str(&format!("/{escaped}/\n!/{escaped}/*/\n"));
    }
    for dir in &self.recursive {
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
  Ok(config_bool(&repo.config()?, "core.sparseCheckout")?.unwrap_or(false))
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

/// The config file that holds `core.sparseCheckout`: `config.worktree` when the repository has
/// opted into per-worktree config, otherwise the repository config, which every linked worktree
/// shares and so cannot hold per-worktree state.
fn writable_config(repo: &git2::Repository) -> crate::Result<git2::Config> {
  let mut config = repo.config()?;
  if config_bool(&config, "extensions.worktreeConfig")?.unwrap_or(false) {
    return match config.open_level(git2::ConfigLevel::Worktree) {
      Ok(worktree_config) => Ok(worktree_config),
      // libgit2 only loads config.worktree when the extension is enabled at open time.
      Err(e) if e.code() == git2::ErrorCode::NotFound => {
        config.add_file(&repo.path().join("config.worktree"), git2::ConfigLevel::Worktree, false)?;
        Ok(config.open_level(git2::ConfigLevel::Worktree)?)
      }
      Err(e) => Err(e.into()),
    };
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
  let config = repo.config()?;
  if !config_bool(&config, "core.sparseCheckout")?.unwrap_or(false) {
    return Err(sparse_error("sparse checkout is not enabled"));
  }
  if config_bool(&config, "core.sparseCheckoutCone")? == Some(false) {
    return Err(non_cone_error());
  }
  let path = pattern_file_path(repo);
  match fs::read_to_string(&path) {
    Ok(content) => Cone::parse(&content),
    Err(e) if e.kind() == ErrorKind::NotFound => Err(sparse_error(format!(
      "sparse checkout is enabled but {} does not exist",
      path.display()
    ))),
    Err(e) => Err(e.into()),
  }
}

fn write_pattern_file(repo: &git2::Repository, cone: &Cone) -> crate::Result<()> {
  let path = pattern_file_path(repo);
  if let Some(dir) = path.parent() {
    fs::create_dir_all(dir)?;
  }
  fs::write(path, cone.to_pattern_file())?;
  Ok(())
}

#[cfg(unix)]
fn bytes_to_path(bytes: &[u8]) -> PathBuf {
  use std::os::unix::ffi::OsStrExt;
  PathBuf::from(std::ffi::OsStr::from_bytes(bytes))
}

#[cfg(not(unix))]
fn bytes_to_path(bytes: &[u8]) -> PathBuf {
  PathBuf::from(String::from_utf8_lossy(bytes).into_owned())
}

fn modified_paths(repo: &git2::Repository) -> crate::Result<HashSet<Vec<u8>>> {
  let mut opts = git2::StatusOptions::new();
  opts
    .show(git2::StatusShow::Workdir)
    .include_untracked(false)
    .exclude_submodules(true);
  let modified = git2::Status::WT_MODIFIED | git2::Status::WT_TYPECHANGE | git2::Status::WT_UNREADABLE;
  let statuses = repo.statuses(Some(&mut opts))?;
  Ok(
    statuses
      .iter()
      .filter(|entry| entry.status().intersects(modified))
      .map(|entry| entry.path_bytes().to_vec())
      .collect(),
  )
}

fn remove_files(workdir: &Path, paths: &[Vec<u8>]) -> crate::Result<()> {
  let mut dirs = BTreeSet::new();
  for bytes in paths {
    let path = bytes_to_path(bytes);
    match fs::remove_file(workdir.join(&path)) {
      Ok(()) => {}
      Err(e) if e.kind() == ErrorKind::NotFound => {}
      Err(e) => return Err(e.into()),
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
  Ok(())
}

/// libgit2 status reports assume-unchanged entries as unmodified without reading them, so they are
/// diffed again from a copy without the bit. The copy has no cached size or mtime, which makes
/// libgit2 hash each file through the repository's filters (core.autocrlf, attributes) as git does.
fn assume_unchanged_changes<'a>(
  repo: &git2::Repository,
  entries: impl Iterator<Item = &'a git2::IndexEntry>,
) -> crate::Result<HashSet<Vec<u8>>> {
  let mut probe = git2::Index::new()?;
  for entry in entries.filter(|entry| entry.flags & ASSUME_UNCHANGED != 0) {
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
      flags_extended: entry.flags_extended,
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
  ancestors_are_dirs && workdir.join(path).symlink_metadata().is_ok()
}

/// Sets the skip-worktree bit on tracked files for which `includes` is false and clears it on the
/// rest, checking out newly included files and deleting newly excluded clean ones. Excluded files
/// with local modifications are left alone and returned.
fn update_worktree(repo: &git2::Repository, includes: impl Fn(&str) -> bool) -> crate::Result<Vec<String>> {
  let workdir = repo
    .workdir()
    .ok_or_else(|| sparse_error("sparse checkout is not supported in a bare repository"))?
    .to_path_buf();
  let mut index = repo.index()?;
  index.read(false)?;
  if index.has_conflicts() {
    return Err(sparse_error(
      "cannot update the sparse checkout while the index has unresolved conflicts",
    ));
  }

  let mut include = Vec::new();
  let mut exclude = Vec::new();
  let mut gitlinks = Vec::new();
  for mut entry in index.iter() {
    let skipped = entry.flags_extended & SKIP_WORKTREE != 0;
    let included = includes(&String::from_utf8_lossy(&entry.path));
    if entry.mode == GITLINK_MODE {
      // Submodule directories are never checked out or removed here; only the bit follows the cone.
      if included == skipped {
        entry.flags_extended ^= SKIP_WORKTREE;
        gitlinks.push(entry);
      }
      continue;
    }
    match (included, skipped) {
      (true, true) => include.push(entry),
      (false, false) => exclude.push(entry),
      _ => {}
    }
  }

  let mut real_dirs = HashMap::new();
  let present = exclude
    .iter()
    .filter(|entry| is_in_workdir(&workdir, &bytes_to_path(&entry.path), &mut real_dirs))
    .map(|entry| entry.path.clone())
    .collect::<HashSet<_>>();
  let mut modified = if present.is_empty() {
    HashSet::new()
  } else {
    modified_paths(repo)?
  };
  modified.extend(assume_unchanged_changes(
    repo,
    exclude.iter().filter(|entry| present.contains(&entry.path)),
  )?);

  let mut kept = Vec::new();
  let mut removals = Vec::new();
  let mut checkout_paths = Vec::new();
  let apply = || -> crate::Result<()> {
    for entry in gitlinks {
      index.add(&entry)?;
    }
    for mut entry in include {
      entry.flags_extended &= !SKIP_WORKTREE;
      index.add(&entry)?;
      checkout_paths.push(entry.path);
    }
    for mut entry in exclude {
      if modified.contains(&entry.path) {
        kept.push(String::from_utf8_lossy(&entry.path).into_owned());
        continue;
      }
      entry.flags_extended |= SKIP_WORKTREE;
      index.add(&entry)?;
      if present.contains(&entry.path) {
        removals.push(entry.path);
      }
    }
    if checkout_paths.is_empty() {
      index.write()?;
      return Ok(());
    }
    let mut builder = git2::build::CheckoutBuilder::new();
    builder.safe().recreate_missing(true).disable_pathspec_match(true);
    for path in &checkout_paths {
      builder.path(bytes_to_path(path));
    }
    repo.checkout_index(Some(&mut index), Some(&mut builder))?;
    Ok(())
  };
  if let Err(e) = apply() {
    index.read(true)?;
    return Err(e);
  }
  remove_files(&workdir, &removals)?;
  Ok(kept)
}

fn apply_cone(repo: &git2::Repository, cone: &Cone) -> crate::Result<SparseCheckoutResult> {
  let mut config = writable_config(repo)?;
  let kept_paths = update_worktree(repo, |path| cone.includes(path))?;
  write_pattern_file(repo, cone)?;
  config.set_bool("core.sparseCheckout", true)?;
  config.set_bool("core.sparseCheckoutCone", true)?;
  Ok(SparseCheckoutResult { kept_paths })
}

/// Turns a clone made without checkout into a sparse checkout of `cone`.
pub(crate) fn setup_cloned_repository(repo: &git2::Repository, cone: &Cone) -> crate::Result<()> {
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
  apply_cone(repo, cone)?;
  Ok(())
}

#[napi]
impl Repository {
  #[napi]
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
  /// @throws Throws if the repository is bare or the index has unresolved conflicts.
  /// @throws Throws if the repository has linked worktrees and `extensions.worktreeConfig` is
  /// not enabled.
  ///
  /// @example
  /// ```ts
  /// import { openRepository } from 'es-git';
  ///
  /// const repo = await openRepository('.');
  /// const { keptPaths } = repo.sparseCheckoutSet(['packages/app', 'packages/shared']);
  /// ```
  pub fn sparse_checkout_set(&self, directories: Vec<String>) -> crate::Result<SparseCheckoutResult> {
    let cone = Cone::from_directories(&directories)?;
    apply_cone(&self.inner, &cone)
  }

  #[napi]
  /// Add directories to the current cone-mode sparse checkout.
  ///
  /// This is the equivalent of `git sparse-checkout add <directories>`.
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
    let mut cone = read_cone(&self.inner)?;
    cone.add_directories(&directories)?;
    apply_cone(&self.inner, &cone)
  }

  #[napi]
  /// Update the working directory and the skip-worktree bits to match the current sparse
  /// checkout patterns again.
  ///
  /// This is the equivalent of `git sparse-checkout reapply`. Use it to remove files that were
  /// kept because they had local modifications, once those changes are committed or discarded.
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
  /// @throws Throws if the repository is bare or the index has unresolved conflicts.
  pub fn sparse_checkout_reapply(&self) -> crate::Result<SparseCheckoutResult> {
    let cone = read_cone(&self.inner)?;
    apply_cone(&self.inner, &cone)
  }

  #[napi]
  /// Turn off sparse checkout and check out every file.
  ///
  /// This is the equivalent of `git sparse-checkout disable`: it clears the skip-worktree bit on
  /// every index entry, checks out the files that were excluded and sets `core.sparseCheckout`
  /// to `false`. The pattern file is left in place.
  ///
  /// @category Repository/Methods
  /// @signature
  /// ```ts
  /// class Repository {
  ///   sparseCheckoutDisable(): void;
  /// }
  /// ```
  ///
  /// @throws Throws if the repository is bare or the index has unresolved conflicts.
  /// @throws Throws if the repository has linked worktrees and `extensions.worktreeConfig` is
  /// not enabled.
  pub fn sparse_checkout_disable(&self) -> crate::Result<()> {
    let mut config = writable_config(&self.inner)?;
    update_worktree(&self.inner, |_| true)?;
    config.set_bool("core.sparseCheckout", false)?;
    match config.remove("core.sparseCheckoutCone") {
      Ok(()) => Ok(()),
      Err(e) if e.code() == git2::ErrorCode::NotFound => Ok(()),
      Err(e) => Err(e.into()),
    }
  }

  #[napi]
  /// List the directories of the current cone-mode sparse checkout.
  ///
  /// This is the equivalent of `git sparse-checkout list`. Ancestor directories, whose direct
  /// files are checked out implicitly, are not listed.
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
    Ok(read_cone(&self.inner)?.recursive.into_iter().collect())
  }

  #[napi]
  /// Check whether sparse checkout is enabled, that is whether `core.sparseCheckout` is `true`.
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
    is_sparse_checkout(&self.inner)
  }
}
