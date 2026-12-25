use crate::object::GitObject;
use crate::repository::Repository;
use crate::signature::{configured_signature, to_git_signature, Signature, SignaturePayload};
use crate::tree::{Tree, TreeInner};
use crate::util::share_owner;
use chrono::{DateTime, Utc};
use napi::bindgen_prelude::*;
use napi_derive::napi;
use std::ops::Deref;

#[napi(object)]
pub struct CommitOptions {
  /// Full name of the reference to move to the new commit, such as `HEAD` or
  /// `refs/heads/main`. `HEAD` moves the current branch. The reference is created
  /// if it does not exist; if it does, `parents[0]` must be its current commit.
  ///
  /// If omitted, no reference moves: the commit is written, but no branch contains
  /// it, and `git gc` can eventually delete it.
  pub update_ref: Option<String>,
  /// Author identity (name, email and time).
  ///
  /// If not provided, the default signature of the repository will be used.
  /// If there is no default signature set for the repository, an error will occur.
  pub author: Option<SignaturePayload>,
  /// Committer identity (name, email and time).
  ///
  /// If not provided, the default signature of the repository will be used.
  /// If there is no default signature set for the repository, an error will occur.
  pub committer: Option<SignaturePayload>,
  /// Parent commit IDs, first parent first. IDs can be abbreviated; branch names
  /// are not accepted.
  ///
  /// If omitted, the commit has no parents (a root commit). The current `HEAD` is
  /// never used as a default.
  pub parents: Option<Vec<String>>,
  /// ASCII-armored signature over the exact UTF-8 commit content. It is not verified.
  ///
  /// Use `commitCreateBuffer` to obtain the content and pass the same author and
  /// committer identities with a fixed `timestamp` to both calls.
  /// A single trailing newline is removed from the signature before storing it.
  pub signature: Option<String>,
  /// Header field name for the signature. Must not be empty or contain whitespace or NUL bytes.
  ///
  /// If not provided, the default signature field (gpgsig) will be used.
  pub signature_field: Option<String>,
}

#[napi(object)]
pub struct CommitCreateBufferOptions {
  /// Author identity (name, email and time).
  ///
  /// If not provided, the default signature of the repository will be used.
  /// If there is no default signature set for the repository, an error will occur.
  pub author: Option<SignaturePayload>,
  /// Committer identity (name, email and time).
  ///
  /// If not provided, the default signature of the repository will be used.
  /// If there is no default signature set for the repository, an error will occur.
  pub committer: Option<SignaturePayload>,
  /// Parent commit IDs. The first parent is the commit this one follows; omit for a root commit.
  pub parents: Option<Vec<String>>,
}

#[napi(object)]
#[derive(Default)]
pub struct AmendOptions {
  /// Name of the reference to move to the new commit, such as `HEAD` for the current
  /// branch. It must already exist, and the commit being amended must be its tip.
  ///
  /// If omitted, no reference moves: the current branch keeps the old commit.
  pub update_ref: Option<String>,
  /// Signature for author.
  pub author: Option<SignaturePayload>,
  /// Signature for committer.
  pub committer: Option<SignaturePayload>,
  /// Full message for this commit
  pub message: Option<String>,
  /// The encoding for the message in the commit, represented with a standard encoding name.
  /// E.g. "UTF-8".
  /// If NULL, no encoding header is written and UTF-8 is assumed.
  pub message_encoding: Option<String>,
}

#[napi]
/// A class to represent a git commit.
pub struct Commit {
  pub(crate) inner: SharedReference<Repository, git2::Commit<'static>>,
}

#[napi]
impl Commit {
  #[napi(catch_unwind)]
  /// Get the id (SHA1) of a repository commit
  ///
  /// @category Commit/Methods
  ///
  /// @signature
  /// ```ts
  /// class Commit {
  ///   id(): string;
  /// }
  /// ```
  ///
  /// @returns ID(SHA1) of a repository commit.
  pub fn id(&self) -> String {
    self.inner.id().to_string()
  }

