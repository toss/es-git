# Unsupported Features

es-git is built on [libgit2](https://libgit2.org), not on the `git` command. The features below are not available in the libgit2 version it uses (1.9.2).

## Hooks

es-git does not run hooks. Committing, pushing, checking out and merging skip `pre-commit`, `commit-msg`, `pre-push` and the rest, without a warning. When you push over HTTP or SSH, the server still runs its own hooks. A push to a local path runs none.

If your project relies on a hook, run it yourself with [`git hook run`](https://git-scm.com/docs/git-hook) (Git 2.36 or later). `execFileSync()` throws when the hook fails, so the commit below is not created.

```ts
import { execFileSync } from 'node:child_process';
import { openRepository } from 'es-git';

const repo = await openRepository('.');
const index = repo.index();
index.addPath('README.md');
index.write(); // The hook reads the index from disk.

execFileSync('git', ['hook', 'run', '--ignore-missing', 'pre-commit'], {
  cwd: repo.workdir()!,
  stdio: 'inherit',
});
index.read(); // The hook may have staged more changes.

repo.commit(repo.getTree(index.writeTree()), 'update README', {
  updateRef: 'HEAD',
  parents: [repo.head().target()!],
});
```

Pass the hook's own arguments after `--`, for example the message file for `commit-msg`.

## Partial Clone

There is no equivalent of `git clone --filter`. es-git does not download missing objects from a repository that `git` cloned that way: `get*` methods throw an `object not found` error for them, and `find*` methods return `null`. `findNote()` and `findStatusFile()` throw it too if they need such an object. If the repository's config has `extensions.partialClone`, `openRepository()` rejects.

Run `git fetch --refetch --no-filter` in such a repository to download everything, or clone it without a filter. This does not remove `extensions.partialClone`, so clone again if that is set.

To download less, limit the history instead with the `depth` option:

```ts
import { cloneRepository } from 'es-git';

const repo = await cloneRepository('https://github.com/toss/es-git', '/path/to/clone', {
  fetch: { depth: 1 },
});
```

## Git LFS and Other Filters

Git LFS works through a `filter` set in `.gitattributes`, and libgit2 does not run the external commands of such filters. For files tracked by LFS, this means:

- Checking out or cloning writes the small LFS pointer file, not the real content.
- Staging a file stores its full content in the repository, not a pointer.
- `statuses()` can report a file as modified when `git status` does not.

Use `git` and `git lfs` to check out and stage these files. The built-in line ending (`text`, `eol`) and `ident` attributes do work.
