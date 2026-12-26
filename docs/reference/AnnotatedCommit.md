# AnnotatedCommit

## id {#id}

Gets the commit ID that the given Annotated Commit refers to.

```ts
id(): string;
```

### Returns

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">string</span>
    <br>
    <p class="param-description">The commit ID that this Annotated Commit refers to.</p>
  </li>
</ul>

## refname {#refname}

Get the refname that the given Annotated Commit refers to.

```ts
refname(): string | null;
```

### Returns

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">string | null</span>
    <br>
    <p class="param-description">The refname that this Annotated Commit refers to. It is <code>null</code> if this<br>was created from a commit with <code>getAnnotatedCommit()</code>.</p>
  </li>
</ul>

### Errors

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">Throws error if the refname is not valid utf-8.</p>
  </li>
</ul>
