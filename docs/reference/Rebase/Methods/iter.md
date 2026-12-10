# iter

Returns an iterator that performs the remaining rebase operations.

Each step applies the next operation, exactly like `next()`: the
iterator and `next()` share the same position. A `Rebase` is itself
iterable, so `for (const op of rebase)` is equivalent to
`for (const op of rebase.iter())`.

## Signature

```ts
class Rebase {
  iter(): RebaseIter;
}
```

### Returns

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">RebaseIter</span>
    <br>
    <p class="param-description">Iterator over rebase operations. It throws if an operation fails.</p>
  </li>
</ul>