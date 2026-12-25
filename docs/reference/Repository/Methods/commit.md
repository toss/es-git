# commit

Create new commit in the repository.

If the `updateRef` is not `null`, name of the reference that will be
updated to point to this commit. If the reference is not direct, it will
be resolved to a direct reference. Use "HEAD" to update the HEAD of the
current branch and make it point to this commit. If the reference
doesn't exist yet, it will be created. If it does exist, the first
parent must be the tip of this branch.

For external signing, obtain the content with `commitCreateBuffer` and pass
the same tree, message, parents, author and committer with a fixed `timestamp`
to both calls. This method rebuilds the content and does not verify that
`signature` matches it. Different timestamps or content invalidate the signature.

## Signature

```ts
class Repository {
  commit(tree: Tree, message: string, options?: CommitOptions | null | undefined): string;
}
```

### Parameters

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">tree</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">Tree</span>
    <br>
    <p class="param-description">Tree of the commit.</p>
  </li>
  <li class="param-li param-li-root">
    <span class="param-name">message</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">string</span>
    <br>
    <p class="param-description">Full commit message.</p>
  </li>
  <li class="param-li param-li-root">
    <span class="param-name">options</span><span class="param-type">CommitOptions | null</span>
    <br>
    <p class="param-description">Options for creating the commit.</p>
    <ul class="param-ul">
      <li class="param-li">
        <span class="param-name">author</span><span class="param-type">SignaturePayload</span>
        <br>
        <p class="param-description">Author identity (name, email and time).  If not provided, the default signature of the repository will be used. If there is no default signature set for the repository, an error will occur.</p>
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
        <p class="param-description">Committer identity (name, email and time).  If not provided, the default signature of the repository will be used. If there is no default signature set for the repository, an error will occur.</p>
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
        <span class="param-name">parents</span><span class="param-type">string[]</span>
        <br>
        <p class="param-description">Parent commit IDs, first parent first. IDs can be abbreviated; branch names are not accepted.  If omitted, the commit has no parents (a root commit). The current <code>HEAD</code> is never used as a default.</p>
      </li>
      <li class="param-li">
        <span class="param-name">signature</span><span class="param-type">string</span>
        <br>
        <p class="param-description">ASCII-armored signature over the exact UTF-8 commit content. It is not verified.  Use <code>commitCreateBuffer</code> to obtain the content and pass the same author and committer identities with a fixed <code>timestamp</code> to both calls. A single trailing newline is removed from the signature before storing it.</p>
      </li>
      <li class="param-li">
        <span class="param-name">signatureField</span><span class="param-type">string</span>
        <br>
        <p class="param-description">Header field name for the signature. Must not be empty or contain whitespace or NUL bytes.  If not provided, the default signature field (gpgsig) will be used.</p>
      </li>
      <li class="param-li">
        <span class="param-name">updateRef</span><span class="param-type">string</span>
        <br>
        <p class="param-description">Full name of the reference to move to the new commit, such as <code>HEAD</code> or <code>refs/heads/main</code>. <code>HEAD</code> moves the current branch. The reference is created if it does not exist; if it does, <code>parents[0]</code> must be its current commit.  If omitted, no reference moves: the commit is written, but no branch contains it, and <code>git gc</code> can eventually delete it.</p>
      </li>
    </ul>
  </li>
</ul>

### Returns

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">string</span>
    <br>
    <p class="param-description">ID(SHA1) of created commit.</p>
  </li>
</ul>

### Errors

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">If an explicit author or committer identity is invalid (for example an empty<br>name or email, or one containing  <code>&lt;</code> ,  <code>&gt;</code>  or a NUL byte), an omitted identity has no<br>configured repository default, a parent commit does not exist, or  <code>updateRef</code>  cannot<br>be updated. For signed commits, also throws if  <code>signatureField</code>  is empty or contains<br>whitespace or NUL bytes. Invalid explicit identities never fall back to the repository default.</p>
  </li>
</ul>