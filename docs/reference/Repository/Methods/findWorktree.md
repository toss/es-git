# findWorktree

Find a worktree by name.

## Signature

```ts
class Repository {
  findWorktree(name: string): Worktree | null;
}
```

### Parameters

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">name</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">string</span>
    <br>
    <p class="param-description">Name of the worktree to find.</p>
  </li>
</ul>

### Returns

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">null | Worktree</span>
    <br>
    <p class="param-description">Worktree instance. Returns <code>null</code> if there is no worktree with this name.</p>
  </li>
</ul>

### Errors

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">Throws error if the worktree exists but cannot be opened.</p>
  </li>
</ul>