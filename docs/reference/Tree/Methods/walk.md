# walk

Traverse the entries in a tree and its subtrees in post or pre-order.

## Signature

```ts
class Tree {
  walk(mode: TreeWalkMode, callback: (entry: TreeEntry) => number | 'skip' | 'stop' | null | void): void;
}
```

### Parameters

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">mode</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">TreeWalkMode</span>
    <br>
    <p class="param-description">A indicator of whether a tree walk should be performed in pre-order or post-order.</p>
    <p class="param-description">- <code>PreOrder</code> : Runs the traversal in pre-order.<br>- <code>PostOrder</code> : Runs the traversal in post-order.</p>
  </li>
  <li class="param-li param-li-root">
    <span class="param-name">callback</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">(entry: TreeEntry) =&gt; number | &#39;skip&#39; | &#39;stop&#39; | null | void</span>
    <br>
    <p class="param-description">The callback function will be run on each node of the tree that&#39;s walked. Return nothing, <code>null</code> or <code>0</code> to continue, <code>&#39;skip&#39;</code> or a positive number to not descend into the entry, and <code>&#39;stop&#39;</code> to end the walk. A negative number ends the walk by throwing an error. Skipping has no effect in post-order, where the entries below a tree are visited before the tree itself. Any other value throws a <code>TypeError</code>.</p>
  </li>
</ul>