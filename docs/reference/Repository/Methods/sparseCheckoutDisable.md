# sparseCheckoutDisable

Turn off sparse checkout and check out every file.

This is the equivalent of `git sparse-checkout disable`: it clears the skip-worktree bit on
every index entry, checks out the files that were excluded and sets `core.sparseCheckout`
to `false`. The pattern file is left in place.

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
    <p class="param-description">Throws if the repository is bare or the index has unresolved conflicts.</p>
  </li>
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">Throws if the repository has linked worktrees and  <code>extensions.worktreeConfig</code>  is<br>not enabled.</p>
  </li>
</ul>