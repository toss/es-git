# Remotes

## Viewing the Remotes

To check the names of remotes configured in the current repository, use [`remoteNames()`](../reference/Repository/Methods/remoteNames.md).

```ts
import { openRepository } from 'es-git';

const repo = await openRepository('/path/to/repo');
console.log(repo.remoteNames()); // ["origin"]
```

To get a remote, use [`getRemote()`](../reference/Repository/Methods/getRemote.md). If the remote for given name does not exist, it will throw an error. To safely get a remote, you can
use [`findRemote()`](../reference/Repository/Methods/findRemote.md) instead.

```ts
import { openRepository } from 'es-git';

const repo = await openRepository('/path/to/repo');
const remote = repo.getRemote('origin');
console.log(remote.name()); // "origin"
console.log(remote.url()); // "https://github.com/toss/es-git"

// Retrieving the Refspecs configured for this remote
const refspecs = remote.refspecs();
console.log(refspecs[0]);
// For the "+refs/heads/*:refs/remotes/origin/*" Refspec
// {
//   "direction": "Fetch",
//   "src": "refs/heads/*",
//   "dst": "refs/remotes/origin/*",
//   "force": true
// }
```

## Fetching from a Remote

To fetch data from a remote repository, use [`fetch()`](../reference/Remote/Methods/fetch.md).

```ts
import { openRepository } from 'es-git';

const repo = await openRepository('/path/to/repo');
const remote = repo.getRemote('origin');

// Fetching data from the "main" branch
await remote.fetch(['main']);

// Providing an empty array fetches data using the default Refspec configured for the remote
await remote.fetch([]);

// Ask the remote for its default branch. This connects to the remote but fetches no data
const branch = await remote.defaultBranch();
console.log(branch); // "refs/heads/main"
```

`fetch()` resolves to the local references it changed, including tags. `oldId` is `null` for a reference it created, and
`newId` is `null` for one it deleted, which only happens when you prune. If nothing changed, `references` is empty.

```ts
const { references } = await remote.fetch([], { fetch: { prune: 'On' } });
for (const { refname, oldId, newId } of references) {
  console.log(refname, oldId ?? '(new)', newId ?? '(deleted)'); // refs/remotes/origin/main 9bb9b8a… 5f4c1d2…
}
```

::: warning
Do not change the config of a repository while `fetch()`, `push()`, `prune()` or `defaultBranch()` runs on one of its
remotes. Wait until the returned promise settles. These methods read the config on another thread, and a change at the
same time can crash the process. Besides the `set*` and `remove*` methods of `Config`, methods such as `createRemote()`,
`Branch.setUpstream()` and `sparseCheckoutSet()` change the config too.
:::

## Pulling from a Remote

To fetch a branch and integrate it into the current branch in one step, like `git pull`, use [`pull()`](../reference/Repository/Methods/pull.md).
Without options, it pulls the upstream of the current branch (`branch.<name>.remote` and `branch.<name>.merge`).

```ts
import { openRepository } from 'es-git';

const repo = await openRepository('/path/to/repo');

const result = await repo.pull();
console.log(result.status); // "UpToDate", "FastForward", "Merge", "Rebase" or "Conflict"
console.log(result.head); // Commit id HEAD points to after the pull
```

The strategy follows git config (`pull.ff`, `branch.<name>.rebase`, `pull.rebase`). When none of them is set, only a
fast-forward is allowed, and `pull()` throws when the branches have diverged. Pass `strategy` to choose explicitly.

```ts
// Create a merge commit when the branches have diverged
await repo.pull({ strategy: 'Merge' });

// Replay local commits on top of "main" from "origin"
await repo.pull({ remote: 'origin', branch: 'main', strategy: 'Rebase' });
```

A merge commit, and the committer of rebased commits, use the repository's default signature (`user.name` and
`user.email`). Pass `committer` to use another one. Fetch options such as credentials go in `fetch`.

```ts
await repo.pull({
  strategy: 'Merge',
  committer: { name: 'Seokju Na', email: 'seokju.me@toss.im' },
  fetch: {
    credential: {
      type: 'Plain',
      password: '<personal access token>',
    },
  },
});
```

After a pull with `fetch: { unshallow: true }`, the open `Repository` still sees the shortened history. Open the
repository again with `openRepository()` to read the added commits.

When the merge or rebase stops on conflicts, `pull()` returns the `Conflict` status and leaves the repository as git
does: for a merge, `MERGE_HEAD` and the conflicts in the index; for a rebase, the rebase in progress.

```ts
const result = await repo.pull({ strategy: 'Rebase' });
if (result.status === 'Conflict') {
  const rebase = repo.openRebase();
  // Resolve the conflicts and continue with `rebase`, or give up:
  rebase.abort();
}
```

`pull()` never overwrites local changes; it throws before the branch is moved. A merge requires that nothing is staged,
and a rebase requires a clean working tree and index. As in git, ignored files are not protected: if the pull writes
a file at the same path, it replaces the ignored one, also when a rebase replays a commit that stopped tracking the file.

When uncommitted changes are in the way, the error lists the files in `conflicts`.

```ts
import { isPullConflictError } from 'es-git';

try {
  await repo.pull();
} catch (e) {
  if (isPullConflictError(e) && e.code === 'LocalChangesConflict') {
    console.log('Commit or stash these files first:', e.conflicts);
  } else {
    throw e;
  }
}
```

## Pushing to a Remote

To push local changes to a remote repository, use [`push()`](../reference/Remote/Methods/push.md).

```ts
import { openRepository } from 'es-git';

const repo = await openRepository('/path/to/repo');
const remote = repo.getRemote('origin');

// Push the local "main" branch to the remote "other" branch
await remote.push(['refs/heads/main:refs/heads/other']);
```

