# isLocked

Check if the worktree is locked.

## Signature

```ts
class Worktree {
  isLocked(): boolean;
}
```

### Returns

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">boolean</span>
    <br>
    <p class="param-description"><code>true</code> if the worktree is locked, <code>false</code> otherwise.</p>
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