# Error

## isGitError {#isGitError}

Tests whether a value is a `GitError` thrown by es-git.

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
    <p class="param-description"><code>true</code> when <code>value</code> is a <code>GitError</code>.</p>
  </li>
</ul>

### Examples

```ts
import { isGitError } from 'es-git';

try {
  repo.head();
} catch (e) {
  if (isGitError(e) && e.code === 'UnbornBranch') {
    console.log('No commits yet');
  }
}
```

## isPullConflictError {#isPullConflictError}

Tests whether a value is the error `Repository.pull()` rejects with when local changes or conflicts already in the
index are in the way.

A merge or rebase that stops on conflicts is not an error: `pull()` resolves with the status `Conflict`.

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
    <p class="param-description"><code>true</code> when <code>value</code> is a <code>PullConflictError</code>.</p>
  </li>
</ul>

### Examples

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

## isPushRejectedError {#isPushRejectedError}

Tests whether a value is the error `Remote.push()` rejects with when the remote rejects a reference.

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
    <p class="param-description"><code>true</code> when <code>value</code> is a <code>PushRejectedError</code>.</p>
  </li>
</ul>

### Examples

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
