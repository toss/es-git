# defaultBranch

Get the remote’s default branch.

This connects to the remote and asks for the branch. It does not fetch any data.

## Signature

```ts
class Remote {
  defaultBranch(
    options?: DefaultBranchOptions | null | undefined,
    signal?: AbortSignal | null | undefined,
  ): Promise<string>;
}
```

### Parameters

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">options</span><span class="param-type">DefaultBranchOptions | null</span>
    <br>
    <p class="param-description">Options for the connection to the remote. Unlike <code>fetch()</code>, it cannot set custom headers or redirects.</p>
    <ul class="param-ul">
      <li class="param-li">
        <span class="param-name">callbacks</span><span class="param-type">RemoteCallbacks</span>
        <br>
        <p class="param-description">Nothing is transferred, so only the callbacks about the connection, such as <code>certificateCheck</code>, are called.</p>
        <ul class="param-ul">
          <li class="param-li">
            <span class="param-name">certificateCheck</span><span class="param-type">(args: CertificateCheckArgs) =&gt; boolean | Promise&lt;boolean | null | undefined&gt; | null | undefined</span>
            <br>
            <p class="param-description">Decide whether to trust the certificate (HTTPS) or host key (SSH) the remote presents.  Called once per connection with the remote&#39;s <code>host</code> and <code>certificate</code>. Return (or resolve to) <code>true</code> to accept it, <code>false</code> to reject it and fail the operation, or <code>undefined</code> to leave the decision to libgit2&#39;s own verification. Throwing or rejecting fails the operation with that reason.  Without this callback, libgit2 verifies the certificate against the system&#39;s trust store (HTTPS) or <code>known_hosts</code> (SSH). Returning <code>true</code> skips that verification for the connection, so return it only for a certificate you checked yourself, such as a pinned fingerprint. The callback is not told libgit2&#39;s own verdict; return <code>undefined</code> to keep it.  The operation waits for the callback like it waits for a <code>credential</code> callback.</p>
          </li>
          <li class="param-li">
            <span class="param-name">packProgress</span><span class="param-type">(stage: PackBuilderStage, current: number, total: number) =&gt; void | Promise&lt;void&gt;</span>
            <br>
            <p class="param-description">Function to call with progress information during pack building.  Be aware that this is called inline with pack building operations, so performance may be affected.</p>
          </li>
          <li class="param-li">
            <span class="param-name">pushNegotiation</span><span class="param-type">(update: PushUpdate[]) =&gt; void | Promise&lt;void&gt;</span>
            <br>
            <p class="param-description">Called once after connecting, before any reference or object is sent. Throw or reject to prevent the push.  The argument to the callback is a slice containing the updates which will be sent as commands to the destination.</p>
          </li>
          <li class="param-li">
            <span class="param-name">pushTransferProgress</span><span class="param-type">(current: number, total: number, bytes: number) =&gt; void | Promise&lt;void&gt;</span>
            <br>
            <p class="param-description">The callback through which progress of push transfer is monitored</p>
          </li>
          <li class="param-li">
            <span class="param-name">pushUpdateReference</span><span class="param-type">(refname: string, status: string | null) =&gt; void | Promise&lt;void&gt;</span>
            <br>
            <p class="param-description">Set a callback to get invoked for each updated reference on a push.  The first argument to the callback is the name of the reference and the second is a status message sent by the server. If the status is not <code>null</code> then the push was rejected.</p>
          </li>
          <li class="param-li">
            <span class="param-name">sidebandProgress</span><span class="param-type">(data: Uint8Array) =&gt; void | Promise&lt;void&gt;</span>
            <br>
            <p class="param-description">Textual progress from the remote.  Text sent over the progress side-band will be passed to this function (this is the &#39;counting objects&#39; output).</p>
          </li>
          <li class="param-li">
            <span class="param-name">transferProgress</span><span class="param-type">(data: RemoteTransferProgress) =&gt; void | Promise&lt;void&gt;</span>
            <br>
            <p class="param-description">Called with transfer progress during fetch.</p>
          </li>
          <li class="param-li">
            <span class="param-name">updateTips</span><span class="param-type">(refname: string, oldId: string, newId: string) =&gt; void | Promise&lt;void&gt;</span>
            <br>
            <p class="param-description">Each time a reference is updated locally, the callback will be called with information about it.</p>
          </li>
        </ul>
      </li>
      <li class="param-li">
        <span class="param-name">credential</span><span class="param-type">Credential | ((args: CredentialCallbackArgs) =&gt; Credential | Promise&lt;Credential | null | undefined&gt; | null | undefined)</span>
        <br>
        <p class="param-description">Credential to authenticate with, or a function that returns one. See <code>FetchOptions.credential</code>.</p>
        <p class="param-description">An interface to represent git credentials in libgit2.<br><br><code>SSHKeyFromPath</code> requires <code>privateKeyPath</code>, <code>SSHKey</code> requires <code>privateKey</code>,<br><code>Plain</code> requires <code>password</code> (an empty password is allowed), and <code>Username</code> requires<br><code>username</code>. Other types default the username to <code>&quot;git&quot;</code>, or to the username in the URL for<br><code>CredentialHelper</code>. Public keys and passphrases are optional.<br><br>Credentials are validated before connecting, even for public or local remotes<br>that do not require authentication. Omit <code>credential</code> when authentication is not needed.</p>
      </li>
      <li class="param-li">
        <span class="param-name">proxy</span><span class="param-type">ProxyOptions</span>
        <br>
        <p class="param-description">Set the proxy options to use for the connection.</p>
        <ul class="param-ul">
          <li class="param-li">
            <span class="param-name">auto</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">Try to auto-detect the proxy from the git configuration.  Note that this will override <code>url</code> specified before.</p>
          </li>
          <li class="param-li">
            <span class="param-name">url</span><span class="param-type">string</span>
            <br>
            <p class="param-description">Specify the exact URL of the proxy to use.  Note that this will override <code>auto</code> specified before.</p>
          </li>
        </ul>
      </li>
    </ul>
  </li>
  <li class="param-li param-li-root">
    <span class="param-name">signal</span><span class="param-type">AbortSignal | null</span>
    <br>
    <p class="param-description">Abort signal.</p>
  </li>
</ul>

### Returns

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Promise&lt;string&gt;</span>
    <br>
    <p class="param-description">Default branch name.</p>
  </li>
</ul>

### Errors

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">Throws an  <code>InvalidArg</code>  error if  <code>options.credential</code>  is missing a field required by its  <code>type</code> .<br>Throws an error if the connection fails.</p>
  </li>
</ul>

## Examples

```ts
import { openRepository } from 'es-git';

const repo = await openRepository('/path/to/repo');
const remote = repo.getRemote('origin');

const branch = await remote.defaultBranch();
console.log(branch); // "refs/heads/main"

// Ask a remote that requires authentication
await remote.defaultBranch({ credential: { type: 'Plain', password: '<personal access token>' } });
```