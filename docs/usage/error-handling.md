# Error Handling

## GitError

Every failure reported by libgit2 is thrown as a `GitError`, both from synchronous methods and from promises
returned by asynchronous ones (`openRepository()`, `cloneRepository()`, `Remote.fetch()`, `Remote.push()`,
submodule operations and so on).

`GitError` extends `Error`, so `message` and `stack` work as usual. Use `code` to decide what to do, and test for the
error with [`isGitError()`](../reference/Error.md#isGitError) or `instanceof GitError`.

```ts
import { GitError, isGitError, openRepository } from 'es-git';

const repo = await openRepository('/path/to/repo');

try {
  repo.head();
} catch (e) {
  if (isGitError(e) && e.code === 'UnbornBranch') {
    console.log('No commits yet');
  } else {
    throw e;
  }
}

try {
  await repo.getRemote('origin').push(['refs/heads/main:refs/heads/main']);
} catch (e) {
  if (e instanceof GitError && e.code === 'NotFastForward') {
    console.log('Pull first');
  } else {
    throw e;
  }
}
```

| Property     | Type            | Description                                                                       |
| ------------ | --------------- | --------------------------------------------------------------------------------- |
| `name`       | `'GitError'`    | Always `'GitError'`.                                                              |
| `message`    | `string`        | libgit2's own message, e.g. `reference 'refs/heads/main' not found`.              |
| `code`       | `GitErrorCode`  | What went wrong. See the table below.                                            |
| `errorClass` | `GitErrorClass` | The libgit2 subsystem the error came from, e.g. `'Reference'`, `'Odb'`, `'Net'`. |
| `rawCode`    | `number`        | libgit2's numeric error code (`git_error_code`), e.g. `-3`.                       |
| `rawClass`   | `number`        | libgit2's numeric error class (`git_error_t`), e.g. `4`.                          |

## `find*` and `get*`

A `find*` method returns `null` if what you look for does not exist, where the `get*` method throws an error, usually
with the code `'NotFound'`. Any other failure, such as an invalid name or a corrupt object, throws the same error from
both.

```ts
repo.findReference('refs/heads/missing'); // null
repo.getReference('refs/heads/missing'); // throws, code 'NotFound'
repo.findReference('a b..c'); // throws, code 'InvalidSpec'
```

Check input from users with [`isValidOid()`](../reference/Oid.md#isValidOid) or
[`isValidReferenceName()`](../reference/Reference.md#isValidReferenceName) first. A short ID that passes `isValidOid()`
can still throw an error with the code `'Ambiguous'` if it has fewer than 4 characters or matches several objects.

## Error Codes

A minor version can add codes, so keep a default branch if you switch on `code`. See [Compatibility](./compatibility.md#errors).

`GitErrorCode` mirrors libgit2's `git_error_code`.

| `code`              | Meaning                                                 |
| ------------------- | ------------------------------------------------------- |
| `'GenericError'`    | Generic error. Check `errorClass` and `message`.        |
| `'NotFound'`        | Requested object could not be found.                    |
| `'Exists'`          | Object exists preventing operation.                     |
| `'Ambiguous'`       | More than one object matches.                           |
| `'BufSize'`         | Output buffer too short to hold data.                   |
| `'User'`            | User-generated error.                                   |
| `'BareRepo'`        | Operation not allowed on bare repository.               |
| `'UnbornBranch'`    | HEAD refers to branch with no commits.                  |
| `'Unmerged'`        | Merge in progress prevented operation.                  |
| `'NotFastForward'`  | Reference was not fast-forwardable.                     |
| `'InvalidSpec'`     | Name/ref spec was not in a valid format.                |
| `'Conflict'`        | Checkout conflicts prevented operation.                 |
| `'Locked'`          | Lock file prevented operation.                          |
| `'Modified'`        | Reference value does not match expected.                |
| `'Auth'`            | Authentication error.                                   |
| `'Certificate'`     | Server certificate is invalid.                          |
| `'Applied'`         | Patch/merge has already been applied.                   |
| `'Peel'`            | The requested peel operation is not possible.           |
| `'Eof'`             | Unexpected EOF.                                         |
| `'Invalid'`         | Invalid operation or input.                             |
| `'Uncommitted'`     | Uncommitted changes in index prevented operation.       |
| `'Directory'`       | Operation was not valid for a directory.                |
| `'MergeConflict'`   | A merge conflict exists and cannot continue.            |
| `'HashsumMismatch'` | Hashsum mismatch in object.                             |
| `'IndexDirty'`      | Unsaved changes in the index would be overwritten.      |
| `'ApplyFail'`       | Patch application failed.                               |
| `'Owner'`           | The object is not owned by the current user.            |
| `'Timeout'`         | Timeout.                                                |
| `'Unchanged'`       | There were no changes.                                  |
| `'NotSupported'`    | An option is not supported.                             |
| `'ReadOnly'`        | The subject is read-only.                               |

`GitErrorClass` mirrors libgit2's `git_error_t`: `'None'`, `'NoMemory'`, `'Os'`, `'Invalid'`, `'Reference'`,
`'Zlib'`, `'Repository'`, `'Config'`, `'Regex'`, `'Odb'`, `'Index'`, `'Object'`, `'Net'`, `'Tag'`, `'Tree'`,
`'Indexer'`, `'Ssl'`, `'Submodule'`, `'Thread'`, `'Stash'`, `'Checkout'`, `'FetchHead'`, `'Merge'`, `'Ssh'`,
`'Filter'`, `'Revert'`, `'Callback'`, `'CherryPick'`, `'Describe'`, `'Rebase'`, `'Filesystem'`, `'Patch'`,
`'Worktree'`, `'Sha1'` and `'Http'`.

## Other Errors

Errors raised by es-git itself, not by libgit2, are plain `Error`s. `isGitError()` returns `false` for them, and
each has a string `code`.

| `code`                   | When                                                                                                  |
| ------------------------ | ----------------------------------------------------------------------------------------------------- |
| `'InvalidArg'`           | An argument was rejected by es-git, e.g. an invalid signature field or index.                         |
| `'StringExpected'`, …    | An argument has the wrong JavaScript type. These codes come from napi-rs.                             |
| `'InvalidUtf8'`          | Data read from the repository, such as a commit message, is not valid UTF-8.                          |
| `'InvalidTime'`          | A timestamp stored in the repository cannot be represented as a `Date`.                               |
| `'SignatureNotFound'`    | No signature was given and none is configured (`user.name` and `user.email`).                         |
| `'PushRejected'`         | `Remote.push()`: the remote rejected a reference. `references` has each one and the reason.           |
| `'LocalChangesConflict'` | `Repository.pull()`: uncommitted changes are in the way. `conflicts` has the paths.                   |
| `'IndexConflict'`        | `Repository.pull()`: the index still has conflicts. `conflicts` has the paths.                        |
| `'RepositoryClosed'`     | The repository was closed with `Repository.close()`.                                                  |
| `'SparseCheckout'`       | A sparse checkout operation was refused, e.g. an invalid directory, or `pull()` in a sparse checkout. |
| `'Io'`                   | es-git could not read, write or delete a file, e.g. the sparse checkout patterns.                     |
| `'GenericFailure'`       | Any other failure inside es-git.                                                                      |

[`isPushRejectedError()`](../reference/Error.md#isPushRejectedError) and
[`isPullConflictError()`](../reference/Error.md#isPullConflictError) test for the errors with extra fields and narrow
their type.

An asynchronous operation stopped with an `AbortSignal` rejects with the signal's `reason`, which is not a `GitError`
unless you pass one. See [Cancelling with an AbortSignal](./async.md#cancelling-with-an-abortsignal).

## Errors While Iterating

An iterator throws when it reaches an item that it cannot return, which ends the `for...of`. The items after it are not lost: loop over the same iterator again to go on behind the item that failed.

```ts
const entries = repo.config().entries();
let done = false;
while (!done) {
  try {
    for (const { name, value } of entries) {
      console.log(name, value);
    }
    done = true;
  } catch (e) {
    if (!(e instanceof Error && 'code' in e && e.code === 'InvalidUtf8')) {
      throw e;
    }
  }
}
```

| Iterator | Goes on after |
| --- | --- |
| `Config.entries()`, `Config.multivar()` | `'InvalidUtf8'`: the name or value is not valid UTF-8. |
| `Repository.branches()` | `'InvalidUtf8'`: the branch name is not valid UTF-8. |
| `Index.entries()` | `'InvalidTime'`: a time cannot be represented as a `Date`. |

After a `GitError`, the iterators of configs, branches and notes end.

## Migrating From Message Parsing

Before, every error had `code: 'GenericFailure'` and a message such as
`libgit2 error: reference 'refs/heads/main' not found; class=Reference (4); code=NotFound (-3)`, so the only way to
tell errors apart was to parse the message. The message is now libgit2's text alone, and the kind of error is in
`code` and `errorClass`.

```ts
// Before
try {
  repo.getReference('refs/heads/main');
} catch (e) {
  if (e instanceof Error && /code=NotFound/.test(e.message)) {
    // ...
  }
}

// After
try {
  repo.getReference('refs/heads/main');
} catch (e) {
  if (isGitError(e) && e.code === 'NotFound') {
    // ...
  }
}
```
