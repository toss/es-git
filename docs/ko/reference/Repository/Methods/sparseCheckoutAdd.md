# sparseCheckoutAdd

현재 콘 모드 스파스 체크아웃에 디렉터리를 추가해요.

`git sparse-checkout add <directories>`와 같은 동작이에요.

실험 기능: 이 API는 마이너 릴리스에서 바뀔 수 있어요.

## 시그니처

```ts
class Repository {
  sparseCheckoutAdd(directories: string[]): SparseCheckoutResult;
}
```

### 파라미터

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">directories</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">string[]</span>
    <br>
    <p class="param-description">추가할 디렉터리. 리포지토리 루트 기준의 상대 경로이고 <code>/</code>로 구분해요.</p>
  </li>
</ul>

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
    <p class="param-description">기존 스파스 체크아웃이 콘 모드가 아니면 &quot;non-cone sparse checkout is not supported&quot; 에러를 던져요.</p>
  </li>
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description"><code>sparseCheckoutSet()</code>과 같은 이유로 에러를 던져요.</p>
  </li>
</ul>