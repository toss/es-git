# Oid

## hashFileOid {#hashFileOid}

Hashes the content of the provided file as an object of the provided type,
and returns an Oid corresponding to the result. This does not store the object
inside any object database or repository.

```ts
function hashFileOid(objType: ObjectType, path: string): string;
```

### Parameters

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">objType</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">ObjectType</span>
    <br>
    <p class="param-description">Git object type.</p>
    <p class="param-description">- <code>Any</code> : Any kind of git object<br>- <code>Commit</code> : An object which corresponds to a git commit<br>- <code>Tree</code> : An object which corresponds to a git tree<br>- <code>Blob</code> : An object which corresponds to a git blob<br>- <code>Tag</code> : An object which corresponds to a git tag</p>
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

## hashObjectOid {#hashObjectOid}

Hashes the provided data as an object of the provided type, and returns
an Oid corresponding to the result. This does not store the object
inside any object database or repository.

```ts
function hashObjectOid(objType: ObjectType, bytes: Uint8Array): string;
```

### Parameters

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">objType</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">ObjectType</span>
    <br>
    <p class="param-description">Git object type.</p>
    <p class="param-description">- <code>Any</code> : Any kind of git object<br>- <code>Commit</code> : An object which corresponds to a git commit<br>- <code>Tree</code> : An object which corresponds to a git tree<br>- <code>Blob</code> : An object which corresponds to a git blob<br>- <code>Tag</code> : An object which corresponds to a git tag</p>
  </li>
  <li class="param-li param-li-root">
    <span class="param-name">bytes</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">Uint8Array</span>
    <br>
    <p class="param-description">Data to hash.</p>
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

## isValidOid {#isValidOid}

Check if given string is valid Oid.

```ts
function isValidOid(value: string): boolean;
```

### Parameters

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">value</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">string</span>
    <br>
    <p class="param-description">String to check if is valid Oid.</p>
  </li>
</ul>

### Returns

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">boolean</span>
    <br>
    <p class="param-description">Returns <code>false</code> if the string is empty, is longer than an object<br>ID, or contains any non-hex characters.</p>
  </li>
</ul>

## isZeroOid {#isZeroOid}

Test if this Oid is all zeros.

```ts
function isZeroOid(value: string): boolean;
```

### Parameters

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">value</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">string</span>
    <br>
    <p class="param-description">String to check if is zero Oid.</p>
  </li>
</ul>

### Returns

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">boolean</span>
    <br>
    <p class="param-description">Returns <code>true</code> if the string is zero Oid.</p>
  </li>
</ul>

### Examples

```ts
import { zeroOid, isZeroOid } from 'es-git';

console.assert(isZeroOid(zeroOid());
```

## zeroOid {#zeroOid}

Creates an all zero Oid structure.

```ts
function zeroOid(): string;
```

### Returns

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">string</span>
    <br>
    <p class="param-description">Zero Oid string.</p>
  </li>
</ul>
