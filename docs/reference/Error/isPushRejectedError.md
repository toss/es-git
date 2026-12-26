# isPushRejectedError

Tests whether a value is the error `Remote.push()` rejects with when the remote rejects a reference.

## Signature

```ts
function isPushRejectedError(value: unknown): value is PushRejectedError;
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
    <span class="param-type">value is PushRejectedError</span>
    <br>
    <p class="param-description"><code>true</code>  when  <code>value</code>  is a  <code>PushRejectedError</code> .</p>
  </li>
</ul>

## Examples

```ts
import { isPushRejectedError } from 'es-git';

try {
  await remote.push(['refs/heads/main']);
} catch (e) {
  if (isPushRejectedError(e)) {
    for (const { refname, status } of e.references) {
      console.log(refname, status);
    }
  }
}
```
