# state

Returns the current state of this repository.

## Signature

```ts
class Repository {
  state(): RepositoryState;
}
```

### Returns

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">RepositoryState</span>
    <br>
    <p class="param-description">The current state of this repository.</p>
    <p class="param-description">Available states are <code>clean</code>, <code>merge</code>, <code>revert</code>, <code>revertSequence</code>, <code>cherryPick</code>,<br><code>cherryPickSequence</code>, <code>bisect</code>, <code>rebase</code>, <code>rebaseInteractive</code>, <code>rebaseMerge</code>,<br><code>applyMailbox</code>, <code>applyMailboxOrRebase</code>.</p>
  </li>
</ul>

## Examples

```ts
import { openRepository } from 'es-git';

const repo = await openRepository('./repo');
console.log(repo.state()); // e.g., 'clean'
// After a revert/merge/cherry-pick, state can be 'revert'/'merge' etc.
// Use repo.cleanupState() to return to 'clean' when done handling.
```