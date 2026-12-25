# setI64

Set the value of an integer config variable in the config file with the
highest level (usually the local one).

## Signature

```ts
class Config {
  setI64(name: string, value: number): void;
}
```

### Parameters

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">name</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">string</span>
    <br>
    <p class="param-description">The name of config entry.</p>
  </li>
  <li class="param-li param-li-root">
    <span class="param-name">value</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">number</span>
    <br>
    <p class="param-description">The value of config entry. A fraction is dropped, and <code>NaN</code> and <code>Infinity</code> are stored as 0. Use <code>setString</code> for integers beyond <code>Number.MAX_SAFE_INTEGER</code>.</p>
  </li>
</ul>