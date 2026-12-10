# isGitError

Tests whether a value is a `GitError` thrown by es-git.

## Signature

```ts
function isGitError(value: unknown): value is GitError;
```

### Parameters

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">value</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">unknown</span>
    <br>
    <p class="param-description">Value to test, usually the error caught by <code>catch</code>.</p>
  </li>
</ul>

### Returns

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">value is GitError</span>
    <br>
    <p class="param-description"><code>true</code>  when  <code>value</code>  is a  <code>GitError</code> .</p>
  </li>
</ul>

## Examples

```ts
import { isGitError } from 'es-git';

try {
  repo.head();
} catch (e) {
  if (isGitError(e) && e.code === 'unbornBranch') {
    console.log('No commits yet');
  }
}
```