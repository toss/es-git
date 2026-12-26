# sparseCheckoutReapply

Update the working directory and the skip-worktree bits to match the current sparse
checkout patterns again.

This is the equivalent of `git sparse-checkout reapply`. Use it to remove files that were
kept because they had local modifications, once those changes are committed or discarded.

Experimental: this API may change in a minor release.

## Signature

```ts
class Repository {
  sparseCheckoutReapply(): SparseCheckoutResult;
}
```

### Returns

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">SparseCheckoutResult</span>
    <br>
    <p class="param-description">Files that were left in the working directory because they have local<br>modifications.</p>
    <ul class="param-ul">
      <li class="param-li">
        <span class="param-name">keptPaths</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">string[]</span>
        <br>
        <p class="param-description">Tracked files outside the sparse checkout that were left in the working directory because they have local modifications. They are not marked skip-worktree. Commit or discard the changes, then call <code>sparseCheckoutReapply()</code> to remove them. Also has files that are in the way of a directory to check out. Move them away, then call <code>sparseCheckoutReapply()</code> to check out the directory.</p>
        <p class="param-description">A modified file that is inside the new sparse checkout is not listed. It stays as it is, and <code>statuses()</code> reports it.</p>
      </li>
    </ul>
  </li>
</ul>

### Errors

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">Throws if sparse checkout is not enabled.</p>
  </li>
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">Throws &quot;non-cone sparse checkout is not supported&quot; if the sparse checkout is not in<br>cone mode.</p>
  </li>
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">Throws if the repository is bare, the index has unresolved conflicts, or a rebase is in progress.</p>
  </li>
</ul>