# sparseCheckoutDisable

Turn off sparse checkout and check out every file.

This is the equivalent of `git sparse-checkout disable`: it clears the skip-worktree bit on
every index entry, checks out the files that were excluded and sets `core.sparseCheckout`
to `false`. The pattern file is left in place.

Experimental: this API may change in a minor release.

## Signature

```ts
class Repository {
  sparseCheckoutDisable(): void;
}
```

### Errors

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">Throws if the repository is bare, the index has unresolved conflicts, or a file is in the way of a<br>directory to check out.</p>
  </li>
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">Throws if the repository has linked worktrees and  <code>extensions.worktreeConfig</code>  is<br>not enabled.</p>
  </li>
</ul>