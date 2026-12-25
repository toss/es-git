use git2::{Config, Error, ErrorClass, ErrorCode, Index, Repository, Submodule};
use std::collections::{BTreeSet, HashMap};
use std::str::from_utf8;

const GITLINK_MODE: u32 = 0o160000;

/// Lists the submodules of `repo` by name.
///
/// Use it instead of `git2::Repository::submodules`, which aborts the process when `.gitmodules` has a section that
/// does not belong to a submodule. Such a section is left out here.
pub(crate) fn submodules(repo: &Repository) -> Result<Vec<Submodule<'_>>, Error> {
  let sections = Sections::read(repo);
  let is_submodule = |name: &Vec<u8>| {
    sections.names_with_path.contains(name) || from_utf8(name).is_ok_and(|x| repo.find_submodule(x).is_ok())
  };
  if sections.names.iter().all(is_submodule) {
    return repo.submodules();
  }

  if let Some(path) = sections.duplicated_path {
    return Err(Error::new(
      ErrorCode::GenericError,
      ErrorClass::Submodule,
      format!("duplicated submodule path '{path}'"),
    ));
  }

  let mut head = Index::new()?;
  if let Ok(tree) = repo.head().and_then(|x| x.peel_to_tree()) {
    head.read_tree(&tree)?;
  }
  let gitlinks = gitlink_paths(&repo.index()?).into_iter().chain(gitlink_paths(&head));
  let mut names = BTreeSet::new();
  for path in gitlinks {
    names.insert(sections.name_by_path.get(&path).cloned().unwrap_or(path));
  }
  names.extend(sections.names);

  let mut submodules = vec![];
  for name in names {
    let name = from_utf8(&name).map_err(|_| {
      let message = format!("submodule '{}' is not valid UTF-8", String::from_utf8_lossy(&name));
      Error::new(ErrorCode::GenericError, ErrorClass::Submodule, message)
    })?;
    match repo.find_submodule(name) {
      Ok(submodule) => submodules.push(submodule),
      Err(e) if matches!(e.code(), ErrorCode::NotFound | ErrorCode::Exists) => {}
      Err(e) => return Err(e),
    }
  }
  Ok(submodules)
}

/// The `[submodule "name"]` sections of `.gitmodules`. Names and paths are bytes because git does not require UTF-8.
#[derive(Default)]
struct Sections {
  names: BTreeSet<Vec<u8>>,
  names_with_path: BTreeSet<Vec<u8>>,
  name_by_path: HashMap<Vec<u8>, Vec<u8>>,
  /// libgit2 rejects a file that gives a path twice.
  duplicated_path: Option<String>,
}

impl Sections {
  /// Returns no sections if the file cannot be read, so that libgit2 reports the error.
  fn read(repo: &Repository) -> Self {
    let mut sections = Self::default();
    let file = repo.workdir().map(|x| x.join(".gitmodules")).filter(|x| x.is_file());
    let Some(config) = file.and_then(|x| Config::open(&x).ok()) else {
      return sections;
    };
    let Ok(entries) = config.entries(None) else {
      return sections;
    };
    let result = entries.for_each(|entry| {
      let Some(key) = entry.name_bytes().strip_prefix(b"submodule.") else {
        return;
      };
      let Some(dot) = key.iter().rposition(|x| *x == b'.').filter(|x| *x > 0) else {
        return;
      };
      let name = key[..dot].to_vec();
      sections.names.insert(name.clone());
      if key[dot + 1..] != *b"path" || !entry.has_value() {
        return;
      }
      sections.names_with_path.insert(name.clone());
      let path = entry.value_bytes().to_vec();
      if sections.name_by_path.insert(path.clone(), name).is_some() {
        sections.duplicated_path = Some(String::from_utf8_lossy(&path).into_owned());
      }
    });
    if result.is_err() {
      return Self::default();
    }
    sections
  }
}

fn gitlink_paths(index: &Index) -> Vec<Vec<u8>> {
  index
    .iter()
    .filter(|x| x.mode == GITLINK_MODE)
    .map(|x| x.path)
    .collect()
}
