# pushUrl

Get the remote's push URL.

`pushurl()` is the deprecated name of this method.

## Signature

```ts
class Remote {
  pushUrl(): string | null;
}
```

### Returns

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">null | string</span>
    <br>
    <p class="param-description">Returns  <code>null</code>  if push url not exists.</p>
  </li>
</ul>

### Errors

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">Throws error if the URL is not valid utf-8.</p>
  </li>
</ul>