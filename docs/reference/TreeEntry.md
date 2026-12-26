# TreeEntry

## filemode {#filemode}

Get the UNIX file attributes of a tree entry.

```ts
filemode(): number;
```

### Returns

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">number</span>
    <br>
    <p class="param-description">UNIX file attributes of a tree entry.</p>
  </li>
</ul>

## id {#id}

Get the id of the object pointed by the entry.

```ts
id(): string;
```

### Returns

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">string</span>
    <br>
    <p class="param-description">ID of the object pointed by the entry.</p>
  </li>
</ul>

## name {#name}

Get the filename of a tree entry.

```ts
name(): string;
```

### Returns

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">string</span>
    <br>
    <p class="param-description">The filename of a tree entry.</p>
  </li>
</ul>

### Errors

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">Throws error if the name is not valid utf-8.</p>
  </li>
</ul>

## toObject {#toObject}

Convert a tree entry to the object it points to.

```ts
toObject(repo: Repository): GitObject;
```

### Parameters

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">repo</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">Repository</span>
    <br>
    <p class="param-description">Repository which this tree entry belongs to.</p>
  </li>
</ul>

### Returns

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">GitObject</span>
    <br>
    <p class="param-description">Git object that pointed by the entry.</p>
  </li>
</ul>

## type {#type}

Get the type of the object pointed by the entry.

```ts
type(): ObjectType | null;
```

### Returns

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">ObjectType | null</span>
    <br>
    <p class="param-description">The type of the object pointed by the entry.</p>
    <p class="param-description">- <code>Any</code> : Any kind of git object<br>- <code>Commit</code> : An object which corresponds to a git commit<br>- <code>Tree</code> : An object which corresponds to a git tree<br>- <code>Blob</code> : An object which corresponds to a git blob<br>- <code>Tag</code> : An object which corresponds to a git tag</p>
  </li>
</ul>
