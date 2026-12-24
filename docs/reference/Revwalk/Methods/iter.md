# iter

Returns an iterator over the commit IDs of this revwalk.

The iterator advances this revwalk: `next()` and the iterator share the
same position. A `Revwalk` is itself iterable, so `for (const oid of revwalk)`
is equivalent to `for (const oid of revwalk.iter())`.

## Signature

```ts
class Revwalk {
  iter(): RevwalkIter;
}
```

### Returns

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">RevwalkIter</span>
    <br>
    <p class="param-description">Iterator over commit IDs. It throws if the walk fails.</p>
  </li>
</ul>

## Examples

```ts
import { openRepository } from 'es-git';

const repo = await openRepository('.');
for (const oid of repo.revwalk().pushHead()) {
  console.log(oid);
}
```