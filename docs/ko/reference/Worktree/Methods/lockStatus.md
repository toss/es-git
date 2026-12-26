# lockStatus

워크트리가 잠겨 있는지와 잠근 이유를 가져와요.

## 시그니처

```ts
class Worktree {
  lockStatus(): WorktreeLockStatus;
}
```

### 반환 값

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">WorktreeLockStatus</span>
    <br>
    <p class="param-description">워크트리의 잠금 상태.</p>
    <ul class="param-ul">
      <li class="param-li">
        <span class="param-name">reason</span><span class="param-type">string</span>
        <br>
        <p class="param-description">워크트리를 잠글 때 남긴 이유예요. 이유가 없으면 값이 없어요. 올바른 UTF-8이 아닌 바이트는 U+FFFD로 바뀌어요.</p>
      </li>
      <li class="param-li">
        <span class="param-name">status</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">WorktreeLockStatusType</span>
        <br>
        <p class="param-description">워크트리가 잠겨 있는지를 나타내요.</p>
        <p class="param-description">워크트리의 잠금 상태.</p>
      </li>
    </ul>
  </li>
</ul>

### 에러

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">잠금 상태 확인에 실패하면 오류를 발생시켜요.</p>
  </li>
</ul>