  #[napi(catch_unwind)]
  /// Get the author of this commit.
  ///
  /// @category Commit/Methods
  ///
  /// @signature
  /// ```ts
  /// class Commit {
  ///   author(): Signature;
  /// }
  /// ```
  ///
  /// @returns Author signature of this commit.
  pub fn author(&self) -> crate::Result<Signature> {
    let signature = Signature::try_from(self.inner.author())?;
    Ok(signature)
  }

  #[napi(catch_unwind)]
  /// Get the committer of this commit.
  ///
  /// @category Commit/Methods
  ///
  /// @signature
  /// ```ts
  /// class Commit {
  ///   committer(): Signature;
  /// }
  /// ```
  ///
  /// @returns Committer signature of this commit.
  pub fn committer(&self) -> crate::Result<Signature> {
    let signature = Signature::try_from(self.inner.committer())?;
    Ok(signature)
  }

  #[napi(catch_unwind)]
  /// Get the full message of a commit.
  ///
  /// The returned message will be slightly prettified by removing any
  /// potential leading newlines.
  ///
  /// Throws error if the message is not valid utf-8.
  ///
  /// @category Commit/Methods
  ///
  /// @signature
  /// ```ts
  /// class Commit {
  ///   message(): string;
  /// }
  /// ```
  ///
  /// @returns Full message of this commit.
  /// @throws If the message is not valid utf-8.
  pub fn message(&self) -> crate::Result<String> {
    let message = std::str::from_utf8(self.inner.message_raw_bytes())?.to_string();
    Ok(message)
  }

  #[napi(catch_unwind)]
  /// Get the short "summary" of the git commit message.
  ///
  /// The returned message is the summary of the commit, comprising the first
  /// paragraph of the message with whitespace trimmed and squashed.
  ///
  /// Throws error if the summary is not valid utf-8.
  ///
  /// @category Commit/Methods
  ///
  /// @signature
  /// ```ts
  /// class Commit {
  ///   summary(): string | null;
  /// }
  /// ```
  ///
  /// @returns Short summary of this commit message.
  /// @throws If the summary is not valid utf-8.
  pub fn summary(&self) -> crate::Result<Option<String>> {
    let summary = match self.inner.summary_bytes() {
      Some(bytes) => Some(std::str::from_utf8(bytes)?.to_string()),
      None => None,
    };
    Ok(summary)
  }

  #[napi(catch_unwind)]
  /// Get the long "body" of the git commit message.
  ///
  /// The returned message is the body of the commit, comprising everything
  /// but the first paragraph of the message. Leading and trailing whitespaces
  /// are trimmed.
  ///
  /// Throws error if the summary is not valid utf-8.
  ///
  /// @category Commit/Methods
  ///
  /// @signature
  /// ```ts
  /// class Commit {
  ///   body(): string | null;
  /// }
  /// ```
  ///
  /// @returns Long body of this commit message.
  /// @throws If the body is not valid utf-8.
  pub fn body(&self) -> crate::Result<Option<String>> {
    let body = match self.inner.body_bytes() {
      Some(bytes) => Some(std::str::from_utf8(bytes)?.to_string()),
      None => None,
    };
    Ok(body)
  }

  #[napi(catch_unwind)]
  /// Get the commit time (i.e. committer time) of a commit.
  ///
  /// @category Commit/Methods
  ///
  /// @signature
  /// ```ts
  /// class Commit {
  ///   time(): Date;
  /// }
  /// ```
  ///
  /// @returns Commit time of a commit.
  pub fn time(&self) -> crate::Result<DateTime<Utc>> {
    let time = DateTime::from_timestamp(self.inner.time().seconds(), 0).ok_or(crate::Error::InvalidTime)?;
    Ok(time)
  }

  #[napi(catch_unwind)]
  /// Get the id of the tree pointed to by this commit.
  ///
  /// No attempts are made to fetch an object from the ODB.
  ///
  /// @category Commit/Methods
  ///
  /// @signature
  /// ```ts
  /// class Commit {
  ///   treeId(): string;
  /// }
  /// ```
  ///
  /// @returns Get the id of the tree pointed to by a commit.
  pub fn tree_id(&self) -> String {
    self.inner.tree_id().to_string()
  }

