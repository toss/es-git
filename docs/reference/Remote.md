# Remote

## defaultBranch {#defaultBranch}

Get the remote’s default branch.

This connects to the remote and asks for the branch. It does not fetch any data.

```ts
defaultBranch(
  options?: DefaultBranchOptions | null | undefined,
  signal?: AbortSignal | null | undefined,
): Promise<string>;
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
            <p class="param-description">Set a callback to get invoked for each reference on a push.  The first argument to the callback is the name of the reference and the second is a status message sent by the server. The status is <code>null</code> if the remote accepted the reference, also when it was already up to date. Otherwise the remote rejected it.</p>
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
            <p class="param-description">Try to auto-detect the proxy from the git configuration.  The proxy is used for <code>https://</code> remotes. For an <code>http://</code> remote it is used only on Windows: elsewhere es-git connects to the remote directly.  Note that this will override <code>url</code> specified before.</p>
          </li>
          <li class="param-li">
            <span class="param-name">url</span><span class="param-type">string</span>
            <br>
            <p class="param-description">Specify the exact URL of the proxy to use.  The proxy is used for <code>https://</code> remotes. For an <code>http://</code> remote it is used only on Windows: elsewhere es-git connects to the remote directly.  Note that this will override <code>auto</code> specified before.</p>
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
    <p class="param-description">Throws an <code>InvalidArg</code> error if <code>options.credential</code> is missing a field required by its <code>type</code>.<br>Throws an error if the connection fails.</p>
  </li>
</ul>

### Examples

```ts
import { openRepository } from 'es-git';

const repo = await openRepository('/path/to/repo');
const remote = repo.getRemote('origin');

const branch = await remote.defaultBranch();
console.log(branch); // "refs/heads/main"

