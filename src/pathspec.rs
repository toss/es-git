//! Pathspecs in the form that makes libgit2 select what git selects.
//!
//! libgit2 parses a pathspec like a line of a `.gitignore`: it skips comments and lines without a name, and cuts
//! trailing whitespace. With no pattern left, it selects every path. It reads past the end of an empty one.

/// Selects nothing, and libgit2 does not skip it. No path of a repository starts with a slash.
const NOTHING: &[u8] = b"//";

/// libgit2 lists only the paths that start with what all patterns have in common, which it takes from their text before
/// it parses them. This has nothing in common with a rewritten pattern, and is skipped as a comment.
const NO_COMMON_PREFIX: &[u8] = b"#";

const EVERYTHING: &[u8] = b".";

/// Returns what to give libgit2 for the `pathspecs` option, and what to set `disable_pathspec_match` to.
pub(crate) fn for_options<T: AsRef<[u8]>>(specs: &[T], disable_match: Option<bool>) -> (Vec<Vec<u8>>, bool) {
  if disable_match == Some(true) {
    return to_literal_patterns(specs);
  }
  let to_listed_pattern = |spec: &[u8]| {
    let pattern = to_pattern(spec)?;
    let is_rewritten = !pattern.starts_with(b"!") && pattern != spec;
    // The common prefix of `a/` keeps a file `a` out, but not its conflict, and a rewritten pattern can have none.
    if is_rewritten && pattern.ends_with(b"/") {
      return inside_directory(without_current_directory(spec));
    }
    Some(pattern)
  };
  (convert(specs, to_listed_pattern), false)
}

/// Returns the patterns to give libgit2 for `specs`. Empty only if `specs` is.
pub(crate) fn to_patterns<T: AsRef<[u8]>>(specs: &[T]) -> Vec<Vec<u8>> {
  convert(specs, to_pattern)
}

fn convert<T: AsRef<[u8]>>(specs: &[T], to_pattern: impl Fn(&[u8]) -> Option<Vec<u8>>) -> Vec<Vec<u8>> {
  let specs: Vec<_> = specs.iter().map(|x| with_forward_slashes(x.as_ref())).collect();
  let patterns: Vec<_> = specs.iter().filter_map(|x| to_pattern(x)).collect();
  let is_rewritten = !patterns.iter().eq(specs.iter().map(|x| without_current_directory(x)));
  if is_rewritten || patterns.iter().any(|x| x == EVERYTHING) {
    return complete(patterns);
  }
  patterns
}

/// Returns what to give libgit2 for the names in `paths`, and whether it must not match them as patterns.
///
/// Even then libgit2 parses them, to select directories, submodules and conflicts. So names that it would change are
/// written as patterns, and all others stay names, which are faster to look up.
fn to_literal_patterns<T: AsRef<[u8]>>(paths: &[T]) -> (Vec<Vec<u8>>, bool) {
  let specs: Vec<_> = paths.iter().map(|x| with_forward_slashes(x.as_ref())).collect();
  let has_shortened_directory = specs.iter().any(|x| is_shortened_directory(x));
  let paths: Vec<_> = specs.iter().map(|x| without_current_directory(x).to_vec()).collect();
  let is_kept = |x: &Vec<u8>| {
    // `*` selects every conflict, even as a name. A checkout removes a backslash from the common prefix.
    x != EVERYTHING && x != b"*" && !x.starts_with(b"!") && !x.contains(&b'\\') && to_pattern(x).as_ref() == Some(x)
  };
  if !has_shortened_directory && paths.iter().all(is_kept) {
    return (paths, true);
  }
  (complete(paths.iter().flat_map(|x| quote(x)).collect()), false)
}

fn complete(mut patterns: Vec<Vec<u8>>) -> Vec<Vec<u8>> {
  if patterns.is_empty() {
    return vec![NOTHING.to_vec()];
  }
  patterns.push(NO_COMMON_PREFIX.to_vec());
  patterns
}

/// Returns `None` for a pathspec that has no name, or that cannot be written for libgit2.
fn to_pattern(spec: &[u8]) -> Option<Vec<u8>> {
  let (is_excluded, name) = match spec.strip_prefix(b"!") {
    Some(excluded) if !excluded.is_empty() => (true, excluded),
    _ => (false, without_current_directory(spec)),
  };
  if matches!(name, b"" | b"/") {
    return None;
  }
  if is_shortened_directory(spec) {
    return inside_directory(name);
  }
  let mut pattern = Vec::new();
  if is_excluded {
    pattern.push(b'!');
  } else if name.starts_with(b"#") || name.starts_with(b"!") {
    // libgit2 drops the slash, after it looked for these characters.
    pattern.push(b'/');
  }
  pattern.extend(escape_whitespace(name)?);
  escape_last_backslash(pattern)
}

