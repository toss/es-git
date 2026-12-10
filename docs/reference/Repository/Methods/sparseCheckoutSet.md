# sparseCheckoutSet

Check out only the given directories, using a cone-mode sparse checkout.

This is the equivalent of `git sparse-checkout set --cone <directories>`, and writes the
same state: `core.sparseCheckout` and `core.sparseCheckoutCone` in the config,
`info/sparse-checkout` in the git directory, and the skip-worktree bit on every index entry
outside the cone. Files at the repository root, files directly inside each ancestor of a
given directory, and everything under the given directories stay checked out.

The config is written to `config.worktree` when `extensions.worktreeConfig` is enabled, and
to the repository config otherwise. This method never enables the extension itself.

Excluded files with local modifications stay in the working directory and are returned in
`keptPaths`, like git does.

## Signature

```ts
class Repository {
  sparseCheckoutSet(directories: string[]): SparseCheckoutResult;
}
```

### Parameters

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">directories</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">string[]</span>
    <br>
    <p class="param-description">Directories to check out, relative to the repository root and separated by <code>/</code>. Pass an empty array to check out only the files at the root.</p>
  </li>
</ul>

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
        <p class="param-description">Tracked files outside the sparse checkout that were left in the working directory because they have local modifications. They are not marked skip-worktree. Commit or discard the changes, then call <code>sparseCheckoutReapply()</code> to remove them.</p>
      </li>
    </ul>
  </li>
</ul>

### Errors

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">Throws if a directory is absolute, empty, contains a backslash, or contains  <code>.</code>  or<br> <code>..</code>  segments.</p>
  </li>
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

## Examples

```ts
import { openRepository } from 'es-git';

const repo = await openRepository('.');
const { keptPaths } = repo.sparseCheckoutSet(['packages/app', 'packages/shared']);
```