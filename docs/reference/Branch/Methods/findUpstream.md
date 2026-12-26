# findUpstream

Return the reference supporting the remote tracking branch, given a
local branch reference.

## Signature

```ts
class Branch {
  findUpstream(): Branch | null;
}
```

### Returns

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">null | Branch</span>
    <br>
    <p class="param-description">The reference supporting the remote tracking branch. Returns  <code>null</code>  if there is none:<br>no upstream is configured, the upstream does not exist in this repository, the remote is<br>configured as a URL, or this branch is itself a remote tracking branch.</p>
  </li>
</ul>

### Errors

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">Throws the same error as  <code>getUpstream</code>  for any other failure, such as an invalid upstream name.</p>
  </li>
</ul>