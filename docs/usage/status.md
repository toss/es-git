# Status

To see which files changed, like `git status`, use [`statuses()`](../reference/Repository/Methods/statuses.md). It compares `HEAD` with the index and the index with the working directory, and returns an entry for every path that differs.

```ts
import { openRepository } from 'es-git';

const repo = await openRepository('/path/to/repo');
const statuses = repo.statuses();

for (const entry of statuses.iter()) {
  const status = entry.status();
  if (status.indexModified) {
    console.log(`staged:   ${entry.path()}`);
  }
  if (status.wtModified) {
    console.log(`modified: ${entry.path()}`);
  }
  if (status.wtNew) {
    console.log(`new:      ${entry.path()}`);
  }
}
```

Without options, untracked files (including the files inside untracked directories) and ignored files are reported too, and renames are not detected.

## Choosing What to Report

Pass [`StatusOptions`](../reference/Repository/Methods/statuses.md) to change that. The example below looks only under `src/` and leaves out ignored files.

```ts
const statuses = repo.statuses({ pathspecs: ['src/*'], includeIgnored: false });
console.log([...statuses.iter()].map(entry => entry.path()));
```

To detect renamed files, turn on rename detection. Leave `pathspecs` out when you do: a file moved into or out of the matched paths has only one side matched, so it is not seen as a rename.

```ts
const statuses = repo.statuses({
  renamesHeadToIndex: true,
  renamesIndexToWorkdir: true,
});

for (const entry of statuses.iter()) {
  const { indexRenamed, wtRenamed } = entry.status();
  if (indexRenamed) {
    const delta = entry.headToIndex();
    console.log(`renamed: ${delta?.oldFile().path()} -> ${delta?.newFile().path()}`);
  }
  if (wtRenamed) {
    const delta = entry.indexToWorkdir();
    console.log(`renamed: ${delta?.oldFile().path()} -> ${delta?.newFile().path()}`);
  }
}
```

Set `show` to `'Index'` to report only staged changes, or to `'Workdir'` to report only changes that are not staged.

```ts
const staged = repo.statuses({ show: 'Index' });
console.log(staged.len()); // the number of files with staged changes
```
