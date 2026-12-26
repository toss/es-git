# Sparse Checkout

::: warning Experimental
Sparse checkout is experimental. Its API may change in a minor release.

`statuses()` with `renamesIndexToWorkdir` can show a file outside the checkout as renamed, when a new file has similar
content.
:::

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

A file that another program saves while one of these methods runs is kept too: each file is checked again right before it
is deleted. Only a save in the instant between that check and the deletion is lost, as with git.

If one of these methods fails halfway, for example because another process holds a lock, call it again. Files are removed
last, so sparse checkout may already be enabled while files outside it are still there.

A sparse checkout can be turned off during a rebase, but not set or changed.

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

If another process, such as the git CLI, changes the sparse checkout after the index was read, these three methods throw a
`SparseCheckout` error instead of staging the wrong files. So does every method that would write the old index over the
change: [`write()`](../reference/Index/Methods/write.md), `apply()`, `checkoutIndex()`, `stashApply()`, `stashPop()`,
`Submodule.addToIndex()` and `Submodule.addFinalize()`, and `checkoutHead()` and `checkoutTree()` with `refresh: false`.
Call `repo.index().read(true)` first. It discards changes to the index that are not written yet.

Checkouts, `statuses()`, `getStatusFile()`, `diffIndexToWorkdir()`, `diffTreeToWorkdirWithIndex()` and the sparse checkout
methods read the index again if another process changed it. If the index also has changes that are not written yet, they
throw a `SparseCheckout` error instead of dropping them.

## Turning It Off

[`sparseCheckoutDisable()`](../reference/Repository/Methods/sparseCheckoutDisable.md) checks out every file again and
sets `core.sparseCheckout` to `false`.

```ts
repo.sparseCheckoutDisable();
console.log(repo.isSparseCheckout()); // false
```

## Files in the way

Checking out more directories never overwrites a file. If an excluded file is in the working directory again, it stays as
it is, and [`statuses()`](../reference/Repository/Methods/statuses.md) reports it if it was changed. If a file such as
`docs` is where a directory has to go, it stays too and is listed in `keptPaths`, and the directory is not checked out
yet. Move the file away and call `sparseCheckoutReapply()`. `sparseCheckoutDisable()` throws in this case.

## Limits

- **The pattern file has to exist.** If sparse checkout is enabled without an `info/sparse-checkout` file,
  `sparseCheckoutList()`, `sparseCheckoutAdd()` and `sparseCheckoutReapply()` throw a `SparseCheckout` error.

- **Cone mode only.** A sparse checkout in non-cone mode (`git sparse-checkout set --no-cone`) or a pattern file that
  is not cone-shaped makes `sparseCheckoutList()`, `sparseCheckoutAdd()` and `sparseCheckoutReapply()` throw
  "non-cone sparse checkout is not supported". `sparseCheckoutSet()` replaces it with a cone-mode checkout.
- **Operations that would ignore the sparse checkout throw.** libgit2 does not respect sparse checkout when it updates
  the working directory, so these throw while sparse checkout is enabled: [`merge()`](../reference/Repository/Methods/merge.md),
  [`pull()`](../reference/Repository/Methods/pull.md), [`rebase()`](../reference/Repository/Methods/rebase.md)
  (unless `inMemory` is set), [`openRebase()`](../reference/Repository/Methods/openRebase.md), [`cherrypick()`](../reference/Repository/Methods/cherrypick.md),
  [`revert()`](../reference/Repository/Methods/revert.md), [`stashSave()`](../reference/Repository/Methods/stashSave.md),
  [`stashApply()`](../reference/Repository/Methods/stashApply.md), [`stashPop()`](../reference/Repository/Methods/stashPop.md),
  and [`checkoutHead()`](../reference/Repository/Methods/checkoutHead.md),
  [`checkoutIndex()`](../reference/Repository/Methods/checkoutIndex.md) and
  [`checkoutTree()`](../reference/Repository/Methods/checkoutTree.md) with `force` or `recreateMissing`. `checkoutIndex()`
  and `checkoutTree()` also throw if the index or the tree adds or changes files outside the checkout, whatever `targetDir`
  is. `checkoutTree()` throws as well if the tree deletes such a file that has staged changes, or has a file in place of a
  directory with such files. [`apply()`](../reference/Repository/Methods/apply.md) throws if the diff touches such a file or
  adds a file in place of a directory with such files. Call `sparseCheckoutDisable()` first if you need them.
- **Submodules with a sparse checkout.** [`Submodule.update()`](../reference/Submodule/Methods/update.md) throws if the
  submodule itself has a sparse checkout and the new commit adds or changes files outside it, or if `force` or
  `recreateMissing` is set. `git submodule update` works in these cases.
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
      .map(entry => entry.path)
  );
  const deltas = [...repo.diffIndexToWorkdir().deltas()].filter(
    delta => !(delta.status() === 'Deleted' && excluded.has(delta.oldFile().path() ?? ''))
  );
  ```

- **Indexes without a checksum.** With `index.skipHash=true`, which `feature.manyFiles` turns on, git writes the index
  without a checksum. `sparseCheckoutSet()`, `sparseCheckoutAdd()`, `sparseCheckoutReapply()` and `sparseCheckoutDisable()`
  then throw if the index has unsaved changes, or if another process changed it. In a sparse checkout, so do
  `checkoutHead()`, `checkoutTree()`, `statuses()`, `getStatusFile()`, `findStatusFile()`, `diffIndexToWorkdir()` and
  `diffTreeToWorkdirWithIndex()`, because libgit2 would read the index again and drop the changes. Call `write()` on the index, or
  `read(true)` to discard its unsaved changes, first.
- **File names that are not UTF-8 on Windows.** `addAll()`, `updateAll()` and `removeAll()` throw in a sparse checkout if
  they match such a name, and a directory with such a file cannot be checked out.
- **No sparse index.** libgit2 cannot read a sparse index, so es-git cannot read the index of a repository where git
  wrote one (`index.sparse=true`, or `git sparse-checkout set --sparse-index`). Run
  `git sparse-checkout set --no-sparse-index` to convert it back.
