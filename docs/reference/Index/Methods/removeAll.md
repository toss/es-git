# removeAll

Remove all matching index entries.

Entries with the skip-worktree bit set, such as the files outside a
sparse checkout, are skipped and `onMatch` is not called for them.

## Signature

```ts
class Index {
  removeAll(pathspecs: string[], options?: IndexRemoveAllOptions | null | undefined): void;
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
    <span class="param-name">options</span><span class="param-type">IndexRemoveAllOptions | null</span>
    <br>
    <p class="param-description">Options for remove all matching index entry.</p>
    <ul class="param-ul">
      <li class="param-li">
        <span class="param-name">onMatch</span><span class="param-type">(args: IndexOnMatchCallbackArgs) =&gt; number | &#39;skip&#39; | &#39;stop&#39; | null | void</span>
        <br>
        <p class="param-description">If you provide a callback function, it will be invoked on each matching item in the index immediately before it is removed. Return nothing, <code>null</code> or <code>0</code> to remove the item, <code>&#39;skip&#39;</code> or a positive number to skip it, and <code>&#39;stop&#39;</code> to end the scan before it. A negative number ends the scan by throwing an error. Either way, items that were already handled stay changed in the index. Any other value throws a <code>TypeError</code>.</p>
      </li>
    </ul>
  </li>
</ul>

### Errors

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">Throws if another process changed the sparse checkout after the index was read. Call <code>read(true)</code> first,<br>which discards unsaved changes.</p>
  </li>
</ul>