  #[napi(catch_unwind)]
  /// Get the tree pointed to by a commit.
  ///
  /// @category Commit/Methods
  ///
  /// @signature
  /// ```ts
  /// class Commit {
  ///   tree(): Tree;
  /// }
  /// ```
  ///
  /// @returns Tree pointed to by a commit.
  pub fn tree(&self, this: Reference<Commit>, env: Env) -> crate::Result<Tree> {
    let tree = this.share_with(env, |commit| {
      commit.inner.tree().map_err(crate::Error::from).map_err(|e| e.into())
    })?;
    Ok(Tree {
      inner: TreeInner::Commit(tree),
    })
  }

  #[napi(catch_unwind)]
  /// Casts this Commit to be usable as an `GitObject`.
  ///
  /// @category Commit/Methods
  ///
  /// @signature
  /// ```ts
  /// class Commit {
  ///   asObject(): GitObject;
  /// }
  /// ```
  ///
  /// @returns `GitObject` that casted from this commit.
  pub fn as_object(&self, env: Env) -> crate::Result<GitObject> {
    let obj = self.inner.as_object().clone();
    Ok(GitObject {
      inner: share_owner(&self.inner, env, obj)?,
    })
  }

  #[napi(catch_unwind)]
  /// Amend this existing commit with all non-nullable values
  ///
  /// This creates a new commit that is exactly the same as the old commit,
  /// except that any non-nullable values will be updated. The new commit has
  /// the same parents as the old commit.
  ///
  /// @category Commit/Methods
  ///
  /// @signature
  /// ```ts
  /// class Commit {
  ///   amend(options?: AmendOptions, tree?: Tree): string;
  /// }
  /// ```
  ///
  /// @param {AmendOptions} [options] - Options for amending commit.
  /// @param {Tree} [tree] - Tree to use for amending commit.
  /// @returns ID(SHA1) of amended commit.
  pub fn amend(&self, options: Option<AmendOptions>, tree: Option<&Tree>) -> crate::Result<String> {
    let opts = options.unwrap_or_default();
    let update_ref = opts.update_ref;
    let author = to_git_signature(opts.author)?;
    let committer = to_git_signature(opts.committer)?;
    let message = opts.message;
    let message_encoding = opts.message_encoding;

    let oid = self.inner.amend(
      update_ref.as_deref(),
      author.as_ref(),
      committer.as_ref(),
      message_encoding.as_deref(),
      message.as_deref(),
      tree.map(|x| x.inner.deref()),
    )?;
    Ok(oid.to_string())
  }
}

#[napi]
impl Repository {
  #[napi(catch_unwind)]
  /// Lookup a reference to one of the commits in a repository.
  ///
  /// Returns `null` if the commit does not exist.
  ///
  /// @category Repository/Methods
  ///
  /// @signature
  /// ```ts
  /// class Repository {
  ///   findCommit(oid: string): Commit | null;
  /// }
  /// ```
  /// @param {string} oid - Commit ID(SHA1) to lookup.
  /// @returns Commit instance found by oid. Returns `null` if the commit does not exist.
  pub fn find_commit(&self, this: Reference<Repository>, env: Env, oid: String) -> Option<Commit> {
    self.get_commit(this, env, oid).ok()
  }

  #[napi(catch_unwind)]
  /// Lookup a reference to one of the commits in a repository.
  ///
  /// @category Repository/Methods
  ///
  /// @signature
  /// ```ts
  /// class Repository {
  ///   getCommit(oid: string): Commit;
  /// }
  /// ```
  ///
  /// @param {string} oid - Commit ID(SHA1) to lookup.
  /// @returns Commit instance found by oid.
  /// @throws Throws error if the commit does not exist.
  pub fn get_commit(&self, this: Reference<Repository>, env: Env, oid: String) -> crate::Result<Commit> {
    let commit = this.share_with(env, |repo| {
      repo
        .inner
        .find_commit_by_prefix(&oid)
        .map_err(crate::Error::from)
        .map_err(|e| e.into())
    })?;
    Ok(Commit { inner: commit })
  }