// Ask a remote that requires authentication
await remote.defaultBranch({ credential: { type: 'Plain', password: '<personal access token>' } });
```

## fetch {#fetch}

Download new data and update tips.

Convenience function to connect to a remote, download the data, disconnect and update the remote-tracking branches.

Do not change the config of the repository until the returned promise settles: it is read on another thread, and a
change at the same time can crash the process.

```ts
fetch(
  refspecs: string[],
  options?: FetchRemoteOptions | null | undefined,
  signal?: AbortSignal | null | undefined,
): Promise<FetchResult>;
```

### Parameters

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">refspecs</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">string[]</span>
    <br>
    <p class="param-description">Refspecs to fetch from remote.</p>
  </li>
  <li class="param-li param-li-root">
    <span class="param-name">options</span><span class="param-type">FetchRemoteOptions | null</span>
    <br>
    <p class="param-description">Options for fetch remote.</p>
    <ul class="param-ul">
      <li class="param-li">
        <span class="param-name">fetch</span><span class="param-type">FetchOptions</span>
        <br>
        <p class="param-description">Options which can be specified to various fetch operations.</p>
        <ul class="param-ul">
          <li class="param-li">
            <span class="param-name">callbacks</span><span class="param-type">RemoteCallbacks</span>
            <br>
            <p class="param-description">Functions called while the operation runs. It waits for a promise they return. If one throws or rejects, the operation stops and rejects with the same error, except for <code>certificateCheck</code>, whose error becomes the message of a <code>GitError</code>.</p>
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
                <p class="param-description">Set a callback to get invoked for each reference on a push.  The first argument to the callback is the name of the reference and the second is a status message sent by the server. The status is <code>null</code> if the remote accepted the reference, also when it was already up to date. Otherwise the remote rejected it.</p>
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
            <p class="param-description">Credential to authenticate with, or a function that returns one.  A function is called only when the remote asks for authentication, with the remote URL, the username in the URL and the credential types the remote accepts. It may return the credential or a promise for it. It is called again whenever the remote rejects the credential; return <code>null</code>/<code>undefined</code> or throw to give up, which fails the operation with that reason. After 10 calls in one operation the operation fails.  The operation waits for the function, so a promise that never settles never finishes it. The wait occupies a libuv threadpool thread, so do not make the function wait for other threadpool work (such as <code>fs.promises</code>) when the pool may be exhausted by waiting operations.</p>
            <p class="param-description">An interface to represent git credentials in libgit2.<br><br><code>SSHKeyFromPath</code> requires <code>privateKeyPath</code>, <code>SSHKey</code> requires <code>privateKey</code>,<br><code>Plain</code> requires <code>password</code> (an empty password is allowed), and <code>Username</code> requires<br><code>username</code>. Other types default the username to <code>&quot;git&quot;</code>, or to the username in the URL for<br><code>CredentialHelper</code>. Public keys and passphrases are optional.<br><br>Credentials are validated before connecting, even for public or local remotes<br>that do not require authentication. Omit <code>credential</code> when authentication is not needed.</p>
          </li>
          <li class="param-li">
            <span class="param-name">customHeaders</span><span class="param-type">string[]</span>
            <br>
            <p class="param-description">Set extra headers for this fetch operation.</p>
          </li>
          <li class="param-li">
            <span class="param-name">depth</span><span class="param-type">number</span>
            <br>
            <p class="param-description">Set fetch depth, the number of commits to fetch from the tip of each remote branch. A depth greater than 0 creates a shallow repository (see <code>Repository.isShallow()</code>).  A value less or equal to 0 is interpreted as pull everything (effectively the same as not declaring a limit depth). This does not unshallow an existing shallow repository; use <code>unshallow</code> for that.  Shallow fetches are not supported by the local transport, so <code>depth</code> fails for local paths and <code>file://</code> URLs.</p>
          </li>
          <li class="param-li">
            <span class="param-name">downloadTags</span><span class="param-type">AutotagOption</span>
            <br>
            <p class="param-description">Set how to behave regarding tags on the remote, such as auto-downloading tags for objects we&#39;re downloading or downloading all of them.  The default is to auto-follow tags.</p>
            <p class="param-description">- <code>Unspecified</code> : Use the setting from the remote&#39;s configuration<br>- <code>Auto</code> : Ask the server for tags pointing to objects we&#39;re already downloading<br>- <code>None</code> : Don&#39;t ask for any tags beyond the refspecs<br>- <code>All</code> : Ask for all the tags</p>
          </li>
          <li class="param-li">
            <span class="param-name">followRedirects</span><span class="param-type">RemoteRedirect</span>
            <br>
            <p class="param-description">Set remote redirection settings; whether redirects to another host are permitted.  By default, git will follow a redirect on the initial request (<code>/info/refs</code>), but not subsequent requests.</p>
            <p class="param-description">- <code>None</code> : Do not follow any off-site redirects at any stage of the fetch or push.<br>- <code>Initial</code> : Allow off-site redirects only upon the initial request. This is the default.<br>- <code>All</code> : Allow redirects at any stage in the fetch or push.</p>
          </li>
          <li class="param-li">
            <span class="param-name">proxy</span><span class="param-type">ProxyOptions</span>
            <br>
            <p class="param-description">Set the proxy options to use for the fetch operation.</p>
            <ul class="param-ul">
              <li class="param-li">
                <span class="param-name">auto</span><span class="param-type">boolean</span>
                <br>
                <p class="param-description">Try to auto-detect the proxy from the git configuration.  The proxy is used for <code>https://</code> remotes. For an <code>http://</code> remote it is used only on Windows: elsewhere es-git connects to the remote directly.  Note that this will override <code>url</code> specified before.</p>
              </li>
              <li class="param-li">
                <span class="param-name">url</span><span class="param-type">string</span>
                <br>
                <p class="param-description">Specify the exact URL of the proxy to use.  The proxy is used for <code>https://</code> remotes. For an <code>http://</code> remote it is used only on Windows: elsewhere es-git connects to the remote directly.  Note that this will override <code>auto</code> specified before.</p>
              </li>
            </ul>
          </li>
          <li class="param-li">
            <span class="param-name">prune</span><span class="param-type">FetchPrune</span>
            <br>
            <p class="param-description">Set whether to perform a prune after the fetch.</p>
            <p class="param-description">- <code>Unspecified</code> : Use the setting from the configuration.<br>- <code>On</code> : Force pruning on.<br>- <code>Off</code> : Force pruning off</p>
          </li>
          <li class="param-li">
            <span class="param-name">unshallow</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">Fetch the history missing from a shallow repository, like <code>git fetch --unshallow</code>. If the remote repository is itself shallow, fetch as much history as it has.  An already open <code>Repository</code> may still see the shortened history. Open it again with <code>openRepository()</code> to read the added commits.  When <code>true</code>, <code>depth</code> is ignored.</p>
          </li>
        </ul>
      </li>
      <li class="param-li">
        <span class="param-name">reflogMsg</span><span class="param-type">string</span>
        <br>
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
    <span class="param-type">Promise&lt;FetchResult&gt;</span>
    <br>
    <p class="param-description">The local references the fetch created, moved or deleted, including tags. <code>references</code> is empty if<br>nothing changed, or if the fetch only wrote <code>FETCH_HEAD</code>. References whose name is not valid UTF-8 are left out.</p>
    <ul class="param-ul">
      <li class="param-li">
        <span class="param-name">references</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">FetchReferenceResult[]</span>
        <br>
        <p class="param-description">One entry for each local reference the fetch created, moved or deleted. Empty if it changed none. References whose name is not valid UTF-8 are left out.</p>
        <ul class="param-ul">
          <li class="param-li">
            <span class="param-name">newId</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">string | null</span>
            <br>
            <p class="param-description">Id the reference points to after the fetch, or <code>null</code> if the fetch deleted it (see <code>FetchOptions.prune</code>).</p>
          </li>
          <li class="param-li">
            <span class="param-name">oldId</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">string | null</span>
            <br>
            <p class="param-description">Id the reference pointed to before the fetch, or <code>null</code> if the fetch created it.</p>
          </li>
          <li class="param-li">
            <span class="param-name">refname</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">string</span>
            <br>
            <p class="param-description">Name of the local reference, such as <code>refs/remotes/origin/main</code> or <code>refs/tags/v1.0.0</code>.</p>
          </li>
        </ul>
      </li>
    </ul>
  </li>
</ul>

### Errors

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">Throws an <code>InvalidArg</code> error if <code>options.fetch.credential</code> is missing a field required by its <code>type</code><br>(<code>privateKeyPath</code> for <code>SSHKeyFromPath</code>, <code>privateKey</code> for <code>SSHKey</code>, <code>password</code> for <code>Plain</code>,<br><code>username</code> for <code>Username</code>),<br>even if the remote does not require authentication. Throws an error if the fetch fails. With an<br><code>updateTips</code> callback, that includes a change of a reference whose name is not valid UTF-8. References updated before<br>the error stay updated.</p>
  </li>
</ul>

### Examples

```ts
import { openRepository } from 'es-git';

