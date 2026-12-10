# state

현재 리포지토리의 상태를 반환해요.

## 시그니처

```ts
class Repository {
  state(): RepositoryState;
}
```

### 반환 값

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">RepositoryState</span>
    <br>
    <p class="param-description">현재 리포지토리의 상태를 반환해요.</p>
    <p class="param-description">사용 가능한 상태는 다음과 같아요:
      <code>clean</code>, <code>merge</code>, <code>revert</code>, <code>revertSequence</code>, <code>cherryPick</code>,<br>
      <code>cherryPickSequence</code>, <code>bisect</code>, <code>rebase</code>, <code>rebaseInteractive</code>, <code>rebaseMerge</code>,<br>
      <code>applyMailbox</code>, <code>applyMailboxOrRebase</code>.</p>
  </li>
</ul>