  #[napi(catch_unwind)]
  /// Create the raw content of a commit object for external signing.
  ///
  /// This creates unsigned commit content without writing it to the object database.
  /// Sign the exact UTF-8 bytes of the returned string, then use `commit` with
  /// `signature` and `updateRef` to write the signed commit and move a reference.
  /// Use `commitSigned` to write only the object without updating any reference.
  /// Changing the content, including whitespace or line endings, invalidates the signature.
  ///
  /// When using `commit`, pass the same tree, message, parents, author and committer
  /// with a fixed `timestamp` to both calls. Otherwise timestamps can differ when
  /// `commit` rebuilds the content. Neither method verifies the signature.
  ///
  /// @category Repository/Methods
  ///
  /// @signature
  /// ```ts
  /// class Repository {
  ///   commitCreateBuffer(
  ///     tree: Tree,
  ///     message: string,
  ///     options?: CommitCreateBufferOptions | null | undefined,
  ///   ): string;
  /// }
  /// ```
  ///
  /// @param {Tree} tree - Tree object to create commit content from.
  /// @param {string} message - Commit message.
  /// @param {CommitCreateBufferOptions} [options] - Options for creating commit content.
  /// @returns Commit content to sign externally.
  /// @throws If an author or committer identity is invalid, no default signature is
  /// configured, or a parent commit does not exist.
  ///
  /// @example
  /// ```ts
  /// import { execFileSync } from 'node:child_process';
  ///
  /// // Requires GPG with a signing key configured.
  /// const identity = {
  ///   name: 'Seokju Na',
  ///   email: 'seokju.me@toss.im',
  ///   timestamp: Math.floor(Date.now() / 1000),
  ///   offset: 0,
  /// };
  /// const options = { author: identity, committer: identity, parents: [repo.head().target()!] };
  /// const content = repo.commitCreateBuffer(tree, 'signed commit', options);
  /// const signature = execFileSync('gpg', ['--detach-sign', '--armor'], {
  ///   input: Buffer.from(content, 'utf8'),
  /// }).toString('utf8');
  /// const oid = repo.commit(tree, 'signed commit', { ...options, signature, updateRef: 'HEAD' });
  /// ```
  pub fn commit_create_buffer(
    &self,
    tree: &Tree,
    message: String,
    options: Option<CommitCreateBufferOptions>,
  ) -> crate::Result<String> {
    let (author, committer, parents) = match options {
      Some(opts) => (opts.author, opts.committer, opts.parents),
      None => (None, None, None),
    };
    let author = self.resolve_signature(author)?;
    let committer = self.resolve_signature(committer)?;
    let parents = self.resolve_parents(parents)?;
    self.create_commit_content(tree, &message, &author, &committer, &parents)
  }

  #[napi(catch_unwind)]
  /// Create a signed commit from externally signed commit content.
  ///
  /// This writes the signed commit to the object database but does not update
  /// `HEAD` or any other reference. Use `commit` with `signature` and `updateRef`
  /// to also move a reference. If `signatureField` is omitted, Git's default
  /// `gpgsig` field is used. The signature itself is not verified.
  /// A single trailing newline is removed from the signature before storing it.
  ///
  /// @category Repository/Methods
  ///
  /// @signature
  /// ```ts
  /// class Repository {
  ///   commitSigned(commitContent: string, signature: string, signatureField?: string | null | undefined): string;
  /// }
  /// ```
  ///
  /// @param {string} commitContent - Commit content returned by `commitCreateBuffer`.
  /// @param {string} signature - ASCII-armored signature over `commitContent`, such as the output of `gpg --detach-sign --armor` or `ssh-keygen -Y sign -n git`.
  /// @param {string} [signatureField] - Header field name. Defaults to `gpgsig`; must not be empty or contain whitespace or NUL bytes.
  /// @returns ID(SHA1) of created commit.
  /// @throws If the commit content cannot be parsed, its tree or a parent does not exist,
  /// an argument contains a NUL byte, or the signature field is empty or contains whitespace.
  ///
  /// @example
  /// ```ts
  /// import { execFileSync } from 'node:child_process';
  ///
  /// // Requires GPG with a signing key configured.
  /// const content = repo.commitCreateBuffer(tree, 'signed commit', {
  ///   parents: [repo.head().target()!],
  /// });
  /// const signature = execFileSync('gpg', ['--detach-sign', '--armor'], {
  ///   input: Buffer.from(content, 'utf8'),
  /// }).toString('utf8');
  /// const oid = repo.commitSigned(content, signature); // HEAD is unchanged.
  /// ```
  pub fn commit_signed(
    &self,
    commit_content: String,
    signature: String,
    signature_field: Option<String>,
  ) -> crate::Result<String> {
    let oid = self.write_signed_commit(&commit_content, &signature, signature_field.as_deref())?;
    Ok(oid.to_string())
  }

