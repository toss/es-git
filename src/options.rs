use crate::remote::{DefaultBranchOptions, FetchRemoteOptions, PruneOptions, PushOptions};
use crate::repository::{
  DiscoverRepositoryOptions, RepositoryCloneOptions, RepositoryInitOptions, RepositoryOpenOptions,
};
use crate::submodule::{
  SubmoduleInitOptions, SubmoduleReloadOptions, SubmoduleRepoInitOptions, SubmoduleUpdateOptions,
};
use napi::bindgen_prelude::{FromNapiValue, JsObjectValue, Object, Unknown};
use napi::{sys, Error, JsValue, Result, Status, ValueType};

/// The options that one object takes. All the levels below an outermost object form one table: a name of another level
/// would be ignored where it is, so it is refused.
pub struct Level {
  names: &'static [&'static str],
  nested: &'static [(&'static str, &'static Level)],
}

impl Level {
  const EMPTY: Level = Level {
    names: &[],
    nested: &[],
  };

  fn has(&self, name: &str) -> bool {
    self.names.contains(&name) || self.nested.iter().any(|(option, _)| *option == name)
  }

  /// Calls `f` with each option of this level and the levels below, and the options that lead to it.
  fn try_for_each(
    &self,
    parents: &mut Vec<&'static str>,
    f: &mut impl FnMut(&[&'static str], &'static str) -> Result<()>,
  ) -> Result<()> {
    for name in self.names {
      f(parents, name)?;
    }
    for (option, level) in self.nested {
      f(parents, option)?;
      parents.push(option);
      level.try_for_each(parents, f)?;
      parents.pop();
    }
    Ok(())
  }
}

/// Leaves out `auto` and `url`: they are common names in objects of a caller that also hold options of es-git.
const PROXY: Level = Level {
  names: &[],
  nested: &[],
};

const CALLBACKS: Level = Level {
  names: &[
    "transferProgress",
    "sidebandProgress",
    "updateTips",
    "certificateCheck",
    "pushUpdateReference",
    "pushTransferProgress",
    "packProgress",
    "pushNegotiation",
  ],
  nested: &[],
};

const FETCH: Level = Level {
  names: &[
    "credential",
    "prune",
    "depth",
    "unshallow",
    "downloadTags",
    "followRedirects",
    "customHeaders",
  ],
  nested: &[("callbacks", &CALLBACKS), ("proxy", &PROXY)],
};

const CHECKOUT: Level = Level {
  names: &[
    "dryRun",
    "force",
    "safe",
    "recreateMissing",
    "allowConflicts",
    "removeUntracked",
    "removeIgnored",
    "updateOnly",
    "updateIndex",
    "refresh",
    "skipUnmerged",
    "useOurs",
    "useTheirs",
    "overwriteIgnored",
    "conflictStyleMerge",
    "conflictStyleDiff3",
    "disablePathspecMatch",
    "disableFilters",
    "dirPerm",
    "filePerm",
    "path",
    "targetDir",
    "ancestorLabel",
    "ourLabel",
    "theirLabel",
  ],
  nested: &[],
};

const MERGE: Level = Level {
  names: &[
    "findRenames",
    "failOnConflict",
    "skipReuc",
    "noRecursive",
    "renameThreshold",
    "targetLimit",
    "recursionLimit",
    "fileFavor",
    "standardStyle",
    "diff3Style",
    "simplifyAlnum",
    "ignoreWhitespace",
    "ignoreWhitespaceChange",
    "ignoreWhitespaceEol",
    "patience",
    "minimal",
  ],
  nested: &[],
};

/// An options object that an async function takes before its `AbortSignal`.
pub trait AsyncOptions: FromNapiValue {
  const LEVEL: Level = Level::EMPTY;
}

impl AsyncOptions for RepositoryInitOptions {}
impl AsyncOptions for RepositoryOpenOptions {}
impl AsyncOptions for DiscoverRepositoryOptions {}
impl AsyncOptions for RepositoryCloneOptions {
  const LEVEL: Level = Level {
    names: &["bare", "branch", "recursive", "sparseCheckout"],
    nested: &[("fetch", &FETCH)],
  };
}
impl AsyncOptions for crate::pull::PullOptions {
  const LEVEL: Level = Level {
    names: &["remote", "branch", "strategy", "committer"],
    nested: &[("fetch", &FETCH), ("mergeOptions", &MERGE)],
  };
}
impl AsyncOptions for FetchRemoteOptions {
  const LEVEL: Level = Level {
    names: &["reflogMsg"],
    nested: &[("fetch", &FETCH)],
  };
}
impl AsyncOptions for PushOptions {
  const LEVEL: Level = Level {
    names: &[
      "credential",
      "pbParallelism",
      "followRedirects",
      "customHeaders",
      "remoteOptions",
      "allowRejected",
    ],
    nested: &[("callbacks", &CALLBACKS), ("proxy", &PROXY)],
  };
}
impl AsyncOptions for DefaultBranchOptions {
  const LEVEL: Level = Level {
    names: &["credential"],
    nested: &[("callbacks", &CALLBACKS), ("proxy", &PROXY)],
  };
}
impl AsyncOptions for PruneOptions {}
impl AsyncOptions for SubmoduleInitOptions {}
impl AsyncOptions for SubmoduleRepoInitOptions {}
impl AsyncOptions for SubmoduleReloadOptions {}
impl AsyncOptions for SubmoduleUpdateOptions {
  /// For `clone()`, which ignores `allowFetch` and `init`, so no message may recommend them.
  const LEVEL: Level = Level {
    names: &[],
    nested: &[("fetch", &FETCH), ("checkout", &CHECKOUT)],
  };
}

/// Options of a function that took a boolean in their place before 1.0.
pub trait ReplacesBoolean: AsyncOptions {
  /// The option that has the meaning of the boolean.
  const OPTION: &'static str;
  /// The table for that function, if another function takes the same type but ignores some of the options.
  const FORMER_BOOLEAN_LEVEL: Level = Self::LEVEL;
}

impl ReplacesBoolean for SubmoduleInitOptions {
  const OPTION: &'static str = "overwrite";
}
impl ReplacesBoolean for SubmoduleRepoInitOptions {
  const OPTION: &'static str = "useGitlink";
}
impl ReplacesBoolean for SubmoduleReloadOptions {
  const OPTION: &'static str = "force";
}
impl ReplacesBoolean for SubmoduleUpdateOptions {
  const OPTION: &'static str = "init";
  const FORMER_BOOLEAN_LEVEL: Level = Level {
    names: &["allowFetch", "init"],
    nested: Self::LEVEL.nested,
  };
}

/// The options argument of an async function. Every option is optional, so a value that belongs elsewhere would be
/// ignored without an error; this refuses it. `transforms/dts.mjs` declares it as `T`.
pub struct OptionsArg<T>(pub T);

impl<T: AsyncOptions> FromNapiValue for OptionsArg<T> {
  unsafe fn from_napi_value(raw_env: sys::napi_env, value: sys::napi_value) -> Result<Self> {
    unsafe { read_options(raw_env, value, &T::LEVEL) }.map(Self)
  }
}

/// An [`OptionsArg`] in the place of a former boolean. `transforms/dts.mjs` declares it as `T`.
pub struct FormerBooleanArg<T>(pub T);

impl<T: ReplacesBoolean> FromNapiValue for FormerBooleanArg<T> {
  unsafe fn from_napi_value(raw_env: sys::napi_env, value: sys::napi_value) -> Result<Self> {
    if unsafe { Unknown::from_napi_value(raw_env, value) }?.get_type()? == ValueType::Boolean {
      let passed = unsafe { bool::from_napi_value(raw_env, value) }?;
      return Err(invalid_arg(format!(
        "expected an options object; pass `{{ {}: {passed} }}` instead of `{passed}`",
        T::OPTION
      )));
    }
    unsafe { read_options(raw_env, value, &T::FORMER_BOOLEAN_LEVEL) }.map(Self)
  }
}

unsafe fn read_options<T: FromNapiValue>(raw_env: sys::napi_env, value: sys::napi_value, level: &Level) -> Result<T> {
  let options = unsafe { Unknown::from_napi_value(raw_env, value) }?;
  if is_abort_signal(&options)? {
    return Err(invalid_arg(
      "the options come before the signal; pass the AbortSignal as the next argument, after the options or `null`",
    ));
  }
  let Some(object) = as_object(&options)? else {
    return Err(invalid_arg(format!(
      "expected an options object, but received {}",
      options.get_type()?
    )));
  };
  refuse_misplaced(object, level, level, &mut Vec::new())?;
  unsafe { T::from_napi_value(raw_env, value) }
}

/// Holds the place of the options in a function that has none yet. Only `null` and `undefined` pass, as `None` of an
/// `Option`.
pub enum NoOptions {}

impl FromNapiValue for NoOptions {
  unsafe fn from_napi_value(raw_env: sys::napi_env, value: sys::napi_value) -> Result<Self> {
    let options = unsafe { Unknown::from_napi_value(raw_env, value) }?;
    if is_abort_signal(&options)? {
      return Err(invalid_arg(
        "pass the AbortSignal as the next argument, after `null` in the place of the options",
      ));
    }
    if let Some(object) = as_object(&options)? {
      refuse_signal(object, &[])?;
    }
    Err(invalid_arg(
      "this function has no options yet; pass `null` in their place",
    ))
  }
}

/// Refuses the signal behind the last argument, where `Submodule.update()` took it before 1.0. `transforms/dts.mjs`
/// leaves this argument out of the declaration.
pub struct FormerSignalArg;

impl FromNapiValue for FormerSignalArg {
  unsafe fn from_napi_value(raw_env: sys::napi_env, value: sys::napi_value) -> Result<Self> {
    if is_abort_signal(&unsafe { Unknown::from_napi_value(raw_env, value) }?)? {
      return Err(invalid_arg(
        "the AbortSignal is the second argument, after the options; pass `init` as one of the options",
      ));
    }
    Ok(Self)
  }
}

/// Whether `value` has what [`crate::abort`] uses of a signal. A class check would refuse polyfills and signals of
/// another realm.
pub(crate) fn is_abort_signal(value: &Unknown) -> Result<bool> {
  let Some(object) = as_object(value)? else {
    return Ok(false);
  };
  let has = |name: &str, kind: ValueType| -> Result<bool> {
    Ok(object.get_named_property::<Unknown>(name)?.get_type()? == kind)
  };
  Ok(
    has("aborted", ValueType::Boolean)?
      && has("addEventListener", ValueType::Function)?
      && has("removeEventListener", ValueType::Function)?,
  )
}

fn as_object<'env>(value: &Unknown<'env>) -> Result<Option<Object<'env>>> {
  if value.get_type()? != ValueType::Object {
    return Ok(None);
  }
  unsafe { Object::from_napi_value(value.value().env, value.raw()) }.map(Some)
}

