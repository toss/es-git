# isLocked

워크트리가 잠겨 있는지 확인해요.

## 시그니처

```ts
class Worktree {
  isLocked(): boolean;
}
```

### 반환 값

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">boolean</span>
    <br>
    <p class="param-description">워크트리가 잠겨 있으면 <code>true</code>, 아니면 <code>false</code>를 반환해요.</p>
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