  #[napi(catch_unwind)]
  /// Create new commit in the repository.
  ///
  /// If the `updateRef` is not `null`, name of the reference that will be
  /// updated to point to this commit. If the reference is not direct, it will
  /// be resolved to a direct reference. Use "HEAD" to update the HEAD of the
  /// current branch and make it point to this commit. If the reference
  /// doesn't exist yet, it will be created. If it does exist, the first
  /// parent must be the tip of this branch.
  ///
  /// For external signing, obtain the content with `commitCreateBuffer` and pass
  /// the same tree, message, parents, author and committer with a fixed `timestamp`
  /// to both calls. This method rebuilds the content and does not verify that
  /// `signature` matches it. Different timestamps or content invalidate the signature.
  ///
  /// @category Repository/Methods
  ///
  /// @signature
  /// ```ts
  /// class Repository {
  ///   commit(tree: Tree, message: string, options?: CommitOptions | null | undefined): string;
  /// }
  /// ```
  ///
  /// @param {Tree} tree - Tree of the commit.
  /// @param {string} message - Full commit message.
  /// @param {CommitOptions} [options] - Options for creating the commit.
  /// @returns ID(SHA1) of created commit.
  /// @throws If an explicit author or committer identity is invalid (for example an empty
  /// name or email, or one containing `<`, `>` or a NUL byte), an omitted identity has no
  /// configured repository default, a parent commit does not exist, or `updateRef` cannot
  /// be updated. For signed commits, also throws if `signatureField` is empty or contains
  /// whitespace or NUL bytes. Invalid explicit identities never fall back to the repository default.
  pub fn commit(&self, tree: &Tree, message: String, options: Option<CommitOptions>) -> crate::Result<String> {
    let (update_ref, author, committer, parents, signature, signature_field) = match options {
      Some(opts) => (
        opts.update_ref,
        opts.author,
        opts.committer,
        opts.parents,
        opts.signature,
        opts.signature_field,
      ),
      None => (None, None, None, None, None, None),
    };
    let author = self.resolve_signature(author)?;
    let committer = self.resolve_signature(committer)?;
    let parents = self.resolve_parents(parents)?;

    let oid = if let Some(signature_str) = signature {
      // `commit_signed()` only writes the commit object, unlike `commit()` which
      // also validates parents against the ref tip and moves the ref inside
      // libgit2. Mirror that behavior here so both paths behave the same.
      let update_target = update_ref
        .as_deref()
        .map(|name| self.resolve_commit_update_ref(name))
        .transpose()?;

      if let Some(CommitUpdateRef::Resolved(reference)) = &update_target {
        // Validate before writing the object so a failure leaves no orphaned
        // commit in the odb, matching libgit2's ordering.
        let first_parent = parents.first().map(|parent| parent.id());
        if reference.target() != first_parent {
          return Err(
            git2::Error::new(
              git2::ErrorCode::Modified,
              git2::ErrorClass::Object,
              "failed to create commit: current tip is not the first parent",
            )
            .into(),
          );
        }
      }

      let commit_content = self.create_commit_content(tree, &message, &author, &committer, &parents)?;
      let oid = self.write_signed_commit(&commit_content, &signature_str, signature_field.as_deref())?;

      if let Some(update_target) = update_target {
        self.update_ref_for_commit(update_target, oid)?;
      }

      oid
    } else {
      self.inner.commit(
        update_ref.as_deref(),
        &author,
        &committer,
        &message,
        &tree.inner,
        &parents.iter().collect::<Vec<_>>(),
      )?
    };

    Ok(oid.to_string())
  }
}

