# reload

Reread submodule info from config, index, and `HEAD`.

Call this to reread cached submodule information for this submodule if
you have reason to believe that it has changed.

## Signature

```ts
class Submodule {
  reload(
    options?: SubmoduleReloadOptions | null | undefined,
    signal?: AbortSignal | null | undefined,
  ): Promise<void>;
}
```

### Parameters

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">options</span><span class="param-type">SubmoduleReloadOptions | null</span>
    <br>
    <p class="param-description">Options for the reload.</p>
    <ul class="param-ul">
      <li class="param-li">
        <span class="param-name">force</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Reload the data even if it doesn&#39;t seem out of date. Default: <code>false</code>.</p>
      </li>
    </ul>
  </li>
  <li class="param-li param-li-root">
    <span class="param-name">signal</span><span class="param-type">AbortSignal | null</span>
    <br>
    <p class="param-description">Optional AbortSignal to cancel the operation.</p>
  </li>
</ul>