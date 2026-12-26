# Mailmap

## createMailmapFromBuffer {#createMailmapFromBuffer}

Create a mailmap from the contents of a string.

The format of the string should follow the rules of the mailmap file:
```
# Comment line (ignored)
Seokju Me <seokju.me@toss.im> Seokju Na <seokju.me@gmail.com>
```

```ts
function createMailmapFromBuffer(content: string): Mailmap;
```

### Parameters

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">content</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">string</span>
    <br>
    <p class="param-description">Content of the mailmap file</p>
  </li>
</ul>

### Returns

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Mailmap</span>
    <br>
    <p class="param-description">A new mailmap object</p>
  </li>
</ul>

### Errors

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">An error if operation failed</p>
  </li>
</ul>

## addEntry {#addEntry}

Add a new Mailmap entry.

Maps an author/committer (specified by `replace_name` and `replace_email`)
to the specified real name and email. The `replace_email` is required but
the other parameters can be null.

If both `replace_name` and `replace_email` are provided, then the entry will
apply to those who match both. If only `replace_name` is provided,
it will apply to anyone with that name, regardless of email. If only
`replace_email` is provided, it will apply to anyone with that email,
regardless of name.

```ts
addEntry(entry: AddMailmapEntryData): void;
```

### Parameters

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">entry</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">AddMailmapEntryData</span>
    <br>
    <p class="param-description">The mailmap entry data.</p>
    <ul class="param-ul">
      <li class="param-li">
        <span class="param-name">realEmail</span><span class="param-type">string</span>
        <br>
      </li>
      <li class="param-li">
        <span class="param-name">realName</span><span class="param-type">string</span>
        <br>
      </li>
      <li class="param-li">
        <span class="param-name">replaceEmail</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">string</span>
        <br>
      </li>
      <li class="param-li">
        <span class="param-name">replaceName</span><span class="param-type">string</span>
        <br>
      </li>
    </ul>
  </li>
</ul>

### Returns

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">void</span>
    <br>
  </li>
</ul>

### Errors

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">An error if the operation failed.</p>
  </li>
</ul>

## resolveSignature {#resolveSignature}

Resolve a signature to its canonical form using a mailmap.

Returns a new signature with the canonical name and email.

```ts
resolveSignature(signature: SignaturePayload): Signature;
```

### Parameters

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">signature</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">SignaturePayload</span>
    <br>
    <p class="param-description">Signature to resolve</p>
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
</ul>

### Returns

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Signature</span>
    <br>
    <p class="param-description">The resolved signature with canonical name and email</p>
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

### Errors

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">An error if the operation failed.</p>
  </li>
</ul>
