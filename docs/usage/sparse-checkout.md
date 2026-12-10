# Sparse Checkout

A sparse checkout writes only some directories of a repository to the working directory. It is useful when you need one
package of a large monorepo, for example in CI or in a tool that reads and commits inside that package.

es-git supports git's cone mode. It writes the same state as `git sparse-checkout set --cone`: the
`core.sparseCheckout` and `core.sparseCheckoutCone` config, the `info/sparse-checkout` pattern file, and the
skip-worktree bit on every index entry outside the checkout. A sparse checkout set up by es-git can be used with the git
CLI, and the other way around.

For a list of directories, the checkout contains:

- every file at the root of the repository,
- every file directly inside each ancestor of a listed directory (`packages/package.json` for `packages/app`),
- everything under each listed directory.

## Cloning with Sparse Checkout

Pass `sparseCheckout` to [`cloneRepository()`](../reference/Repository/cloneRepository.md) to check out only the given
directories. The full history is still fetched; only the working directory is sparse.

```ts
import { cloneRepository } from 'es-git';

const repo = await cloneRepository('https://github.com/toss/es-git', '/path/to/clone', {
  sparseCheckout: ['packages/app'],
});
```

Pass an empty array to check out only the files at the root. `sparseCheckout` cannot be combined with `bare` or
`recursive`.

## Setting Up an Existing Repository

[`sparseCheckoutSet()`](../reference/Repository/Methods/sparseCheckoutSet.md) replaces the list of directories,
[`sparseCheckoutAdd()`](../reference/Repository/Methods/sparseCheckoutAdd.md) adds to it, and
[`sparseCheckoutList()`](../reference/Repository/Methods/sparseCheckoutList.md) returns it.
[`isSparseCheckout()`](../reference/Repository/Methods/isSparseCheckout.md) tells whether sparse checkout is enabled,
whether es-git or git set it up.

```ts
import { openRepository } from 'es-git';

const repo = await openRepository('/path/to/repo');
repo.sparseCheckoutSet(['packages/app']);
repo.sparseCheckoutAdd(['packages/shared']);

console.log(repo.isSparseCheckout()); // true
console.log(repo.sparseCheckoutList()); // ["packages/app", "packages/shared"]
```

Directories are relative to the repository root and separated by `/`. A directory that is absolute, empty, uses `\`, or
contains `.` or `..` segments is rejected. Trailing slashes and duplicates are removed, and a directory inside another
listed directory is dropped.

Like git, these methods do not delete files that leave the checkout while they have local modifications. Those files
are returned in `keptPaths`. Commit or discard the changes, then call
[`sparseCheckoutReapply()`](../reference/Repository/Methods/sparseCheckoutReapply.md) to remove them.

```ts
const { keptPaths } = repo.sparseCheckoutSet(['packages/app']);
if (keptPaths.length > 0) {
  console.warn('Left in the working directory because of local changes:', keptPaths);
}
```

The config is written to `config.worktree` when `extensions.worktreeConfig` is enabled (git enables it when it sets up
a sparse checkout), and to the repository config otherwise. es-git never enables the extension itself. In a repository
with linked worktrees, the extension is required, because the repository config is shared by every worktree.

## Reading and Committing

[`statuses()`](../reference/Repository/Methods/statuses.md),
[`getStatusFile()`](../reference/Repository/Methods/getStatusFile.md) and
[`findStatusFile()`](../reference/Repository/Methods/findStatusFile.md) do not report files outside the checkout as
deleted. [`addAll()`](../reference/Index/Methods/addAll.md), [`updateAll()`](../reference/Index/Methods/updateAll.md)
and [`removeAll()`](../reference/Index/Methods/removeAll.md) skip them, so a commit keeps them as they are in `HEAD`.

```ts
const index = repo.index();
index.addAll(['*']);
index.write();

const signature = { name: 'Seokju Na', email: 'seokju.me@toss.im' };
repo.commit(repo.getTree(index.writeTree()), 'update app', {
  updateRef: 'HEAD',
  author: signature,
  committer: signature,
  parents: [repo.head().target()!],
});
```

## Turning It Off

[`sparseCheckoutDisable()`](../reference/Repository/Methods/sparseCheckoutDisable.md) checks out every file again and
sets `core.sparseCheckout` to `false`.

```ts
repo.sparseCheckoutDisable();
console.log(repo.isSparseCheckout()); // false
```

## Limits

- **Cone mode only.** A sparse checkout in non-cone mode (`git sparse-checkout set --no-cone`) or a pattern file that
  is not cone-shaped makes `sparseCheckoutList()`, `sparseCheckoutAdd()` and `sparseCheckoutReapply()` throw
  "non-cone sparse checkout is not supported". `sparseCheckoutSet()` replaces it with a cone-mode checkout.
- **Operations that would ignore the sparse checkout throw.** libgit2 does not respect sparse checkout when it updates
  the working directory, so these throw while sparse checkout is enabled: [`merge()`](../reference/Repository/Methods/merge.md),
  [`rebase()`](../reference/Repository/Methods/rebase.md) and [`openRebase()`](../reference/Repository/Methods/openRebase.md)
  (unless `inmemory` is set), [`cherrypick()`](../reference/Repository/Methods/cherrypick.md),
  [`revert()`](../reference/Repository/Methods/revert.md), [`stashSave()`](../reference/Repository/Methods/stashSave.md),
  [`stashApply()`](../reference/Repository/Methods/stashApply.md), [`stashPop()`](../reference/Repository/Methods/stashPop.md),
  and [`checkoutHead()`](../reference/Repository/Methods/checkoutHead.md),
  [`checkoutIndex()`](../reference/Repository/Methods/checkoutIndex.md) and
  [`checkoutTree()`](../reference/Repository/Methods/checkoutTree.md) with `force` or `recreateMissing`. Call
  `sparseCheckoutDisable()` first if you need them.
- **Diff reports excluded files as deleted.** [`diffIndexToWorkdir()`](../reference/Repository/Methods/diffIndexToWorkdir.md)
  and [`diffTreeToWorkdir()`](../reference/Repository/Methods/diffTreeToWorkdir.md) still report every file outside the
  checkout as deleted, until libgit2 fixes [libgit2#5813](https://github.com/libgit2/libgit2/issues/5813). Limit the diff
  to the checked-out directories with `pathspecs`:

  ```ts
  const diff = repo.diffIndexToWorkdir(undefined, { pathspecs: repo.sparseCheckoutList() });
  ```

  Files at the root and directly inside ancestor directories are not covered by those pathspecs. To keep them, skip
  the deletions of skip-worktree entries instead:

  ```ts
  const SKIP_WORKTREE = 1 << 14;
  const excluded = new Set(
    [...repo.index().entries()]
      .filter(entry => (entry.flagsExtended & SKIP_WORKTREE) !== 0)
      .map(entry => entry.path.toString())
  );
  const deltas = [...repo.diffIndexToWorkdir().deltas()].filter(
    delta => !(delta.status() === 'Deleted' && excluded.has(delta.oldFile().path() ?? ''))
  );
  ```

- **No sparse index.** libgit2 cannot read a sparse index, so es-git cannot read the index of a repository where git
  wrote one (`index.sparse=true`, or `git sparse-checkout set --sparse-index`). Run
  `git sparse-checkout set --no-sparse-index` to convert it back.
