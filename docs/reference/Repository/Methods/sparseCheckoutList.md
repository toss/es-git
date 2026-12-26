# sparseCheckoutList

List the directories of the current cone-mode sparse checkout.

This is the equivalent of `git sparse-checkout list`. Ancestor directories, whose direct
files are checked out implicitly, are not listed.

Experimental: this API may change in a minor release.

## Signature

```ts
class Repository {
  sparseCheckoutList(): string[];
}
```

### Returns

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">string[]</span>
    <br>
    <p class="param-description">Directories checked out in full, sorted.</p>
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
</ul>