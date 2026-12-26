# sparseCheckoutReapply

작업 디렉터리와 skip-worktree 비트를 현재 스파스 체크아웃 패턴에 다시 맞춰요.

`git sparse-checkout reapply`와 같은 동작이에요. 로컬 변경 때문에 남겨 둔 파일을, 변경을 커밋하거나 버린 다음 지울 때
사용하세요.

실험 기능: 이 API는 마이너 릴리스에서 바뀔 수 있어요.

## 시그니처

```ts
class Repository {
  sparseCheckoutReapply(): SparseCheckoutResult;
}
```

### 반환 값

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">SparseCheckoutResult</span>
    <br>
    <p class="param-description">로컬 변경이 있어서 작업 디렉터리에 남겨 둔 파일.</p>
    <ul class="param-ul">
      <li class="param-li">
        <span class="param-name">keptPaths</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">string[]</span>
        <br>
        <p class="param-description">로컬 변경이 있어서 작업 디렉터리에 남겨 둔, 스파스 체크아웃 밖의 추적 파일. skip-worktree로 표시하지 않아요. 변경을 커밋하거나 버린 다음 <code>sparseCheckoutReapply()</code>를 호출하면 지워져요. 체크아웃할 디렉터리의 자리에 있는 파일도 들어 있어요. 이 파일을 옮긴 다음 <code>sparseCheckoutReapply()</code>를 호출하면 디렉터리를 체크아웃해요.</p>
        <p class="param-description">새 스파스 체크아웃 안에 있는 수정된 파일은 들어 있지 않아요. 그 파일은 그대로 남고 <code>statuses()</code>가 보고해요.</p>
      </li>
    </ul>
  </li>
</ul>

### 에러

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">스파스 체크아웃이 켜져 있지 않으면 에러를 던져요.</p>
  </li>
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">스파스 체크아웃이 콘 모드가 아니면 &quot;non-cone sparse checkout is not supported&quot; 에러를 던져요.</p>
  </li>
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">리포지토리가 bare이거나, 인덱스에 해결되지 않은 충돌이 있거나, 리베이스가 진행 중이면 에러를 던져요.</p>
  </li>
</ul>