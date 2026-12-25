# lockStatus

Get whether the worktree is locked, together with the reason it was locked for.

## Signature

```ts
class Worktree {
  lockStatus(): WorktreeLockStatus;
}
```

### Returns

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">WorktreeLockStatus</span>
    <br>
    <p class="param-description">Lock status of the worktree.</p>
    <ul class="param-ul">
      <li class="param-li">
        <span class="param-name">reason</span><span class="param-type">string</span>
        <br>
        <p class="param-description">Reason given when the worktree was locked, if any. Bytes that are not valid utf8 are replaced with U+FFFD.</p>
      </li>
      <li class="param-li">
        <span class="param-name">status</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">WorktreeLockStatusType</span>
        <br>
        <p class="param-description">Whether the worktree is locked.</p>
        <p class="param-description">Lock Status of a worktree</p>
      </li>
    </ul>
  </li>
</ul>

### Errors

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">Throws error if checking the lock status fails.</p>
  </li>
</ul>