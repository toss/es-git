# addAll

Add or update index entries matching files in the working directory.

Entries with the skip-worktree bit set, such as the files outside a
sparse checkout, are skipped and `onMatch` is not called for them.
A file is also skipped if adding it would remove such an entry, for example
a file `docs` while `docs/a.md` is excluded.

## Signature

```ts
class Index {
  addAll(pathspecs: string[], options?: IndexAddAllOptions | null | undefined): void;
}
```

### Parameters

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">pathspecs</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">string[]</span>
    <br>
    <p class="param-description">A List of file names of shell glob patterns that will matched against files in the repository&#39;s working directory. Each file that matches will be added to the index (either updating an existing entry or adding a new entry).</p>
  </li>
  <li class="param-li param-li-root">
    <span class="param-name">options</span><span class="param-type">IndexAddAllOptions | null</span>
    <br>
    <p class="param-description">Options for add or update index entries.</p>
    <ul class="param-ul">
      <li class="param-li">
        <span class="param-name">checkPathspec</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">To emulate <code>git add -A</code> and generate an error if the pathspec contains the exact path of an ignored file (when not using <code>force</code>), add the <code>checkPathspec</code> flag. This checks that each entry in <code>pathspecs</code> that is an exact match to a filename on disk is either not ignored or already in the index. If this check fails, the function will return an error.</p>
      </li>
      <li class="param-li">
        <span class="param-name">disablePathspecMatch</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">The <code>pathspecs</code> are a list of file names or shell glob patterns that will matched against files in the repository&#39;s working directory. Each file that matches will be added to the index (either updating an existing entry or adding a new entry). You can disable glob expansion and force exact matching with the <code>disablePathspecMatch</code> flag.</p>
      </li>
      <li class="param-li">
        <span class="param-name">force</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Files that are ignored will be skipped (unlike <code>addPath</code>). If a file is already tracked in the index, then it will be updated even if it is ignored. Pass the <code>force</code> flag to skip the checking of ignore rules.</p>
      </li>
      <li class="param-li">
        <span class="param-name">onMatch</span><span class="param-type">(args: IndexOnMatchCallbackArgs) =&gt; number | &#39;skip&#39; | &#39;stop&#39; | null | void</span>
        <br>
        <p class="param-description">If you provide a callback function, it will be invoked on each matching item in the working directory immediately before it is added to / updated in the index. Return nothing, <code>null</code> or <code>0</code> to add the item, <code>&#39;skip&#39;</code> or a positive number to skip it, and <code>&#39;stop&#39;</code> to end the scan before it. A negative number ends the scan by throwing an error. Either way, items that were already handled stay changed in the index. Any other value throws a <code>TypeError</code>.</p>
      </li>
    </ul>
  </li>
</ul>

### Errors

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">This method will fail in bare index instances.</p>
  </li>
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">Throws if another process changed the sparse checkout after the index was read. Call <code>read(true)</code> first,<br>which discards unsaved changes.</p>
  </li>
</ul>

## Examples

Emulate `git add *`:

```ts
import { openRepository } from 'es-git';

const repo = await openRepository('.');
const index = repo.index();
index.addAll(['*']);
index.write();
```