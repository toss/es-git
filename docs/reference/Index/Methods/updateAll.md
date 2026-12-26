# updateAll

Update all index entries to match the working directory.

This scans the existing index entries and synchronizes them with the
working directory, deleting them if the corresponding working directory
file no longer exists otherwise updating the information (including
adding the latest version of file to the ODB if needed).

Entries with the skip-worktree bit set, such as the files outside a
sparse checkout, are skipped and `onMatch` is not called for them.

## Signature

```ts
class Index {
  updateAll(pathspecs: string[], options?: IndexUpdateAllOptions | null | undefined): void;
}
```

### Parameters

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">pathspecs</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">string[]</span>
    <br>
    <p class="param-description">A List of file names of shell glob patterns that will matched against files in the repository&#39;s working directory</p>
  </li>
  <li class="param-li param-li-root">
    <span class="param-name">options</span><span class="param-type">IndexUpdateAllOptions | null</span>
    <br>
    <p class="param-description">Options for update all matching index entry.</p>
    <ul class="param-ul">
      <li class="param-li">
        <span class="param-name">onMatch</span><span class="param-type">(args: IndexOnMatchCallbackArgs) =&gt; number | &#39;skip&#39; | &#39;stop&#39; | null | void</span>
        <br>
        <p class="param-description">If you provide a callback function, it will be invoked on each matching item in the index immediately before it is updated (either refreshed or removed depending on working directory state). Return nothing, <code>null</code> or <code>0</code> to update the item, <code>&#39;skip&#39;</code> or a positive number to skip it, and <code>&#39;stop&#39;</code> to end the scan before it. A negative number ends the scan by throwing an error. Either way, items that were already handled stay changed in the index. Any other value throws a <code>TypeError</code>.</p>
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