# Blob

## content {#content}

Get the content of this blob.

```ts
content(): Uint8Array;
```

### Returns

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Uint8Array</span>
    <br>
    <p class="param-description">Content of this blob.</p>
  </li>
</ul>

## id {#id}

Get the id (SHA1) of a repository blob.

```ts
id(): string;
```

### Returns

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">string</span>
    <br>
    <p class="param-description">ID(SHA1) of a repository blob.</p>
  </li>
</ul>

## isBinary {#isBinary}

Determine if the blob content is most certainly binary or not.

```ts
isBinary(): boolean;
```

### Returns

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">boolean</span>
    <br>
    <p class="param-description"><code>true</code> if blob content is binary.</p>
  </li>
</ul>

## size {#size}

Get the size in bytes of the contents of this blob.

```ts
size(): number;
```

### Returns

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">number</span>
    <br>
    <p class="param-description">Size in bytes of the contents of this blob.</p>
  </li>
</ul>
