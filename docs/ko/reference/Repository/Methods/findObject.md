# findObject

리포지토리에서 특정 Git 개체를 조회해요.

## 시그니처

```ts
class Repository {
  findObject(oid: string): GitObject | null;
}
```

### 파라미터

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">oid</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">string</span>
    <br>
    <p class="param-description">Git object ID(SHA1) to lookup.</p>
  </li>
</ul>

### 반환 값

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">null | GitObject</span>
    <br>
    <p class="param-description">조회한 Git 개체예요. 개체가 존재하지 않으면 <code>null</code>을 반환해요.</p>
  </li>
</ul>

### 에러

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">그 밖의 이유로 실패하면 <code>getObject</code>와 같은 에러를 던져요. 예: 올바르지 않은 ID, 손상된 개체</p>
  </li>
</ul>