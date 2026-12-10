# hashFileOid

Hashes the content of the provided file as an object of the provided type,
and returns an Oid corresponding to the result. This does not store the object
inside any object database or repository.

## Signature

```ts
function hashFileOid(objType: ObjectType, path: string): string;
```

### Parameters

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">objType</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">ObjectType</span>
    <br>
    <p class="param-description">Git object type.</p>
    <p class="param-description">- <code>any</code> : Any kind of git object<br>- <code>commit</code> : An object which corresponds to a git commit<br>- <code>tree</code> : An object which corresponds to a git tree<br>- <code>blob</code> : An object which corresponds to a git blob<br>- <code>tag</code> : An object which corresponds to a git tag</p>
  </li>
  <li class="param-li param-li-root">
    <span class="param-name">path</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">string</span>
    <br>
    <p class="param-description">File path to make hash.</p>
  </li>
</ul>

### Returns

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">string</span>
    <br>
    <p class="param-description">Hashed string.</p>
  </li>
</ul>