# isSparseCheckout

Check whether sparse checkout is enabled, that is whether `core.sparseCheckout` is `true`.

Experimental: this API may change in a minor release.

## Signature

```ts
class Repository {
  isSparseCheckout(): boolean;
}
```

### Returns

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">boolean</span>
    <br>
    <p class="param-description"><code>true</code>  if sparse checkout is enabled, whether es-git or git set it up.</p>
  </li>
</ul>