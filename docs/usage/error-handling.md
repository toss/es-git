# Error Handling

## GitError

Every failure reported by libgit2 is thrown as a `GitError`, both from synchronous methods and from promises
returned by asynchronous ones (`openRepository()`, `cloneRepository()`, `Remote.fetch()`, `Remote.push()`,
submodule operations and so on).

`GitError` extends `Error`, so `message` and `stack` work as usual. Use `code` to decide what to do, and test for the
error with [`isGitError()`](../reference/Error/isGitError.md) or `instanceof GitError`.

```ts
import { GitError, isGitError, openRepository } from 'es-git';

const repo = await openRepository('/path/to/repo');

try {
  repo.head();
} catch (e) {
  if (isGitError(e) && e.code === 'unbornBranch') {
    console.log('No commits yet');
  } else {
    throw e;
  }
}

try {
  await repo.getRemote('origin').push(['refs/heads/main:refs/heads/main']);
} catch (e) {
  if (e instanceof GitError && e.code === 'notFastForward') {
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
| `errorClass` | `GitErrorClass` | The libgit2 subsystem the error came from, e.g. `'reference'`, `'odb'`, `'net'`. |
| `rawCode`    | `number`        | libgit2's numeric error code (`git_error_code`), e.g. `-3`.                       |
| `rawClass`   | `number`        | libgit2's numeric error class (`git_error_t`), e.g. `4`.                          |

## Error Codes

`GitErrorCode` mirrors libgit2's `git_error_code`.

| `code`              | Meaning                                                 |
| ------------------- | ------------------------------------------------------- |
| `'genericError'`    | Generic error. Check `errorClass` and `message`.        |
| `'notFound'`        | Requested object could not be found.                    |
| `'exists'`          | Object exists preventing operation.                     |
| `'ambiguous'`       | More than one object matches.                           |
| `'bufSize'`         | Output buffer too short to hold data.                   |
| `'user'`            | User-generated error.                                   |
| `'bareRepo'`        | Operation not allowed on bare repository.               |
| `'unbornBranch'`    | HEAD refers to branch with no commits.                  |
| `'unmerged'`        | Merge in progress prevented operation.                  |
| `'notFastForward'`  | Reference was not fast-forwardable.                     |
| `'invalidSpec'`     | Name/ref spec was not in a valid format.                |
| `'conflict'`        | Checkout conflicts prevented operation.                 |
| `'locked'`          | Lock file prevented operation.                          |
| `'modified'`        | Reference value does not match expected.                |
| `'auth'`            | Authentication error.                                   |
| `'certificate'`     | Server certificate is invalid.                          |
| `'applied'`         | Patch/merge has already been applied.                   |
| `'peel'`            | The requested peel operation is not possible.           |
| `'eof'`             | Unexpected EOF.                                         |
| `'invalid'`         | Invalid operation or input.                             |
| `'uncommitted'`     | Uncommitted changes in index prevented operation.       |
| `'directory'`       | Operation was not valid for a directory.                |
| `'mergeConflict'`   | A merge conflict exists and cannot continue.            |
| `'hashsumMismatch'` | Hashsum mismatch in object.                             |
| `'indexDirty'`      | Unsaved changes in the index would be overwritten.      |
| `'applyFail'`       | Patch application failed.                               |
| `'owner'`           | The object is not owned by the current user.            |
| `'timeout'`         | Timeout.                                                |

`GitErrorClass` mirrors libgit2's `git_error_t`: `'none'`, `'noMemory'`, `'os'`, `'invalid'`, `'reference'`,
`'zlib'`, `'repository'`, `'config'`, `'regex'`, `'odb'`, `'index'`, `'object'`, `'net'`, `'tag'`, `'tree'`,
`'indexer'`, `'ssl'`, `'submodule'`, `'thread'`, `'stash'`, `'checkout'`, `'fetchHead'`, `'merge'`, `'ssh'`,
`'filter'`, `'revert'`, `'callback'`, `'cherryPick'`, `'describe'`, `'rebase'`, `'filesystem'`, `'patch'`,
`'worktree'`, `'sha1'` and `'http'`.

## Other Errors

Errors raised by es-git itself, not by libgit2, are plain `Error`s. `isGitError()` returns `false` for them, and
each has a stable string `code`.

| `code`                | When                                                                                  |
| --------------------- | ------------------------------------------------------------------------------------- |
| `'InvalidArg'`        | An argument was rejected by es-git, e.g. an invalid signature field or index.         |
| `'StringExpected'`, … | An argument has the wrong JavaScript type. These codes come from napi-rs.             |
| `'InvalidUtf8'`       | Data read from the repository, such as a commit message, is not valid UTF-8.          |
| `'InvalidTime'`       | A timestamp stored in the repository cannot be represented as a `Date`.               |
| `'SignatureNotFound'` | No signature was given and none is configured (`user.name` and `user.email`).        |
| `'GenericFailure'`    | Any other failure inside es-git.                                                      |

An asynchronous operation cancelled with an `AbortSignal` before it starts rejects with an `Error` whose `name` is
`'AbortError'` and `code` is `'Cancelled'`.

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
  if (isGitError(e) && e.code === 'notFound') {
    // ...
  }
}
```