const repo = await openRepository('/path/to/repo');
const remote = repo.getRemote('origin');

// Fetching data from the "main" branch
await remote.fetch(['main']);

// Providing an empty array fetches data using the default Refspec configured for the remote
await remote.fetch([]);
```

Find out what the fetch changed.

```ts
const { references } = await remote.fetch([], { fetch: { prune: 'On' } });
const created = references.filter(({ oldId }) => oldId == null);
const deleted = references.filter(({ newId }) => newId == null);
```

Pick a credential when the remote asks for one.

```ts
await remote.fetch(['main'], {
  fetch: {
    credential: ({ url, usernameFromUrl, allowedTypes }) => {
      if (allowedTypes.includes('SSHKeyFromAgent')) {
        return { type: 'SSHKeyFromAgent', username: usernameFromUrl ?? 'git' };
      }
      // Return `null` to give up.
      return { type: 'Plain', password: tokenFor(new URL(url).host) };
    },
  },
});
```

## name {#name}

Get the remote's name.

```ts
name(): string | null;
```

### Returns

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">string | null</span>
    <br>
    <p class="param-description">Returns <code>null</code> if this remote has not yet been named.</p>
  </li>
</ul>

### Errors

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">Throws error if the name is not valid utf-8.</p>
  </li>
</ul>

## prune {#prune}

Prune tracking refs that are no longer present on remote.

Compares with the references the remote had when this `Remote` last connected to it, so call `fetch([])` first.
Do so again after a signal or an error in a callback interrupted a call.

```ts
prune(options?: PruneOptions | null | undefined, signal?: AbortSignal | null | undefined): Promise<void>;
```

### Parameters

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">options</span><span class="param-type">PruneOptions | null</span>
    <br>
    <p class="param-description">Options for prune remote.</p>
    <ul class="param-ul">
      <li class="param-li">
        <span class="param-name">credential</span><span class="param-type">Credential | ((args: CredentialCallbackArgs) =&gt; Credential | Promise&lt;Credential | null | undefined&gt; | null | undefined)</span>
        <br>
        <p class="param-description">Credential to authenticate with, or a function that returns one.  Pruning compares against the references from the last connection to the remote and does not connect again, so this is currently never used.</p>
        <p class="param-description">An interface to represent git credentials in libgit2.<br><br><code>SSHKeyFromPath</code> requires <code>privateKeyPath</code>, <code>SSHKey</code> requires <code>privateKey</code>,<br><code>Plain</code> requires <code>password</code> (an empty password is allowed), and <code>Username</code> requires<br><code>username</code>. Other types default the username to <code>&quot;git&quot;</code>, or to the username in the URL for<br><code>CredentialHelper</code>. Public keys and passphrases are optional.<br><br>Credentials are validated before connecting, even for public or local remotes<br>that do not require authentication. Omit <code>credential</code> when authentication is not needed.</p>
      </li>
    </ul>
  </li>
  <li class="param-li param-li-root">
    <span class="param-name">signal</span><span class="param-type">AbortSignal | null</span>
    <br>
    <p class="param-description">Abort signal.</p>
  </li>
</ul>

### Errors

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">Throws an <code>InvalidArg</code> error if <code>options.credential</code> is missing a field required by its <code>type</code><br>(<code>privateKeyPath</code> for <code>SSHKeyFromPath</code>, <code>privateKey</code> for <code>SSHKey</code>, <code>password</code> for <code>Plain</code>,<br><code>username</code> for <code>Username</code>),<br>even if the remote does not require authentication. Throws an error if the prune fails.</p>
  </li>
</ul>

## push {#push}

Perform a push.

Perform all the steps for a push.
If no refspecs are passed, then the configured refspecs will be used.

Do not change the config of the repository until the returned promise settles: it is read on another thread, and a
change at the same time can crash the process.

```ts
push(
  refspecs: string[],
  options?: PushOptions | null | undefined,
  signal?: AbortSignal | null | undefined,
): Promise<PushResult>;
```

### Parameters

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">refspecs</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">string[]</span>
    <br>
    <p class="param-description">Refspecs to push to remote.</p>
  </li>
  <li class="param-li param-li-root">
    <span class="param-name">options</span><span class="param-type">PushOptions | null</span>
    <br>
    <p class="param-description">Options for push remote.</p>
    <ul class="param-ul">
      <li class="param-li">
        <span class="param-name">allowRejected</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">If <code>true</code>, resolve even if the remote rejected some of the references, and leave checking the <code>status</code> of each reference to the caller.  Defaults to <code>false</code>.</p>
      </li>
      <li class="param-li">
        <span class="param-name">callbacks</span><span class="param-type">RemoteCallbacks</span>
        <br>
        <p class="param-description">Functions called while the operation runs. It waits for a promise they return. If one throws or rejects, the operation stops and rejects with the same error, except for <code>certificateCheck</code>, whose error becomes the message of a <code>GitError</code>.</p>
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
            <p class="param-description">Set a callback to get invoked for each reference on a push.  The first argument to the callback is the name of the reference and the second is a status message sent by the server. The status is <code>null</code> if the remote accepted the reference, also when it was already up to date. Otherwise the remote rejected it.</p>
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
        <p class="param-description">Credential to authenticate with, or a function that returns one.  A function is called only when the remote asks for authentication, with the remote URL, the username in the URL and the credential types the remote accepts. It may return the credential or a promise for it. It is called again whenever the remote rejects the credential; return <code>null</code>/<code>undefined</code> or throw to give up, which fails the operation with that reason. After 10 calls in one operation the operation fails.  The operation waits for the function, so a promise that never settles never finishes it. The wait occupies a libuv threadpool thread, so do not make the function wait for other threadpool work (such as <code>fs.promises</code>) when the pool may be exhausted by waiting operations.</p>
        <p class="param-description">An interface to represent git credentials in libgit2.<br><br><code>SSHKeyFromPath</code> requires <code>privateKeyPath</code>, <code>SSHKey</code> requires <code>privateKey</code>,<br><code>Plain</code> requires <code>password</code> (an empty password is allowed), and <code>Username</code> requires<br><code>username</code>. Other types default the username to <code>&quot;git&quot;</code>, or to the username in the URL for<br><code>CredentialHelper</code>. Public keys and passphrases are optional.<br><br>Credentials are validated before connecting, even for public or local remotes<br>that do not require authentication. Omit <code>credential</code> when authentication is not needed.</p>
      </li>
      <li class="param-li">
        <span class="param-name">customHeaders</span><span class="param-type">string[]</span>
        <br>
        <p class="param-description">Set extra headers for this push operation.</p>
      </li>
      <li class="param-li">
        <span class="param-name">followRedirects</span><span class="param-type">RemoteRedirect</span>
        <br>
        <p class="param-description">Set remote redirection settings; whether redirects to another host are permitted.  By default, git will follow a redirect on the initial request (<code>/info/refs</code>), but not subsequent requests.</p>
        <p class="param-description">- <code>None</code> : Do not follow any off-site redirects at any stage of the fetch or push.<br>- <code>Initial</code> : Allow off-site redirects only upon the initial request. This is the default.<br>- <code>All</code> : Allow redirects at any stage in the fetch or push.</p>
      </li>
      <li class="param-li">
        <span class="param-name">pbParallelism</span><span class="param-type">number</span>
        <br>
        <p class="param-description">If the transport being used to push to the remote requires the creation of a pack file, this controls the number of worker threads used by the packbuilder when creating that pack file to be sent to the remote.  If set to 0, the packbuilder will auto-detect the number of threads to create, and the default value is 1.</p>
      </li>
      <li class="param-li">
        <span class="param-name">proxy</span><span class="param-type">ProxyOptions</span>
        <br>
        <p class="param-description">Set the proxy options to use for the push operation.</p>
        <ul class="param-ul">
          <li class="param-li">
            <span class="param-name">auto</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">Try to auto-detect the proxy from the git configuration.  The proxy is used for <code>https://</code> remotes. For an <code>http://</code> remote it is used only on Windows: elsewhere es-git connects to the remote directly.  Note that this will override <code>url</code> specified before.</p>
          </li>
          <li class="param-li">
            <span class="param-name">url</span><span class="param-type">string</span>
            <br>
            <p class="param-description">Specify the exact URL of the proxy to use.  The proxy is used for <code>https://</code> remotes. For an <code>http://</code> remote it is used only on Windows: elsewhere es-git connects to the remote directly.  Note that this will override <code>auto</code> specified before.</p>
          </li>
        </ul>
      </li>
      <li class="param-li">
        <span class="param-name">remoteOptions</span><span class="param-type">string[]</span>
        <br>
        <p class="param-description">Set &quot;push options&quot; to deliver to the remote.</p>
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
    <span class="param-type">Promise&lt;PushResult&gt;</span>
    <br>
    <p class="param-description">What the remote did with each reference.</p>
    <ul class="param-ul">
      <li class="param-li">
        <span class="param-name">references</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">PushReferenceResult[]</span>
        <br>
        <p class="param-description">One entry for each reference the remote reported on.</p>
        <ul class="param-ul">
          <li class="param-li">
            <span class="param-name">refname</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">string</span>
            <br>
            <p class="param-description">Name of the reference on the remote, such as <code>refs/heads/main</code>.</p>
          </li>
          <li class="param-li">
            <span class="param-name">status</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">string | null</span>
            <br>
            <p class="param-description"><code>null</code> if the remote accepted the reference, also when it was already up to date. Otherwise the reason it gave for rejecting it, such as <code>pre-receive hook declined</code>.</p>
          </li>
        </ul>
      </li>
    </ul>
  </li>
</ul>

### Errors

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">Throws an <code>InvalidArg</code> error if <code>options.credential</code> is missing a field required by its <code>type</code><br>(<code>privateKeyPath</code> for <code>SSHKeyFromPath</code>, <code>privateKey</code> for <code>SSHKey</code>, <code>password</code> for <code>Plain</code>,<br><code>username</code> for <code>Username</code>),<br>even if the remote does not require authentication. Throws an error if the push fails, or if the remote<br>rejects any reference (for example in a hook) and <code>options.allowRejected</code> is not <code>true</code>. The latter is a<br><code>PushRejectedError</code>, whose <code>references</code> are the rejected ones. The other references of that push may still have<br>been updated.</p>
  </li>
</ul>

### Examples

```ts
import { openRepository } from 'es-git';

