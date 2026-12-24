# iter

이 Revwalk가 순회하는 커밋 ID의 이터레이터를 반환해요.

이터레이터는 이 Revwalk 자체를 진행시켜요. `next()`와 이터레이터는 같은 위치를 공유해요.
`Revwalk`도 그 자체로 이터러블이라서 `for (const oid of revwalk)`는 `for (const oid of revwalk.iter())`와 같아요.

## 시그니처

```ts
class Revwalk {
  iter(): RevwalkIter;
}
```

### 반환 값

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">RevwalkIter</span>
    <br>
    <p class="param-description">커밋 ID의 이터레이터예요. 순회에 실패하면 에러를 던져요.</p>
  </li>
</ul>

## 예제

```ts
import { openRepository } from 'es-git';

const repo = await openRepository('.');
for (const oid of repo.revwalk().pushHead()) {
  console.log(oid);
}
```