/// `directory` ends in a slash. Like in git, it selects nothing if it has a wildcard, and is a plain name otherwise.
fn inside_directory(directory: &[u8]) -> Option<Vec<u8>> {
  if directory.iter().any(|x| b"*?[".contains(x)) {
    return None;
  }
  quote(directory).pop()
}

/// libgit2 drops a single backslash at the end, and would select another file. In git it is part of a plain name, and
/// makes a pattern select nothing.
fn escape_last_backslash(mut pattern: Vec<u8>) -> Option<Vec<u8>> {
  let backslashes = pattern.iter().rev().take_while(|x| **x == b'\\').count();
  if backslashes % 2 == 0 {
    return Some(pattern);
  }
  let is_plain = backslashes == 1 && !pattern.iter().rev().skip(1).any(|x| b"*?[\\".contains(x));
  pattern.push(b'\\');
  is_plain.then_some(pattern)
}

/// Returns the patterns for the file `path`, and for the directory `path` with all that is in it.
fn quote(path: &[u8]) -> Vec<Vec<u8>> {
  if path == EVERYTHING {
    return vec![path.to_vec()];
  }
  let name = path.strip_suffix(b"/").unwrap_or(path);
  if name.is_empty() || name.starts_with(b"/") {
    return vec![];
  }
  let mut quoted = b"/".to_vec();
  for &byte in name {
    match byte {
      b'*' | b'?' | b'[' => quoted.extend([b'[', byte, b']']),
      b'\\' => quoted.extend(br"[\\]"),
      _ => quoted.push(byte),
    }
  }
  let Some(file) = escape_whitespace(&quoted) else {
    return vec![];
  };
  let directory = escape_whitespace(&[&quoted, b"/*".as_slice()].concat());
  let mut patterns: Vec<_> = directory.into_iter().collect();
  if name == path {
    patterns.push(file);
  }
  patterns
}

/// Escapes the whitespace that libgit2 would cut. git2 replaces the backslash on Windows, which has no files with such
/// names, so there this returns `None`, also for any carriage return.
fn escape_whitespace(name: &[u8]) -> Option<Vec<u8>> {
  if cfg!(windows) && name.contains(&b'\r') {
    return None;
  }
  let name_end = name
    .iter()
    .rposition(|x| !matches!(x, b' ' | b'\t'))
    .map_or(0, |x| x + 1);
  let mut escaped = Vec::new();
  let mut is_escaped = false;
  for (i, &byte) in name.iter().enumerate() {
    if !is_escaped && (i >= name_end || matches!(byte, b'\n' | b'\x0b' | b'\x0c')) {
      if cfg!(windows) {
        return None;
      }
      escaped.push(b'\\');
    }
    escaped.push(byte);
    is_escaped = byte == b'\\' && !is_escaped;
  }
  if name.ends_with(b"\r") {
    // libgit2 cuts one, even if it is escaped.
    escaped.push(b'\r');
  }
  Some(escaped)
}

/// Whether `spec` is like `./a/`. libgit2 selects nothing for it, but for `a/` also a file `a` or its conflict.
fn is_shortened_directory(spec: &[u8]) -> bool {
  spec.starts_with(b"./") && spec.ends_with(b"/") && without_current_directory(spec) != EVERYTHING
}

/// Removes `./` from the start.
fn without_current_directory(mut name: &[u8]) -> &[u8] {
  while let Some(rest) = name.strip_prefix(b"./") {
    let slashes = rest.iter().take_while(|x| **x == b'/').count();
    name = &rest[slashes..];
    if name.is_empty() {
      return EVERYTHING;
    }
  }
  name
}

fn with_forward_slashes(spec: &[u8]) -> Vec<u8> {
  let mut spec = spec.to_vec();
  if cfg!(windows) {
    for byte in spec.iter_mut().filter(|x| **x == b'\\') {
      *byte = b'/';
    }
  }
  spec
}

#[cfg(test)]
mod tests {
  use super::for_options;

  /// libgit2 reads past the end of an empty pattern, which no caller can see.
  #[test]
  fn never_returns_an_empty_pattern() {
    for specs in [
      vec![""],
      vec!["", "a"],
      vec!["", "#a"],
      vec!["./"],
      vec!["/", ""],
      vec!["!", "!/"],
    ] {
      for disable_match in [None, Some(true)] {
        let (patterns, _) = for_options(&specs, disable_match);
        assert!(!patterns.is_empty(), "{specs:?}");
        assert!(patterns.iter().all(|x| !x.is_empty()), "{specs:?} {patterns:?}");
      }
    }
  }
}
