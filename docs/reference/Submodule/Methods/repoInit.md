# repoInit

Set up the subrepository for a submodule in preparation for clone.

This function can be called to init and set up a submodule repository
from a submodule in preparation to clone it from its remote.

## Signature

```ts
class Submodule {
  repoInit(
    options?: SubmoduleRepoInitOptions | null | undefined,
    signal?: AbortSignal | null | undefined,
  ): Promise<Repository>;
}
```

### Parameters

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">options</span><span class="param-type">SubmoduleRepoInitOptions | null</span>
    <br>
    <p class="param-description">Options for the repository.</p>
    <ul class="param-ul">
      <li class="param-li">
        <span class="param-name">useGitlink</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Whether the working directory contains a gitlink to a repository in <code>.git/modules</code>, instead of the repository itself. Default: <code>false</code>.</p>
      </li>
    </ul>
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