const repo = await openRepository('/path/to/repo');
const remote = repo.getRemote('origin');

// Push the local "main" branch to the remote "other" branch
await remote.push(['refs/heads/main:refs/heads/other']);

// Push with credential.
await remote.push(['refs/heads/main:refs/heads/other'], {
  credential: {
    type: 'Plain',
    password: '<personal access token>',
  },
});
```

Find out which references the remote rejected.

```ts
const { references } = await remote.push(['refs/heads/main', 'refs/heads/topic'], { allowRejected: true });
const rejected = references.filter(({ status }) => status != null);
```

## pushUrl {#pushUrl}

Get the remote's push URL.

```ts
pushUrl(): string | null;
```

### Returns

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">string | null</span>
    <br>
    <p class="param-description">Returns <code>null</code> if push url not exists.</p>
  </li>
</ul>

### Errors

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">Throws error if the URL is not valid utf-8.</p>
  </li>
</ul>

## refspecs {#refspecs}

List all refspecs.

Filter refspec if has not valid `src` or `dst` with utf-8.

```ts
refspecs(): Refspec[];
```

### Returns

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Refspec[]</span>
    <br>
    <p class="param-description">List all refspecs.</p>
    <ul class="param-ul">
      <li class="param-li">
        <span class="param-name">direction</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">Direction</span>
        <br>
        <p class="param-description">- <code>Fetch</code> : Fetch direction.<br>- <code>Push</code> : Push direction.</p>
      </li>
      <li class="param-li">
        <span class="param-name">dst</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">string</span>
        <br>
        <p class="param-description">The destination specifier.</p>
      </li>
      <li class="param-li">
        <span class="param-name">force</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">boolean</span>
        <br>
        <p class="param-description">Force update setting.</p>
      </li>
      <li class="param-li">
        <span class="param-name">src</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">string</span>
        <br>
        <p class="param-description">The source specifier.</p>
      </li>
    </ul>
  </li>
</ul>

### Examples

```ts
import { openRepository } from 'es-git';

const repo = await openRepository('/path/to/repo');
const remote = repo.getRemote('origin');

// Retrieving the Refspecs configured for this remote
const refspecs = remote.refspecs();
console.log(refspecs[0]);
// For the "+refs/heads/*:refs/remotes/origin/*" Refspec
// {
//   "direction": "Fetch",
//   "src": "refs/heads/*",
//   "dst": "refs/remotes/origin/*",
//   "force": true
// }
```

## url {#url}

Get the remote's URL.

```ts
url(): string;
```

### Errors

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">Throws error if the URL is not valid utf-8.</p>
  </li>
</ul>
