# iter

남은 리베이스 작업을 수행하는 이터레이터를 반환해요.

각 단계는 `next()`와 똑같이 다음 작업을 적용해요. 이터레이터와 `next()`는 같은 위치를 공유해요.
`Rebase`도 그 자체로 이터러블이라서 `for (const op of rebase)`는 `for (const op of rebase.iter())`와 같아요.

## 시그니처

```ts
class Rebase {
  iter(): RebaseIter;
}
```

### 반환 값

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">RebaseIter</span>
    <br>
    <p class="param-description">리베이스 작업의 이터레이터예요. 작업에 실패하면 에러를 던져요.</p>
  </li>
</ul>
