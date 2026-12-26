# Error

## isGitError {#isGitError}

값이 es-git이 던진 `GitError`인지 확인해요.

```ts
function isGitError(value: unknown): value is GitError;
```

### 파라미터

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">value</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">unknown</span>
    <br>
    <p class="param-description">확인할 값이에요. 보통 <code>catch</code>로 잡은 에러예요.</p>
  </li>
</ul>

### 반환 값

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">value is GitError</span>
    <br>
    <p class="param-description"><code>value</code>가 <code>GitError</code>이면 <code>true</code>를 반환해요.</p>
  </li>
</ul>

### 예제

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

로컬 변경사항이나 인덱스에 남아 있는 충돌 때문에 `Repository.pull()`이 던진 에러인지 확인해요.

머지나 리베이스가 충돌로 멈춘 것은 에러가 아니에요. 이때 `pull()`은 `Conflict` 상태를 돌려줘요.

```ts
function isPullConflictError(value: unknown): value is PullConflictError;
```

### 파라미터

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">value</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">unknown</span>
    <br>
    <p class="param-description">확인할 값이에요. 보통 <code>catch</code>로 잡은 에러예요.</p>
  </li>
</ul>

### 반환 값

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">value is PullConflictError</span>
    <br>
    <p class="param-description"><code>value</code>가 <code>PullConflictError</code>이면 <code>true</code>를 반환해요.</p>
  </li>
</ul>

### 예제

```ts
import { isPullConflictError } from 'es-git';

try {
  await repo.pull();
} catch (e) {
  if (isPullConflictError(e) && e.code === 'LocalChangesConflict') {
    console.log('먼저 커밋하거나 stash할 파일:', e.conflicts);
  }
}
```

## isPushRejectedError {#isPushRejectedError}

리모트가 레퍼런스를 거부해서 `Remote.push()`가 던진 에러인지 확인해요.

```ts
function isPushRejectedError(value: unknown): value is PushRejectedError;
```

### 파라미터

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">value</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">unknown</span>
    <br>
    <p class="param-description">확인할 값이에요. 보통 <code>catch</code>로 잡은 에러예요.</p>
  </li>
</ul>

### 반환 값

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">value is PushRejectedError</span>
    <br>
    <p class="param-description"><code>value</code>가 <code>PushRejectedError</code>이면 <code>true</code>를 반환해요.</p>
  </li>
</ul>

### 예제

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
