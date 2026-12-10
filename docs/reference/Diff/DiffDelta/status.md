# status

Returns the status of this entry.

## Signature

```ts
class DiffDelta {
  status(): DeltaType;
}
```

### Returns

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">DeltaType</span>
    <br>
    <p class="param-description">The status of this entry.</p>
    <p class="param-description">- <code>unmodified</code> : No changes.<br>- <code>added</code> : Entry does not exist in an old version.<br>- <code>deleted</code> : Entry does not exist in a new version.<br>- <code>modified</code> : Entry content changed between old and new.<br>- <code>renamed</code> : Entry was renamed between old and new.<br>- <code>copied</code> : Entry was copied from another old entry.<br>- <code>ignored</code> : Entry is ignored item in workdir.<br>- <code>untracked</code> : Entry is untracked item in workdir.<br>- <code>typechange</code> : Type of entry changed between old and new.<br>- <code>unreadable</code> : Entry is unreadable.<br>- <code>conflicted</code> : Entry in the index is conflicted.</p>
  </li>
</ul>