/// Resolution of an `updateRef` name for commit creation, mirroring how libgit2
/// treats the ref on its unsigned commit path (`git_commit__create_internal`).
enum CommitUpdateRef<'repo> {
  /// The name resolved to an existing direct reference.
  Resolved(git2::Reference<'repo>),
  /// The name (or the branch its symbolic ref points to) does not exist yet;
  /// a reference with this name should be created.
  Create(String),
}

impl Repository {
  pub(crate) fn resolve_signature(&self, payload: Option<SignaturePayload>) -> crate::Result<git2::Signature<'static>> {
    match payload {
      Some(payload) => git2::Signature::try_from(payload),
      None => configured_signature(&self.inner).map_err(|_| crate::Error::SignatureNotFound),
    }
  }

  fn resolve_parents(&self, parents: Option<Vec<String>>) -> crate::Result<Vec<git2::Commit<'_>>> {
    parents
      .unwrap_or_default()
      .iter()
      .map(|oid| self.inner.find_commit_by_prefix(oid).map_err(crate::Error::from))
      .collect()
  }

  fn create_commit_content(
    &self,
    tree: &Tree,
    message: &str,
    author: &git2::Signature<'_>,
    committer: &git2::Signature<'_>,
    parents: &[git2::Commit<'_>],
  ) -> crate::Result<String> {
    let content = self.inner.commit_create_buffer(
      author,
      committer,
      message,
      &tree.inner,
      &parents.iter().collect::<Vec<_>>(),
    )?;
    Ok(std::str::from_utf8(&content)?.to_string())
  }

  fn write_signed_commit(
    &self,
    content: &str,
    signature: &str,
    signature_field: Option<&str>,
  ) -> crate::Result<git2::Oid> {
    if let Some(field) = signature_field {
      if field.is_empty() || field.chars().any(|c| c.is_whitespace() || c == '\0') {
        return Err(
          napi::Error::new(
            napi::Status::InvalidArg,
            "signature field must not be empty or contain whitespace or NUL bytes",
          )
          .into(),
        );
      }
    }
    let signature = signature.strip_suffix('\n').unwrap_or(signature);
    Ok(self.inner.commit_signed(content, signature, signature_field)?)
  }

  /// Mirrors `git_reference_lookup_resolved` as used by libgit2 when creating
  /// a commit: a missing ref or a symbolic ref to an unborn branch (e.g. HEAD
  /// in a fresh repository) is not an error, anything else propagates.
  fn resolve_commit_update_ref(&self, name: &str) -> crate::Result<CommitUpdateRef<'_>> {
    match self.inner.find_reference(name) {
      Ok(reference) => match reference.resolve() {
        Ok(resolved) => Ok(CommitUpdateRef::Resolved(resolved)),
        Err(e) if e.code() == git2::ErrorCode::NotFound => {
          let target = reference.symbolic_target().unwrap_or(name).to_string();
          Ok(CommitUpdateRef::Create(target))
        }
        Err(e) => Err(e.into()),
      },
      Err(e) if e.code() == git2::ErrorCode::NotFound => Ok(CommitUpdateRef::Create(name.to_string())),
      Err(e) => Err(e.into()),
    }
  }

  /// Points the resolved ref at the new commit, mirroring
  /// `git_reference__update_for_commit`: same reflog message format, and
  /// updating an existing ref asserts its target has not moved since it was
  /// resolved. The reflog identity falls back to the repository default since
  /// git2 does not accept a signature on reference updates.
  fn update_ref_for_commit(&self, target: CommitUpdateRef<'_>, oid: git2::Oid) -> crate::Result<()> {
    let commit = self.inner.find_commit(oid)?;
    let commit_type = match commit.parent_count() {
      0 => " (initial)",
      1 => "",
      _ => " (merge)",
    };
    let reflog_message = format!("commit{}: {}", commit_type, commit.summary().unwrap_or_default());
    match target {
      CommitUpdateRef::Resolved(mut reference) => {
        reference.set_target(oid, &reflog_message)?;
      }
      CommitUpdateRef::Create(name) => {
        // Create-only (no force), like libgit2's `git_reference__update_terminal`:
        // if the ref appeared in the meantime this errors instead of clobbering it.
        self.inner.reference(&name, oid, false, &reflog_message)?;
      }
    }
    Ok(())
  }
}
