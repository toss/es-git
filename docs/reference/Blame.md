# Blame

## buffer {#buffer}

Generates blame information from an in-memory buffer

```ts
buffer(buffer: Uint8Array): Blame;
```

### Parameters

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">buffer</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">Uint8Array</span>
    <br>
    <p class="param-description">File content to blame</p>
  </li>
</ul>

### Returns

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Blame</span>
    <br>
    <p class="param-description">A new Blame object for the buffer content</p>
  </li>
</ul>

### Examples

```ts
const buffer = Buffer.from('modified content');
const bufferBlame = blame.buffer(buffer);
```

## getHunkByIndex {#getHunkByIndex}

Gets blame information for the specified index

```ts
getHunkByIndex(index: number): BlameHunk;
```

### Parameters

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">index</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">number</span>
    <br>
    <p class="param-description">Index of the hunk to get (0-based)</p>
  </li>
</ul>

### Returns

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">BlameHunk</span>
    <br>
    <p class="param-description">Blame information for the specified index</p>
    <ul class="param-ul">
      <li class="param-li">
        <span class="param-name">finalCommitId</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">string</span>
        <br>
        <p class="param-description">The oid of the commit where this line was last changed.</p>
      </li>
      <li class="param-li">
        <span class="param-name">finalSignature</span><span class="param-type">Signature</span>
        <br>
        <p class="param-description">The signature of the commit where this line was last changed.</p>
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
      <li class="param-li">
        <span class="param-name">finalStartLineNumber</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">number</span>
        <br>
        <p class="param-description">The 1-based line number in the final file where this hunk starts.</p>
      </li>
      <li class="param-li">
        <span class="param-name">isBoundary</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">boolean</span>
        <br>
        <p class="param-description">True if the hunk has been determined to be a boundary commit (the commit when the file was first introduced to the repository).</p>
      </li>
      <li class="param-li">
        <span class="param-name">linesInHunk</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">number</span>
        <br>
        <p class="param-description">The number of lines in this hunk.</p>
      </li>
      <li class="param-li">
        <span class="param-name">origCommitId</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">string</span>
        <br>
        <p class="param-description">The oid of the commit where this line was originally written.</p>
      </li>
      <li class="param-li">
        <span class="param-name">origSignature</span><span class="param-type">Signature</span>
        <br>
        <p class="param-description">The signature of the commit where this line was originally written.</p>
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
      <li class="param-li">
        <span class="param-name">origStartLineNumber</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">number</span>
        <br>
        <p class="param-description">The 1-based line number in the original file where this hunk starts.</p>
      </li>
      <li class="param-li">
        <span class="param-name">path</span><span class="param-type">string</span>
        <br>
        <p class="param-description">The path to the file where this line was originally written.</p>
      </li>
    </ul>
  </li>
</ul>

### Errors

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">If no hunk is found at the index</p>
  </li>
</ul>

## getHunkByLine {#getHunkByLine}

Gets blame information for the specified line

```ts
getHunkByLine(line: number): BlameHunk;
```

### Parameters

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">line</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">number</span>
    <br>
    <p class="param-description">Line number to get blame information for (1-based)</p>
  </li>
</ul>

### Returns

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">BlameHunk</span>
    <br>
    <p class="param-description">Blame information for the specified line</p>
    <ul class="param-ul">
      <li class="param-li">
        <span class="param-name">finalCommitId</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">string</span>
        <br>
        <p class="param-description">The oid of the commit where this line was last changed.</p>
      </li>
      <li class="param-li">
        <span class="param-name">finalSignature</span><span class="param-type">Signature</span>
        <br>
        <p class="param-description">The signature of the commit where this line was last changed.</p>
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
      <li class="param-li">
        <span class="param-name">finalStartLineNumber</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">number</span>
        <br>
        <p class="param-description">The 1-based line number in the final file where this hunk starts.</p>
      </li>
      <li class="param-li">
        <span class="param-name">isBoundary</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">boolean</span>
        <br>
        <p class="param-description">True if the hunk has been determined to be a boundary commit (the commit when the file was first introduced to the repository).</p>
      </li>
      <li class="param-li">
        <span class="param-name">linesInHunk</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">number</span>
        <br>
        <p class="param-description">The number of lines in this hunk.</p>
      </li>
      <li class="param-li">
        <span class="param-name">origCommitId</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">string</span>
        <br>
        <p class="param-description">The oid of the commit where this line was originally written.</p>
      </li>
      <li class="param-li">
        <span class="param-name">origSignature</span><span class="param-type">Signature</span>
        <br>
        <p class="param-description">The signature of the commit where this line was originally written.</p>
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
      <li class="param-li">
        <span class="param-name">origStartLineNumber</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">number</span>
        <br>
        <p class="param-description">The 1-based line number in the original file where this hunk starts.</p>
      </li>
      <li class="param-li">
        <span class="param-name">path</span><span class="param-type">string</span>
        <br>
        <p class="param-description">The path to the file where this line was originally written.</p>
      </li>
    </ul>
  </li>
</ul>

### Errors

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">If no hunk is found for the line</p>
  </li>
</ul>

## getHunkCount {#getHunkCount}

Gets the number of hunks in the blame result

```ts
getHunkCount(): number;
```

### Returns

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">number</span>
    <br>
    <p class="param-description">The number of hunks in the blame result</p>
  </li>
</ul>

## isEmpty {#isEmpty}

Checks if the blame result is empty

```ts
isEmpty(): boolean;
```

### Returns

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">boolean</span>
    <br>
    <p class="param-description">True if the blame result contains no hunks</p>
  </li>
</ul>

## iter {#iter}

Gets all blame hunks as an iterator

```ts
iter(): Generator<BlameHunk>;
```

### Returns

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">BlameHunks</span>
    <br>
    <p class="param-description">Iterator of all blame hunks</p>
  </li>
</ul>

### Examples

```ts
// Using for...of loop
for (const hunk of blame.iter()) {
  console.log(hunk.finalCommitId);
}

// Using spread operator to collect all hunks
const hunks = [...blame.iter()];
```

## iterByLine {#iterByLine}

Collects blame hunks by scanning file lines as an iterator

```ts
iterByLine(): Generator<BlameHunk>;
```

### Returns

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">BlameHunksByLine</span>
    <br>
    <p class="param-description">Iterator of blame hunks collected by line scanning</p>
  </li>
</ul>

### Examples

```ts
// Using for...of loop
for (const hunk of blame.iterByLine()) {
  console.log(hunk.finalCommitId);
}

// Using spread operator to collect all hunks
const hunks = [...blame.iterByLine()];
```
