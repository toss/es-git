# Tag

## isValidTagName {#isValidTagName}

Determine whether a tag name is valid, meaning that (when prefixed with refs/tags/) that
it is a valid reference name, and that any additional tag name restrictions are imposed
(eg, it cannot start with a -).

```ts
function isValidTagName(tagName: string): boolean;
```

### Parameters

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">tagName</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">string</span>
    <br>
    <p class="param-description">Tag name to check if it is valid.</p>
  </li>
</ul>

### Returns

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">boolean</span>
    <br>
    <p class="param-description">Returns <code>true</code> if tag name is valid.</p>
  </li>
</ul>

## id {#id}

Get the id (SHA1) of a repository tag.

```ts
id(): string;
```

### Returns

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">string</span>
    <br>
    <p class="param-description">ID(SHA1) of this tag.</p>
  </li>
</ul>

## message {#message}

Get the message of a tag.

```ts
message(): string | null;
```

### Returns

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">string | null</span>
    <br>
    <p class="param-description">Returns <code>null</code> if there is no message or if it is not valid utf8.</p>
  </li>
</ul>

## name {#name}

Get the name of a tag.

```ts
name(): string;
```

### Returns

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">string</span>
    <br>
    <p class="param-description">Name of tag.</p>
  </li>
</ul>

### Errors

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">Throws error if it is not valid utf8.</p>
  </li>
</ul>

## peel {#peel}

Recursively peel a tag until a non tag Git object is found.

```ts
peel(): GitObject;
```

### Returns

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">GitObject</span>
    <br>
    <p class="param-description">Git object for this tag.</p>
  </li>
</ul>

## tagger {#tagger}

Get the tagger (author) of a tag.

```ts
tagger(): Signature | null;
```

### Returns

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Signature | null</span>
    <br>
    <p class="param-description">If the author is unspecified, then <code>null</code> is returned.</p>
    <ul class="param-ul">
      <li class="param-li">
        <span class="param-name">email</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">string</span>
        <br>
        <p class="param-description">Email on the signature.</p>
      </li>
      <li class="param-li">
        <span class="param-name">name</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">string</span>
        <br>
        <p class="param-description">Name on the signature.</p>
      </li>
      <li class="param-li">
        <span class="param-name">offset</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">number</span>
        <br>
        <p class="param-description">Timezone offset in minutes east of UTC, e.g. <code>540</code> for <code>+09:00</code> and <code>-300</code> for <code>-05:00</code>.</p>
      </li>
      <li class="param-li">
        <span class="param-name">timestamp</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">number</span>
        <br>
        <p class="param-description">Seconds since the Unix epoch (UTC).</p>
      </li>
    </ul>
  </li>
</ul>

## target {#target}

Get the tagged object of a tag.

This method performs a repository lookup for the given object and
returns it.

```ts
target(): GitObject;
```

### Returns

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">GitObject</span>
    <br>
    <p class="param-description">Tagged git object of a tag.</p>
  </li>
</ul>

## targetId {#targetId}

Get the OID of the tagged object of a tag.

```ts
targetId(): string;
```

### Returns

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">string</span>
    <br>
    <p class="param-description">OID of the tagged object of a tag.</p>
  </li>
</ul>

## targetType {#targetType}

Get the ObjectType of the tagged object of a tag.

```ts
targetType(): ObjectType | null;
```

### Returns

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">ObjectType | null</span>
    <br>
    <p class="param-description">ObjectType of the tagged object of a tag.</p>
    <p class="param-description">- <code>Any</code> : Any kind of git object<br>- <code>Commit</code> : An object which corresponds to a git commit<br>- <code>Tree</code> : An object which corresponds to a git tree<br>- <code>Blob</code> : An object which corresponds to a git blob<br>- <code>Tag</code> : An object which corresponds to a git tag</p>
  </li>
</ul>
