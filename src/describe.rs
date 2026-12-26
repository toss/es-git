use crate::handle::Shared;
use crate::object::GitObject;
use crate::repository::Repository;
use crate::util::reject_nul;
use napi_derive::napi;
use std::panic::{catch_unwind, AssertUnwindSafe};

#[napi]
/// The result of a `describe` operation on either an `Describe` or a
/// `Repository`.
pub struct Describe {
  pub(crate) inner: Shared<git2::Describe<'static>>,
}

#[napi(object)]
pub struct DescribeFormatOptions {
  /// Sets the size of the abbreviated commit id to use.
  ///
  /// The value is the lower bound for the length of the abbreviated string,
  /// and the default is 7.
  pub abbreviated_size: Option<u32>,
  /// Sets whether or not the long format is used even when a shorter name
  /// could be used.
  pub always_use_long_format: Option<bool>,
  /// If the workdir is dirty and this is set, this string will be appended to
  /// the description string.
  pub dirty_suffix: Option<String>,
}

impl TryFrom<DescribeFormatOptions> for git2::DescribeFormatOptions {
  type Error = crate::Error;

  fn try_from(value: DescribeFormatOptions) -> crate::Result<Self> {
    let mut opts = git2::DescribeFormatOptions::new();
    if let Some(size) = value.abbreviated_size {
      opts.abbreviated_size(size);
    }
    if let Some(long) = value.always_use_long_format {
      opts.always_use_long_format(long);
    }
    if let Some(suffix) = value.dirty_suffix {
      opts.dirty_suffix(&reject_nul("dirtySuffix", suffix)?);
    }
    Ok(opts)
  }
}

#[napi]
impl Describe {
  #[napi(catch_unwind)]
  /// Prints this describe result, returning the result as a string.
  ///
  /// @category Describe/Methods
  /// @signature
  /// ```ts
  /// class Describe {
  ///   format(options?: DescribeFormatOptions | null | undefined): string;
  /// }
  /// ```
  ///
  /// @param {DescribeFormatOptions} [options] - Options for formatting describe.
  /// @returns Formatted string for this describe.
  /// @throws Throws error if the name of the described tag or branch is not valid utf8.
  pub fn format(&self, options: Option<DescribeFormatOptions>) -> crate::Result<String> {
    let opts = options.map(git2::DescribeFormatOptions::try_from).transpose()?;
    let inner = self.inner.get()?;
    // `git2::Describe::format` panics on a name that is not valid utf8.
    let formatted = catch_unwind(AssertUnwindSafe(|| inner.format(opts.as_ref())))
      .map_err(|_| napi::Error::from_reason("the described name is not valid utf8"))?;
    Ok(formatted?)
  }
}

#[napi(object)]
pub struct DescribeOptions {
  pub max_candidates_tags: Option<u32>,
  /// Sets the reference lookup strategy
  ///
  /// This behaves like the `--tags` option to git-describe.
  pub describe_tags: Option<bool>,
  /// Sets the reference lookup strategy
  ///
  /// This behaves like the `--all` option to git-describe.
  pub describe_all: Option<bool>,
  /// Indicates when calculating the distance from the matching tag or
  /// reference whether to only walk down the first-parent ancestry.
  pub only_follow_first_parent: Option<bool>,
  /// If no matching tag or reference is found whether a describe option would
  /// normally fail. This option indicates, however, that it will instead fall
  /// back to showing the full id of the commit.
  pub show_commit_oid_as_fallback: Option<bool>,
  pub pattern: Option<String>,
}

impl TryFrom<DescribeOptions> for git2::DescribeOptions {
  type Error = crate::Error;

  fn try_from(value: DescribeOptions) -> crate::Result<Self> {
    let mut opts = git2::DescribeOptions::new();
    if let Some(max) = value.max_candidates_tags {
      opts.max_candidates_tags(max);
    }
    if let Some(true) = value.describe_tags {
      opts.describe_tags();
    }
    if let Some(true) = value.describe_all {
      opts.describe_all();
    }
    if let Some(follow) = value.only_follow_first_parent {
      opts.only_follow_first_parent(follow);
    }
    if let Some(show) = value.show_commit_oid_as_fallback {
      opts.show_commit_oid_as_fallback(show);
    }
    if let Some(pattern) = value.pattern {
      opts.pattern(&reject_nul("pattern", pattern)?);
    }
    Ok(opts)
  }
}

#[napi]
impl Repository {
  #[napi(catch_unwind)]
  /// Describes a commit
  ///
  /// Performs a describe operation on the current commit and the worktree.
  /// After performing a describe on `HEAD`, a status is run and description is
  /// considered to be dirty if there are.
  ///
  /// @category Repository/Methods
  /// @signature
  /// ```ts
  /// class Repository {
  ///   describe(options?: DescribeOptions | null | undefined): Describe;
  /// }
  /// ```
  ///
  /// @param {DescribeOptions} [options] - Options for describe operation.
  /// @returns Instance of describe.
  pub fn describe(&self, options: Option<DescribeOptions>) -> crate::Result<Describe> {
    let opts = options
      .map(git2::DescribeOptions::try_from)
      .transpose()?
      .unwrap_or_default();
    let inner = self.inner.derive(|repo| repo.describe(&opts))?;
    Ok(Describe { inner })
  }
}

#[napi]
impl GitObject {
  #[napi(catch_unwind)]
  /// Describes a commit
  ///
  /// Performs a describe operation on this commitish object.
  ///
  /// @category GitObject/Methods
  /// @signature
  /// ```ts
  /// class GitObject {
  ///   describe(options?: DescribeOptions | null | undefined): Describe;
  /// }
  /// ```
  ///
  /// @param {DescribeOptions} [options] - Options for describe operation.
  /// @returns Instance of describe.
  pub fn describe(&self, options: Option<DescribeOptions>) -> crate::Result<Describe> {
    let opts = options
      .map(git2::DescribeOptions::try_from)
      .transpose()?
      .unwrap_or_default();
    // libgit2 frees an uninitialized pointer if the object does not lead to a commit.
    self.inner.get()?.peel_to_commit()?;
    let inner = self.inner.derive(|obj| obj.describe(&opts))?;
    Ok(Describe { inner })
  }
}
