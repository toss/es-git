# close

Close the repository and free what it holds: open files, memory maps and caches.

Without this call they are freed when the garbage collector finds that neither the repository nor any
object obtained from it is reachable, at a time you cannot choose. Close it when you open many
repositories in one process, or want to remove or move the directory on Windows.

- Every later use of the repository, or of a commit, remote, iterator or any other object obtained from
  it, throws `the repository is closed`. Async methods reject with it.
- Work already running, such as a fetch or the method whose callback calls `close()`, goes on to its end.
  The repository is freed after that.
- Copies stay readable: strings, plain objects, `TreeEntry`, `StatusEntry`, `ReflogEntry`, `StashEntry`,
  `DiffDelta`, `DiffFile`, `DiffStats`, `Mailmap` and `Worktree`. So does an index that exists only in memory, such
  as the result of `mergeTrees()`.
- Repositories opened separately are not affected, even for the same path. They share open pack files, which
  are closed with the last of them.
- Closing twice does nothing.

`[Symbol.dispose]()` does the same, for `using` declarations.

## Signature

```ts
class Repository {
  close(): void;
}
```

## Examples

```ts
import { openRepository } from 'es-git';

const repo = await openRepository('./repo');
try {
  console.log(repo.head().target());
} finally {
  repo.close();
}
```

With a `using` declaration:

```ts
using repo = await openRepository('./repo');
console.log(repo.head().target());
```