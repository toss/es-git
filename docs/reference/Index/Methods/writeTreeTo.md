# writeTreeTo

Write the index as a tree to the given repository.

This is the same as `writeTree()`, except that the tree objects are
written to `repo`. The index does not need to be associated to a
repository, so this also works for in-memory indexes, such as the
result of `mergeTrees()` or `mergeCommits()`.

The index must not contain any file in conflict.

## Signature

```ts
class Index {
  writeTreeTo(repo: Repository): string;
}
```

### Parameters

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">repo</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">Repository</span>
    <br>
    <p class="param-description">Repository to write the tree objects to.</p>
  </li>
</ul>

### Returns

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">string</span>
    <br>
    <p class="param-description">Object ID (SHA1) of the root tree.</p>
  </li>
</ul>

### Errors

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">Throws error if the index has conflicts.</p>
  </li>
</ul>

## Examples

```ts
import { openRepository } from 'es-git';

const repo = await openRepository('.');
const ours = repo.getCommit(repo.revparseSingle('main'));
const theirs = repo.getCommit(repo.revparseSingle('feature'));

const index = repo.mergeCommits(ours, theirs);
if (!index.hasConflicts()) {
  const tree = repo.getTree(index.writeTreeTo(repo));
}
```