# isPushRejectedError

리모트가 레퍼런스를 거부해서 `Remote.push()`가 던진 에러인지 확인해요.

## 시그니처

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

## 예제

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
