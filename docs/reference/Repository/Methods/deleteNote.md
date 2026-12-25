# deleteNote

Remove the note for an object.

The `notesRef` argument is the canonical name of the reference to use,
defaulting to "refs/notes/commits".

The id specified is the Oid of the git object to remove the note from.

## Signature

```ts
class Repository {
  deleteNote(id: string, options?: DeleteNoteOptions | null | undefined): void;
}
```

### Parameters

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">id</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">string</span>
    <br>
    <p class="param-description">OID of the git object to remove the note from.</p>
  </li>
  <li class="param-li param-li-root">
    <span class="param-name">options</span><span class="param-type">null | DeleteNoteOptions</span>
    <br>
    <p class="param-description">Options for deleting note.</p>
    <ul class="param-ul">
      <li class="param-li">
        <span class="param-name">author</span><span class="param-type">SignaturePayload</span>
        <br>
        <p class="param-description">Signature of the notes commit author.  If not provided, the default signature of the repository will be used. If there is no default signature set for the repository, an error will occur.</p>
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
        <span class="param-name">committer</span><span class="param-type">SignaturePayload</span>
        <br>
        <p class="param-description">Signature of the notes commit commiter.  If not provided, the default signature of the repository will be used. If there is no default signature set for the repository, an error will occur.</p>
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
        <span class="param-name">notesRef</span><span class="param-type">string</span>
        <br>
        <p class="param-description">canonical name of the reference to use.  Defaults to &quot;refs/notes/commits&quot;.</p>
      </li>
    </ul>
  </li>
</ul>