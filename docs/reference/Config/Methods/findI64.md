# findI64

Find the value of an integer config variable.

All config files will be looked into, in the order of their defined
level. A higher level means a higher priority. The first occurrence of
the variable will be returned here.

## Signature

```ts
class Config {
  findI64(name: string): number | null;
}
```

### Parameters

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">name</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">string</span>
    <br>
    <p class="param-description">The name of config entry.</p>
  </li>
</ul>

### Returns

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">number | null</span>
    <br>
    <p class="param-description">The value of an integer config variable. Rounded when beyond<br> <code>Number.MAX_SAFE_INTEGER</code> ; use  <code>getString</code>  for the exact value. Returns  <code>null</code>  if the variable is not set.</p>
  </li>
</ul>

### Errors

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">Throws the same error as  <code>getI64</code>  for any other failure, such as a value that is not an integer.</p>
  </li>
</ul>