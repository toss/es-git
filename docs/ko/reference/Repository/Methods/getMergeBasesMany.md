# getMergeBasesMany

커밋 목록이 주어졌을 때 모든 병합 베이스를 찾아요

커밋이 세 개 이상이면 `getMergeBaseMany`처럼 첫 번째 커밋을 나머지 커밋을 모두 병합한 가상의 커밋과 비교해요. 그래서 병합 베이스가 항상 모든 커밋의 조상인 것은 아니에요.

## 시그니처

```ts
class Repository {
  getMergeBasesMany(oids: string[]): string[];
}
```

### 파라미터

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">oids</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">string[]</span>
    <br>
    <p class="param-description">커밋의 OID들</p>
  </li>
</ul>

### 반환 값

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">string[]</span>
    <br>
    <p class="param-description">병합 베이스의 OID 목록이에요. 첫 번째 커밋과 나머지 커밋들 사이에 공통 조상이 없으면 빈 배열이에요.</p>
  </li>
</ul>