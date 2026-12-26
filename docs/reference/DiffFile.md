# DiffFile

## exists {#exists}

Returns `true` if file exists at this side of the delta.

```ts
exists(): boolean;
```

### Returns

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">boolean</span>
    <br>
    <p class="param-description">Returns <code>true</code> if file exists at this side of the delta.</p>
  </li>
</ul>

## id {#id}

Returns the Oid of this item.

If this entry represents an absent side of a diff (e.g. the `oldFile`
of a `Added` delta), then the oid returned will be zeroes.

```ts
id(): string;
```

### Returns

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">string</span>
    <br>
    <p class="param-description">The Oid of this item.</p>
  </li>
</ul>

## isBinary {#isBinary}

Returns `true` if file(s) are treated as binary data.

```ts
isBinary(): boolean;
```

### Returns

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">boolean</span>
    <br>
    <p class="param-description">Returns <code>true</code> if file(s) are treated as binary data.</p>
  </li>
</ul>

## isValidId {#isValidId}

Returns `true` if `id` value is known correct.

```ts
isValidId(): boolean;
```

### Returns

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">boolean</span>
    <br>
    <p class="param-description">Returns <code>true</code> if <code>id</code> value is known correct.</p>
  </li>
</ul>

## mode {#mode}

Returns file mode.

```ts
mode(): FileMode;
```

### Returns

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">FileMode</span>
    <br>
    <p class="param-description">Valid modes for index and tree entries.</p>
  </li>
</ul>

## path {#path}

Returns the path of the entry relative to the working directory of the
repository.

```ts
path(): string | null;
```

### Returns

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">string | null</span>
    <br>
    <p class="param-description">Ths path of the entry relative to the working directory of the repository.</p>
  </li>
</ul>

## size {#size}

Returns the size of this entry, in bytes.

```ts
size(): number;
```

### Returns

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">number</span>
    <br>
    <p class="param-description">The size of this entry, in bytes.</p>
  </li>
</ul>
