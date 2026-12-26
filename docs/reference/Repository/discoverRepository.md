# discoverRepository

Attempt to open an already-existing repository at or above `path`.

This starts at `path` and looks up the filesystem hierarchy
until it finds a repository.

## Signature

```ts
function discoverRepository(
  path: string,
  options?: DiscoverRepositoryOptions | null | undefined,
  signal?: AbortSignal | null | undefined,
): Promise<Repository>;
```

### Parameters

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">path</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">string</span>
    <br>
    <p class="param-description">Directory path to discover repository.</p>
  </li>
  <li class="param-li param-li-root">
    <span class="param-name">options</span><span class="param-type">DiscoverRepositoryOptions | null</span>
    <br>
    <p class="param-description">Options that limit the search.</p>
    <ul class="param-ul">
      <li class="param-li">
        <span class="param-name">ceilingDirs</span><span class="param-type">string[]</span>
        <br>
        <p class="param-description">Absolute paths that the search through parent directories will stop before entering. Relative paths are ignored.</p>
      </li>
      <li class="param-li">
        <span class="param-name">crossFs</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Whether the search through parent directories continues across filesystem boundaries (detected when the stat st_dev field changes). Unlike for <code>openRepository()</code>, the default is <code>true</code>.</p>
      </li>
    </ul>
  </li>
  <li class="param-li param-li-root">
    <span class="param-name">signal</span><span class="param-type">AbortSignal | null</span>
    <br>
    <p class="param-description">Abort signal.</p>
  </li>
</ul>

### Returns

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Promise&lt;Repository&gt;</span>
    <br>
    <p class="param-description">Git repository.</p>
  </li>
</ul>