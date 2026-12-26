# open

Open the repository for a submodule.

This will only work if the submodule is checked out into the working
directory.

## Signature

```ts
class Submodule {
  open(options?: null | undefined, signal?: AbortSignal | null | undefined): Promise<Repository>;
}
```

### Parameters

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">options</span><span class="param-type">null</span>
    <br>
    <p class="param-description">Reserved for options. There are none yet, so pass <code>null</code> before a signal.</p>
  </li>
  <li class="param-li param-li-root">
    <span class="param-name">signal</span><span class="param-type">AbortSignal | null</span>
    <br>
    <p class="param-description">Optional AbortSignal to cancel the operation.</p>
  </li>
</ul>

### Returns

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Promise&lt;Repository&gt;</span>
    <br>
    <p class="param-description">The repository.</p>
  </li>
</ul>