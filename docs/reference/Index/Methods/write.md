# write

Write an existing index object from memory back to disk using an atomic
file lock.

## Signature

```ts
class Index {
  write(): void;
}
```

### Errors

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">Throws if another process changed the sparse checkout after the index was read, because this would undo it.<br>Call <code>read(true)</code> first, which discards unsaved changes.</p>
  </li>
</ul>