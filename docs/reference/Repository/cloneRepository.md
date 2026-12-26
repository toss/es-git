# cloneRepository

Clone a remote repository.

This will use the options configured so far to clone the specified URL
into the specified local path.

## Signature

```ts
function cloneRepository(
  url: string,
  path: string,
  options?: RepositoryCloneOptions | null | undefined,
  signal?: AbortSignal | null | undefined
): Promise<Repository>;
```

### Parameters

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">url</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">string</span>
    <br>
    <p class="param-description">Remote URL for repository.</p>
  </li>
  <li class="param-li param-li-root">
    <span class="param-name">path</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">string</span>
    <br>
    <p class="param-description">Local path to clone repository.</p>
  </li>
  <li class="param-li param-li-root">
    <span class="param-name">options</span><span class="param-type">RepositoryCloneOptions | null</span>
    <br>
    <p class="param-description">Clone options for repository.</p>
    <ul class="param-ul">
      <li class="param-li">
        <span class="param-name">bare</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Indicate whether the repository will be cloned as a bare repository or not.</p>
      </li>
      <li class="param-li">
        <span class="param-name">branch</span><span class="param-type">string</span>
        <br>
        <p class="param-description">Specify the name of the branch to check out after the clone.  If not specified, the remote&#39;s default branch will be used.</p>
      </li>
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
                <p class="param-description">Try to auto-detect the proxy from the git configuration.  Note that this will override <code>url</code> specified before.</p>
              </li>
              <li class="param-li">
                <span class="param-name">url</span><span class="param-type">string</span>
                <br>
                <p class="param-description">Specify the exact URL of the proxy to use.  Note that this will override <code>auto</code> specified before.</p>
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
        <span class="param-name">recursive</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Clone a remote repository, initialize and update its submodules recursively.  This is similar to <code>git clone --recursive</code>.</p>
      </li>
      <li class="param-li">
        <span class="param-name">sparseCheckout</span><span class="param-type">string[]</span>
        <br>
        <p class="param-description">Set up a cone-mode sparse checkout of these directories instead of checking out every file, like <code>git clone --sparse</code> followed by <code>git sparse-checkout set</code>. Pass an empty array to check out only the files at the root.  The whole history is still fetched. Cannot be combined with <code>bare</code> or <code>recursive</code>. See <code>Repository.sparseCheckoutSet()</code> for how directories are interpreted.  Experimental: this API may change in a minor release.</p>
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
    <span class="param-type">Promise&lt;Repository&gt;</span>
    <br>
    <p class="param-description">Repository instance</p>
  </li>
</ul>

### Errors

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">Throws an  <code>InvalidArg</code>  error if  <code>options.fetch.credential</code>  is missing a field required by its  <code>type</code> <br>( <code>privateKeyPath</code>  for  <code>SSHKeyFromPath</code> ,  <code>privateKey</code>  for  <code>SSHKey</code> ,  <code>password</code>  for  <code>Plain</code> ,<br> <code>username</code>  for  <code>Username</code> ),<br>even if the remote does not require authentication. Throws an error if the clone fails.</p>
  </li>
</ul>

## Examples

Clone repository using `https://` protocol.

```ts
import { cloneRepository } from 'es-git';

const repo = await cloneRepository(
  'https://github.com/toss/es-git',
  '/path/to/clone',
);
```

Clone repository using `git://` protocol.

```ts
import { cloneRepository } from 'es-git';

const repo = await cloneRepository(
  'git@github.com:toss/es-git',
  '/path/to/clone',
);
```

Clone repository with authentication.

```ts
import { cloneRepository } from 'es-git';

// Authenticate using ssh-agent
const repo = await cloneRepository('git@github.com:toss/es-git', '.', {
  fetch: {
    credential: {
      type: 'SSHKeyFromAgent',
    },
  },
});
```

Clone repository with a token that is read only when the server asks for authentication.

```ts
import { cloneRepository } from 'es-git';

const repo = await cloneRepository('https://github.com/toss/es-git', '.', {
  fetch: {
    credential: async () => ({ type: 'Plain', password: await readTokenFromKeychain() }),
  },
});
```

Shallow clone repository with only the latest commit.

```ts
import { cloneRepository } from 'es-git';

const repo = await cloneRepository('https://github.com/toss/es-git', '/path/to/clone', {
  fetch: { depth: 1 },
});
console.log(repo.isShallow()); // true

// Fetch the rest of the history later.
await repo.getRemote('origin').fetch([], { fetch: { unshallow: true } });
console.log(repo.isShallow()); // false
```