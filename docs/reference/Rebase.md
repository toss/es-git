# Rebase

## abort {#abort}

Aborts a rebase that is currently in progress, resetting the repository
and working directory to their state before rebase began.

```ts
abort(): void;
```

## commit {#commit}

Commits the current patch.  You must have resolved any conflicts that
were introduced during the patch application from the rebase next
invocation.

```ts
commit(options: RebaseCommitOptions): string;
```

### Parameters

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">options</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">RebaseCommitOptions</span>
    <br>
    <p class="param-description">Options for committing the patch.</p>
    <ul class="param-ul">
      <li class="param-li">
        <span class="param-name">author</span><span class="param-type">SignaturePayload</span>
        <br>
        <p class="param-description">Signature for author. To keep the author from the original commit leave this as empty.</p>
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
      <li class="param-li">
        <span class="param-name">committer</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">SignaturePayload</span>
        <br>
        <p class="param-description">Signature for commiter.</p>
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
      <li class="param-li">
        <span class="param-name">message</span><span class="param-type">string</span>
        <br>
        <p class="param-description">To keep the message from the original commit leave this as empty.</p>
      </li>
    </ul>
  </li>
</ul>

### Returns

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">string</span>
    <br>
    <p class="param-description">The commit ID of the commit that was created.</p>
  </li>
</ul>

### Examples

```ts
import { openRepository } from 'es-git';

const repo = await openRepository('.');
const rebase = repo.rebase(...);
const sig = { name: 'Seokju Na', email: 'seokju.me@toss.im' };
for (const op of rebase) {
  rebase.commit({ committer: sig });
}
```

## finish {#finish}

Finishes a rebase that is currently in progress once all patches have
been applied.

```ts
finish(signature?: SignaturePayload | undefined | null): void;
```

### Parameters

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">signature</span><span class="param-type">SignaturePayload | null</span>
    <br>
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

## inMemoryIndex {#inMemoryIndex}

Gets the index produced by the last operation, which is the result of
`next()` and which will be committed by the next invocation of
`commit()`. This is useful for resolving conflicts in an in-memory
rebase before committing them.

This is only applicable for in-memory rebases; for rebases within a
working directory, the changes were applied to the repository's index.

```ts
inMemoryIndex(): Index;
```

### Returns

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Index</span>
    <br>
    <p class="param-description">The index produced by the last operation.</p>
  </li>
</ul>

## iter {#iter}

Returns an iterator that performs the remaining rebase operations.

Each step applies the next operation, exactly like `next()`: the
iterator and `next()` share the same position. A `Rebase` is itself
iterable, so `for (const op of rebase)` is equivalent to
`for (const op of rebase.iter())`.

```ts
iter(): RebaseIter;
```

### Returns

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">RebaseIter</span>
    <br>
    <p class="param-description">Iterator over rebase operations. It throws if an operation fails.</p>
  </li>
</ul>

## len {#len}

Gets the count of rebase operations that are to be applied.

```ts
len(): number;
```

### Returns

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">number</span>
    <br>
    <p class="param-description">The count of rebase operations.</p>
  </li>
</ul>

## originHeadId {#originHeadId}

Gets the original `HEAD` id for merge rebases.

```ts
originHeadId(): string | null;
```

### Returns

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">string | null</span>
    <br>
    <p class="param-description">The original <code>HEAD</code> id for merge rebases.</p>
  </li>
</ul>

## originHeadName {#originHeadName}

Gets the original `HEAD` ref name for merge rebases.

```ts
originHeadName(): string | null;
```

### Returns

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">string | null</span>
    <br>
    <p class="param-description">The original <code>HEAD</code> ref name for merge rebases.</p>
  </li>
</ul>