/// Checks `options`, which `parents` lead to from the outermost object, and the objects in it.
fn refuse_misplaced(options: Object, root: &Level, level: &Level, parents: &mut Vec<&'static str>) -> Result<()> {
  refuse_signal(options, parents)?;
  root.try_for_each(&mut Vec::new(), &mut |place, name| {
    if level.has(name) || read_option(options, name)?.is_none() {
      return Ok(());
    }
    let owner = match place {
      [] => "the outermost object".to_string(),
      _ => format!("`{}`", place.join(".")),
    };
    let example = place.iter().rev().fold(format!("{{ {name} }}"), |inner, option| {
      format!("{{ {option}: {inner} }}")
    });
    Err(invalid_arg(format!(
      "`{name}` is an option of {owner}; pass it as `{example}`"
    )))
  })?;
  for (option, nested) in level.nested {
    let value = read_option(options, option)?;
    if let Some(inner) = value.as_ref().map(as_object).transpose()?.flatten() {
      parents.push(option);
      refuse_misplaced(inner, root, nested, parents)?;
      parents.pop();
    }
  }
  Ok(())
}

fn refuse_signal(options: Object, parents: &[&str]) -> Result<()> {
  if read_option(options, "signal")?.is_none() {
    return Ok(());
  }
  let name = [parents, &["signal"]].concat().join(".");
  Err(invalid_arg(format!(
    "`{name}` is not an option; pass the AbortSignal as the last argument"
  )))
}

fn read_option<'env>(options: Object<'env>, name: &str) -> Result<Option<Unknown<'env>>> {
  options.get_named_property(name)
}

pub(crate) fn invalid_arg(message: impl Into<String>) -> Error {
  Error::new(Status::InvalidArg, message.into())
}
