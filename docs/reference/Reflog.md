# Reflog

## append {#append}

Append a new entry to the reflog.

```ts
append(newOid: string, committer: SignaturePayload, msg?: string | null | undefined): void;
```

### Parameters

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">newOid</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">string</span>
    <br>
    <p class="param-description">New object ID (SHA1) for this reflog entry.</p>
  </li>
  <li class="param-li param-li-root">
    <span class="param-name">committer</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">SignaturePayload</span>
    <br>
    <p class="param-description">Committer signature for this reflog entry.</p>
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
        <span class="param-name">offset</span><span class="param-type">number</span>
        <br>
        <p class="param-description">Timezone offset in minutes east of UTC, e.g. <code>540</code> for <code>+09:00</code> and <code>-300</code> for <code>-05:00</code>. Must be an integer from <code>-899</code> to <code>899</code> (<code>-14:59</code> to <code>+14:59</code>). Defaults to the local timezone offset when <code>timestamp</code> is omitted too, and to <code>0</code> otherwise.</p>
      </li>
      <li class="param-li">
        <span class="param-name">timestamp</span><span class="param-type">number</span>
        <br>
        <p class="param-description">Seconds since the Unix epoch (UTC). Must be an integer from <code>0</code> to <code>4294967295</code>. Defaults to the current time.</p>
      </li>
    </ul>
  </li>
  <li class="param-li param-li-root">
    <span class="param-name">msg</span><span class="param-type">string | null</span>
    <br>
    <p class="param-description">Optional message for this reflog entry.</p>
  </li>
</ul>

### Errors

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">Throws error if the OID is invalid, the committer signature is invalid, or if appending fails.</p>
  </li>
</ul>

## get {#get}

Get a reflog entry by index.

```ts
get(i: number): ReflogEntry | null;
```

### Parameters

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">i</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">number</span>
    <br>
    <p class="param-description">Index of the entry to get.</p>
  </li>
</ul>

### Returns

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">ReflogEntry | null</span>
    <br>
    <p class="param-description">Reflog entry at the given index. Returns <code>null</code> if the index is out of bounds.</p>
  </li>
</ul>

## isEmpty {#isEmpty}

Check if the reflog is empty.

```ts
isEmpty(): boolean;
```

### Returns

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">boolean</span>
    <br>
    <p class="param-description"><code>true</code> if the reflog is empty, <code>false</code> otherwise.</p>
  </li>
</ul>

## iter {#iter}

Create an iterator over the entries in the reflog.

```ts
iter(): ReflogIter;
```

### Returns

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">ReflogIter</span>
    <br>
    <p class="param-description">Iterator over the reflog entries.</p>
  </li>
</ul>

### Errors

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">Throws error if the reflog cannot be accessed.</p>
  </li>
</ul>

## len {#len}

Get the number of entries in the reflog.

```ts
len(): number;
```

### Returns

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">number</span>
    <br>
    <p class="param-description">Number of entries in the reflog.</p>
  </li>
</ul>

## remove {#remove}

Remove an entry from the reflog.

```ts
remove(i: number, rewritePreviousEntry?: boolean): void;
```

### Parameters

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">i</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">number</span>
    <br>
    <p class="param-description">Index of the entry to remove.</p>
  </li>
  <li class="param-li param-li-root">
    <span class="param-name">rewritePreviousEntry</span><span class="param-type">boolean | null</span>
    <br>
    <p class="param-description">Whether to rewrite the previous entry. Defaults to <code>false</code>.</p>
  </li>
</ul>

### Errors

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">Throws error if the index is invalid or if removal fails.</p>
  </li>
</ul>

## write {#write}

Write the reflog to disk.

```ts
write(): void;
```

### Errors

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">Throws error if writing fails.</p>
  </li>
</ul>
