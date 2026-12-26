# append

Append a new entry to the reflog.

## Signature

```ts
class Reflog {
  append(newOid: string, committer: SignaturePayload, msg?: string | null | undefined): void;
}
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
    <span class="param-name">msg</span><span class="param-type">null | string</span>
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