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

// Fetching the default branch from the remote repository also performs a fetch operation
const branch = await remote.defaultBranch();
console.log(branch); // "refs/heads/main"
```

## Pulling from a Remote

To fetch a branch and integrate it into the current branch in one step, like `git pull`, use [`pull()`](../reference/Repository/Methods/pull.md).
Without options, it pulls the upstream of the current branch (`branch.<name>.remote` and `branch.<name>.merge`).

```ts
import { openRepository } from 'es-git';

const repo = await openRepository('/path/to/repo');

const result = await repo.pull();
console.log(result.status); // "upToDate", "fastForward", "merge", "rebase" or "conflict"
console.log(result.head); // Commit id HEAD points to after the pull
```

The strategy follows git config (`pull.ff`, `branch.<name>.rebase`, `pull.rebase`). When none of them is set, only a
fast-forward is allowed, and `pull()` throws when the branches have diverged. Pass `strategy` to choose explicitly.

```ts
// Create a merge commit when the branches have diverged
await repo.pull({ strategy: 'merge' });

// Replay local commits on top of "main" from "origin"
await repo.pull({ remote: 'origin', branch: 'main', strategy: 'rebase' });
```

A merge commit, and the committer of rebased commits, use the repository's default signature (`user.name` and
`user.email`). Pass `signature` to use another one. Fetch options such as credentials go in `fetch`.

```ts
await repo.pull({
  strategy: 'merge',
  signature: { name: 'Seokju Na', email: 'seokju.me@toss.im' },
  fetch: {
    credential: {
      type: 'Plain',
      password: '<personal access token>',
    },
  },
});
```

When the merge or rebase stops on conflicts, `pull()` returns the `conflict` status and leaves the repository as git
does: for a merge, `MERGE_HEAD` and the conflicts in the index; for a rebase, the rebase in progress.

```ts
const result = await repo.pull({ strategy: 'rebase' });
if (result.status === 'conflict') {
  const rebase = repo.openRebase();
  // Resolve the conflicts and continue with `rebase`, or give up:
  rebase.abort();
}
```

`pull()` never overwrites local changes. A fast-forward that would overwrite them throws before the branch is moved, and
a rebase requires a clean working tree and index.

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
