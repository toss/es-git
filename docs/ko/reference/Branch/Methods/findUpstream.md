# findUpstream

해당 브랜치의 업스트림을 조회해요.

## 시그니처

```ts
class Branch {
  findUpstream(): Branch | null;
}
```

### 반환 값

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">null | Branch</span>
    <br>
    <p class="param-description">이 브랜치의 업스트림이에요. 업스트림이 없으면 <code>null</code>을 반환해요. 업스트림을 설정하지 않았거나, 업스트림이 이 리포지토리에 없거나, 리모트를 URL로 설정했거나, 이 브랜치가 리모트 추적 브랜치인 경우예요.</p>
  </li>
</ul>

### 에러

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">그 밖의 이유로 실패하면 <code>getUpstream</code>과 같은 에러를 던져요. 예: 올바르지 않은 업스트림 이름</p>
  </li>
</ul>