If authentication is required to write to the remote repository, you can add authentication options. The following example uses
a GitHub [Personal Access Token](https://docs.github.com/en/authentication/keeping-your-account-and-data-secure/managing-your-personal-access-tokens) as the password to push to a GitHub repository.

```ts
await remote.push(['refs/heads/main:refs/heads/other'], {
  credential: {
    type: 'Plain',
    password: '<personal access token>',
  },
});
```

`credential` can also be a function that returns the credential when the remote asks for one. See
[Choosing a credential when asked](./repository.md#choosing-a-credential-when-asked).

```ts
await remote.push(['refs/heads/main:refs/heads/other'], {
  credential: ({ url }) => ({ type: 'Plain', password: tokenFor(new URL(url).host) }),
});
```

If the remote rejects a reference, for example in a hook, `push()` rejects with an error whose `references` are the
rejected ones. Other references in the same push may still have been updated.

```ts
import { isPushRejectedError } from 'es-git';

try {
  await remote.push(['refs/heads/main', 'refs/heads/topic']);
} catch (e) {
  if (!isPushRejectedError(e)) {
    throw e;
  }
  for (const { refname, status } of e.references) {
    console.log(refname, status); // refs/heads/main pre-receive hook declined
  }
}
```

To get every reference without an error, pass `allowRejected: true` and read the `status` of each: `null` if the remote
updated it, otherwise the reason it gave.

```ts
const { references } = await remote.push(['refs/heads/main', 'refs/heads/topic'], { allowRejected: true });
for (const { refname, status } of references) {
  console.log(refname, status ?? 'updated');
}
```

## Following the Progress

Pass `callbacks` to follow a fetch, push, pull or clone, or to stop it. If a callback returns a promise, the operation
waits for it. If a callback throws or rejects, the operation stops and rejects with the same error. An error of
[`certificateCheck`](#verifying-certificates) instead becomes the message of a `GitError`. For example, `pushNegotiation`
runs after connecting, before any reference or object is sent, and can prevent the push:

```ts
await remote.push(['refs/heads/main'], {
  callbacks: {
    pushNegotiation: async updates => {
      if (!(await confirm(updates))) {
        throw new Error('push cancelled');
      }
    },
    pushTransferProgress: (current, total) => {
      console.log(`${current}/${total}`);
    },
  },
});
```

- Every call to a callback holds up the transfer until it returns or its promise settles. Progress callbacks can run
  thousands of times, so keep them short.
- Return nothing. Other returned values are ignored, but they are reserved for later versions. Only `certificateCheck`
  answers with its return value.
- Throw or reject with an `Error`. Any other value is wrapped in an `Error` that has it as its `cause`.
- An error in `packProgress` or `pushTransferProgress` cannot stop libgit2 at once, so the remote may still be updated
  before the promise rejects. Use `pushNegotiation` to prevent a push.

::: warning
Do not wait in a callback for the operation that called it. In `const done = remote.fetch([], { fetch: { callbacks } })`,
a callback that awaits `done` waits for an operation that waits for the callback. Other calls on the same `Remote`, such as
`defaultBranch()`, do work.

A waiting callback also occupies a thread of Node.js's thread pool. If waiting callbacks occupy all of them (4 by
default) and wait for work that needs another one, such as `fs.promises` or a second `fetch()`, none of them
can go on.
:::

Aborting the signal ends the wait for a promise, and the operation rejects with the signal's `reason`, also if the
promise rejects because of the abort. So you can pass the same signal to the work that a callback waits for. This does not
apply where the operation can no longer be stopped: in `updateTips`, `pushUpdateReference`, and, during a push,
`sidebandProgress` and every `pushTransferProgress` whose `current` equals `total`, which can be several. There, a
promise that never settles can keep the operation waiting even after an abort.

## Credential Helper

A `CredentialHelper` credential reads the username and password from the
[git credential helper](https://git-scm.com/docs/gitcredentials) set in `credential.helper`, the same way the `git`
command line does. `fetch()` and `push()` read the repository's config (which includes the global config);
`cloneRepository()` and submodules read the global config. The helper is only asked for credentials; es-git does
not tell it to store or erase them. `username` is optional and is passed to the helper when given.

```ts
await remote.push(['refs/heads/main:refs/heads/other'], {
  credential: { type: 'CredentialHelper' },
});
```

SSH remotes whose URL has no username first ask for the username alone. A credential callback then receives
`allowedTypes` of `['Username']` and can answer with `{ type: 'Username', username: 'git' }`.

## Verifying Certificates

By default libgit2 verifies the TLS certificate of an HTTPS remote against the system's trust store, and the host key
of an SSH remote against `known_hosts`. To decide yourself, pass `certificateCheck` in `callbacks`. It receives the
`host` and the `certificate`: `{ type: 'X509', data }` with the DER encoded certificate for HTTPS, or
`{ type: 'HostKey', hostKeyType, sha256, ... }` for SSH. Return `true` to accept, `false` to reject, or `undefined` to
leave the decision to libgit2. Throwing or rejecting also fails the operation.

```ts
import { createHash } from 'node:crypto';

const pinned = '<sha-256 fingerprint of the server certificate, in hex>';

await remote.fetch([], {
  fetch: {
    callbacks: {
      certificateCheck: ({ certificate }) => {
        if (certificate.type !== 'X509') {
          return undefined;
        }
        // Accept the pinned certificate even if it is self-signed; keep the default check for anything else.
        return createHash('sha256').update(certificate.data).digest('hex') === pinned ? true : undefined;
      },
    },
  },
});
```

Returning `true` disables verification for that connection, including for an invalid or self-signed certificate,
so return it only for a certificate you checked yourself.
