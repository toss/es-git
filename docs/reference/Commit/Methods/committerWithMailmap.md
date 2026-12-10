# committerWithMailmap

Get the committer of this commit, using the mailmap to map it to the canonical name and email.

## Signature

```ts
class Commit {
  committerWithMailmap(mailmap: Mailmap): Signature;
}
```

### Parameters

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">mailmap</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">Mailmap</span>
    <br>
    <p class="param-description">The mailmap to use for mapping</p>
  </li>
</ul>

### Returns

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Signature</span>
    <br>
    <p class="param-description">Committer signature of this commit with mapping applied</p>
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