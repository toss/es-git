# isGitError

값이 es-git이 던진 `GitError`인지 확인해요.

## 시그니처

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

## 예제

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
