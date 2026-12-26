# init

Copy submodule info into ".git/config" file.

Just like "git submodule init", this copies information about the
submodule into ".git/config". You can use the accessor functions above
to alter the in-memory git_submodule object and control what is written
to the config, overriding what is in .gitmodules.

By default, existing entries will not be overwritten, but the `overwrite`
option forces them to be updated.

## Signature

```ts
class Submodule {
  init(
    options?: SubmoduleInitOptions | null | undefined,
    signal?: AbortSignal | null | undefined,
  ): Promise<void>;
}
```

### Parameters

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">options</span><span class="param-type">SubmoduleInitOptions | null</span>
    <br>
    <p class="param-description">Options for the initialization.</p>
    <ul class="param-ul">
      <li class="param-li">
        <span class="param-name">overwrite</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Overwrite entries that <code>.git/config</code> already has. Default: <code>false</code>.</p>
      </li>
    </ul>
  </li>
  <li class="param-li param-li-root">
    <span class="param-name">signal</span><span class="param-type">AbortSignal | null</span>
    <br>
    <p class="param-description">Optional AbortSignal to cancel the operation.</p>
  </li>
</ul>