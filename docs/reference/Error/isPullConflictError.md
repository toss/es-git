# isPullConflictError

Tests whether a value is the error `Repository.pull()` rejects with when local changes or conflicts already in the
index are in the way.

A merge or rebase that stops on conflicts is not an error: `pull()` resolves with the status `Conflict`.

## Signature

```ts
function isPullConflictError(value: unknown): value is PullConflictError;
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
    <span class="param-type">value is PullConflictError</span>
    <br>
    <p class="param-description"><code>true</code>  when  <code>value</code>  is a  <code>PullConflictError</code> .</p>
  </li>
</ul>

## Examples

```ts
import { isPullConflictError } from 'es-git';

try {
  await repo.pull();
} catch (e) {
  if (isPullConflictError(e) && e.code === 'LocalChangesConflict') {
    console.log('Commit or stash these files first:', e.conflicts);
  }
}
```
