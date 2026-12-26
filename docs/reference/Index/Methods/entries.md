# entries

Get an iterator over the entries in this index.

## Signature

```ts
class Index {
  entries(): IndexEntries;
}
```

### Returns

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">IndexEntries</span>
    <br>
    <p class="param-description">An iterator over the entries in this index.</p>
  </li>
</ul>

### Errors

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">The iterator throws an  <code>InvalidTime</code>  error at an entry whose time cannot be represented as a  <code>Date</code> . To go on<br>with the entries after it, loop over the same iterator again.</p>
  </li>
</ul>