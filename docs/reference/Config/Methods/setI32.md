# setI32

Set the value of an integer config variable in the config file with the
highest level (usually the local one).

## Signature

```ts
class Config {
  setI32(name: string, value: number): void;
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
    <p class="param-description">The value of config entry. A fraction is dropped. Values outside the 32-bit range wrap around without an error; use <code>setI64</code> for them.</p>
  </li>
</ul>