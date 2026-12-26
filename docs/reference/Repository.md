# Repository

## cloneRepository {#cloneRepository}

Clone a remote repository.

This will use the options configured so far to clone the specified URL
into the specified local path.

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
        <span class="param-name">recursive</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Clone a remote repository, initialize and update its submodules recursively.  This is similar to <code>git clone --recursive</code>. Like git, it does not clone a submodule whose <code>submodule.&lt;name&gt;.update</code> is <code>none</code>: the submodule is initialized and its directory stays empty. <code>Submodule.update()</code> clones it.</p>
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
    <p class="param-description">Throws an <code>InvalidArg</code> error if <code>options.fetch.credential</code> is missing a field required by its <code>type</code><br>(<code>privateKeyPath</code> for <code>SSHKeyFromPath</code>, <code>privateKey</code> for <code>SSHKey</code>, <code>password</code> for <code>Plain</code>,<br><code>username</code> for <code>Username</code>),<br>even if the remote does not require authentication. Throws an error if the clone fails.</p>
  </li>
</ul>

### Examples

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

## discoverRepository {#discoverRepository}

Attempt to open an already-existing repository at or above `path`.

This starts at `path` and looks up the filesystem hierarchy
until it finds a repository.

```ts
function discoverRepository(
  path: string,
  options?: DiscoverRepositoryOptions | null | undefined,
  signal?: AbortSignal | null | undefined,
): Promise<Repository>;
```

### Parameters

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">path</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">string</span>
    <br>
    <p class="param-description">Directory path to discover repository.</p>
  </li>
  <li class="param-li param-li-root">
    <span class="param-name">options</span><span class="param-type">DiscoverRepositoryOptions | null</span>
    <br>
    <p class="param-description">Options that limit the search.</p>
    <ul class="param-ul">
      <li class="param-li">
        <span class="param-name">ceilingDirs</span><span class="param-type">string[]</span>
        <br>
        <p class="param-description">Absolute paths that the search through parent directories will stop before entering. Relative paths are ignored.</p>
      </li>
      <li class="param-li">
        <span class="param-name">crossFs</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Whether the search through parent directories continues across filesystem boundaries (detected when the stat st_dev field changes). Unlike for <code>openRepository()</code>, the default is <code>true</code>.</p>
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
    <p class="param-description">Git repository.</p>
  </li>
</ul>

## initRepository {#initRepository}

Creates a new repository in the specified folder.

```ts
function initRepository(
  path: string,
  options?: RepositoryInitOptions | null | undefined,
  signal?: AbortSignal | null | undefined,
): Promise<Repository>;
```

### Parameters

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">path</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">string</span>
    <br>
    <p class="param-description">Directory path to create new repository.</p>
  </li>
  <li class="param-li param-li-root">
    <span class="param-name">options</span><span class="param-type">RepositoryInitOptions | null</span>
    <br>
    <p class="param-description">Options which can be used to configure how a repository is initialized.</p>
    <ul class="param-ul">
      <li class="param-li">
        <span class="param-name">bare</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Create a bare repository with no working directory.  Defaults to <code>false</code>.</p>
      </li>
      <li class="param-li">
        <span class="param-name">description</span><span class="param-type">string</span>
        <br>
        <p class="param-description">If set, this will be used to initialize the &quot;description&quot; file in the repository instead of using the template content.</p>
      </li>
      <li class="param-li">
        <span class="param-name">externalTemplate</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Enable or disable using external templates.  If enabled, then the <code>templatePath</code> option will be queried first, then <code>init.templatedir</code> from the global config, and finally <code>/usr/share/git-core/templates</code> (on Windows, the templates of an installed Git) will be used (if it exists).  If disabled, <code>templatePath</code> is still used when it is set.  Defaults to <code>true</code>.</p>
      </li>
      <li class="param-li">
        <span class="param-name">initialHead</span><span class="param-type">string</span>
        <br>
        <p class="param-description">The name of the head to point HEAD at.  If not configured, this will be taken from your git configuration. If this begins with <code>refs/</code> it will be used verbatim; otherwise <code>refs/heads/</code> will be prefixed.</p>
      </li>
      <li class="param-li">
        <span class="param-name">mkdir</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Make the repo path (and workdir path) as needed. The &quot;.git&quot; directory will always be created regardless of this flag.  Defaults to <code>true</code>.</p>
      </li>
      <li class="param-li">
        <span class="param-name">mkpath</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Make the repo path (and workdir path) as needed. The &quot;.git&quot; directory will always be created regardless of this flag.  Defaults to <code>true</code>.</p>
      </li>
      <li class="param-li">
        <span class="param-name">mode</span><span class="param-type">number</span>
        <br>
        <p class="param-description">Set to one of the <code>RepositoryInit</code> constants, or a custom value.</p>
      </li>
      <li class="param-li">
        <span class="param-name">noDotgitDir</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Normally a &#39;/.git/&#39; will be appended to the repo path for non-bare repos (if it is not already there), but passing this flag prevents that behavior.  Defaults to <code>false</code>.</p>
      </li>
      <li class="param-li">
        <span class="param-name">noReinit</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Return an error if the repository path appears to already be a git repository.  Defaults to <code>false</code>.</p>
      </li>
      <li class="param-li">
        <span class="param-name">originUrl</span><span class="param-type">string</span>
        <br>
        <p class="param-description">If set, then after the rest of the repository initialization is completed an <code>origin</code> remote will be added pointing to this URL.</p>
      </li>
      <li class="param-li">
        <span class="param-name">templatePath</span><span class="param-type">string</span>
        <br>
        <p class="param-description">The first location to check for the template directory, also when <code>externalTemplate</code> is <code>false</code>.  If this is not set, the default locations are searched, unless <code>externalTemplate</code> is <code>false</code>.</p>
      </li>
      <li class="param-li">
        <span class="param-name">workdirPath</span><span class="param-type">string</span>
        <br>
        <p class="param-description">The path to the working directory.  If this is a relative path it will be evaluated relative to the repo path. If this is not the &quot;natural&quot; working directory, a .git gitlink file will be created here linking to the repo path.</p>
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
    <p class="param-description">A new repository.</p>
  </li>
</ul>

### Examples

Basic example.

```ts
import { initRepository } from 'es-git';

const repo = await initRepository('/path/to/repo');
```

Create bare repository.

```ts
import { initRepository } from 'es-git';

const repo = await initRepository('/path/to/repo.git', {
  bare: true,
});
```

## openRepository {#openRepository}

Attempt to open an already-existing repository at `path`.

```ts
function openRepository(
  path: string,
  options?: RepositoryOpenOptions | null | undefined,
  signal?: AbortSignal | null | undefined,
): Promise<Repository>;
```

### Parameters

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">path</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">string</span>
    <br>
    <p class="param-description">Directory path to repository already-existing.</p>
  </li>
  <li class="param-li param-li-root">
    <span class="param-name">options</span><span class="param-type">RepositoryOpenOptions | null</span>
    <br>
    <p class="param-description">Options which can be used to configure how a repository is initialized.</p>
    <ul class="param-ul">
      <li class="param-li">
        <span class="param-name">bare</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">If this option is <code>true</code>, force opening the repository as bare event if it isn&#39;t, ignoring any working directory, and defer loading the repository configuration for performance.</p>
      </li>
      <li class="param-li">
        <span class="param-name">ceilingDirs</span><span class="param-type">string[]</span>
        <br>
        <p class="param-description">Absolute paths that the search through parent directories will stop before entering. Relative paths are ignored.</p>
      </li>
      <li class="param-li">
        <span class="param-name">crossFs</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">If this option is <code>true</code>, the search through parent directories continues across filesystem boundaries (detected when the stat st_dev field changes). Default: <code>false</code>.</p>
      </li>
      <li class="param-li">
        <span class="param-name">fromEnv</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">If this option is <code>true</code>, <code>open</code> will ignore other options and <code>ceilingDirs</code>, and respect the same environment variables git does. Note, however, that <code>path</code> overrides <code>$GIT_DIR</code>.</p>
      </li>
      <li class="param-li">
        <span class="param-name">noDotgit</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">If this options is <code>true</code>, don&#39;t try appending <code>/.git</code> to <code>path</code>.</p>
      </li>
      <li class="param-li">
        <span class="param-name">noSearch</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">If this option is <code>true</code>, the path must point directly to a repository; otherwise, this may point to a subdirectory of a repository, and <code>open</code> will search up through parent directories.</p>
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
    <p class="param-description">Opened repository.</p>
  </li>
</ul>

### Examples

Basic example.

```ts
import { openRepository } from 'es-git';

const repo = await openRepository('/path/to/repo');
```

Open bare repository.

```ts
import { openRepository } from 'es-git';

const repo = await openRepository('/path/to/repo.git', {
  bare: true,
});
```

## openRepositoryFromWorktree {#openRepositoryFromWorktree}

Open a repository from a worktree.

This will open the repository associated with the given worktree.

```ts
function openRepositoryFromWorktree(worktree: Worktree): Repository;
```

### Parameters

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">worktree</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">Worktree</span>
    <br>
    <p class="param-description">Worktree to open repository from.</p>
  </li>
</ul>

### Returns

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Repository</span>
    <br>
    <p class="param-description">Repository instance.</p>
  </li>
</ul>

### Errors

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">Throws error if opening the repository fails.</p>
  </li>
</ul>

### Examples

Open a repository from a worktree.

```ts
import { openWorktreeFromRepository, openRepositoryFromWorktree } from 'es-git';

const worktree = await openWorktreeFromRepository(repo);
const repo = openRepositoryFromWorktree(worktree);
```

## addIgnoreRule {#addIgnoreRule}

Add ignore rules for a repository.

This adds ignore rules to the repository. The rules will be used
in addition to any existing ignore rules (such as .gitignore files).

```ts
addIgnoreRule(rules: string): void;
```

### Parameters

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">rules</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">string</span>
    <br>
    <p class="param-description">Rules to add, separated by newlines.</p>
  </li>
</ul>

### Examples

```ts
import { openRepository } from 'es-git';

const repo = await openRepository('./path/to/repo');
repo.addIgnoreRule("node_modules/");
```

## analyzeMerge {#analyzeMerge}

Analyzes the given branch(es) and determines the opportunities for
merging them into the HEAD of the repository.

```ts
analyzeMergeFor(theirHeads: AnnotatedCommit[]): MergeAnalysisResult;
```

### Parameters

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">theirHeads</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">AnnotatedCommit[]</span>
    <br>
    <p class="param-description">The heads to merge into.</p>
  </li>
</ul>

### Returns

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">MergeAnalysisResult</span>
    <br>
    <p class="param-description">Merge analysis result.</p>
    <ul class="param-ul">
      <li class="param-li">
        <span class="param-name">analysis</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">MergeAnalysis</span>
        <br>
        <ul class="param-ul">
          <li class="param-li">
            <span class="param-name">fastForward</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">boolean</span>
            <br>
            <p class="param-description">The given merge input is a fast-forward from HEAD and no merge needs to be performed.  Instead, the client can check out the given merge input.</p>
          </li>
          <li class="param-li">
            <span class="param-name">none</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">boolean</span>
            <br>
            <p class="param-description">No merge is possible.</p>
          </li>
          <li class="param-li">
            <span class="param-name">normal</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">boolean</span>
            <br>
            <p class="param-description">A &quot;normal&quot; merge; both HEAD and the given merge input have diverged from their common ancestor. The divergent commits must be merged.</p>
          </li>
          <li class="param-li">
            <span class="param-name">unborn</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">boolean</span>
            <br>
            <p class="param-description">The HEAD of the current repository is &quot;unborn&quot; and does not point to a valid commit.  No merge can be performed, but the caller may wish to simply set HEAD to the target commit(s).</p>
          </li>
          <li class="param-li">
            <span class="param-name">upToDate</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">boolean</span>
            <br>
            <p class="param-description">All given merge inputs are reachable from HEAD, meaning the repository is up-to-date and no merge needs to be performed.</p>
          </li>
        </ul>
      </li>
      <li class="param-li">
        <span class="param-name">preference</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">MergePreference</span>
        <br>
        <ul class="param-ul">
          <li class="param-li">
            <span class="param-name">fastForwardOnly</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">boolean</span>
            <br>
            <p class="param-description">There is a <code>merge.ff=only</code> configuration setting, suggesting that the user only wants fast-forward merges.</p>
          </li>
          <li class="param-li">
            <span class="param-name">noFastForward</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">boolean</span>
            <br>
            <p class="param-description">There is a <code>merge.ff=false</code> configuration setting, suggesting that the user does not want to allow a fast-forward merge.</p>
          </li>
          <li class="param-li">
            <span class="param-name">none</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">boolean</span>
            <br>
            <p class="param-description">No configuration was found that suggests a preferred behavior for merge.</p>
          </li>
        </ul>
      </li>
    </ul>
  </li>
</ul>

## analyzeMergeForRef {#analyzeMergeForRef}

Analyzes the given branch(es) and determines the opportunities for
merging them into a reference.

```ts
analyzeMergeForRef(ourRef: Reference, theirHeads: AnnotatedCommit[]): MergeAnalysisResult;
```

### Parameters

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">ourRef</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">Reference</span>
    <br>
    <p class="param-description">The reference to perform the analysis from.</p>
  </li>
  <li class="param-li param-li-root">
    <span class="param-name">theirHeads</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">AnnotatedCommit[]</span>
    <br>
    <p class="param-description">The heads to merge into.</p>
  </li>
</ul>

### Returns

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">MergeAnalysisResult</span>
    <br>
    <p class="param-description">Merge analysis result.</p>
    <ul class="param-ul">
      <li class="param-li">
        <span class="param-name">analysis</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">MergeAnalysis</span>
        <br>
        <ul class="param-ul">
          <li class="param-li">
            <span class="param-name">fastForward</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">boolean</span>
            <br>
            <p class="param-description">The given merge input is a fast-forward from HEAD and no merge needs to be performed.  Instead, the client can check out the given merge input.</p>
          </li>
          <li class="param-li">
            <span class="param-name">none</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">boolean</span>
            <br>
            <p class="param-description">No merge is possible.</p>
          </li>
          <li class="param-li">
            <span class="param-name">normal</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">boolean</span>
            <br>
            <p class="param-description">A &quot;normal&quot; merge; both HEAD and the given merge input have diverged from their common ancestor. The divergent commits must be merged.</p>
          </li>
          <li class="param-li">
            <span class="param-name">unborn</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">boolean</span>
            <br>
            <p class="param-description">The HEAD of the current repository is &quot;unborn&quot; and does not point to a valid commit.  No merge can be performed, but the caller may wish to simply set HEAD to the target commit(s).</p>
          </li>
          <li class="param-li">
            <span class="param-name">upToDate</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">boolean</span>
            <br>
            <p class="param-description">All given merge inputs are reachable from HEAD, meaning the repository is up-to-date and no merge needs to be performed.</p>
          </li>
        </ul>
      </li>
      <li class="param-li">
        <span class="param-name">preference</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">MergePreference</span>
        <br>
        <ul class="param-ul">
          <li class="param-li">
            <span class="param-name">fastForwardOnly</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">boolean</span>
            <br>
            <p class="param-description">There is a <code>merge.ff=only</code> configuration setting, suggesting that the user only wants fast-forward merges.</p>
          </li>
          <li class="param-li">
            <span class="param-name">noFastForward</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">boolean</span>
            <br>
            <p class="param-description">There is a <code>merge.ff=false</code> configuration setting, suggesting that the user does not want to allow a fast-forward merge.</p>
          </li>
          <li class="param-li">
            <span class="param-name">none</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">boolean</span>
            <br>
            <p class="param-description">No configuration was found that suggests a preferred behavior for merge.</p>
          </li>
        </ul>
      </li>
    </ul>
  </li>
</ul>

## apply {#apply}

Apply a Diff to the given repo, making changes directly in the working directory, the index, or both.

```ts
apply(diff: Diff, location: ApplyLocation, options?: ApplyOptions | null | undefined): void;
```

### Parameters

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">diff</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">Diff</span>
    <br>
    <p class="param-description">The diff to apply</p>
  </li>
  <li class="param-li param-li-root">
    <span class="param-name">location</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">ApplyLocation</span>
    <br>
    <p class="param-description">The location to apply</p>
    <p class="param-description">Possible application locations for git_apply<br>see &lt;https://libgit2.org/libgit2/#HEAD/type/git_apply_options&gt;</p>
  </li>
  <li class="param-li param-li-root">
    <span class="param-name">options</span><span class="param-type">ApplyOptions | null</span>
    <br>
    <p class="param-description">The options for the apply</p>
    <ul class="param-ul">
      <li class="param-li">
        <span class="param-name">check</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Don&#39;t actually make changes, just test that the patch applies.</p>
      </li>
    </ul>
  </li>
</ul>

### Errors

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">Throws if sparse checkout is enabled and the diff touches files outside it, or adds a file in place of a<br>directory with such files. Call <code>sparseCheckoutDisable()</code> first.</p>
  </li>
</ul>

## applyToTree {#applyToTree}

Apply a Diff to the provided tree, and return the resulting Index.

```ts
applyToTree(
  tree: Tree,
  diff: Diff,
  options?: ApplyOptions | null | undefined
): Index;
```

### Parameters

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">tree</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">Tree</span>
    <br>
    <p class="param-description">The tree to apply the diff to</p>
  </li>
  <li class="param-li param-li-root">
    <span class="param-name">diff</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">Diff</span>
    <br>
    <p class="param-description">The diff to apply</p>
  </li>
  <li class="param-li param-li-root">
    <span class="param-name">options</span><span class="param-type">ApplyOptions | null</span>
    <br>
    <p class="param-description">The options for the apply</p>
    <ul class="param-ul">
      <li class="param-li">
        <span class="param-name">check</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Don&#39;t actually make changes, just test that the patch applies.</p>
      </li>
    </ul>
  </li>
</ul>

### Returns

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Index</span>
    <br>
    <p class="param-description">The postimage of the application</p>
  </li>
</ul>

## blameFile {#blameFile}

Creates a blame object for the file at the given path

```ts
blameFile(path: string, options?: BlameOptions): Blame;
```

### Parameters

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">path</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">string</span>
    <br>
    <p class="param-description">Path to the file to blame</p>
  </li>
  <li class="param-li param-li-root">
    <span class="param-name">options</span><span class="param-type">BlameOptions | null</span>
    <br>
    <p class="param-description">Options to control blame behavior</p>
    <ul class="param-ul">
      <li class="param-li">
        <span class="param-name">firstParent</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Restrict search to commits reachable following only first parents.</p>
      </li>
      <li class="param-li">
        <span class="param-name">ignoreWhitespace</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Ignore whitespace differences.</p>
      </li>
      <li class="param-li">
        <span class="param-name">maxLine</span><span class="param-type">number</span>
        <br>
        <p class="param-description">The maximum line number to blame (1-based index)</p>
      </li>
      <li class="param-li">
        <span class="param-name">minLine</span><span class="param-type">number</span>
        <br>
        <p class="param-description">The minimum line number to blame (1-based index)</p>
      </li>
      <li class="param-li">
        <span class="param-name">newestCommit</span><span class="param-type">string</span>
        <br>
        <p class="param-description">The oid of the newest commit to consider. Defaults to HEAD.</p>
      </li>
      <li class="param-li">
        <span class="param-name">oldestCommit</span><span class="param-type">string</span>
        <br>
        <p class="param-description">The oid of the oldest commit to consider. The blame algorithm will stop when this commit is reached.</p>
      </li>
      <li class="param-li">
        <span class="param-name">path</span><span class="param-type">string</span>
        <br>
        <p class="param-description">The path to the file being worked on. Path has to be relative to the repo root.</p>
      </li>
      <li class="param-li">
        <span class="param-name">trackCopiesAnyCommitCopies</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Track lines that have been copied from another file that exists in any commit.</p>
      </li>
      <li class="param-li">
        <span class="param-name">trackCopiesSameCommitCopies</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Track lines that have been copied from another file that exists in the same commit.</p>
      </li>
      <li class="param-li">
        <span class="param-name">trackCopiesSameCommitMoves</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Track lines that have moved across files in the same commit.</p>
      </li>
      <li class="param-li">
        <span class="param-name">trackLinesMovement</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Track lines that have moved within a file. This is the git-blame -M option.</p>
      </li>
      <li class="param-li">
        <span class="param-name">useMailmap</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Use mailmap file to map author and committer names and email addresses to canonical real names and email addresses.</p>
      </li>
    </ul>
  </li>
</ul>

### Returns

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Blame</span>
    <br>
    <p class="param-description">Blame object for the specified file</p>
  </li>
</ul>

### Errors

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">If the file doesn&#39;t exist or can&#39;t be opened, or if <code>newestCommit</code> or <code>oldestCommit</code> is not an object ID</p>
  </li>
</ul>

### Examples

```ts
// Blame the entire file
const blame = repo.blameFile('path/to/file.js');

// Blame a single line
const lineBlame = repo.blameFile('path/to/file.js', { minLine: 10, maxLine: 10 });

// Blame a range of lines
const rangeBlame = repo.blameFile('path/to/file.js', { minLine: 5, maxLine: 15 });
```

## branches {#branches}

Create an iterator which loops over the requested branches.

```ts
branches(filter?: BranchesFilter | null | undefined): Branches;
```

### Parameters

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">filter</span><span class="param-type">BranchesFilter | null</span>
    <br>
    <p class="param-description">Filter for the branches iterator.</p>
    <ul class="param-ul">
      <li class="param-li">
        <span class="param-name">type</span><span class="param-type">BranchType</span>
        <br>
        <p class="param-description">Branch type to filter.</p>
        <p class="param-description">- <code>Local</code> : A local branch not on a remote.<br>- <code>Remote</code> : A branch for a remote.</p>
      </li>
    </ul>
  </li>
</ul>

### Returns

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Branches</span>
    <br>
    <p class="param-description">An iterator which loops over the requested branches.</p>
  </li>
</ul>

### Errors

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">The iterator throws an <code>InvalidUtf8</code> error at a branch whose name is not valid UTF-8. To go on with the<br>branches after it, loop over the same iterator again.</p>
  </li>
</ul>

### Examples

```ts
import { openRepository } from 'es-git';

const repo = await openRepository('/path/to/repo');

for (const branch of repo.branches()) {
  console.log(branch.type); // "Local"
  console.log(branch.name); // "main"
}
```

## checkoutHead {#checkoutHead}

Updates files in the index and the working tree to match the content of
the commit pointed at by HEAD.

If the repository already has an index, files are compared with HEAD. Right after `setHead()` this then does not
write the files that differ between the two commits, unless `force` is set; `recreateMissing` writes only the
missing ones. To switch branches, call `checkoutTree()` with the new commit before `setHead()`.

With `force`, a staged change stays in the index if the file in the working directory already equals the one in HEAD.

```ts
checkoutHead(options?: CheckoutOptions | undefined | null): void;
```

### Parameters

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">options</span><span class="param-type">CheckoutOptions | null</span>
    <br>
    <p class="param-description">Options for checkout.</p>
    <ul class="param-ul">
      <li class="param-li">
        <span class="param-name">allowConflicts</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">In safe mode, apply safe file updates even when there are conflicts instead of canceling the checkout.  Defaults to false.</p>
      </li>
      <li class="param-li">
        <span class="param-name">ancestorLabel</span><span class="param-type">string</span>
        <br>
        <p class="param-description">The name of the common ancestor side of conflicts</p>
      </li>
      <li class="param-li">
        <span class="param-name">conflictStyleDiff3</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Indicates whether to include common ancestor data in diff3 format files for conflicts.  Defaults to false.</p>
      </li>
      <li class="param-li">
        <span class="param-name">conflictStyleMerge</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Indicate whether a normal merge file should be written for conflicts.  Defaults to false.</p>
      </li>
      <li class="param-li">
        <span class="param-name">dirPerm</span><span class="param-type">number</span>
        <br>
        <p class="param-description">Set the mode with which new directories are created.  Default is 0755</p>
      </li>
      <li class="param-li">
        <span class="param-name">disableFilters</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Indicate whether to apply filters like CRLF conversion.</p>
      </li>
      <li class="param-li">
        <span class="param-name">disablePathspecMatch</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Treat paths specified in <code>path</code> as exact file paths instead of as pathspecs.</p>
      </li>
      <li class="param-li">
        <span class="param-name">dryRun</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Do not change any file in the working directory.  <code>merge()</code>, <code>cherrypick()</code> and <code>revert()</code> still change the repository with this option: conflicts in the paths of the checkout go into the index unless <code>updateIndex</code> is <code>false</code> or <code>skipUnmerged</code> is <code>true</code>, and <code>state()</code> changes until <code>cleanupState()</code>. Use <code>mergeCommits()</code>, <code>cherrypickCommit()</code> or <code>revertCommit()</code> to compute the result without a change to the working directory, the index or the state. They can still write objects.</p>
      </li>
      <li class="param-li">
        <span class="param-name">filePerm</span><span class="param-type">number</span>
        <br>
        <p class="param-description">Set the mode with which new files are created.  The default is 0644 or 0755 as dictated by the blob.</p>
      </li>
      <li class="param-li">
        <span class="param-name">force</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Take any action necessary to get the working directory to match the target including potentially discarding modified files.</p>
      </li>
      <li class="param-li">
        <span class="param-name">ourLabel</span><span class="param-type">string</span>
        <br>
        <p class="param-description">The name of the common our side of conflicts</p>
      </li>
      <li class="param-li">
        <span class="param-name">overwriteIgnored</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Indicate whether ignored files should be overwritten during the checkout.  Defaults to true.</p>
      </li>
      <li class="param-li">
        <span class="param-name">path</span><span class="param-type">string</span>
        <br>
        <p class="param-description">Add a path to be checked out.  The path is a <a href="https://git-scm.com/docs/gitglossary.html#Documentation/gitglossary.txt-aiddefpathspecapathspec">pathspec</a> pattern, unless <code>disablePathspecMatch</code> is set.  If no paths are specified, then all files are checked out. Otherwise only these specified paths are checked out.</p>
      </li>
      <li class="param-li">
        <span class="param-name">recreateMissing</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">In safe mode, create files that don&#39;t exist.  Defaults to false.</p>
      </li>
      <li class="param-li">
        <span class="param-name">refresh</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Indicate whether the index and git attributes should be refreshed from disk before any operations.  Defaults to true,</p>
      </li>
      <li class="param-li">
        <span class="param-name">removeIgnored</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Remove ignored files from the working dir.  Defaults to false.</p>
      </li>
      <li class="param-li">
        <span class="param-name">removeUntracked</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Remove untracked files from the working dir.  Defaults to false.</p>
      </li>
      <li class="param-li">
        <span class="param-name">safe</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Indicate that the checkout should be performed safely, allowing new files to be created but not overwriting existing files or changes.  This is the default.</p>
      </li>
      <li class="param-li">
        <span class="param-name">skipUnmerged</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Skip files with unmerged index entries.  Defaults to false.</p>
      </li>
      <li class="param-li">
        <span class="param-name">targetDir</span><span class="param-type">string</span>
        <br>
        <p class="param-description">Set the directory to check out to</p>
      </li>
      <li class="param-li">
        <span class="param-name">theirLabel</span><span class="param-type">string</span>
        <br>
        <p class="param-description">The name of the common their side of conflicts</p>
      </li>
      <li class="param-li">
        <span class="param-name">updateIndex</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Prevents checkout from writing the updated files&#39; information to the index.  Defaults to true.</p>
      </li>
      <li class="param-li">
        <span class="param-name">updateOnly</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Only update the contents of files that already exist.  If set, files will not be created or deleted.  Defaults to false.</p>
      </li>
      <li class="param-li">
        <span class="param-name">useOurs</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Indicate whether the checkout should proceed on conflicts by using the stage 2 version of the file (&quot;ours&quot;).  Defaults to false.</p>
      </li>
      <li class="param-li">
        <span class="param-name">useTheirs</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Indicate whether the checkout should proceed on conflicts by using the stage 3 version of the file (&quot;theirs&quot;).  Defaults to false.</p>
      </li>
    </ul>
  </li>
</ul>

### Errors

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">Throws if sparse checkout is enabled and <code>force</code> or <code>recreateMissing</code> is set,<br>because those write every file regardless of it. Call <code>sparseCheckoutDisable()</code> first.</p>
  </li>
</ul>

## checkoutIndex {#checkoutIndex}

Updates files in the working tree to match the content of the index.

```ts
checkoutIndex(
  index?: Index | undefined | null,
  options?: CheckoutOptions | undefined | null,
): void;
```

### Parameters

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">index</span><span class="param-type">Index | null</span>
    <br>
    <p class="param-description">Index to checkout. If not given, the repository&#39;s index will be used.</p>
  </li>
  <li class="param-li param-li-root">
    <span class="param-name">options</span><span class="param-type">CheckoutOptions | null</span>
    <br>
    <p class="param-description">Options for checkout.</p>
    <ul class="param-ul">
      <li class="param-li">
        <span class="param-name">allowConflicts</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">In safe mode, apply safe file updates even when there are conflicts instead of canceling the checkout.  Defaults to false.</p>
      </li>
      <li class="param-li">
        <span class="param-name">ancestorLabel</span><span class="param-type">string</span>
        <br>
        <p class="param-description">The name of the common ancestor side of conflicts</p>
      </li>
      <li class="param-li">
        <span class="param-name">conflictStyleDiff3</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Indicates whether to include common ancestor data in diff3 format files for conflicts.  Defaults to false.</p>
      </li>
      <li class="param-li">
        <span class="param-name">conflictStyleMerge</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Indicate whether a normal merge file should be written for conflicts.  Defaults to false.</p>
      </li>
      <li class="param-li">
        <span class="param-name">dirPerm</span><span class="param-type">number</span>
        <br>
        <p class="param-description">Set the mode with which new directories are created.  Default is 0755</p>
      </li>
      <li class="param-li">
        <span class="param-name">disableFilters</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Indicate whether to apply filters like CRLF conversion.</p>
      </li>
      <li class="param-li">
        <span class="param-name">disablePathspecMatch</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Treat paths specified in <code>path</code> as exact file paths instead of as pathspecs.</p>
      </li>
      <li class="param-li">
        <span class="param-name">dryRun</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Do not change any file in the working directory.  <code>merge()</code>, <code>cherrypick()</code> and <code>revert()</code> still change the repository with this option: conflicts in the paths of the checkout go into the index unless <code>updateIndex</code> is <code>false</code> or <code>skipUnmerged</code> is <code>true</code>, and <code>state()</code> changes until <code>cleanupState()</code>. Use <code>mergeCommits()</code>, <code>cherrypickCommit()</code> or <code>revertCommit()</code> to compute the result without a change to the working directory, the index or the state. They can still write objects.</p>
      </li>
      <li class="param-li">
        <span class="param-name">filePerm</span><span class="param-type">number</span>
        <br>
        <p class="param-description">Set the mode with which new files are created.  The default is 0644 or 0755 as dictated by the blob.</p>
      </li>
      <li class="param-li">
        <span class="param-name">force</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Take any action necessary to get the working directory to match the target including potentially discarding modified files.</p>
      </li>
      <li class="param-li">
        <span class="param-name">ourLabel</span><span class="param-type">string</span>
        <br>
        <p class="param-description">The name of the common our side of conflicts</p>
      </li>
      <li class="param-li">
        <span class="param-name">overwriteIgnored</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Indicate whether ignored files should be overwritten during the checkout.  Defaults to true.</p>
      </li>
      <li class="param-li">
        <span class="param-name">path</span><span class="param-type">string</span>
        <br>
        <p class="param-description">Add a path to be checked out.  The path is a <a href="https://git-scm.com/docs/gitglossary.html#Documentation/gitglossary.txt-aiddefpathspecapathspec">pathspec</a> pattern, unless <code>disablePathspecMatch</code> is set.  If no paths are specified, then all files are checked out. Otherwise only these specified paths are checked out.</p>
      </li>
      <li class="param-li">
        <span class="param-name">recreateMissing</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">In safe mode, create files that don&#39;t exist.  Defaults to false.</p>
      </li>
      <li class="param-li">
        <span class="param-name">refresh</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Indicate whether the index and git attributes should be refreshed from disk before any operations.  Defaults to true,</p>
      </li>
      <li class="param-li">
        <span class="param-name">removeIgnored</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Remove ignored files from the working dir.  Defaults to false.</p>
      </li>
      <li class="param-li">
        <span class="param-name">removeUntracked</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Remove untracked files from the working dir.  Defaults to false.</p>
      </li>
      <li class="param-li">
        <span class="param-name">safe</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Indicate that the checkout should be performed safely, allowing new files to be created but not overwriting existing files or changes.  This is the default.</p>
      </li>
      <li class="param-li">
        <span class="param-name">skipUnmerged</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Skip files with unmerged index entries.  Defaults to false.</p>
      </li>
      <li class="param-li">
        <span class="param-name">targetDir</span><span class="param-type">string</span>
        <br>
        <p class="param-description">Set the directory to check out to</p>
      </li>
      <li class="param-li">
        <span class="param-name">theirLabel</span><span class="param-type">string</span>
        <br>
        <p class="param-description">The name of the common their side of conflicts</p>
      </li>
      <li class="param-li">
        <span class="param-name">updateIndex</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Prevents checkout from writing the updated files&#39; information to the index.  Defaults to true.</p>
      </li>
      <li class="param-li">
        <span class="param-name">updateOnly</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Only update the contents of files that already exist.  If set, files will not be created or deleted.  Defaults to false.</p>
      </li>
      <li class="param-li">
        <span class="param-name">useOurs</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Indicate whether the checkout should proceed on conflicts by using the stage 2 version of the file (&quot;ours&quot;).  Defaults to false.</p>
      </li>
      <li class="param-li">
        <span class="param-name">useTheirs</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Indicate whether the checkout should proceed on conflicts by using the stage 3 version of the file (&quot;theirs&quot;).  Defaults to false.</p>
      </li>
    </ul>
  </li>
</ul>

### Errors

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">Throws if sparse checkout is enabled and <code>force</code> or <code>recreateMissing</code> is set,<br>because those write every file regardless of it, or if the index has added or changed files outside the sparse<br>checkout, or a file in place of a directory with such files. Call <code>sparseCheckoutDisable()</code> first.</p>
  </li>
</ul>

## checkoutTree {#checkoutTree}

Updates files in the index and working tree to match the content of the
tree pointed at by the treeish.

```ts
checkoutTree(treeish: GitObject, options?: CheckoutOptions | undefined | null): void;
```

### Parameters

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">treeish</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">GitObject</span>
    <br>
    <p class="param-description">Git object which tree pointed.</p>
  </li>
  <li class="param-li param-li-root">
    <span class="param-name">options</span><span class="param-type">CheckoutOptions | null</span>
    <br>
    <p class="param-description">Options for checkout.</p>
    <ul class="param-ul">
      <li class="param-li">
        <span class="param-name">allowConflicts</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">In safe mode, apply safe file updates even when there are conflicts instead of canceling the checkout.  Defaults to false.</p>
      </li>
      <li class="param-li">
        <span class="param-name">ancestorLabel</span><span class="param-type">string</span>
        <br>
        <p class="param-description">The name of the common ancestor side of conflicts</p>
      </li>
      <li class="param-li">
        <span class="param-name">conflictStyleDiff3</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Indicates whether to include common ancestor data in diff3 format files for conflicts.  Defaults to false.</p>
      </li>
      <li class="param-li">
        <span class="param-name">conflictStyleMerge</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Indicate whether a normal merge file should be written for conflicts.  Defaults to false.</p>
      </li>
      <li class="param-li">
        <span class="param-name">dirPerm</span><span class="param-type">number</span>
        <br>
        <p class="param-description">Set the mode with which new directories are created.  Default is 0755</p>
      </li>
      <li class="param-li">
        <span class="param-name">disableFilters</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Indicate whether to apply filters like CRLF conversion.</p>
      </li>
      <li class="param-li">
        <span class="param-name">disablePathspecMatch</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Treat paths specified in <code>path</code> as exact file paths instead of as pathspecs.</p>
      </li>
      <li class="param-li">
        <span class="param-name">dryRun</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Do not change any file in the working directory.  <code>merge()</code>, <code>cherrypick()</code> and <code>revert()</code> still change the repository with this option: conflicts in the paths of the checkout go into the index unless <code>updateIndex</code> is <code>false</code> or <code>skipUnmerged</code> is <code>true</code>, and <code>state()</code> changes until <code>cleanupState()</code>. Use <code>mergeCommits()</code>, <code>cherrypickCommit()</code> or <code>revertCommit()</code> to compute the result without a change to the working directory, the index or the state. They can still write objects.</p>
      </li>
      <li class="param-li">
        <span class="param-name">filePerm</span><span class="param-type">number</span>
        <br>
        <p class="param-description">Set the mode with which new files are created.  The default is 0644 or 0755 as dictated by the blob.</p>
      </li>
      <li class="param-li">
        <span class="param-name">force</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Take any action necessary to get the working directory to match the target including potentially discarding modified files.</p>
      </li>
      <li class="param-li">
        <span class="param-name">ourLabel</span><span class="param-type">string</span>
        <br>
        <p class="param-description">The name of the common our side of conflicts</p>
      </li>
      <li class="param-li">
        <span class="param-name">overwriteIgnored</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Indicate whether ignored files should be overwritten during the checkout.  Defaults to true.</p>
      </li>
      <li class="param-li">
        <span class="param-name">path</span><span class="param-type">string</span>
        <br>
        <p class="param-description">Add a path to be checked out.  The path is a <a href="https://git-scm.com/docs/gitglossary.html#Documentation/gitglossary.txt-aiddefpathspecapathspec">pathspec</a> pattern, unless <code>disablePathspecMatch</code> is set.  If no paths are specified, then all files are checked out. Otherwise only these specified paths are checked out.</p>
      </li>
      <li class="param-li">
        <span class="param-name">recreateMissing</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">In safe mode, create files that don&#39;t exist.  Defaults to false.</p>
      </li>
      <li class="param-li">
        <span class="param-name">refresh</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Indicate whether the index and git attributes should be refreshed from disk before any operations.  Defaults to true,</p>
      </li>
      <li class="param-li">
        <span class="param-name">removeIgnored</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Remove ignored files from the working dir.  Defaults to false.</p>
      </li>
      <li class="param-li">
        <span class="param-name">removeUntracked</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Remove untracked files from the working dir.  Defaults to false.</p>
      </li>
      <li class="param-li">
        <span class="param-name">safe</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Indicate that the checkout should be performed safely, allowing new files to be created but not overwriting existing files or changes.  This is the default.</p>
      </li>
      <li class="param-li">
        <span class="param-name">skipUnmerged</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Skip files with unmerged index entries.  Defaults to false.</p>
      </li>
      <li class="param-li">
        <span class="param-name">targetDir</span><span class="param-type">string</span>
        <br>
        <p class="param-description">Set the directory to check out to</p>
      </li>
      <li class="param-li">
        <span class="param-name">theirLabel</span><span class="param-type">string</span>
        <br>
        <p class="param-description">The name of the common their side of conflicts</p>
      </li>
      <li class="param-li">
        <span class="param-name">updateIndex</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Prevents checkout from writing the updated files&#39; information to the index.  Defaults to true.</p>
      </li>
      <li class="param-li">
        <span class="param-name">updateOnly</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Only update the contents of files that already exist.  If set, files will not be created or deleted.  Defaults to false.</p>
      </li>
      <li class="param-li">
        <span class="param-name">useOurs</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Indicate whether the checkout should proceed on conflicts by using the stage 2 version of the file (&quot;ours&quot;).  Defaults to false.</p>
      </li>
      <li class="param-li">
        <span class="param-name">useTheirs</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Indicate whether the checkout should proceed on conflicts by using the stage 3 version of the file (&quot;theirs&quot;).  Defaults to false.</p>
      </li>
    </ul>
  </li>
</ul>

### Errors

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">Throws if sparse checkout is enabled and <code>force</code> or <code>recreateMissing</code> is set,<br>because those write every file regardless of it, or if the tree adds or changes files outside the sparse checkout,<br>deletes one that has staged changes, or has a file in place of a directory with such files. Call<br><code>sparseCheckoutDisable()</code> first.</p>
  </li>
</ul>

## cherrypick {#cherrypick}

Cherrypicks the given commit onto HEAD and updates the working tree and index.
This method prepares the index and tree as if the commit were applied, but does not actually make a new commit.

```ts
cherrypick(
  commit: Commit,
  options?: CherrypickOptions | undefined | null,
): void;
```

### Parameters

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">commit</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">Commit</span>
    <br>
    <p class="param-description">The commit to cherrypick.</p>
  </li>
  <li class="param-li param-li-root">
    <span class="param-name">options</span><span class="param-type">CherrypickOptions | null</span>
    <br>
    <p class="param-description">Options for the cherrypick operation.</p>
    <ul class="param-ul">
      <li class="param-li">
        <span class="param-name">checkoutOptions</span><span class="param-type">CheckoutOptions</span>
        <br>
        <p class="param-description">Options for checkout behavior when updating working directory.</p>
        <ul class="param-ul">
          <li class="param-li">
            <span class="param-name">allowConflicts</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">In safe mode, apply safe file updates even when there are conflicts instead of canceling the checkout.  Defaults to false.</p>
          </li>
          <li class="param-li">
            <span class="param-name">ancestorLabel</span><span class="param-type">string</span>
            <br>
            <p class="param-description">The name of the common ancestor side of conflicts</p>
          </li>
          <li class="param-li">
            <span class="param-name">conflictStyleDiff3</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">Indicates whether to include common ancestor data in diff3 format files for conflicts.  Defaults to false.</p>
          </li>
          <li class="param-li">
            <span class="param-name">conflictStyleMerge</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">Indicate whether a normal merge file should be written for conflicts.  Defaults to false.</p>
          </li>
          <li class="param-li">
            <span class="param-name">dirPerm</span><span class="param-type">number</span>
            <br>
            <p class="param-description">Set the mode with which new directories are created.  Default is 0755</p>
          </li>
          <li class="param-li">
            <span class="param-name">disableFilters</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">Indicate whether to apply filters like CRLF conversion.</p>
          </li>
          <li class="param-li">
            <span class="param-name">disablePathspecMatch</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">Treat paths specified in <code>path</code> as exact file paths instead of as pathspecs.</p>
          </li>
          <li class="param-li">
            <span class="param-name">dryRun</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">Do not change any file in the working directory.  <code>merge()</code>, <code>cherrypick()</code> and <code>revert()</code> still change the repository with this option: conflicts in the paths of the checkout go into the index unless <code>updateIndex</code> is <code>false</code> or <code>skipUnmerged</code> is <code>true</code>, and <code>state()</code> changes until <code>cleanupState()</code>. Use <code>mergeCommits()</code>, <code>cherrypickCommit()</code> or <code>revertCommit()</code> to compute the result without a change to the working directory, the index or the state. They can still write objects.</p>
          </li>
          <li class="param-li">
            <span class="param-name">filePerm</span><span class="param-type">number</span>
            <br>
            <p class="param-description">Set the mode with which new files are created.  The default is 0644 or 0755 as dictated by the blob.</p>
          </li>
          <li class="param-li">
            <span class="param-name">force</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">Take any action necessary to get the working directory to match the target including potentially discarding modified files.</p>
          </li>
          <li class="param-li">
            <span class="param-name">ourLabel</span><span class="param-type">string</span>
            <br>
            <p class="param-description">The name of the common our side of conflicts</p>
          </li>
          <li class="param-li">
            <span class="param-name">overwriteIgnored</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">Indicate whether ignored files should be overwritten during the checkout.  Defaults to true.</p>
          </li>
          <li class="param-li">
            <span class="param-name">path</span><span class="param-type">string</span>
            <br>
            <p class="param-description">Add a path to be checked out.  The path is a <a href="https://git-scm.com/docs/gitglossary.html#Documentation/gitglossary.txt-aiddefpathspecapathspec">pathspec</a> pattern, unless <code>disablePathspecMatch</code> is set.  If no paths are specified, then all files are checked out. Otherwise only these specified paths are checked out.</p>
          </li>
          <li class="param-li">
            <span class="param-name">recreateMissing</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">In safe mode, create files that don&#39;t exist.  Defaults to false.</p>
          </li>
          <li class="param-li">
            <span class="param-name">refresh</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">Indicate whether the index and git attributes should be refreshed from disk before any operations.  Defaults to true,</p>
          </li>
          <li class="param-li">
            <span class="param-name">removeIgnored</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">Remove ignored files from the working dir.  Defaults to false.</p>
          </li>
          <li class="param-li">
            <span class="param-name">removeUntracked</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">Remove untracked files from the working dir.  Defaults to false.</p>
          </li>
          <li class="param-li">
            <span class="param-name">safe</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">Indicate that the checkout should be performed safely, allowing new files to be created but not overwriting existing files or changes.  This is the default.</p>
          </li>
          <li class="param-li">
            <span class="param-name">skipUnmerged</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">Skip files with unmerged index entries.  Defaults to false.</p>
          </li>
          <li class="param-li">
            <span class="param-name">targetDir</span><span class="param-type">string</span>
            <br>
            <p class="param-description">Set the directory to check out to</p>
          </li>
          <li class="param-li">
            <span class="param-name">theirLabel</span><span class="param-type">string</span>
            <br>
            <p class="param-description">The name of the common their side of conflicts</p>
          </li>
          <li class="param-li">
            <span class="param-name">updateIndex</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">Prevents checkout from writing the updated files&#39; information to the index.  Defaults to true.</p>
          </li>
          <li class="param-li">
            <span class="param-name">updateOnly</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">Only update the contents of files that already exist.  If set, files will not be created or deleted.  Defaults to false.</p>
          </li>
          <li class="param-li">
            <span class="param-name">useOurs</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">Indicate whether the checkout should proceed on conflicts by using the stage 2 version of the file (&quot;ours&quot;).  Defaults to false.</p>
          </li>
          <li class="param-li">
            <span class="param-name">useTheirs</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">Indicate whether the checkout should proceed on conflicts by using the stage 3 version of the file (&quot;theirs&quot;).  Defaults to false.</p>
          </li>
        </ul>
      </li>
      <li class="param-li">
        <span class="param-name">mainline</span><span class="param-type">number</span>
        <br>
        <p class="param-description">Parent number for merge commits (1-based).  The changes to apply are the ones the merge made relative to this parent. For a branch merged into main, <code>1</code> is main, so <code>1</code> applies the changes of the branch.</p>
      </li>
      <li class="param-li">
        <span class="param-name">mergeOptions</span><span class="param-type">MergeOptions</span>
        <br>
        <p class="param-description">Options for merge resolution when cherrypicking a merge commit.</p>
        <ul class="param-ul">
          <li class="param-li">
            <span class="param-name">diff3Style</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">Create diff3-style file</p>
          </li>
          <li class="param-li">
            <span class="param-name">failOnConflict</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">If a conflict occurs, exit immediately instead of attempting to continue resolving conflicts</p>
          </li>
          <li class="param-li">
            <span class="param-name">fileFavor</span><span class="param-type">FileFavor</span>
            <br>
            <p class="param-description">Specify a side to favor for resolving conflicts</p>
          </li>
          <li class="param-li">
            <span class="param-name">findRenames</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">Detect file renames</p>
          </li>
          <li class="param-li">
            <span class="param-name">ignoreWhitespace</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">Ignore all whitespace</p>
          </li>
          <li class="param-li">
            <span class="param-name">ignoreWhitespaceChange</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">Ignore changes in amount of whitespace</p>
          </li>
          <li class="param-li">
            <span class="param-name">ignoreWhitespaceEol</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">Ignore whitespace at end of line</p>
          </li>
          <li class="param-li">
            <span class="param-name">minimal</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">Take extra time to find minimal diff</p>
          </li>
          <li class="param-li">
            <span class="param-name">noRecursive</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">If the commits being merged have multiple merge bases, do not build a recursive merge base (by merging the multiple merge bases), instead simply use the first base.</p>
          </li>
          <li class="param-li">
            <span class="param-name">patience</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">Use the &quot;patience diff&quot; algorithm</p>
          </li>
          <li class="param-li">
            <span class="param-name">recursionLimit</span><span class="param-type">number</span>
            <br>
            <p class="param-description">Maximum number of times to merge common ancestors to build a virtual merge base when faced with criss-cross merges.  When this limit is reached, the next ancestor will simply be used instead of attempting to merge it.  The default is unlimited.</p>
          </li>
          <li class="param-li">
            <span class="param-name">renameThreshold</span><span class="param-type">number</span>
            <br>
            <p class="param-description">Similarity to consider a file renamed (default 50)</p>
          </li>
          <li class="param-li">
            <span class="param-name">simplifyAlnum</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">Condense non-alphanumeric regions for simplified diff file</p>
          </li>
          <li class="param-li">
            <span class="param-name">skipReuc</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">Do not write the REUC extension on the generated index.  This has no effect at the moment.</p>
          </li>
          <li class="param-li">
            <span class="param-name">standardStyle</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">Create standard conflicted merge files</p>
          </li>
          <li class="param-li">
            <span class="param-name">targetLimit</span><span class="param-type">number</span>
            <br>
            <p class="param-description">Maximum similarity sources to examine for renames (default 200). If the number of rename candidates (add / delete pairs) is greater than this value, inexact rename detection is aborted. This setting overrides the <code>merge.renameLimit</code> configuration value.</p>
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
    <p class="param-description">If the commit is a merge commit and no mainline is specified.</p>
  </li>
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">If there are conflicts during the cherrypick operation.</p>
  </li>
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">If sparse checkout is enabled, because cherrypicking does not respect it.<br>Call <code>sparseCheckoutDisable()</code> first.</p>
  </li>
</ul>

### Examples

```ts
import { openRepository } from 'es-git';

const repo = await openRepository('./path/to/repo');
const cherrypickCommit = repo.getCommit('cherrypick-commit');

// Cherrypick the commit onto HEAD and working tree
repo.cherrypick(cherrypickCommit);
repo.cleanupState();

// Cherrypick the commit against our commit selecting the first parent as mainline (This is necessary because, for merge commits, there is ambiguity about which side of the merge should be treated as the baseline.)
repo.cherrypick(cherrypickCommit, { mainline: 1 });
repo.cleanupState();

// Prevent working tree changes (dry run) but compute conflicts
repo.cherrypick(cherrypickCommit, { checkoutOptions: { dryRun: true } });
repo.cleanupState();

// Cherrypick the commit against our commit selecting the first parent as mainline and prevent working tree changes (dry run) but compute conflicts
repo.cherrypick(cherrypickCommit, { mainline: 1, checkoutOptions: { dryRun: true } });
repo.cleanupState();
```

## cherrypickCommit {#cherrypickCommit}

Applies a cherrypick of `cherrypickCommit` against `ourCommit` and returns the resulting Index,
without modifying the working directory or repository state.
This method does not write any changes to disk or update HEAD.
it is useful for computing what the cherrypick result would look like without actually applying it.

```ts
cherrypickCommit(
  cherrypickCommit: Commit,
  ourCommit: Commit,
  options?: CherrypickCommitOptions | undefined | null,
): Index;
```

### Parameters

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">cherrypickCommit</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">Commit</span>
    <br>
    <p class="param-description">The commit to cherrypick.</p>
  </li>
  <li class="param-li param-li-root">
    <span class="param-name">ourCommit</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">Commit</span>
    <br>
    <p class="param-description">The commit to cherrypick against (usually HEAD).</p>
  </li>
  <li class="param-li param-li-root">
    <span class="param-name">options</span><span class="param-type">CherrypickCommitOptions | null</span>
    <br>
    <p class="param-description">Options for the cherrypick.</p>
    <ul class="param-ul">
      <li class="param-li">
        <span class="param-name">mainline</span><span class="param-type">number</span>
        <br>
        <p class="param-description">Parent number for merge commits (1-based).  The changes to apply are the ones the merge made relative to this parent. For a branch merged into main, <code>1</code> is main, so <code>1</code> applies the changes of the branch.</p>
      </li>
      <li class="param-li">
        <span class="param-name">mergeOptions</span><span class="param-type">MergeOptions</span>
        <br>
        <p class="param-description">Options for merge conflict resolution.</p>
        <ul class="param-ul">
          <li class="param-li">
            <span class="param-name">diff3Style</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">Create diff3-style file</p>
          </li>
          <li class="param-li">
            <span class="param-name">failOnConflict</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">If a conflict occurs, exit immediately instead of attempting to continue resolving conflicts</p>
          </li>
          <li class="param-li">
            <span class="param-name">fileFavor</span><span class="param-type">FileFavor</span>
            <br>
            <p class="param-description">Specify a side to favor for resolving conflicts</p>
          </li>
          <li class="param-li">
            <span class="param-name">findRenames</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">Detect file renames</p>
          </li>
          <li class="param-li">
            <span class="param-name">ignoreWhitespace</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">Ignore all whitespace</p>
          </li>
          <li class="param-li">
            <span class="param-name">ignoreWhitespaceChange</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">Ignore changes in amount of whitespace</p>
          </li>
          <li class="param-li">
            <span class="param-name">ignoreWhitespaceEol</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">Ignore whitespace at end of line</p>
          </li>
          <li class="param-li">
            <span class="param-name">minimal</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">Take extra time to find minimal diff</p>
          </li>
          <li class="param-li">
            <span class="param-name">noRecursive</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">If the commits being merged have multiple merge bases, do not build a recursive merge base (by merging the multiple merge bases), instead simply use the first base.</p>
          </li>
          <li class="param-li">
            <span class="param-name">patience</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">Use the &quot;patience diff&quot; algorithm</p>
          </li>
          <li class="param-li">
            <span class="param-name">recursionLimit</span><span class="param-type">number</span>
            <br>
            <p class="param-description">Maximum number of times to merge common ancestors to build a virtual merge base when faced with criss-cross merges.  When this limit is reached, the next ancestor will simply be used instead of attempting to merge it.  The default is unlimited.</p>
          </li>
          <li class="param-li">
            <span class="param-name">renameThreshold</span><span class="param-type">number</span>
            <br>
            <p class="param-description">Similarity to consider a file renamed (default 50)</p>
          </li>
          <li class="param-li">
            <span class="param-name">simplifyAlnum</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">Condense non-alphanumeric regions for simplified diff file</p>
          </li>
          <li class="param-li">
            <span class="param-name">skipReuc</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">Do not write the REUC extension on the generated index.  This has no effect at the moment.</p>
          </li>
          <li class="param-li">
            <span class="param-name">standardStyle</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">Create standard conflicted merge files</p>
          </li>
          <li class="param-li">
            <span class="param-name">targetLimit</span><span class="param-type">number</span>
            <br>
            <p class="param-description">Maximum similarity sources to examine for renames (default 200). If the number of rename candidates (add / delete pairs) is greater than this value, inexact rename detection is aborted. This setting overrides the <code>merge.renameLimit</code> configuration value.</p>
          </li>
        </ul>
      </li>
    </ul>
  </li>
</ul>

### Returns

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Index</span>
    <br>
    <p class="param-description">The index result.</p>
  </li>
</ul>

### Errors

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">If the cherrypick commit is a merge and <code>mainline</code> is not set.</p>
  </li>
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">If there are conflicts and <code>mergeOptions.failOnConflict</code> is <code>true</code>. Otherwise the returned index has the conflicts.</p>
  </li>
</ul>

### Examples

```ts
// This is an example for cherrypick_commit
import { openRepository } from "es-git";

const repo = await openRepository("./path/to/repo");
const cherry = repo.getCommit("cherrypick-commit");
const target = repo.getCommit("onto-commit");

// Returns the Index resulting from the cherrypick in memory,
// without affecting HEAD or the working tree.
const idx = repo.cherrypickCommit(cherry, target);

// For a merge commit, `mainline` says which parent to use as the baseline (1 or 2).
const merge = repo.getCommit("merge-commit");
const mergeIdx = repo.cherrypickCommit(merge, target, { mainline: 1 });

// You can check for conflicts with idx.hasConflicts()
```

## cleanupState {#cleanupState}

Remove all the metadata associated with an ongoing command like merge,
revert, cherry-pick, etc. For example: `MERGE_HEAD`, `MERGE_MSG`, etc.

```ts
cleanupState(): void;
```

### Examples

```ts
import { openRepository } from 'es-git';

const repo = await openRepository('./repo');
// After revert or merge operations:
if (repo.state() !== 'Clean') {
  repo.cleanupState();
}
```

## clearIgnoreRules {#clearIgnoreRules}

Clear ignore rules that were explicitly added.

Resets to the default internal ignore rules.
This will not turn off rules in .gitignore files that actually exist in the filesystem.
The default internal ignores ignore ".", ".." and ".git" entries.

```ts
clearIgnoreRules(): void;
```

### Examples

```ts
import { openRepository } from 'es-git';

const repo = await openRepository('./path/to/repo');
repo.addIgnoreRule("*.log");
// Later, clear all added rules
repo.clearIgnoreRules();
```

## close {#close}

Close the repository and free what it holds: open files, memory maps and caches.

Without this call they are freed when the garbage collector finds that neither the repository nor any
object obtained from it is reachable, at a time you cannot choose. Close it when you open many
repositories in one process, or want to remove or move the directory on Windows.

- Every later use of the repository, or of a commit, remote, iterator or any other object obtained from
  it, throws `the repository is closed`. Async methods reject with it.
- Work already running, such as a fetch or the method whose callback calls `close()`, goes on to its end.
  The repository is freed after that.
- Copies stay readable: strings, plain objects, `TreeEntry`, `StatusEntry`, `ReflogEntry`, `StashEntry`,
  `DiffDelta`, `DiffFile`, `DiffStats`, `Mailmap` and `Worktree`. So does an index that exists only in memory, such
  as the result of `mergeTrees()`.
- Repositories opened separately are not affected, even for the same path. They share open pack files, which
  are closed with the last of them.
- Closing twice does nothing.

`[Symbol.dispose]()` does the same, for `using` declarations.

```ts
close(): void;
```

### Examples

```ts
import { openRepository } from 'es-git';

const repo = await openRepository('./repo');
try {
  console.log(repo.head().target());
} finally {
  repo.close();
}
```

With a `using` declaration:

```ts
using repo = await openRepository('./repo');
console.log(repo.head().target());
```

## commit {#commit}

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

```ts
commit(tree: Tree, message: string, options?: CommitOptions | null | undefined): string;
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
    <p class="param-description">If an explicit author or committer identity is invalid (for example an empty<br>name or email, or one containing <code>&lt;</code>, <code>&gt;</code> or a NUL byte), an omitted identity has no<br>configured repository default, a parent commit does not exist, or <code>updateRef</code> cannot<br>be updated. For signed commits, also throws if <code>signatureField</code> is empty or contains<br>whitespace or NUL bytes. Invalid explicit identities never fall back to the repository default.</p>
  </li>
</ul>

## commitCreateBuffer {#commitCreateBuffer}

Create the raw content of a commit object for external signing.

This creates unsigned commit content without writing it to the object database.
Sign the exact UTF-8 bytes of the returned string, then use `commit` with
`signature` and `updateRef` to write the signed commit and move a reference.
Use `commitSigned` to write only the object without updating any reference.
Changing the content, including whitespace or line endings, invalidates the signature.

When using `commit`, pass the same tree, message, parents, author and committer
with a fixed `timestamp` to both calls. Otherwise timestamps can differ when
`commit` rebuilds the content. Neither method verifies the signature.

```ts
commitCreateBuffer(
  tree: Tree,
  message: string,
  options?: CommitCreateBufferOptions | null | undefined,
): string;
```

### Parameters

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">tree</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">Tree</span>
    <br>
    <p class="param-description">Tree object to create commit content from.</p>
  </li>
  <li class="param-li param-li-root">
    <span class="param-name">message</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">string</span>
    <br>
    <p class="param-description">Commit message.</p>
  </li>
  <li class="param-li param-li-root">
    <span class="param-name">options</span><span class="param-type">CommitCreateBufferOptions | null</span>
    <br>
    <p class="param-description">Options for creating commit content.</p>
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
        <p class="param-description">Parent commit IDs. The first parent is the commit this one follows; omit for a root commit.</p>
      </li>
    </ul>
  </li>
</ul>

### Returns

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">string</span>
    <br>
    <p class="param-description">Commit content to sign externally.</p>
  </li>
</ul>

### Errors

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">If an author or committer identity is invalid, no default signature is<br>configured, or a parent commit does not exist.</p>
  </li>
</ul>

### Examples

```ts
import { execFileSync } from 'node:child_process';

// Requires GPG with a signing key configured.
const identity = {
  name: 'Seokju Na',
  email: 'seokju.me@toss.im',
  timestamp: Math.floor(Date.now() / 1000),
  offset: 0,
};
const options = { author: identity, committer: identity, parents: [repo.head().target()!] };
const content = repo.commitCreateBuffer(tree, 'signed commit', options);
const signature = execFileSync('gpg', ['--detach-sign', '--armor'], {
  input: Buffer.from(content, 'utf8'),
}).toString('utf8');
const oid = repo.commit(tree, 'signed commit', { ...options, signature, updateRef: 'HEAD' });
```

## commitSigned {#commitSigned}

Create a signed commit from externally signed commit content.

This writes the signed commit to the object database but does not update
`HEAD` or any other reference. Use `commit` with `signature` and `updateRef`
to also move a reference. If `signatureField` is omitted, Git's default
`gpgsig` field is used. The signature itself is not verified.
A single trailing newline is removed from the signature before storing it.

```ts
commitSigned(commitContent: string, signature: string, signatureField?: string | null | undefined): string;
```

### Parameters

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">commitContent</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">string</span>
    <br>
    <p class="param-description">Commit content returned by <code>commitCreateBuffer</code>.</p>
  </li>
  <li class="param-li param-li-root">
    <span class="param-name">signature</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">string</span>
    <br>
    <p class="param-description">ASCII-armored signature over <code>commitContent</code>, such as the output of <code>gpg --detach-sign --armor</code> or <code>ssh-keygen -Y sign -n git</code>.</p>
  </li>
  <li class="param-li param-li-root">
    <span class="param-name">signatureField</span><span class="param-type">string | null</span>
    <br>
    <p class="param-description">Header field name. Defaults to <code>gpgsig</code>; must not be empty or contain whitespace or NUL bytes.</p>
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
    <p class="param-description">If the commit content cannot be parsed, its tree or a parent does not exist,<br>an argument contains a NUL byte, or the signature field is empty or contains whitespace.</p>
  </li>
</ul>

### Examples

```ts
import { execFileSync } from 'node:child_process';

// Requires GPG with a signing key configured.
const content = repo.commitCreateBuffer(tree, 'signed commit', {
  parents: [repo.head().target()!],
});
const signature = execFileSync('gpg', ['--detach-sign', '--armor'], {
  input: Buffer.from(content, 'utf8'),
}).toString('utf8');
const oid = repo.commitSigned(content, signature); // HEAD is unchanged.
```

## config {#config}

Get the configuration file for this repository.

```ts
config(): Config;
```

### Returns

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Config</span>
    <br>
    <p class="param-description">If a configuration file has not been set, the default config set for the<br>repository will be returned, including global and system configurations<br>(if they are available).</p>
  </li>
</ul>

## createAnnotationTag {#createAnnotationTag}

Create a new tag in the repository from an object without creating a reference.

The message will not be cleaned up.

The tag name will be checked for validity. You must avoid the characters
'~', '^', ':', ' \ ', '?', '[', and '*', and the sequences ".." and " @
{" which have special meaning to revparse.

```ts
createAnnotationTag(
  name: string,
  target: GitObject,
  message: string,
  options?: CreateAnnotationTagOptions | null | undefined,
): string;
```

### Parameters

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">name</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">string</span>
    <br>
    <p class="param-description">The name of tag.</p>
  </li>
  <li class="param-li param-li-root">
    <span class="param-name">target</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">GitObject</span>
    <br>
    <p class="param-description">Git object to pointed by this tag.</p>
  </li>
  <li class="param-li param-li-root">
    <span class="param-name">message</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">string</span>
    <br>
    <p class="param-description">The message of tag.</p>
  </li>
  <li class="param-li param-li-root">
    <span class="param-name">options</span><span class="param-type">CreateAnnotationTagOptions | null</span>
    <br>
    <p class="param-description">Options for creating the tag.</p>
    <ul class="param-ul">
      <li class="param-li">
        <span class="param-name">tagger</span><span class="param-type">SignaturePayload</span>
        <br>
        <p class="param-description">Signature for tagger.  If not provided, default signature of repository will be used. If there is no default signature set for the repository, an error will occur.</p>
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
  </li>
</ul>

### Returns

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">string</span>
    <br>
    <p class="param-description">Tag OID(SHA1) which created.</p>
  </li>
</ul>

## createBranch {#createBranch}

Create a new branch pointing at a target commit

A new direct reference will be created pointing to this target commit.

```ts
createBranch(
  branchName: string,
  target: Commit,
  options?: CreateBranchOptions | null | undefined,
): Branch;
```

### Parameters

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">branchName</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">string</span>
    <br>
    <p class="param-description">Name for the new branch.</p>
  </li>
  <li class="param-li param-li-root">
    <span class="param-name">target</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">Commit</span>
    <br>
    <p class="param-description">Target commit which will be pointed by this branch.</p>
  </li>
  <li class="param-li param-li-root">
    <span class="param-name">options</span><span class="param-type">CreateBranchOptions | null</span>
    <br>
    <p class="param-description">Options for create branch.</p>
    <ul class="param-ul">
      <li class="param-li">
        <span class="param-name">force</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">If <code>force</code> is true and a reference already exists with the given name, it&#39;ll be replaced.</p>
      </li>
    </ul>
  </li>
</ul>

### Returns

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Branch</span>
    <br>
    <p class="param-description">Newly created branch.</p>
  </li>
</ul>

## createLightweightTag {#createLightweightTag}

Create a new lightweight tag pointing at a target object.

A new direct reference will be created pointing to this target object.

```ts
createLightweightTag(
  name: string,
  target: GitObject,
  options?: CreateLightweightTagOptions | null | undefined,
): string;
```

### Parameters

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">name</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">string</span>
    <br>
    <p class="param-description">The name of tag.</p>
  </li>
  <li class="param-li param-li-root">
    <span class="param-name">target</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">GitObject</span>
    <br>
    <p class="param-description">Git object to pointed by this tag.</p>
  </li>
  <li class="param-li param-li-root">
    <span class="param-name">options</span><span class="param-type">CreateLightweightTagOptions | null</span>
    <br>
    <p class="param-description">Options for creating the tag.</p>
    <ul class="param-ul">
      <li class="param-li">
        <span class="param-name">force</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">If <code>force</code> is true and a reference already exists with the given name, it&#39;ll be replaced.</p>
      </li>
    </ul>
  </li>
</ul>

### Returns

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">string</span>
    <br>
    <p class="param-description">Tag OID(SHA1) which created.</p>
  </li>
</ul>

## createRemote {#createRemote}

Add a remote with the default fetch refspec to the repository’s configuration.

```ts
createRemote(name: string, url: string, options?: CreateRemoteOptions | null | undefined): Remote;
```

### Parameters

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">name</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">string</span>
    <br>
    <p class="param-description">The name of the remote.</p>
  </li>
  <li class="param-li param-li-root">
    <span class="param-name">url</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">string</span>
    <br>
    <p class="param-description">Remote url.</p>
  </li>
  <li class="param-li param-li-root">
    <span class="param-name">options</span><span class="param-type">CreateRemoteOptions | null</span>
    <br>
    <p class="param-description">Options for creating remote.</p>
    <ul class="param-ul">
      <li class="param-li">
        <span class="param-name">fetchRefspec</span><span class="param-type">string</span>
        <br>
      </li>
    </ul>
  </li>
</ul>

### Returns

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Remote</span>
    <br>
    <p class="param-description">Created remote.</p>
  </li>
</ul>

## createTag {#createTag}

Create a new tag in the repository from an object.

A new reference will also be created pointing to this tag object.

The message will not be cleaned up.

The tag name will be checked for validity. You must avoid the characters
'~', '^', ':', ' \ ', '?', '[', and '*', and the sequences ".." and " @
{" which have special meaning to revparse.

```ts
createTag(
  name: string,
  target: GitObject,
  message: string,
  options?: CreateTagOptions | null | undefined,
): string;
```

### Parameters

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">name</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">string</span>
    <br>
    <p class="param-description">The name of tag.</p>
  </li>
  <li class="param-li param-li-root">
    <span class="param-name">target</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">GitObject</span>
    <br>
    <p class="param-description">Git object to pointed by this tag.</p>
  </li>
  <li class="param-li param-li-root">
    <span class="param-name">message</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">string</span>
    <br>
    <p class="param-description">The message of tag.</p>
  </li>
  <li class="param-li param-li-root">
    <span class="param-name">options</span><span class="param-type">CreateTagOptions | null</span>
    <br>
    <p class="param-description">Options for creating the tag.</p>
    <ul class="param-ul">
      <li class="param-li">
        <span class="param-name">force</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">If <code>force</code> is true and a reference already exists with the given name, it&#39;ll be replaced.</p>
      </li>
      <li class="param-li">
        <span class="param-name">tagger</span><span class="param-type">SignaturePayload</span>
        <br>
        <p class="param-description">Signature for tagger.  If not provided, default signature of repository will be used. If there is no default signature set for the repository, an error will occur.</p>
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
  </li>
</ul>

### Returns

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">string</span>
    <br>
    <p class="param-description">Tag OID(SHA1) which created.</p>
  </li>
</ul>

### Examples

```ts
import { openRepository } from 'es-git';

const repo = await openRepository('.');
const commit = repo.getCommit('828954df9f08dc8e172447cdacf0ddea1adf9e63');

const sha = repo.createTag(
  'mytag',
  commit.asObject(),
  'this is my tag message',
  {
    tagger: {
      name: 'Seokju Na',
      email: 'seokju.me@toss.im',
    },
  },
);
const tag = repo.getTag(sha);
console.log(tag.name()); // "mytag"
console.log(tag.target().id()); // "828954df9f08dc8e172447cdacf0ddea1adf9e63"
```

## deleteNote {#deleteNote}

Remove the note for an object.

The `notesRef` argument is the canonical name of the reference to use,
defaulting to "refs/notes/commits".

The id specified is the Oid of the git object to remove the note from.

```ts
deleteNote(id: string, options?: DeleteNoteOptions | null | undefined): void;
```

### Parameters

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">id</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">string</span>
    <br>
    <p class="param-description">OID of the git object to remove the note from.</p>
  </li>
  <li class="param-li param-li-root">
    <span class="param-name">options</span><span class="param-type">DeleteNoteOptions | null</span>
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

## deleteTag {#deleteTag}

Delete an existing tag reference.

```ts
deleteTag(name: string): void;
```

### Parameters

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">name</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">string</span>
    <br>
    <p class="param-description">The tag name will be checked for validity, see <code>isValidTagName</code> for some rules about valid names.</p>
  </li>
</ul>

## describe {#describe}

Describes a commit

Performs a describe operation on the current commit and the worktree.
After performing a describe on `HEAD`, a status is run and description is
considered to be dirty if there are.

```ts
describe(options?: DescribeOptions | null | undefined): Describe;
```

### Parameters

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">options</span><span class="param-type">DescribeOptions | null</span>
    <br>
    <p class="param-description">Options for describe operation.</p>
    <ul class="param-ul">
      <li class="param-li">
        <span class="param-name">describeAll</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Sets the reference lookup strategy  This behaves like the <code>--all</code> option to git-describe.</p>
      </li>
      <li class="param-li">
        <span class="param-name">describeTags</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Sets the reference lookup strategy  This behaves like the <code>--tags</code> option to git-describe.</p>
      </li>
      <li class="param-li">
        <span class="param-name">maxCandidatesTags</span><span class="param-type">number</span>
        <br>
      </li>
      <li class="param-li">
        <span class="param-name">onlyFollowFirstParent</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Indicates when calculating the distance from the matching tag or reference whether to only walk down the first-parent ancestry.</p>
      </li>
      <li class="param-li">
        <span class="param-name">pattern</span><span class="param-type">string</span>
        <br>
      </li>
      <li class="param-li">
        <span class="param-name">showCommitOidAsFallback</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">If no matching tag or reference is found whether a describe option would normally fail. This option indicates, however, that it will instead fall back to showing the full id of the commit.</p>
      </li>
    </ul>
  </li>
</ul>

### Returns

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Describe</span>
    <br>
    <p class="param-description">Instance of describe.</p>
  </li>
</ul>

## diffIndexToIndex {#diffIndexToIndex}

Create a diff between two index objects.

```ts
diffIndexToIndex(
  oldIndex: Index,
  newIndex: Index,
  options?: DiffOptions | null | undefined,
): Diff;
```

### Parameters

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">oldIndex</span><span class="param-type">Index</span>
    <br>
    <p class="param-description">Index used for the &quot;oldFile&quot; side of the delta.</p>
  </li>
  <li class="param-li param-li-root">
    <span class="param-name">newIndex</span><span class="param-type">Index</span>
    <br>
    <p class="param-description">Index used for the &quot;newFile&quot; side of the delta.</p>
  </li>
  <li class="param-li param-li-root">
    <span class="param-name">options</span><span class="param-type">DiffOptions | null</span>
    <br>
    <p class="param-description">Describing options about how the diff should be executed.</p>
    <ul class="param-ul">
      <li class="param-li">
        <span class="param-name">contextLines</span><span class="param-type">number</span>
        <br>
        <p class="param-description">Set the number of unchanged lines that define the boundary of a hunk (and to display before and after).  The default value for this is 3.</p>
      </li>
      <li class="param-li">
        <span class="param-name">disablePathspecMatch</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">If pathspecs are specified, this flag means that they should be applied as an exact match instead of a fnmatch pattern.</p>
      </li>
      <li class="param-li">
        <span class="param-name">enableFastUntrackedDirs</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">When diff finds an untracked directory, to match the behavior of core Git, it scans the contents for ignored and untracked files. If all contents are ignored, then the directory is ignored; if any contents are not ignored, then the directory is untracked. This is extra work that may not matter in many cases.  This flag turns off that scan and immediately labels an untracked directory as untracked (changing the behavior to not match core git).</p>
      </li>
      <li class="param-li">
        <span class="param-name">forceBinary</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Treat all files as binary, disabling text diffs</p>
      </li>
      <li class="param-li">
        <span class="param-name">forceText</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Treat all files as text, disabling binary attributes and detection.</p>
      </li>
      <li class="param-li">
        <span class="param-name">idAbbrev</span><span class="param-type">number</span>
        <br>
        <p class="param-description">The default value for this is <code>core.abbrev</code> or 7 if unset.</p>
      </li>
      <li class="param-li">
        <span class="param-name">ignoreBlankLines</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Ignore blank lines</p>
      </li>
      <li class="param-li">
        <span class="param-name">ignoreCase</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Flag indicating whether case insensitive filenames should be used.</p>
      </li>
      <li class="param-li">
        <span class="param-name">ignoreFilemode</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Flag indicating whether file mode changes are ignored.</p>
      </li>
      <li class="param-li">
        <span class="param-name">ignoreSubmodules</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Flag indicating whether all submodules should be treated as unmodified.</p>
      </li>
      <li class="param-li">
        <span class="param-name">ignoreWhitespace</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Ignore all whitespace</p>
      </li>
      <li class="param-li">
        <span class="param-name">ignoreWhitespaceChange</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Ignore changes in the amount of whitespace</p>
      </li>
      <li class="param-li">
        <span class="param-name">ignoreWhitespaceEol</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Ignore whitespace at the end of line</p>
      </li>
      <li class="param-li">
        <span class="param-name">includeIgnored</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Flag indicating whether ignored files are included.</p>
      </li>
      <li class="param-li">
        <span class="param-name">includeTypechange</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">If enabled, then Typechange delta records are generated.</p>
      </li>
      <li class="param-li">
        <span class="param-name">includeTypechangeTrees</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Event with <code>includeTypechange</code>, the tree returned generally shows a deleted blob. This flag correctly labels the tree transitions as a typechange record with the <code>newFile</code>&#39;s mode set to tree.  Note that the tree SHA will not be available.</p>
      </li>
      <li class="param-li">
        <span class="param-name">includeUnmodified</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Flag indicating whether unmodified files are in the diff.</p>
      </li>
      <li class="param-li">
        <span class="param-name">includeUnreadable</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Include unreadable files in the diff</p>
      </li>
      <li class="param-li">
        <span class="param-name">includeUnreadableAsUntracked</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Include unreadable files in the diff as untracked files</p>
      </li>
      <li class="param-li">
        <span class="param-name">includeUntracked</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Flag indicating whether untracked files are in the diff</p>
      </li>
      <li class="param-li">
        <span class="param-name">indentHeuristic</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Use a heuristic that takes indentation and whitespace into account which generally can produce better diffs when dealing with ambiguous diff hunks.</p>
      </li>
      <li class="param-li">
        <span class="param-name">interhunkLines</span><span class="param-type">number</span>
        <br>
        <p class="param-description">Set the maximum number of unchanged lines between hunk boundaries before the hunks will be merged into one.  The default value for this is 0.</p>
      </li>
      <li class="param-li">
        <span class="param-name">maxSize</span><span class="param-type">number</span>
        <br>
        <p class="param-description">Maximum size (in bytes) above which a blob will be marked as binary automatically.  A negative value will disable this entirely.  The default value for this is 512MB.</p>
      </li>
      <li class="param-li">
        <span class="param-name">minimal</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Take extra time to find the minimal diff</p>
      </li>
      <li class="param-li">
        <span class="param-name">newPrefix</span><span class="param-type">string</span>
        <br>
        <p class="param-description">The virtual &quot;directory&quot; to prefix new file names with in hunk headers.  The default value for this is &quot;b&quot;.</p>
      </li>
      <li class="param-li">
        <span class="param-name">oldPrefix</span><span class="param-type">string</span>
        <br>
        <p class="param-description">The virtual &quot;directory&quot; to prefix old file names with in hunk headers.  The default value for this is &quot;a&quot;.</p>
      </li>
      <li class="param-li">
        <span class="param-name">pathspecs</span><span class="param-type">string[]</span>
        <br>
        <p class="param-description">Add to the array of paths/fnmatch patterns to constrain the diff.</p>
      </li>
      <li class="param-li">
        <span class="param-name">patience</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Use the &quot;patience diff&quot; algorithm</p>
      </li>
      <li class="param-li">
        <span class="param-name">recurseIgnoredDirs</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Flag indicating whether ignored directories are traversed deeply or not.</p>
      </li>
      <li class="param-li">
        <span class="param-name">recurseUntrackedDirs</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Flag indicating whether untracked directories are traversed deeply or not.</p>
      </li>
      <li class="param-li">
        <span class="param-name">reverse</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Flag indicating whether the sides of the diff will be reversed.</p>
      </li>
      <li class="param-li">
        <span class="param-name">showBinary</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Include the necessary deflate/delta information so that <code>git-apply</code> can apply given diff information to binary files.</p>
      </li>
      <li class="param-li">
        <span class="param-name">showUnmodified</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">When generating output, include the names of unmodified files if they are included in the <code>Diff</code>. Normally these are skipped in the formats that list files (e.g. name-only, name-status, raw). Even with this these will not be included in the patch format.</p>
      </li>
      <li class="param-li">
        <span class="param-name">showUntrackedContent</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">When generating patch text, include the content of untracked files.  This automatically turns on <code>includeUntracked</code> but it does not turn on <code>recurseUntrackedDirs</code>. Add that flag if you want the content of every single untracked file.</p>
      </li>
      <li class="param-li">
        <span class="param-name">skipBinaryCheck</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Disable updating the <code>binary</code> flag in delta records. This is useful when iterating over a diff if you don&#39;t need hunk and data callbacks and want to avoid having to load a file completely.</p>
      </li>
      <li class="param-li">
        <span class="param-name">updateIndex</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">When diff finds a file in the working directory with stat information different from the index, but the OID ends up being the same, write the correct stat information into the index. Note: without this flag, diff will always leave the index untouched.</p>
      </li>
    </ul>
  </li>
</ul>

### Returns

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Diff</span>
    <br>
    <p class="param-description">Diff between two index objects.</p>
  </li>
</ul>

## diffIndexToWorkdir {#diffIndexToWorkdir}

Create a diff between the repository index and the workdir directory.

This matches the `git diff` command.  See the note below on
`diffTreeToWorkdir` for a discussion of the difference between
`git diff` and `git diff HEAD` and how to emulate a `git diff <treeish>`
using libgit2.

```ts
diffIndexToWorkdir(index?: Index | null | undefined, options?: DiffOptions | null | undefined): Diff;
```

### Parameters

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">index</span><span class="param-type">Index | null</span>
    <br>
    <p class="param-description">Index used for the &quot;oldFile&quot; side of the delta. The working directory will be used for the &quot;newFile&quot; side of the delta.  If not you pass, then the existing index of the repository  will be used. In this case, the index will be refreshed from disk (if it has changed) before the diff is generated.</p>
  </li>
  <li class="param-li param-li-root">
    <span class="param-name">options</span><span class="param-type">DiffOptions | null</span>
    <br>
    <p class="param-description">Describing options about how the diff should be executed.</p>
    <ul class="param-ul">
      <li class="param-li">
        <span class="param-name">contextLines</span><span class="param-type">number</span>
        <br>
        <p class="param-description">Set the number of unchanged lines that define the boundary of a hunk (and to display before and after).  The default value for this is 3.</p>
      </li>
      <li class="param-li">
        <span class="param-name">disablePathspecMatch</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">If pathspecs are specified, this flag means that they should be applied as an exact match instead of a fnmatch pattern.</p>
      </li>
      <li class="param-li">
        <span class="param-name">enableFastUntrackedDirs</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">When diff finds an untracked directory, to match the behavior of core Git, it scans the contents for ignored and untracked files. If all contents are ignored, then the directory is ignored; if any contents are not ignored, then the directory is untracked. This is extra work that may not matter in many cases.  This flag turns off that scan and immediately labels an untracked directory as untracked (changing the behavior to not match core git).</p>
      </li>
      <li class="param-li">
        <span class="param-name">forceBinary</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Treat all files as binary, disabling text diffs</p>
      </li>
      <li class="param-li">
        <span class="param-name">forceText</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Treat all files as text, disabling binary attributes and detection.</p>
      </li>
      <li class="param-li">
        <span class="param-name">idAbbrev</span><span class="param-type">number</span>
        <br>
        <p class="param-description">The default value for this is <code>core.abbrev</code> or 7 if unset.</p>
      </li>
      <li class="param-li">
        <span class="param-name">ignoreBlankLines</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Ignore blank lines</p>
      </li>
      <li class="param-li">
        <span class="param-name">ignoreCase</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Flag indicating whether case insensitive filenames should be used.</p>
      </li>
      <li class="param-li">
        <span class="param-name">ignoreFilemode</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Flag indicating whether file mode changes are ignored.</p>
      </li>
      <li class="param-li">
        <span class="param-name">ignoreSubmodules</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Flag indicating whether all submodules should be treated as unmodified.</p>
      </li>
      <li class="param-li">
        <span class="param-name">ignoreWhitespace</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Ignore all whitespace</p>
      </li>
      <li class="param-li">
        <span class="param-name">ignoreWhitespaceChange</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Ignore changes in the amount of whitespace</p>
      </li>
      <li class="param-li">
        <span class="param-name">ignoreWhitespaceEol</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Ignore whitespace at the end of line</p>
      </li>
      <li class="param-li">
        <span class="param-name">includeIgnored</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Flag indicating whether ignored files are included.</p>
      </li>
      <li class="param-li">
        <span class="param-name">includeTypechange</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">If enabled, then Typechange delta records are generated.</p>
      </li>
      <li class="param-li">
        <span class="param-name">includeTypechangeTrees</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Event with <code>includeTypechange</code>, the tree returned generally shows a deleted blob. This flag correctly labels the tree transitions as a typechange record with the <code>newFile</code>&#39;s mode set to tree.  Note that the tree SHA will not be available.</p>
      </li>
      <li class="param-li">
        <span class="param-name">includeUnmodified</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Flag indicating whether unmodified files are in the diff.</p>
      </li>
      <li class="param-li">
        <span class="param-name">includeUnreadable</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Include unreadable files in the diff</p>
      </li>
      <li class="param-li">
        <span class="param-name">includeUnreadableAsUntracked</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Include unreadable files in the diff as untracked files</p>
      </li>
      <li class="param-li">
        <span class="param-name">includeUntracked</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Flag indicating whether untracked files are in the diff</p>
      </li>
      <li class="param-li">
        <span class="param-name">indentHeuristic</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Use a heuristic that takes indentation and whitespace into account which generally can produce better diffs when dealing with ambiguous diff hunks.</p>
      </li>
      <li class="param-li">
        <span class="param-name">interhunkLines</span><span class="param-type">number</span>
        <br>
        <p class="param-description">Set the maximum number of unchanged lines between hunk boundaries before the hunks will be merged into one.  The default value for this is 0.</p>
      </li>
      <li class="param-li">
        <span class="param-name">maxSize</span><span class="param-type">number</span>
        <br>
        <p class="param-description">Maximum size (in bytes) above which a blob will be marked as binary automatically.  A negative value will disable this entirely.  The default value for this is 512MB.</p>
      </li>
      <li class="param-li">
        <span class="param-name">minimal</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Take extra time to find the minimal diff</p>
      </li>
      <li class="param-li">
        <span class="param-name">newPrefix</span><span class="param-type">string</span>
        <br>
        <p class="param-description">The virtual &quot;directory&quot; to prefix new file names with in hunk headers.  The default value for this is &quot;b&quot;.</p>
      </li>
      <li class="param-li">
        <span class="param-name">oldPrefix</span><span class="param-type">string</span>
        <br>
        <p class="param-description">The virtual &quot;directory&quot; to prefix old file names with in hunk headers.  The default value for this is &quot;a&quot;.</p>
      </li>
      <li class="param-li">
        <span class="param-name">pathspecs</span><span class="param-type">string[]</span>
        <br>
        <p class="param-description">Add to the array of paths/fnmatch patterns to constrain the diff.</p>
      </li>
      <li class="param-li">
        <span class="param-name">patience</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Use the &quot;patience diff&quot; algorithm</p>
      </li>
      <li class="param-li">
        <span class="param-name">recurseIgnoredDirs</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Flag indicating whether ignored directories are traversed deeply or not.</p>
      </li>
      <li class="param-li">
        <span class="param-name">recurseUntrackedDirs</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Flag indicating whether untracked directories are traversed deeply or not.</p>
      </li>
      <li class="param-li">
        <span class="param-name">reverse</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Flag indicating whether the sides of the diff will be reversed.</p>
      </li>
      <li class="param-li">
        <span class="param-name">showBinary</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Include the necessary deflate/delta information so that <code>git-apply</code> can apply given diff information to binary files.</p>
      </li>
      <li class="param-li">
        <span class="param-name">showUnmodified</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">When generating output, include the names of unmodified files if they are included in the <code>Diff</code>. Normally these are skipped in the formats that list files (e.g. name-only, name-status, raw). Even with this these will not be included in the patch format.</p>
      </li>
      <li class="param-li">
        <span class="param-name">showUntrackedContent</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">When generating patch text, include the content of untracked files.  This automatically turns on <code>includeUntracked</code> but it does not turn on <code>recurseUntrackedDirs</code>. Add that flag if you want the content of every single untracked file.</p>
      </li>
      <li class="param-li">
        <span class="param-name">skipBinaryCheck</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Disable updating the <code>binary</code> flag in delta records. This is useful when iterating over a diff if you don&#39;t need hunk and data callbacks and want to avoid having to load a file completely.</p>
      </li>
      <li class="param-li">
        <span class="param-name">updateIndex</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">When diff finds a file in the working directory with stat information different from the index, but the OID ends up being the same, write the correct stat information into the index. Note: without this flag, diff will always leave the index untouched.</p>
      </li>
    </ul>
  </li>
</ul>

### Returns

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Diff</span>
    <br>
    <p class="param-description">Diff between the repository index and the workdir directory.</p>
  </li>
</ul>

## diffTreeToTree {#diffTreeToTree}

Create a diff with the difference between two tree objects.

This is equivalent to `git diff <old-tree> <new-tree>`.

```ts
diffTreeToTree(
  oldTree?: Tree | null | undefined,
  newTree?: Tree | null | undefined,
  options?: DiffOptions | null | undefined,
): Diff;
```

### Parameters

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">oldTree</span><span class="param-type">Tree | null</span>
    <br>
    <p class="param-description">Tree used for the &quot;oldFile&quot; side of the delta. If you not pass, then an empty tree is used.</p>
  </li>
  <li class="param-li param-li-root">
    <span class="param-name">newTree</span><span class="param-type">Tree | null</span>
    <br>
    <p class="param-description">Tree used for the &quot;newFile&quot; side of the delta. If you not pass, then an empty tree is used.</p>
  </li>
  <li class="param-li param-li-root">
    <span class="param-name">options</span><span class="param-type">DiffOptions | null</span>
    <br>
    <p class="param-description">Describing options about how the diff should be executed.</p>
    <ul class="param-ul">
      <li class="param-li">
        <span class="param-name">contextLines</span><span class="param-type">number</span>
        <br>
        <p class="param-description">Set the number of unchanged lines that define the boundary of a hunk (and to display before and after).  The default value for this is 3.</p>
      </li>
      <li class="param-li">
        <span class="param-name">disablePathspecMatch</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">If pathspecs are specified, this flag means that they should be applied as an exact match instead of a fnmatch pattern.</p>
      </li>
      <li class="param-li">
        <span class="param-name">enableFastUntrackedDirs</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">When diff finds an untracked directory, to match the behavior of core Git, it scans the contents for ignored and untracked files. If all contents are ignored, then the directory is ignored; if any contents are not ignored, then the directory is untracked. This is extra work that may not matter in many cases.  This flag turns off that scan and immediately labels an untracked directory as untracked (changing the behavior to not match core git).</p>
      </li>
      <li class="param-li">
        <span class="param-name">forceBinary</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Treat all files as binary, disabling text diffs</p>
      </li>
      <li class="param-li">
        <span class="param-name">forceText</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Treat all files as text, disabling binary attributes and detection.</p>
      </li>
      <li class="param-li">
        <span class="param-name">idAbbrev</span><span class="param-type">number</span>
        <br>
        <p class="param-description">The default value for this is <code>core.abbrev</code> or 7 if unset.</p>
      </li>
      <li class="param-li">
        <span class="param-name">ignoreBlankLines</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Ignore blank lines</p>
      </li>
      <li class="param-li">
        <span class="param-name">ignoreCase</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Flag indicating whether case insensitive filenames should be used.</p>
      </li>
      <li class="param-li">
        <span class="param-name">ignoreFilemode</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Flag indicating whether file mode changes are ignored.</p>
      </li>
      <li class="param-li">
        <span class="param-name">ignoreSubmodules</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Flag indicating whether all submodules should be treated as unmodified.</p>
      </li>
      <li class="param-li">
        <span class="param-name">ignoreWhitespace</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Ignore all whitespace</p>
      </li>
      <li class="param-li">
        <span class="param-name">ignoreWhitespaceChange</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Ignore changes in the amount of whitespace</p>
      </li>
      <li class="param-li">
        <span class="param-name">ignoreWhitespaceEol</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Ignore whitespace at the end of line</p>
      </li>
      <li class="param-li">
        <span class="param-name">includeIgnored</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Flag indicating whether ignored files are included.</p>
      </li>
      <li class="param-li">
        <span class="param-name">includeTypechange</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">If enabled, then Typechange delta records are generated.</p>
      </li>
      <li class="param-li">
        <span class="param-name">includeTypechangeTrees</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Event with <code>includeTypechange</code>, the tree returned generally shows a deleted blob. This flag correctly labels the tree transitions as a typechange record with the <code>newFile</code>&#39;s mode set to tree.  Note that the tree SHA will not be available.</p>
      </li>
      <li class="param-li">
        <span class="param-name">includeUnmodified</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Flag indicating whether unmodified files are in the diff.</p>
      </li>
      <li class="param-li">
        <span class="param-name">includeUnreadable</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Include unreadable files in the diff</p>
      </li>
      <li class="param-li">
        <span class="param-name">includeUnreadableAsUntracked</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Include unreadable files in the diff as untracked files</p>
      </li>
      <li class="param-li">
        <span class="param-name">includeUntracked</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Flag indicating whether untracked files are in the diff</p>
      </li>
      <li class="param-li">
        <span class="param-name">indentHeuristic</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Use a heuristic that takes indentation and whitespace into account which generally can produce better diffs when dealing with ambiguous diff hunks.</p>
      </li>
      <li class="param-li">
        <span class="param-name">interhunkLines</span><span class="param-type">number</span>
        <br>
        <p class="param-description">Set the maximum number of unchanged lines between hunk boundaries before the hunks will be merged into one.  The default value for this is 0.</p>
      </li>
      <li class="param-li">
        <span class="param-name">maxSize</span><span class="param-type">number</span>
        <br>
        <p class="param-description">Maximum size (in bytes) above which a blob will be marked as binary automatically.  A negative value will disable this entirely.  The default value for this is 512MB.</p>
      </li>
      <li class="param-li">
        <span class="param-name">minimal</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Take extra time to find the minimal diff</p>
      </li>
      <li class="param-li">
        <span class="param-name">newPrefix</span><span class="param-type">string</span>
        <br>
        <p class="param-description">The virtual &quot;directory&quot; to prefix new file names with in hunk headers.  The default value for this is &quot;b&quot;.</p>
      </li>
      <li class="param-li">
        <span class="param-name">oldPrefix</span><span class="param-type">string</span>
        <br>
        <p class="param-description">The virtual &quot;directory&quot; to prefix old file names with in hunk headers.  The default value for this is &quot;a&quot;.</p>
      </li>
      <li class="param-li">
        <span class="param-name">pathspecs</span><span class="param-type">string[]</span>
        <br>
        <p class="param-description">Add to the array of paths/fnmatch patterns to constrain the diff.</p>
      </li>
      <li class="param-li">
        <span class="param-name">patience</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Use the &quot;patience diff&quot; algorithm</p>
      </li>
      <li class="param-li">
        <span class="param-name">recurseIgnoredDirs</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Flag indicating whether ignored directories are traversed deeply or not.</p>
      </li>
      <li class="param-li">
        <span class="param-name">recurseUntrackedDirs</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Flag indicating whether untracked directories are traversed deeply or not.</p>
      </li>
      <li class="param-li">
        <span class="param-name">reverse</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Flag indicating whether the sides of the diff will be reversed.</p>
      </li>
      <li class="param-li">
        <span class="param-name">showBinary</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Include the necessary deflate/delta information so that <code>git-apply</code> can apply given diff information to binary files.</p>
      </li>
      <li class="param-li">
        <span class="param-name">showUnmodified</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">When generating output, include the names of unmodified files if they are included in the <code>Diff</code>. Normally these are skipped in the formats that list files (e.g. name-only, name-status, raw). Even with this these will not be included in the patch format.</p>
      </li>
      <li class="param-li">
        <span class="param-name">showUntrackedContent</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">When generating patch text, include the content of untracked files.  This automatically turns on <code>includeUntracked</code> but it does not turn on <code>recurseUntrackedDirs</code>. Add that flag if you want the content of every single untracked file.</p>
      </li>
      <li class="param-li">
        <span class="param-name">skipBinaryCheck</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Disable updating the <code>binary</code> flag in delta records. This is useful when iterating over a diff if you don&#39;t need hunk and data callbacks and want to avoid having to load a file completely.</p>
      </li>
      <li class="param-li">
        <span class="param-name">updateIndex</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">When diff finds a file in the working directory with stat information different from the index, but the OID ends up being the same, write the correct stat information into the index. Note: without this flag, diff will always leave the index untouched.</p>
      </li>
    </ul>
  </li>
</ul>

### Returns

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Diff</span>
    <br>
    <p class="param-description">Diff between two tree objects. It is empty if you pass neither tree.</p>
  </li>
</ul>

## diffTreeToWorkdir {#diffTreeToWorkdir}

Create a diff between a tree and the working directory.

The tree you provide will be used for the "oldFile" side of the delta,
and the working directory will be used for the "newFile" side.

This is not the same as `git diff <treeish>` or `git diff-index <treeish>`.
Those commands use information from the index, whereas this
function strictly returns the differences between the tree and the files
in the working directory, regardless of the state of the index. Use
`diffTreeToWorkdirWithIndex` to emulate those commands.

To see difference between this and `diffTreeToWorkdirWithIndex`,
consider the example of a staged file deletion where the file has then
been put back into the working dir and further modified. The
tree-to-workdir diff for that file is 'modified', but `git diff` would
show status 'deleted' since there is a staged delete.

```ts
diffTreeToWorkdir(oldTree?: Tree | null | undefined, options?: DiffOptions | null | undefined): Diff;
```

### Parameters

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">oldTree</span><span class="param-type">Tree | null</span>
    <br>
    <p class="param-description">Tree used for the &quot;oldFile&quot; side of the delta. If you not pass, then an empty tree is used.</p>
  </li>
  <li class="param-li param-li-root">
    <span class="param-name">options</span><span class="param-type">DiffOptions | null</span>
    <br>
    <p class="param-description">Describing options about how the diff should be executed.</p>
    <ul class="param-ul">
      <li class="param-li">
        <span class="param-name">contextLines</span><span class="param-type">number</span>
        <br>
        <p class="param-description">Set the number of unchanged lines that define the boundary of a hunk (and to display before and after).  The default value for this is 3.</p>
      </li>
      <li class="param-li">
        <span class="param-name">disablePathspecMatch</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">If pathspecs are specified, this flag means that they should be applied as an exact match instead of a fnmatch pattern.</p>
      </li>
      <li class="param-li">
        <span class="param-name">enableFastUntrackedDirs</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">When diff finds an untracked directory, to match the behavior of core Git, it scans the contents for ignored and untracked files. If all contents are ignored, then the directory is ignored; if any contents are not ignored, then the directory is untracked. This is extra work that may not matter in many cases.  This flag turns off that scan and immediately labels an untracked directory as untracked (changing the behavior to not match core git).</p>
      </li>
      <li class="param-li">
        <span class="param-name">forceBinary</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Treat all files as binary, disabling text diffs</p>
      </li>
      <li class="param-li">
        <span class="param-name">forceText</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Treat all files as text, disabling binary attributes and detection.</p>
      </li>
      <li class="param-li">
        <span class="param-name">idAbbrev</span><span class="param-type">number</span>
        <br>
        <p class="param-description">The default value for this is <code>core.abbrev</code> or 7 if unset.</p>
      </li>
      <li class="param-li">
        <span class="param-name">ignoreBlankLines</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Ignore blank lines</p>
      </li>
      <li class="param-li">
        <span class="param-name">ignoreCase</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Flag indicating whether case insensitive filenames should be used.</p>
      </li>
      <li class="param-li">
        <span class="param-name">ignoreFilemode</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Flag indicating whether file mode changes are ignored.</p>
      </li>
      <li class="param-li">
        <span class="param-name">ignoreSubmodules</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Flag indicating whether all submodules should be treated as unmodified.</p>
      </li>
      <li class="param-li">
        <span class="param-name">ignoreWhitespace</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Ignore all whitespace</p>
      </li>
      <li class="param-li">
        <span class="param-name">ignoreWhitespaceChange</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Ignore changes in the amount of whitespace</p>
      </li>
      <li class="param-li">
        <span class="param-name">ignoreWhitespaceEol</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Ignore whitespace at the end of line</p>
      </li>
      <li class="param-li">
        <span class="param-name">includeIgnored</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Flag indicating whether ignored files are included.</p>
      </li>
      <li class="param-li">
        <span class="param-name">includeTypechange</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">If enabled, then Typechange delta records are generated.</p>
      </li>
      <li class="param-li">
        <span class="param-name">includeTypechangeTrees</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Event with <code>includeTypechange</code>, the tree returned generally shows a deleted blob. This flag correctly labels the tree transitions as a typechange record with the <code>newFile</code>&#39;s mode set to tree.  Note that the tree SHA will not be available.</p>
      </li>
      <li class="param-li">
        <span class="param-name">includeUnmodified</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Flag indicating whether unmodified files are in the diff.</p>
      </li>
      <li class="param-li">
        <span class="param-name">includeUnreadable</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Include unreadable files in the diff</p>
      </li>
      <li class="param-li">
        <span class="param-name">includeUnreadableAsUntracked</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Include unreadable files in the diff as untracked files</p>
      </li>
      <li class="param-li">
        <span class="param-name">includeUntracked</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Flag indicating whether untracked files are in the diff</p>
      </li>
      <li class="param-li">
        <span class="param-name">indentHeuristic</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Use a heuristic that takes indentation and whitespace into account which generally can produce better diffs when dealing with ambiguous diff hunks.</p>
      </li>
      <li class="param-li">
        <span class="param-name">interhunkLines</span><span class="param-type">number</span>
        <br>
        <p class="param-description">Set the maximum number of unchanged lines between hunk boundaries before the hunks will be merged into one.  The default value for this is 0.</p>
      </li>
      <li class="param-li">
        <span class="param-name">maxSize</span><span class="param-type">number</span>
        <br>
        <p class="param-description">Maximum size (in bytes) above which a blob will be marked as binary automatically.  A negative value will disable this entirely.  The default value for this is 512MB.</p>
      </li>
      <li class="param-li">
        <span class="param-name">minimal</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Take extra time to find the minimal diff</p>
      </li>
      <li class="param-li">
        <span class="param-name">newPrefix</span><span class="param-type">string</span>
        <br>
        <p class="param-description">The virtual &quot;directory&quot; to prefix new file names with in hunk headers.  The default value for this is &quot;b&quot;.</p>
      </li>
      <li class="param-li">
        <span class="param-name">oldPrefix</span><span class="param-type">string</span>
        <br>
        <p class="param-description">The virtual &quot;directory&quot; to prefix old file names with in hunk headers.  The default value for this is &quot;a&quot;.</p>
      </li>
      <li class="param-li">
        <span class="param-name">pathspecs</span><span class="param-type">string[]</span>
        <br>
        <p class="param-description">Add to the array of paths/fnmatch patterns to constrain the diff.</p>
      </li>
      <li class="param-li">
        <span class="param-name">patience</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Use the &quot;patience diff&quot; algorithm</p>
      </li>
      <li class="param-li">
        <span class="param-name">recurseIgnoredDirs</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Flag indicating whether ignored directories are traversed deeply or not.</p>
      </li>
      <li class="param-li">
        <span class="param-name">recurseUntrackedDirs</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Flag indicating whether untracked directories are traversed deeply or not.</p>
      </li>
      <li class="param-li">
        <span class="param-name">reverse</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Flag indicating whether the sides of the diff will be reversed.</p>
      </li>
      <li class="param-li">
        <span class="param-name">showBinary</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Include the necessary deflate/delta information so that <code>git-apply</code> can apply given diff information to binary files.</p>
      </li>
      <li class="param-li">
        <span class="param-name">showUnmodified</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">When generating output, include the names of unmodified files if they are included in the <code>Diff</code>. Normally these are skipped in the formats that list files (e.g. name-only, name-status, raw). Even with this these will not be included in the patch format.</p>
      </li>
      <li class="param-li">
        <span class="param-name">showUntrackedContent</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">When generating patch text, include the content of untracked files.  This automatically turns on <code>includeUntracked</code> but it does not turn on <code>recurseUntrackedDirs</code>. Add that flag if you want the content of every single untracked file.</p>
      </li>
      <li class="param-li">
        <span class="param-name">skipBinaryCheck</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Disable updating the <code>binary</code> flag in delta records. This is useful when iterating over a diff if you don&#39;t need hunk and data callbacks and want to avoid having to load a file completely.</p>
      </li>
      <li class="param-li">
        <span class="param-name">updateIndex</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">When diff finds a file in the working directory with stat information different from the index, but the OID ends up being the same, write the correct stat information into the index. Note: without this flag, diff will always leave the index untouched.</p>
      </li>
    </ul>
  </li>
</ul>

### Returns

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Diff</span>
    <br>
    <p class="param-description">Diff between a tree and the working directory.</p>
  </li>
</ul>

## diffTreeToWorkdirWithIndex {#diffTreeToWorkdirWithIndex}

Create a diff between a tree and the working directory using index data
to account for staged deletes, tracked files, etc.

This emulates `git diff <tree>` by diffing the tree to the index and
the index to the working directory and blending the results into a
single diff that includes staged deleted, etc.

```ts
diffTreeToWorkdirWithIndex(oldTree?: Tree | null | undefined, options?: DiffOptions | null | undefined): Diff;
```

### Parameters

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">oldTree</span><span class="param-type">Tree | null</span>
    <br>
    <p class="param-description">Tree used for the &quot;oldFile&quot; side of the delta. If you not pass, then an empty tree is used.</p>
  </li>
  <li class="param-li param-li-root">
    <span class="param-name">options</span><span class="param-type">DiffOptions | null</span>
    <br>
    <p class="param-description">Describing options about how the diff should be executed.</p>
    <ul class="param-ul">
      <li class="param-li">
        <span class="param-name">contextLines</span><span class="param-type">number</span>
        <br>
        <p class="param-description">Set the number of unchanged lines that define the boundary of a hunk (and to display before and after).  The default value for this is 3.</p>
      </li>
      <li class="param-li">
        <span class="param-name">disablePathspecMatch</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">If pathspecs are specified, this flag means that they should be applied as an exact match instead of a fnmatch pattern.</p>
      </li>
      <li class="param-li">
        <span class="param-name">enableFastUntrackedDirs</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">When diff finds an untracked directory, to match the behavior of core Git, it scans the contents for ignored and untracked files. If all contents are ignored, then the directory is ignored; if any contents are not ignored, then the directory is untracked. This is extra work that may not matter in many cases.  This flag turns off that scan and immediately labels an untracked directory as untracked (changing the behavior to not match core git).</p>
      </li>
      <li class="param-li">
        <span class="param-name">forceBinary</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Treat all files as binary, disabling text diffs</p>
      </li>
      <li class="param-li">
        <span class="param-name">forceText</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Treat all files as text, disabling binary attributes and detection.</p>
      </li>
      <li class="param-li">
        <span class="param-name">idAbbrev</span><span class="param-type">number</span>
        <br>
        <p class="param-description">The default value for this is <code>core.abbrev</code> or 7 if unset.</p>
      </li>
      <li class="param-li">
        <span class="param-name">ignoreBlankLines</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Ignore blank lines</p>
      </li>
      <li class="param-li">
        <span class="param-name">ignoreCase</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Flag indicating whether case insensitive filenames should be used.</p>
      </li>
      <li class="param-li">
        <span class="param-name">ignoreFilemode</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Flag indicating whether file mode changes are ignored.</p>
      </li>
      <li class="param-li">
        <span class="param-name">ignoreSubmodules</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Flag indicating whether all submodules should be treated as unmodified.</p>
      </li>
      <li class="param-li">
        <span class="param-name">ignoreWhitespace</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Ignore all whitespace</p>
      </li>
      <li class="param-li">
        <span class="param-name">ignoreWhitespaceChange</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Ignore changes in the amount of whitespace</p>
      </li>
      <li class="param-li">
        <span class="param-name">ignoreWhitespaceEol</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Ignore whitespace at the end of line</p>
      </li>
      <li class="param-li">
        <span class="param-name">includeIgnored</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Flag indicating whether ignored files are included.</p>
      </li>
      <li class="param-li">
        <span class="param-name">includeTypechange</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">If enabled, then Typechange delta records are generated.</p>
      </li>
      <li class="param-li">
        <span class="param-name">includeTypechangeTrees</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Event with <code>includeTypechange</code>, the tree returned generally shows a deleted blob. This flag correctly labels the tree transitions as a typechange record with the <code>newFile</code>&#39;s mode set to tree.  Note that the tree SHA will not be available.</p>
      </li>
      <li class="param-li">
        <span class="param-name">includeUnmodified</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Flag indicating whether unmodified files are in the diff.</p>
      </li>
      <li class="param-li">
        <span class="param-name">includeUnreadable</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Include unreadable files in the diff</p>
      </li>
      <li class="param-li">
        <span class="param-name">includeUnreadableAsUntracked</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Include unreadable files in the diff as untracked files</p>
      </li>
      <li class="param-li">
        <span class="param-name">includeUntracked</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Flag indicating whether untracked files are in the diff</p>
      </li>
      <li class="param-li">
        <span class="param-name">indentHeuristic</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Use a heuristic that takes indentation and whitespace into account which generally can produce better diffs when dealing with ambiguous diff hunks.</p>
      </li>
      <li class="param-li">
        <span class="param-name">interhunkLines</span><span class="param-type">number</span>
        <br>
        <p class="param-description">Set the maximum number of unchanged lines between hunk boundaries before the hunks will be merged into one.  The default value for this is 0.</p>
      </li>
      <li class="param-li">
        <span class="param-name">maxSize</span><span class="param-type">number</span>
        <br>
        <p class="param-description">Maximum size (in bytes) above which a blob will be marked as binary automatically.  A negative value will disable this entirely.  The default value for this is 512MB.</p>
      </li>
      <li class="param-li">
        <span class="param-name">minimal</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Take extra time to find the minimal diff</p>
      </li>
      <li class="param-li">
        <span class="param-name">newPrefix</span><span class="param-type">string</span>
        <br>
        <p class="param-description">The virtual &quot;directory&quot; to prefix new file names with in hunk headers.  The default value for this is &quot;b&quot;.</p>
      </li>
      <li class="param-li">
        <span class="param-name">oldPrefix</span><span class="param-type">string</span>
        <br>
        <p class="param-description">The virtual &quot;directory&quot; to prefix old file names with in hunk headers.  The default value for this is &quot;a&quot;.</p>
      </li>
      <li class="param-li">
        <span class="param-name">pathspecs</span><span class="param-type">string[]</span>
        <br>
        <p class="param-description">Add to the array of paths/fnmatch patterns to constrain the diff.</p>
      </li>
      <li class="param-li">
        <span class="param-name">patience</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Use the &quot;patience diff&quot; algorithm</p>
      </li>
      <li class="param-li">
        <span class="param-name">recurseIgnoredDirs</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Flag indicating whether ignored directories are traversed deeply or not.</p>
      </li>
      <li class="param-li">
        <span class="param-name">recurseUntrackedDirs</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Flag indicating whether untracked directories are traversed deeply or not.</p>
      </li>
      <li class="param-li">
        <span class="param-name">reverse</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Flag indicating whether the sides of the diff will be reversed.</p>
      </li>
      <li class="param-li">
        <span class="param-name">showBinary</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Include the necessary deflate/delta information so that <code>git-apply</code> can apply given diff information to binary files.</p>
      </li>
      <li class="param-li">
        <span class="param-name">showUnmodified</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">When generating output, include the names of unmodified files if they are included in the <code>Diff</code>. Normally these are skipped in the formats that list files (e.g. name-only, name-status, raw). Even with this these will not be included in the patch format.</p>
      </li>
      <li class="param-li">
        <span class="param-name">showUntrackedContent</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">When generating patch text, include the content of untracked files.  This automatically turns on <code>includeUntracked</code> but it does not turn on <code>recurseUntrackedDirs</code>. Add that flag if you want the content of every single untracked file.</p>
      </li>
      <li class="param-li">
        <span class="param-name">skipBinaryCheck</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Disable updating the <code>binary</code> flag in delta records. This is useful when iterating over a diff if you don&#39;t need hunk and data callbacks and want to avoid having to load a file completely.</p>
      </li>
      <li class="param-li">
        <span class="param-name">updateIndex</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">When diff finds a file in the working directory with stat information different from the index, but the OID ends up being the same, write the correct stat information into the index. Note: without this flag, diff will always leave the index untouched.</p>
      </li>
    </ul>
  </li>
</ul>

### Returns

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Diff</span>
    <br>
    <p class="param-description">Diff between a tree and the working directory using index data to account for<br>staged deletes, tracked files, etc.</p>
  </li>
</ul>

## extractSignature {#extractSignature}

Extract the signature of a commit identified by its ID.

This reads the `gpgsig` header, which holds a GPG or an SSH signature.

```ts
extractSignature(oid: string): ExtractedSignature | null;
```

### Parameters

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">oid</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">string</span>
    <br>
    <p class="param-description">ID (SHA1) of the commit.</p>
  </li>
</ul>

### Returns

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">ExtractedSignature | null</span>
    <br>
    <p class="param-description">The signature and the signed data, or <code>null</code> if the commit has no such header. It is <code>null</code><br>too if there is no commit with this ID.</p>
    <ul class="param-ul">
      <li class="param-li">
        <span class="param-name">signature</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">string</span>
        <br>
        <p class="param-description">Signature in the <code>gpgsig</code> header of the commit.</p>
      </li>
      <li class="param-li">
        <span class="param-name">signedData</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">string</span>
        <br>
        <p class="param-description">Signed data of the commit.</p>
      </li>
    </ul>
  </li>
</ul>

### Examples

```ts
import { openRepository } from 'es-git';

const repo = await openRepository('.');
const commit = repo.getCommit('a01e9888e46729ef4aa68953ba19b02a7a64eb82');

// Extract the signature from a commit
const signatureInfo = repo.extractSignature(commit.id());

if (signatureInfo) {
  console.log('Commit is signed!');
  console.log('Signature:', signatureInfo.signature);
  console.log('Signed data:', signatureInfo.signedData);
} else {
  console.log('No signature in the gpgsig header');
}
```

## findBranch {#findBranch}

Lookup a branch by its name in a repository.

```ts
findBranch(name: string, branchType: BranchType): Branch | null;
```

### Parameters

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">name</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">string</span>
    <br>
    <p class="param-description">A branch name.</p>
  </li>
  <li class="param-li param-li-root">
    <span class="param-name">branchType</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">BranchType</span>
    <br>
    <p class="param-description">Branch type to lookup.</p>
    <p class="param-description">- <code>Local</code> : A local branch not on a remote.<br>- <code>Remote</code> : A branch for a remote.</p>
  </li>
</ul>

### Returns

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Branch | null</span>
    <br>
    <p class="param-description">A found branch. Returns <code>null</code> if the branch does not exist.</p>
  </li>
</ul>

### Errors

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">Throws the same error as <code>getBranch</code> for any other failure, such as an invalid name.</p>
  </li>
</ul>

## findCommit {#findCommit}

Lookup a reference to one of the commits in a repository.

Returns `null` if the commit does not exist.

```ts
findCommit(oid: string): Commit | null;
```

### Parameters

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">oid</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">string</span>
    <br>
    <p class="param-description">Commit ID(SHA1) to lookup.</p>
  </li>
</ul>

### Returns

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Commit | null</span>
    <br>
    <p class="param-description">Commit instance found by oid. Returns <code>null</code> if the commit does not exist.</p>
  </li>
</ul>

### Errors

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">Throws the same error as <code>getCommit</code> for any other failure, such as an invalid ID or a corrupt object.</p>
  </li>
</ul>

## findNote {#findNote}

Read the note for an object.

The `notesRef` argument is the canonical name of the reference to use,
defaulting to "refs/notes/commits".

The id specified is the Oid of the git object to read the note from.

```ts
findNote(id: string, options?: FindNoteOptions | null | undefined): Note | null;
```

### Parameters

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">id</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">string</span>
    <br>
    <p class="param-description">OID of the git object to read the note from.</p>
  </li>
  <li class="param-li param-li-root">
    <span class="param-name">options</span><span class="param-type">FindNoteOptions | null</span>
    <br>
    <p class="param-description">Options for finding note.</p>
    <ul class="param-ul">
      <li class="param-li">
        <span class="param-name">notesRef</span><span class="param-type">string</span>
        <br>
      </li>
    </ul>
  </li>
</ul>

### Returns

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Note | null</span>
    <br>
    <p class="param-description">Instance of the note. If does not exists, returns <code>null</code>.</p>
  </li>
</ul>

### Errors

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">Throws the same error as <code>getNote</code> for any other failure, such as an invalid ID or <code>notesRef</code>,<br>or an object of the note that is missing.</p>
  </li>
</ul>

## findObject {#findObject}

Lookup a reference to one of the objects in a repository.

```ts
findObject(oid: string): GitObject | null;
```

### Parameters

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">oid</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">string</span>
    <br>
    <p class="param-description">Git object ID(SHA1) to lookup.</p>
  </li>
</ul>

### Returns

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">GitObject | null</span>
    <br>
    <p class="param-description">Git object. Returns <code>null</code> if the object does not exist.</p>
  </li>
</ul>

### Errors

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">Throws the same error as <code>getObject</code> for any other failure, such as an invalid ID or a corrupt object.</p>
  </li>
</ul>

## findReference {#findReference}

Lookup a reference to one of the objects in a repository.

```ts
findReference(name: string): Reference | null;
```

### Parameters

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">name</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">string</span>
    <br>
    <p class="param-description">Reference name to lookup.</p>
  </li>
</ul>

### Returns

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Reference | null</span>
    <br>
    <p class="param-description">Returns <code>null</code> if the reference does not exist.</p>
  </li>
</ul>

### Errors

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">Throws the same error as <code>getReference</code> for any other failure, such as an invalid name.</p>
  </li>
</ul>

### Examples

Get `HEAD` reference from the repository.

```ts
import { openRepository } from 'es-git';

const repo = await openRepository('.');
const reference = repo.findReference('HEAD');
```

## findRemote {#findRemote}

Find remote from repository.

```ts
findRemote(name: string): Remote | null;
```

### Parameters

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">name</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">string</span>
    <br>
  </li>
</ul>

### Returns

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Remote | null</span>
    <br>
    <p class="param-description">Returns <code>null</code> if remote does not exist.</p>
  </li>
</ul>

### Errors

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">Throws the same error as <code>getRemote</code> for any other failure, such as an invalid name or refspec.</p>
  </li>
</ul>

## findStatusFile {#findStatusFile}

Get file status for a single file.

This tries to get status for the filename that you give. If no files
match that name (in either the HEAD, index, or working directory), this
returns `null`.

If the name matches multiple files (for example, if the path names a
directory or if running on a case- insensitive filesystem and yet the
HEAD has two entries that both match the path), then this throws an
`Ambiguous` error because it cannot give correct results.

This does not do any sort of rename detection. Renames require a set of
targets and because of the path filtering, there is not enough
information to check renames correctly. To check file status with rename
detection, there is no choice but to do a full `statuses` and scan
through looking for the path that you are interested in.

A file with the skip-worktree bit set that is missing from the working
directory, such as a file outside a sparse checkout, is not reported as
deleted, matching git.

```ts
findStatusFile(path: string): Status | null;
```

### Parameters

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">path</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">string</span>
    <br>
    <p class="param-description">A single file path.</p>
  </li>
</ul>

### Returns

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Status | null</span>
    <br>
    <p class="param-description">The <code>Status</code> of this single file. If the status file does not exists, returns <code>null</code>.</p>
    <ul class="param-ul">
      <li class="param-li">
        <span class="param-name">conflicted</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">boolean</span>
        <br>
        <p class="param-description">Has an unresolved merge conflict in the index.</p>
      </li>
      <li class="param-li">
        <span class="param-name">current</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">boolean</span>
        <br>
        <p class="param-description">The file is unchanged: every other field is <code>false</code>.</p>
      </li>
      <li class="param-li">
        <span class="param-name">ignored</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">boolean</span>
        <br>
        <p class="param-description">Untracked and matched by an ignore rule.</p>
      </li>
      <li class="param-li">
        <span class="param-name">indexDeleted</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">boolean</span>
        <br>
        <p class="param-description">Staged as deleted: in <code>HEAD</code>, not in the index.</p>
      </li>
      <li class="param-li">
        <span class="param-name">indexModified</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">boolean</span>
        <br>
        <p class="param-description">Staged with different content or a different executable bit than in <code>HEAD</code>.</p>
      </li>
      <li class="param-li">
        <span class="param-name">indexNew</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">boolean</span>
        <br>
        <p class="param-description">Staged as a new file: in the index, not in <code>HEAD</code>.</p>
      </li>
      <li class="param-li">
        <span class="param-name">indexRenamed</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">boolean</span>
        <br>
        <p class="param-description">Staged under a new path. Only set with <code>renamesHeadToIndex</code>; without it, a rename is one <code>indexDeleted</code> entry and one <code>indexNew</code> entry.</p>
      </li>
      <li class="param-li">
        <span class="param-name">indexTypechange</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">boolean</span>
        <br>
        <p class="param-description">Staged as a different type than in <code>HEAD</code>, such as a file replaced by a symbolic link.</p>
      </li>
      <li class="param-li">
        <span class="param-name">wtDeleted</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">boolean</span>
        <br>
        <p class="param-description">In the index, missing from the working directory.</p>
      </li>
      <li class="param-li">
        <span class="param-name">wtModified</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">boolean</span>
        <br>
        <p class="param-description">Changed in the working directory since it was staged or committed.</p>
      </li>
      <li class="param-li">
        <span class="param-name">wtNew</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">boolean</span>
        <br>
        <p class="param-description">Untracked: in the working directory, not in the index.</p>
      </li>
      <li class="param-li">
        <span class="param-name">wtRenamed</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">boolean</span>
        <br>
        <p class="param-description">Moved in the working directory without staging. Only set with <code>renamesIndexToWorkdir</code>; without it, a rename is one <code>wtDeleted</code> entry and one <code>wtNew</code> entry.</p>
      </li>
      <li class="param-li">
        <span class="param-name">wtTypechange</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">boolean</span>
        <br>
        <p class="param-description">Different type in the working directory than in the index, such as a file replaced by a symbolic link.</p>
      </li>
      <li class="param-li">
        <span class="param-name">wtUnreadable</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">boolean</span>
        <br>
        <p class="param-description">File information (<code>stat</code>) could not be read. Only set with <code>includeUnreadable</code>. Lacking read permission on the file itself does not set it.</p>
      </li>
    </ul>
  </li>
</ul>

### Errors

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">Throws the same error as <code>getStatusFile</code> for any other failure, such as a path that names<br>a directory with files in it.</p>
  </li>
</ul>

## findSubmodule {#findSubmodule}

Lookup submodule information by name or path.

Given either the submodule name or path (they are usually the same),
this returns a structure describing the submodule.

```ts
findSubmodule(name: string): Submodule | null;
```

### Parameters

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">name</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">string</span>
    <br>
    <p class="param-description">The name of or path to the submodule; trailing slashes okay.</p>
  </li>
</ul>

### Returns

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Submodule | null</span>
    <br>
    <p class="param-description">The submodule. Returns <code>null</code> if the submodule is not found, also when there is<br>a repository at the path that is not a submodule.</p>
  </li>
</ul>

### Errors

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">Throws the same error as <code>getSubmodule</code> for any other failure, such as a <code>.gitmodules</code> that cannot be parsed.</p>
  </li>
</ul>

## findTag {#findTag}

Lookup a tag object by prefix hash from the repository.

```ts
findTag(oid: string): Tag | null;
```

### Parameters

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">oid</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">string</span>
    <br>
    <p class="param-description">Prefix hash.</p>
  </li>
</ul>

### Returns

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Tag | null</span>
    <br>
    <p class="param-description">Returns <code>null</code> if tag does not exist.</p>
  </li>
</ul>

### Errors

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">Throws the same error as <code>getTag</code> for any other failure, such as an invalid ID or a corrupt object.</p>
  </li>
</ul>

## findTree {#findTree}

Lookup a reference to one of the objects in a repository.

```ts
findTree(oid: string): Tree | null;
```

### Parameters

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">oid</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">string</span>
    <br>
    <p class="param-description">ID(SHA1) to lookup.</p>
  </li>
</ul>

### Returns

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Tree | null</span>
    <br>
    <p class="param-description">If it does not exist, returns <code>null</code>.</p>
  </li>
</ul>

### Errors

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">Throws the same error as <code>getTree</code> for any other failure, such as an invalid ID or a corrupt object.</p>
  </li>
</ul>

## findWorktree {#findWorktree}

Find a worktree by name.

```ts
findWorktree(name: string): Worktree | null;
```

### Parameters

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">name</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">string</span>
    <br>
    <p class="param-description">Name of the worktree to find.</p>
  </li>
</ul>

### Returns

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Worktree | null</span>
    <br>
    <p class="param-description">Worktree instance. Returns <code>null</code> if there is no worktree with this name.</p>
  </li>
</ul>

### Errors

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">Throws error if the worktree exists but cannot be opened.</p>
  </li>
</ul>

## getAnnotatedCommit {#getAnnotatedCommit}

Creates an Annotated Commit from the given commit.

```ts
getAnnotatedCommit(commit: Commit): AnnotatedCommit;
```

### Parameters

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">commit</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">Commit</span>
    <br>
    <p class="param-description">Commit to creates a Annotated Commit.</p>
  </li>
</ul>

### Returns

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">AnnotatedCommit</span>
    <br>
    <p class="param-description">An Annotated Commit created from commit.</p>
  </li>
</ul>

## getAnnotatedCommitFromFetchHead {#getAnnotatedCommitFromFetchHead}

Creates a Annotated Commit from `FETCH_HEAD`.

```ts
getAnnotatedCommitFromFetchHead(
  branchName: string,
  remoteUrl: string,
  id: string,
): AnnotatedCommit;
```

### Parameters

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">branchName</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">string</span>
    <br>
    <p class="param-description">Name of the remote branch.</p>
  </li>
  <li class="param-li param-li-root">
    <span class="param-name">remoteUrl</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">string</span>
    <br>
    <p class="param-description">Url of the remote.</p>
  </li>
  <li class="param-li param-li-root">
    <span class="param-name">id</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">string</span>
    <br>
    <p class="param-description">The commit object id of the remote branch.</p>
  </li>
</ul>

### Returns

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">AnnotatedCommit</span>
    <br>
    <p class="param-description">An Annotated Commit created from <code>FETCH_HEAD</code>.</p>
  </li>
</ul>

## getAnnotatedCommitFromReference {#getAnnotatedCommitFromReference}

Creates an Annotated Commit from the given reference.

```ts
getAnnotatedCommitFromReference(reference: Reference): AnnotatedCommit;
```

### Parameters

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">reference</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">Reference</span>
    <br>
    <p class="param-description">Reference to create an Annotated Commit from.</p>
  </li>
</ul>

### Returns

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">AnnotatedCommit</span>
    <br>
    <p class="param-description">An Annotated Commit created from reference.</p>
  </li>
</ul>

## getAttr {#getAttr}

Get the value of a git attribute for a path.

```ts
getAttr(
  path: string,
  name: string,
  options?: AttrOptions | null | undefined
): boolean | string | Uint8Array | null;
```

### Parameters

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">path</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">string</span>
    <br>
    <p class="param-description">The path to check for attributes. Relative paths are interpreted relative to the repo root.</p>
  </li>
  <li class="param-li param-li-root">
    <span class="param-name">name</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">string</span>
    <br>
    <p class="param-description">The name of the attribute to look up.</p>
  </li>
  <li class="param-li param-li-root">
    <span class="param-name">options</span><span class="param-type">AttrOptions | null</span>
    <br>
    <p class="param-description">Options for attribute lookup.</p>
    <ul class="param-ul">
      <li class="param-li">
        <span class="param-name">checkFileThenIndex</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Check the working directory, then the index.</p>
      </li>
      <li class="param-li">
        <span class="param-name">checkIndexOnly</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Check the index only.</p>
      </li>
      <li class="param-li">
        <span class="param-name">checkIndexThenFile</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Check the index, then the working directory.</p>
      </li>
      <li class="param-li">
        <span class="param-name">checkNoSystem</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Do not use the system gitattributes file.</p>
      </li>
    </ul>
  </li>
</ul>

### Returns

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">string | boolean | Uint8Array&lt;ArrayBufferLike&gt; | null</span>
    <br>
    <p class="param-description">Output of the value of the attribute.</p>
  </li>
</ul>

## getBranch {#getBranch}

Lookup a branch by its name in a repository.

```ts
getBranch(name: string, branchType: BranchType): Branch;
```

### Parameters

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">name</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">string</span>
    <br>
    <p class="param-description">A branch name.</p>
  </li>
  <li class="param-li param-li-root">
    <span class="param-name">branchType</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">BranchType</span>
    <br>
    <p class="param-description">Branch type to lookup.</p>
    <p class="param-description">- <code>Local</code> : A local branch not on a remote.<br>- <code>Remote</code> : A branch for a remote.</p>
  </li>
</ul>

### Returns

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Branch</span>
    <br>
    <p class="param-description">A found branch.</p>
  </li>
</ul>

### Errors

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">Throws error if branch does not exist.</p>
  </li>
</ul>

## getCommit {#getCommit}

Lookup a reference to one of the commits in a repository.

```ts
getCommit(oid: string): Commit;
```

### Parameters

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">oid</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">string</span>
    <br>
    <p class="param-description">Commit ID(SHA1) to lookup.</p>
  </li>
</ul>

### Returns

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Commit</span>
    <br>
    <p class="param-description">Commit instance found by oid.</p>
  </li>
</ul>

### Errors

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">Throws error if the commit does not exist.</p>
  </li>
</ul>

## getMergeBase {#getMergeBase}

Find a merge base between two commits

```ts
mergeBase(one: string, two: string): string;
```

### Parameters

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">one</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">string</span>
    <br>
    <p class="param-description">One of the commits OID.</p>
  </li>
  <li class="param-li param-li-root">
    <span class="param-name">two</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">string</span>
    <br>
    <p class="param-description">The other commit OID.</p>
  </li>
</ul>

### Returns

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">string</span>
    <br>
    <p class="param-description">The OID of a merge base between &#39;one&#39; and &#39;two&#39;.</p>
  </li>
</ul>

### Errors

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">Throws a <code>NotFound</code> error if the commits have no common ancestor.</p>
  </li>
</ul>

## getMergeBaseMany {#getMergeBaseMany}

Find a merge base given a list of commits

This behaves similar to [`git merge-base`](https://git-scm.com/docs/git-merge-base#_discussion).
Given three commits `a`, `b`, and `c`, `getMergeBaseMany([a, b, c])`
will compute a hypothetical commit `m`, which is a merge between `b`
and `c`.

For example, with the following topology:
```text
       o---o---o---o---C
      /
     /   o---o---o---B
    /   /
---2---1---o---o---o---A
```

the result of `getMergeBaseMany([a, b, c])` is 1. This is because the
equivalent topology with a merge commit `m` between `b` and `c` would
is:
```text
       o---o---o---o---o
      /                 \
     /   o---o---o---o---M
    /   /
---2---1---o---o---o---A
```

and the result of `getMergeBaseMany([a, m])` is 1.

---

If you're looking to recieve the common merge base between all the
given commits, use `getMergeBaseOctopus`.

```ts
getMergeBaseMany(oids: string[]): string;
```

### Parameters

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">oids</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">string[]</span>
    <br>
    <p class="param-description">Oids of the commits.</p>
  </li>
</ul>

### Returns

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">string</span>
    <br>
    <p class="param-description">The OID of a merge base between the first commit and a hypothetical merge of the others.</p>
  </li>
</ul>

### Errors

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">Throws a <code>NotFound</code> error if the first commit has no common ancestor with any of the others.</p>
  </li>
</ul>

## getMergeBaseOctopus {#getMergeBaseOctopus}

Find a merge base in preparation for an octopus merge.

```ts
getMergeBaseOctopus(oids: string[]): string;
```

### Parameters

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">oids</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">string[]</span>
    <br>
    <p class="param-description">Oids of the commits.</p>
  </li>
</ul>

### Returns

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">string</span>
    <br>
    <p class="param-description">The OID of a merge base considering all the commits.</p>
  </li>
</ul>

### Errors

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">Throws a <code>NotFound</code> error if the commits have no ancestor common to all of them.</p>
  </li>
</ul>

## getMergeBases {#getMergeBases}

Find all merge bases between two commits

```ts
getMergeBases(one: string, two: string): string[];
```

### Parameters

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">one</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">string</span>
    <br>
    <p class="param-description">One of the commits OID.</p>
  </li>
  <li class="param-li param-li-root">
    <span class="param-name">two</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">string</span>
    <br>
    <p class="param-description">The other commit OID.</p>
  </li>
</ul>

### Returns

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">string[]</span>
    <br>
    <p class="param-description">OIDs of the merge bases. Empty if the commits have no common ancestor.</p>
  </li>
</ul>

## getMergeBasesMany {#getMergeBasesMany}

Find all merge bases given a list of commits

Given three or more commits, this compares the first one with a hypothetical merge of all the
others, as `getMergeBaseMany` does. A merge base is then not always an ancestor of every commit.

```ts
getMergeBasesMany(oids: string[]): string[];
```

### Parameters

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">oids</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">string[]</span>
    <br>
    <p class="param-description">Oids of the commits.</p>
  </li>
</ul>

### Returns

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">string[]</span>
    <br>
    <p class="param-description">OIDs of the merge bases. Empty if the first commit has no common ancestor with any of the others.</p>
  </li>
</ul>

## getNote {#getNote}

Read the note for an object.

The `notesRef` argument is the canonical name of the reference to use,
defaulting to "refs/notes/commits".

The id specified is the Oid of the git object to read the note from.

```ts
getNote(id: string, options?: FindNoteOptions | null | undefined): Note;
```

### Parameters

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">id</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">string</span>
    <br>
    <p class="param-description">OID of the git object to read the note from.</p>
  </li>
  <li class="param-li param-li-root">
    <span class="param-name">options</span><span class="param-type">FindNoteOptions | null</span>
    <br>
    <p class="param-description">Options for finding note.</p>
    <ul class="param-ul">
      <li class="param-li">
        <span class="param-name">notesRef</span><span class="param-type">string</span>
        <br>
      </li>
    </ul>
  </li>
</ul>

### Returns

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Note</span>
    <br>
    <p class="param-description">Instance of the note.</p>
  </li>
</ul>

### Errors

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">Throws error if note does not exists.</p>
  </li>
</ul>

## getObject {#getObject}

Lookup a reference to one of the objects in a repository.

```ts
getObject(oid: string): GitObject;
```

### Parameters

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">oid</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">string</span>
    <br>
    <p class="param-description">Git object ID(SHA1) to lookup.</p>
  </li>
</ul>

### Returns

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">GitObject</span>
    <br>
    <p class="param-description">Git object.</p>
  </li>
</ul>

### Errors

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">Throws error if the object does not exist.</p>
  </li>
</ul>

## getReference {#getReference}

Lookup a reference to one of the objects in a repository.

```ts
getReference(name: string): Reference;
```

### Parameters

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">name</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">string</span>
    <br>
    <p class="param-description">Reference name to lookup.</p>
  </li>
</ul>

### Returns

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Reference</span>
    <br>
    <p class="param-description">Git reference.</p>
  </li>
</ul>

### Errors

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">Throws error if the reference does not exist.</p>
  </li>
</ul>

### Examples

Get `HEAD` reference from the repository.

```ts
import { openRepository } from 'es-git';

const repo = await openRepository('.');
const reference = repo.getReference('HEAD');
```

## getRemote {#getRemote}

Get remote from repository.

```ts
getRemote(name: string): Remote;
```

### Parameters

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">name</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">string</span>
    <br>
  </li>
</ul>

### Returns

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Remote</span>
    <br>
    <p class="param-description">Remote instance.</p>
  </li>
</ul>

### Errors

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">Throws error if remote does not exist.</p>
  </li>
</ul>

## getStatusFile {#getStatusFile}

Get file status for a single file.

This tries to get status for the filename that you give. If no files
match that name (in either the HEAD, index, or working directory), this
returns NotFound.

If the name matches multiple files (for example, if the path names a
directory or if running on a case- insensitive filesystem and yet the
HEAD has two entries that both match the path), then this returns
Ambiguous because it cannot give correct results.

This does not do any sort of rename detection. Renames require a set of
targets and because of the path filtering, there is not enough
information to check renames correctly. To check file status with rename
detection, there is no choice but to do a full `statuses` and scan
through looking for the path that you are interested in.

A file with the skip-worktree bit set that is missing from the working
directory, such as a file outside a sparse checkout, is not reported as
deleted, matching git.

```ts
getStatusFile(path: string): Status;
```

### Parameters

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">path</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">string</span>
    <br>
    <p class="param-description">A single file path.</p>
  </li>
</ul>

### Returns

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Status</span>
    <br>
    <p class="param-description">The <code>Status</code> of this single file.</p>
    <ul class="param-ul">
      <li class="param-li">
        <span class="param-name">conflicted</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">boolean</span>
        <br>
        <p class="param-description">Has an unresolved merge conflict in the index.</p>
      </li>
      <li class="param-li">
        <span class="param-name">current</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">boolean</span>
        <br>
        <p class="param-description">The file is unchanged: every other field is <code>false</code>.</p>
      </li>
      <li class="param-li">
        <span class="param-name">ignored</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">boolean</span>
        <br>
        <p class="param-description">Untracked and matched by an ignore rule.</p>
      </li>
      <li class="param-li">
        <span class="param-name">indexDeleted</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">boolean</span>
        <br>
        <p class="param-description">Staged as deleted: in <code>HEAD</code>, not in the index.</p>
      </li>
      <li class="param-li">
        <span class="param-name">indexModified</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">boolean</span>
        <br>
        <p class="param-description">Staged with different content or a different executable bit than in <code>HEAD</code>.</p>
      </li>
      <li class="param-li">
        <span class="param-name">indexNew</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">boolean</span>
        <br>
        <p class="param-description">Staged as a new file: in the index, not in <code>HEAD</code>.</p>
      </li>
      <li class="param-li">
        <span class="param-name">indexRenamed</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">boolean</span>
        <br>
        <p class="param-description">Staged under a new path. Only set with <code>renamesHeadToIndex</code>; without it, a rename is one <code>indexDeleted</code> entry and one <code>indexNew</code> entry.</p>
      </li>
      <li class="param-li">
        <span class="param-name">indexTypechange</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">boolean</span>
        <br>
        <p class="param-description">Staged as a different type than in <code>HEAD</code>, such as a file replaced by a symbolic link.</p>
      </li>
      <li class="param-li">
        <span class="param-name">wtDeleted</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">boolean</span>
        <br>
        <p class="param-description">In the index, missing from the working directory.</p>
      </li>
      <li class="param-li">
        <span class="param-name">wtModified</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">boolean</span>
        <br>
        <p class="param-description">Changed in the working directory since it was staged or committed.</p>
      </li>
      <li class="param-li">
        <span class="param-name">wtNew</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">boolean</span>
        <br>
        <p class="param-description">Untracked: in the working directory, not in the index.</p>
      </li>
      <li class="param-li">
        <span class="param-name">wtRenamed</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">boolean</span>
        <br>
        <p class="param-description">Moved in the working directory without staging. Only set with <code>renamesIndexToWorkdir</code>; without it, a rename is one <code>wtDeleted</code> entry and one <code>wtNew</code> entry.</p>
      </li>
      <li class="param-li">
        <span class="param-name">wtTypechange</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">boolean</span>
        <br>
        <p class="param-description">Different type in the working directory than in the index, such as a file replaced by a symbolic link.</p>
      </li>
      <li class="param-li">
        <span class="param-name">wtUnreadable</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">boolean</span>
        <br>
        <p class="param-description">File information (<code>stat</code>) could not be read. Only set with <code>includeUnreadable</code>. Lacking read permission on the file itself does not set it.</p>
      </li>
    </ul>
  </li>
</ul>

### Errors

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">Throws error if the status file does not exist.</p>
  </li>
</ul>

## getSubmodule {#getSubmodule}

Lookup submodule information by name or path.

Given either the submodule name or path (they are usually the same),
this returns a structure describing the submodule.

```ts
getSubmodule(name: string): Submodule;
```

### Parameters

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">name</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">string</span>
    <br>
    <p class="param-description">The name of or path to the submodule; trailing slashes okay.</p>
  </li>
</ul>

### Returns

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Submodule</span>
    <br>
    <p class="param-description">The submodule.</p>
  </li>
</ul>

### Errors

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">If the submodule not found.</p>
  </li>
</ul>

## getTag {#getTag}

Lookup a tag object by prefix hash from the repository.

```ts
getTag(oid: string): Tag;
```

### Parameters

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">oid</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">string</span>
    <br>
    <p class="param-description">Prefix hash.</p>
  </li>
</ul>

### Errors

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">Throws error if tag does not exist.</p>
  </li>
</ul>

## getTree {#getTree}

Lookup a reference to one of the objects in a repository.

```ts
getTree(oid: string): Tree;
```

### Parameters

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">oid</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">string</span>
    <br>
    <p class="param-description">ID(SHA1) to lookup.</p>
  </li>
</ul>

### Returns

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Tree</span>
    <br>
    <p class="param-description">Git tree.</p>
  </li>
</ul>

### Errors

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">Throws error if tree does not exist.</p>
  </li>
</ul>

## head {#head}

Retrieve and resolve the reference pointed at by `HEAD`.

```ts
head(): Reference;
```

### Returns

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Reference</span>
    <br>
    <p class="param-description">Reference pointed at by <code>HEAD</code>.</p>
  </li>
</ul>

## index {#index}

Get the Index file for this repository.

If a custom index has not been set, the default index for the repository
will be returned (the one located in `.git/index`).

```ts
index(): Index;
```

### Returns

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Index</span>
    <br>
    <p class="param-description">The index file for this repository.</p>
  </li>
</ul>

## isBare {#isBare}

Tests whether this repository is a bare repository or not.

```ts
isBare(): boolean;
```

### Returns

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">boolean</span>
    <br>
    <p class="param-description">Returns <code>true</code> if repository is a bare.</p>
  </li>
</ul>

## isEmpty {#isEmpty}

Tests whether this repository is empty.

An empty repository has no references, and HEAD points to the default
branch: `init.defaultBranch` in the git config, or `master`. A new
repository with another `initialHead` is therefore not empty.

```ts
isEmpty(): boolean;
```

### Returns

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">boolean</span>
    <br>
    <p class="param-description">Returns <code>true</code> if repository is empty.</p>
  </li>
</ul>

## isHeadDetached {#isHeadDetached}

Determines whether the repository `HEAD` is detached.

```ts
isHeadDetached(): boolean;
```

### Returns

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">boolean</span>
    <br>
    <p class="param-description">Returns <code>true</code> if the repository <code>HEAD</code> is detached.</p>
  </li>
</ul>

## isPathIgnored {#isPathIgnored}

Test if the ignore rules apply to a given path.

This function checks the ignore rules to see if they would apply to the given file.
This indicates if the file would be ignored regardless of whether the file is already in the index or committed to the repository.

```ts
isPathIgnored(path: string): boolean;
```

### Parameters

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">path</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">string</span>
    <br>
    <p class="param-description">The path to check.</p>
  </li>
</ul>

### Returns

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">boolean</span>
    <br>
    <p class="param-description">- True if the path is ignored, false otherwise.</p>
  </li>
</ul>

### Examples

```ts
import { openRepository } from 'es-git';

const repo = await openRepository('./path/to/repo');
const isIgnored = repo.isPathIgnored("node_modules/some-package");
console.log(`Path is ${isIgnored ? "ignored" : "not ignored"}`);
```

## isShallow {#isShallow}

Tests whether this repository is a shallow clone.

```ts
isShallow(): boolean;
```

### Returns

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">boolean</span>
    <br>
    <p class="param-description">Returns <code>true</code> if repository is a shallow clone.</p>
  </li>
</ul>

## isSparseCheckout {#isSparseCheckout}

Check whether sparse checkout is enabled, that is whether `core.sparseCheckout` is `true`.

Experimental: this API may change in a minor release.

```ts
isSparseCheckout(): boolean;
```

### Returns

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">boolean</span>
    <br>
    <p class="param-description"><code>true</code> if sparse checkout is enabled, whether es-git or git set it up.</p>
  </li>
</ul>

## isWorktree {#isWorktree}

Tests whether this repository is a worktree.

```ts
isWorktree(): boolean;
```

### Returns

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">boolean</span>
    <br>
    <p class="param-description">Returns <code>true</code> if repository is a worktree.</p>
  </li>
</ul>

## mailmap {#mailmap}

Gets this repository's mailmap.

```ts
mailmap(): Mailmap | null;
```

### Returns

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Mailmap | null</span>
    <br>
    <p class="param-description">The mailmap, without entries if the repository has none. <code>null</code> only if libgit2 fails to create it.</p>
  </li>
</ul>

## merge {#merge}

Merges the given commit(s) into HEAD, writing the results into the
working directory. Any changes are staged for commit and any conflicts
are written to the index. Callers should inspect the repository's index
after this completes, resolve any conflicts and prepare a commit.

For compatibility with git, the repository is put into a merging state.
Once the commit is done (or if the user wishes to abort), you should
clear this state by calling `cleanupState()`.

```ts
merge(
  annotatedCommits: AnnotatedCommit[],
  mergeOptions?: MergeOptions | undefined | null,
  checkoutOptions?: CheckoutOptions | undefined | null,
): void;
```

### Parameters

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">annotatedCommits</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">AnnotatedCommit[]</span>
    <br>
    <p class="param-description">Commits to merge.</p>
  </li>
  <li class="param-li param-li-root">
    <span class="param-name">mergeOptions</span><span class="param-type">MergeOptions | null</span>
    <br>
    <p class="param-description">Merge options.</p>
    <ul class="param-ul">
      <li class="param-li">
        <span class="param-name">diff3Style</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Create diff3-style file</p>
      </li>
      <li class="param-li">
        <span class="param-name">failOnConflict</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">If a conflict occurs, exit immediately instead of attempting to continue resolving conflicts</p>
      </li>
      <li class="param-li">
        <span class="param-name">fileFavor</span><span class="param-type">FileFavor</span>
        <br>
        <p class="param-description">Specify a side to favor for resolving conflicts</p>
      </li>
      <li class="param-li">
        <span class="param-name">findRenames</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Detect file renames</p>
      </li>
      <li class="param-li">
        <span class="param-name">ignoreWhitespace</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Ignore all whitespace</p>
      </li>
      <li class="param-li">
        <span class="param-name">ignoreWhitespaceChange</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Ignore changes in amount of whitespace</p>
      </li>
      <li class="param-li">
        <span class="param-name">ignoreWhitespaceEol</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Ignore whitespace at end of line</p>
      </li>
      <li class="param-li">
        <span class="param-name">minimal</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Take extra time to find minimal diff</p>
      </li>
      <li class="param-li">
        <span class="param-name">noRecursive</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">If the commits being merged have multiple merge bases, do not build a recursive merge base (by merging the multiple merge bases), instead simply use the first base.</p>
      </li>
      <li class="param-li">
        <span class="param-name">patience</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Use the &quot;patience diff&quot; algorithm</p>
      </li>
      <li class="param-li">
        <span class="param-name">recursionLimit</span><span class="param-type">number</span>
        <br>
        <p class="param-description">Maximum number of times to merge common ancestors to build a virtual merge base when faced with criss-cross merges.  When this limit is reached, the next ancestor will simply be used instead of attempting to merge it.  The default is unlimited.</p>
      </li>
      <li class="param-li">
        <span class="param-name">renameThreshold</span><span class="param-type">number</span>
        <br>
        <p class="param-description">Similarity to consider a file renamed (default 50)</p>
      </li>
      <li class="param-li">
        <span class="param-name">simplifyAlnum</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Condense non-alphanumeric regions for simplified diff file</p>
      </li>
      <li class="param-li">
        <span class="param-name">skipReuc</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Do not write the REUC extension on the generated index.  This has no effect at the moment.</p>
      </li>
      <li class="param-li">
        <span class="param-name">standardStyle</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Create standard conflicted merge files</p>
      </li>
      <li class="param-li">
        <span class="param-name">targetLimit</span><span class="param-type">number</span>
        <br>
        <p class="param-description">Maximum similarity sources to examine for renames (default 200). If the number of rename candidates (add / delete pairs) is greater than this value, inexact rename detection is aborted. This setting overrides the <code>merge.renameLimit</code> configuration value.</p>
      </li>
    </ul>
  </li>
  <li class="param-li param-li-root">
    <span class="param-name">checkoutOptions</span><span class="param-type">CheckoutOptions | null</span>
    <br>
    <p class="param-description">Checkout options.</p>
    <ul class="param-ul">
      <li class="param-li">
        <span class="param-name">allowConflicts</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">In safe mode, apply safe file updates even when there are conflicts instead of canceling the checkout.  Defaults to false.</p>
      </li>
      <li class="param-li">
        <span class="param-name">ancestorLabel</span><span class="param-type">string</span>
        <br>
        <p class="param-description">The name of the common ancestor side of conflicts</p>
      </li>
      <li class="param-li">
        <span class="param-name">conflictStyleDiff3</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Indicates whether to include common ancestor data in diff3 format files for conflicts.  Defaults to false.</p>
      </li>
      <li class="param-li">
        <span class="param-name">conflictStyleMerge</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Indicate whether a normal merge file should be written for conflicts.  Defaults to false.</p>
      </li>
      <li class="param-li">
        <span class="param-name">dirPerm</span><span class="param-type">number</span>
        <br>
        <p class="param-description">Set the mode with which new directories are created.  Default is 0755</p>
      </li>
      <li class="param-li">
        <span class="param-name">disableFilters</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Indicate whether to apply filters like CRLF conversion.</p>
      </li>
      <li class="param-li">
        <span class="param-name">disablePathspecMatch</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Treat paths specified in <code>path</code> as exact file paths instead of as pathspecs.</p>
      </li>
      <li class="param-li">
        <span class="param-name">dryRun</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Do not change any file in the working directory.  <code>merge()</code>, <code>cherrypick()</code> and <code>revert()</code> still change the repository with this option: conflicts in the paths of the checkout go into the index unless <code>updateIndex</code> is <code>false</code> or <code>skipUnmerged</code> is <code>true</code>, and <code>state()</code> changes until <code>cleanupState()</code>. Use <code>mergeCommits()</code>, <code>cherrypickCommit()</code> or <code>revertCommit()</code> to compute the result without a change to the working directory, the index or the state. They can still write objects.</p>
      </li>
      <li class="param-li">
        <span class="param-name">filePerm</span><span class="param-type">number</span>
        <br>
        <p class="param-description">Set the mode with which new files are created.  The default is 0644 or 0755 as dictated by the blob.</p>
      </li>
      <li class="param-li">
        <span class="param-name">force</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Take any action necessary to get the working directory to match the target including potentially discarding modified files.</p>
      </li>
      <li class="param-li">
        <span class="param-name">ourLabel</span><span class="param-type">string</span>
        <br>
        <p class="param-description">The name of the common our side of conflicts</p>
      </li>
      <li class="param-li">
        <span class="param-name">overwriteIgnored</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Indicate whether ignored files should be overwritten during the checkout.  Defaults to true.</p>
      </li>
      <li class="param-li">
        <span class="param-name">path</span><span class="param-type">string</span>
        <br>
        <p class="param-description">Add a path to be checked out.  The path is a <a href="https://git-scm.com/docs/gitglossary.html#Documentation/gitglossary.txt-aiddefpathspecapathspec">pathspec</a> pattern, unless <code>disablePathspecMatch</code> is set.  If no paths are specified, then all files are checked out. Otherwise only these specified paths are checked out.</p>
      </li>
      <li class="param-li">
        <span class="param-name">recreateMissing</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">In safe mode, create files that don&#39;t exist.  Defaults to false.</p>
      </li>
      <li class="param-li">
        <span class="param-name">refresh</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Indicate whether the index and git attributes should be refreshed from disk before any operations.  Defaults to true,</p>
      </li>
      <li class="param-li">
        <span class="param-name">removeIgnored</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Remove ignored files from the working dir.  Defaults to false.</p>
      </li>
      <li class="param-li">
        <span class="param-name">removeUntracked</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Remove untracked files from the working dir.  Defaults to false.</p>
      </li>
      <li class="param-li">
        <span class="param-name">safe</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Indicate that the checkout should be performed safely, allowing new files to be created but not overwriting existing files or changes.  This is the default.</p>
      </li>
      <li class="param-li">
        <span class="param-name">skipUnmerged</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Skip files with unmerged index entries.  Defaults to false.</p>
      </li>
      <li class="param-li">
        <span class="param-name">targetDir</span><span class="param-type">string</span>
        <br>
        <p class="param-description">Set the directory to check out to</p>
      </li>
      <li class="param-li">
        <span class="param-name">theirLabel</span><span class="param-type">string</span>
        <br>
        <p class="param-description">The name of the common their side of conflicts</p>
      </li>
      <li class="param-li">
        <span class="param-name">updateIndex</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Prevents checkout from writing the updated files&#39; information to the index.  Defaults to true.</p>
      </li>
      <li class="param-li">
        <span class="param-name">updateOnly</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Only update the contents of files that already exist.  If set, files will not be created or deleted.  Defaults to false.</p>
      </li>
      <li class="param-li">
        <span class="param-name">useOurs</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Indicate whether the checkout should proceed on conflicts by using the stage 2 version of the file (&quot;ours&quot;).  Defaults to false.</p>
      </li>
      <li class="param-li">
        <span class="param-name">useTheirs</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Indicate whether the checkout should proceed on conflicts by using the stage 3 version of the file (&quot;theirs&quot;).  Defaults to false.</p>
      </li>
    </ul>
  </li>
</ul>

### Errors

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">Throws if sparse checkout is enabled, because merging does not respect it. Call<br><code>sparseCheckoutDisable()</code> first.</p>
  </li>
</ul>

## mergeCommits {#mergeCommits}

Merge two commits, producing an index that reflects the result of
the merge. The index may be written as-is to the working directory or
checked out. If the index is to be converted to a tree, the caller
should resolve any conflicts that arose as part of the merge.

The index is not associated with the repository, so write it as a tree
with `index.writeTreeTo(repo)`.

```ts
mergeCommits(
  ourCommit: Commit,
  theirCommit: Commit,
  options?: MergeOptions | undefined | null,
): Index;
```

### Parameters

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">ourCommit</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">Commit</span>
    <br>
    <p class="param-description">The commit that reflects the destination tree.</p>
  </li>
  <li class="param-li param-li-root">
    <span class="param-name">theirCommit</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">Commit</span>
    <br>
    <p class="param-description">The commit to merge in to <code>ourCommit</code>.</p>
  </li>
  <li class="param-li param-li-root">
    <span class="param-name">options</span><span class="param-type">MergeOptions | null</span>
    <br>
    <p class="param-description">Merge options.</p>
    <ul class="param-ul">
      <li class="param-li">
        <span class="param-name">diff3Style</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Create diff3-style file</p>
      </li>
      <li class="param-li">
        <span class="param-name">failOnConflict</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">If a conflict occurs, exit immediately instead of attempting to continue resolving conflicts</p>
      </li>
      <li class="param-li">
        <span class="param-name">fileFavor</span><span class="param-type">FileFavor</span>
        <br>
        <p class="param-description">Specify a side to favor for resolving conflicts</p>
      </li>
      <li class="param-li">
        <span class="param-name">findRenames</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Detect file renames</p>
      </li>
      <li class="param-li">
        <span class="param-name">ignoreWhitespace</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Ignore all whitespace</p>
      </li>
      <li class="param-li">
        <span class="param-name">ignoreWhitespaceChange</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Ignore changes in amount of whitespace</p>
      </li>
      <li class="param-li">
        <span class="param-name">ignoreWhitespaceEol</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Ignore whitespace at end of line</p>
      </li>
      <li class="param-li">
        <span class="param-name">minimal</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Take extra time to find minimal diff</p>
      </li>
      <li class="param-li">
        <span class="param-name">noRecursive</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">If the commits being merged have multiple merge bases, do not build a recursive merge base (by merging the multiple merge bases), instead simply use the first base.</p>
      </li>
      <li class="param-li">
        <span class="param-name">patience</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Use the &quot;patience diff&quot; algorithm</p>
      </li>
      <li class="param-li">
        <span class="param-name">recursionLimit</span><span class="param-type">number</span>
        <br>
        <p class="param-description">Maximum number of times to merge common ancestors to build a virtual merge base when faced with criss-cross merges.  When this limit is reached, the next ancestor will simply be used instead of attempting to merge it.  The default is unlimited.</p>
      </li>
      <li class="param-li">
        <span class="param-name">renameThreshold</span><span class="param-type">number</span>
        <br>
        <p class="param-description">Similarity to consider a file renamed (default 50)</p>
      </li>
      <li class="param-li">
        <span class="param-name">simplifyAlnum</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Condense non-alphanumeric regions for simplified diff file</p>
      </li>
      <li class="param-li">
        <span class="param-name">skipReuc</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Do not write the REUC extension on the generated index.  This has no effect at the moment.</p>
      </li>
      <li class="param-li">
        <span class="param-name">standardStyle</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Create standard conflicted merge files</p>
      </li>
      <li class="param-li">
        <span class="param-name">targetLimit</span><span class="param-type">number</span>
        <br>
        <p class="param-description">Maximum similarity sources to examine for renames (default 200). If the number of rename candidates (add / delete pairs) is greater than this value, inexact rename detection is aborted. This setting overrides the <code>merge.renameLimit</code> configuration value.</p>
      </li>
    </ul>
  </li>
</ul>

### Returns

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Index</span>
    <br>
    <p class="param-description">The index result.</p>
  </li>
</ul>

## mergeTrees {#mergeTrees}

Merge two trees, producing an index that reflects the result of
the merge. The index may be written as-is to the working directory or
checked out. If the index is to be converted to a tree, the caller
should resolve any conflicts that arose as part of the merge.

The index is not associated with the repository, so write it as a tree
with `index.writeTreeTo(repo)`.

```ts
mergeTrees(
  ancestorTree: Tree,
  ourTree: Tree,
  theirTree: Tree,
  options?: MergeOptions | undefined | null,
): Index;
```

### Parameters

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">ancestorTree</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">Tree</span>
    <br>
    <p class="param-description">The common ancestor between.</p>
  </li>
  <li class="param-li param-li-root">
    <span class="param-name">ourTree</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">Tree</span>
    <br>
    <p class="param-description">The tree that reflects the destination tree.</p>
  </li>
  <li class="param-li param-li-root">
    <span class="param-name">theirTree</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">Tree</span>
    <br>
    <p class="param-description">The tree to merge in to <code>ourTree</code>.</p>
  </li>
  <li class="param-li param-li-root">
    <span class="param-name">options</span><span class="param-type">MergeOptions | null</span>
    <br>
    <p class="param-description">Merge options.</p>
    <ul class="param-ul">
      <li class="param-li">
        <span class="param-name">diff3Style</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Create diff3-style file</p>
      </li>
      <li class="param-li">
        <span class="param-name">failOnConflict</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">If a conflict occurs, exit immediately instead of attempting to continue resolving conflicts</p>
      </li>
      <li class="param-li">
        <span class="param-name">fileFavor</span><span class="param-type">FileFavor</span>
        <br>
        <p class="param-description">Specify a side to favor for resolving conflicts</p>
      </li>
      <li class="param-li">
        <span class="param-name">findRenames</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Detect file renames</p>
      </li>
      <li class="param-li">
        <span class="param-name">ignoreWhitespace</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Ignore all whitespace</p>
      </li>
      <li class="param-li">
        <span class="param-name">ignoreWhitespaceChange</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Ignore changes in amount of whitespace</p>
      </li>
      <li class="param-li">
        <span class="param-name">ignoreWhitespaceEol</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Ignore whitespace at end of line</p>
      </li>
      <li class="param-li">
        <span class="param-name">minimal</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Take extra time to find minimal diff</p>
      </li>
      <li class="param-li">
        <span class="param-name">noRecursive</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">If the commits being merged have multiple merge bases, do not build a recursive merge base (by merging the multiple merge bases), instead simply use the first base.</p>
      </li>
      <li class="param-li">
        <span class="param-name">patience</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Use the &quot;patience diff&quot; algorithm</p>
      </li>
      <li class="param-li">
        <span class="param-name">recursionLimit</span><span class="param-type">number</span>
        <br>
        <p class="param-description">Maximum number of times to merge common ancestors to build a virtual merge base when faced with criss-cross merges.  When this limit is reached, the next ancestor will simply be used instead of attempting to merge it.  The default is unlimited.</p>
      </li>
      <li class="param-li">
        <span class="param-name">renameThreshold</span><span class="param-type">number</span>
        <br>
        <p class="param-description">Similarity to consider a file renamed (default 50)</p>
      </li>
      <li class="param-li">
        <span class="param-name">simplifyAlnum</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Condense non-alphanumeric regions for simplified diff file</p>
      </li>
      <li class="param-li">
        <span class="param-name">skipReuc</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Do not write the REUC extension on the generated index.  This has no effect at the moment.</p>
      </li>
      <li class="param-li">
        <span class="param-name">standardStyle</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Create standard conflicted merge files</p>
      </li>
      <li class="param-li">
        <span class="param-name">targetLimit</span><span class="param-type">number</span>
        <br>
        <p class="param-description">Maximum similarity sources to examine for renames (default 200). If the number of rename candidates (add / delete pairs) is greater than this value, inexact rename detection is aborted. This setting overrides the <code>merge.renameLimit</code> configuration value.</p>
      </li>
    </ul>
  </li>
</ul>

### Returns

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Index</span>
    <br>
    <p class="param-description">The index result.</p>
  </li>
</ul>

## note {#note}

Add a note for an object

The `notesRef` argument is the canonical name of the reference to use,
defaulting to "refs/notes/commits". If `force` is specified then
previous notes are overwritten.

```ts
note(oid: string, note: string, options?: CreateNoteOptions | null | undefined): string;
```

### Parameters

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">oid</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">string</span>
    <br>
    <p class="param-description">OID of the git object to decorate.</p>
  </li>
  <li class="param-li param-li-root">
    <span class="param-name">note</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">string</span>
    <br>
    <p class="param-description">Content of the note to add for object oid.</p>
  </li>
  <li class="param-li param-li-root">
    <span class="param-name">options</span><span class="param-type">CreateNoteOptions | null</span>
    <br>
    <p class="param-description">Options for creating note.</p>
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
        <span class="param-name">force</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Overwrite existing note.</p>
      </li>
      <li class="param-li">
        <span class="param-name">notesRef</span><span class="param-type">string</span>
        <br>
        <p class="param-description">canonical name of the reference to use.  Defaults to &quot;refs/notes/commits&quot;.</p>
      </li>
    </ul>
  </li>
</ul>

### Returns

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">string</span>
    <br>
    <p class="param-description">OID for the note.</p>
  </li>
</ul>

## noteDefaultRef {#noteDefaultRef}

Get the default notes reference for this repository

```ts
noteDefaultRef(): string;
```

### Returns

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">string</span>
    <br>
    <p class="param-description">The default notes reference.</p>
  </li>
</ul>

## notes {#notes}

Creates a new iterator for notes in this repository.

The `notesRef` argument is the canonical name of the reference to use,
defaulting to "refs/notes/commits".

```ts
notes(notesRef?: string | null | undefined): Notes;
```

### Parameters

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">notesRef</span><span class="param-type">string | null</span>
    <br>
    <p class="param-description">The canonical name of the reference to use.</p>
  </li>
</ul>

### Returns

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Notes</span>
    <br>
    <p class="param-description">Iterator of all notes. Each item has the <code>noteId</code> of the note and the <code>annotatedId</code> of the object that the<br>note is on. <code>getNote()</code> takes the <code>annotatedId</code>.</p>
  </li>
</ul>

### Errors

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">The iterator throws an error and ends if a part of the notes tree cannot be read.</p>
  </li>
</ul>

### Examples

```ts
import { openRepository } from 'es-git';

const repo = await openRepository('.');
for (const { annotatedId } of repo.notes()) {
  const note = repo.getNote(annotatedId);
  console.log(annotatedId, note.message());
}
```

## openRebase {#openRebase}

Opens an existing rebase that was previously started by either an
invocation of `rebase()` or by another client.

```ts
openRebase(options?: RebaseOptions | undefined | null): Rebase;
```

### Parameters

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">options</span><span class="param-type">RebaseOptions | null</span>
    <br>
    <p class="param-description">Fine-grained control of the rebase behavior, such as checkout and merge options.</p>
    <ul class="param-ul">
      <li class="param-li">
        <span class="param-name">checkoutOptions</span><span class="param-type">CheckoutOptions</span>
        <br>
        <p class="param-description">Options to control how files are written during <code>Repository::rebase</code>, <code>next()</code> and <code>abort()</code>. Note that a minimum strategy of <code>GIT_CHECKOUT_SAFE</code> is defaulted in <code>init</code> and <code>next</code>, and a minimum strategy of <code>GIT_CHECKOUT_FORCE</code> is defaulted in <code>abort</code> to match git semantics.  <code>dryRun</code> works only in <code>rebase()</code> with <code>inMemory</code>. Otherwise it throws an <code>InvalidArg</code> error, because each step needs the files of the one before.</p>
        <ul class="param-ul">
          <li class="param-li">
            <span class="param-name">allowConflicts</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">In safe mode, apply safe file updates even when there are conflicts instead of canceling the checkout.  Defaults to false.</p>
          </li>
          <li class="param-li">
            <span class="param-name">ancestorLabel</span><span class="param-type">string</span>
            <br>
            <p class="param-description">The name of the common ancestor side of conflicts</p>
          </li>
          <li class="param-li">
            <span class="param-name">conflictStyleDiff3</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">Indicates whether to include common ancestor data in diff3 format files for conflicts.  Defaults to false.</p>
          </li>
          <li class="param-li">
            <span class="param-name">conflictStyleMerge</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">Indicate whether a normal merge file should be written for conflicts.  Defaults to false.</p>
          </li>
          <li class="param-li">
            <span class="param-name">dirPerm</span><span class="param-type">number</span>
            <br>
            <p class="param-description">Set the mode with which new directories are created.  Default is 0755</p>
          </li>
          <li class="param-li">
            <span class="param-name">disableFilters</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">Indicate whether to apply filters like CRLF conversion.</p>
          </li>
          <li class="param-li">
            <span class="param-name">disablePathspecMatch</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">Treat paths specified in <code>path</code> as exact file paths instead of as pathspecs.</p>
          </li>
          <li class="param-li">
            <span class="param-name">dryRun</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">Do not change any file in the working directory.  <code>merge()</code>, <code>cherrypick()</code> and <code>revert()</code> still change the repository with this option: conflicts in the paths of the checkout go into the index unless <code>updateIndex</code> is <code>false</code> or <code>skipUnmerged</code> is <code>true</code>, and <code>state()</code> changes until <code>cleanupState()</code>. Use <code>mergeCommits()</code>, <code>cherrypickCommit()</code> or <code>revertCommit()</code> to compute the result without a change to the working directory, the index or the state. They can still write objects.</p>
          </li>
          <li class="param-li">
            <span class="param-name">filePerm</span><span class="param-type">number</span>
            <br>
            <p class="param-description">Set the mode with which new files are created.  The default is 0644 or 0755 as dictated by the blob.</p>
          </li>
          <li class="param-li">
            <span class="param-name">force</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">Take any action necessary to get the working directory to match the target including potentially discarding modified files.</p>
          </li>
          <li class="param-li">
            <span class="param-name">ourLabel</span><span class="param-type">string</span>
            <br>
            <p class="param-description">The name of the common our side of conflicts</p>
          </li>
          <li class="param-li">
            <span class="param-name">overwriteIgnored</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">Indicate whether ignored files should be overwritten during the checkout.  Defaults to true.</p>
          </li>
          <li class="param-li">
            <span class="param-name">path</span><span class="param-type">string</span>
            <br>
            <p class="param-description">Add a path to be checked out.  The path is a <a href="https://git-scm.com/docs/gitglossary.html#Documentation/gitglossary.txt-aiddefpathspecapathspec">pathspec</a> pattern, unless <code>disablePathspecMatch</code> is set.  If no paths are specified, then all files are checked out. Otherwise only these specified paths are checked out.</p>
          </li>
          <li class="param-li">
            <span class="param-name">recreateMissing</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">In safe mode, create files that don&#39;t exist.  Defaults to false.</p>
          </li>
          <li class="param-li">
            <span class="param-name">refresh</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">Indicate whether the index and git attributes should be refreshed from disk before any operations.  Defaults to true,</p>
          </li>
          <li class="param-li">
            <span class="param-name">removeIgnored</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">Remove ignored files from the working dir.  Defaults to false.</p>
          </li>
          <li class="param-li">
            <span class="param-name">removeUntracked</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">Remove untracked files from the working dir.  Defaults to false.</p>
          </li>
          <li class="param-li">
            <span class="param-name">safe</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">Indicate that the checkout should be performed safely, allowing new files to be created but not overwriting existing files or changes.  This is the default.</p>
          </li>
          <li class="param-li">
            <span class="param-name">skipUnmerged</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">Skip files with unmerged index entries.  Defaults to false.</p>
          </li>
          <li class="param-li">
            <span class="param-name">targetDir</span><span class="param-type">string</span>
            <br>
            <p class="param-description">Set the directory to check out to</p>
          </li>
          <li class="param-li">
            <span class="param-name">theirLabel</span><span class="param-type">string</span>
            <br>
            <p class="param-description">The name of the common their side of conflicts</p>
          </li>
          <li class="param-li">
            <span class="param-name">updateIndex</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">Prevents checkout from writing the updated files&#39; information to the index.  Defaults to true.</p>
          </li>
          <li class="param-li">
            <span class="param-name">updateOnly</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">Only update the contents of files that already exist.  If set, files will not be created or deleted.  Defaults to false.</p>
          </li>
          <li class="param-li">
            <span class="param-name">useOurs</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">Indicate whether the checkout should proceed on conflicts by using the stage 2 version of the file (&quot;ours&quot;).  Defaults to false.</p>
          </li>
          <li class="param-li">
            <span class="param-name">useTheirs</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">Indicate whether the checkout should proceed on conflicts by using the stage 3 version of the file (&quot;theirs&quot;).  Defaults to false.</p>
          </li>
        </ul>
      </li>
      <li class="param-li">
        <span class="param-name">inMemory</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">This will begin an in-memory rebase, which will allow callers to step through the rebase operations and commit the rebased changes, but will not rewind HEAD or update the repository to be in a rebasing state.  This will not interfere with the working directory (if there is one). It has no effect in <code>openRebase()</code>, because it only applies when a rebase is started.</p>
      </li>
      <li class="param-li">
        <span class="param-name">mergeOptions</span><span class="param-type">MergeOptions</span>
        <br>
        <p class="param-description">Options to control how trees are merged during <code>next()</code>.</p>
        <ul class="param-ul">
          <li class="param-li">
            <span class="param-name">diff3Style</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">Create diff3-style file</p>
          </li>
          <li class="param-li">
            <span class="param-name">failOnConflict</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">If a conflict occurs, exit immediately instead of attempting to continue resolving conflicts</p>
          </li>
          <li class="param-li">
            <span class="param-name">fileFavor</span><span class="param-type">FileFavor</span>
            <br>
            <p class="param-description">Specify a side to favor for resolving conflicts</p>
          </li>
          <li class="param-li">
            <span class="param-name">findRenames</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">Detect file renames</p>
          </li>
          <li class="param-li">
            <span class="param-name">ignoreWhitespace</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">Ignore all whitespace</p>
          </li>
          <li class="param-li">
            <span class="param-name">ignoreWhitespaceChange</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">Ignore changes in amount of whitespace</p>
          </li>
          <li class="param-li">
            <span class="param-name">ignoreWhitespaceEol</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">Ignore whitespace at end of line</p>
          </li>
          <li class="param-li">
            <span class="param-name">minimal</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">Take extra time to find minimal diff</p>
          </li>
          <li class="param-li">
            <span class="param-name">noRecursive</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">If the commits being merged have multiple merge bases, do not build a recursive merge base (by merging the multiple merge bases), instead simply use the first base.</p>
          </li>
          <li class="param-li">
            <span class="param-name">patience</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">Use the &quot;patience diff&quot; algorithm</p>
          </li>
          <li class="param-li">
            <span class="param-name">recursionLimit</span><span class="param-type">number</span>
            <br>
            <p class="param-description">Maximum number of times to merge common ancestors to build a virtual merge base when faced with criss-cross merges.  When this limit is reached, the next ancestor will simply be used instead of attempting to merge it.  The default is unlimited.</p>
          </li>
          <li class="param-li">
            <span class="param-name">renameThreshold</span><span class="param-type">number</span>
            <br>
            <p class="param-description">Similarity to consider a file renamed (default 50)</p>
          </li>
          <li class="param-li">
            <span class="param-name">simplifyAlnum</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">Condense non-alphanumeric regions for simplified diff file</p>
          </li>
          <li class="param-li">
            <span class="param-name">skipReuc</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">Do not write the REUC extension on the generated index.  This has no effect at the moment.</p>
          </li>
          <li class="param-li">
            <span class="param-name">standardStyle</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">Create standard conflicted merge files</p>
          </li>
          <li class="param-li">
            <span class="param-name">targetLimit</span><span class="param-type">number</span>
            <br>
            <p class="param-description">Maximum similarity sources to examine for renames (default 200). If the number of rename candidates (add / delete pairs) is greater than this value, inexact rename detection is aborted. This setting overrides the <code>merge.renameLimit</code> configuration value.</p>
          </li>
        </ul>
      </li>
      <li class="param-li">
        <span class="param-name">quiet</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">This will instruct other clients working on this rebase that you want a quiet rebase experience, which they may choose to provide in an application-specific manner. This has no effect upon libgit2 directly, but is provided for interoperability between Git tools.</p>
      </li>
      <li class="param-li">
        <span class="param-name">rewriteNotesRef</span><span class="param-type">string</span>
        <br>
        <p class="param-description">Used by <code>finish()</code>, this is the name of the notes reference used to rewrite notes for rebased commits when finishing the rebase; if NULL, the contents of the configuration option <code>notes.rewriteRef</code> is examined, unless the configuration option <code>notes.rewrite.rebase</code> is set to false. If <code>notes.rewriteRef</code> is also NULL, notes will not be rewritten.</p>
      </li>
    </ul>
  </li>
</ul>

### Returns

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Rebase</span>
    <br>
    <p class="param-description">The initialized rebase handle to iterate and apply steps.</p>
  </li>
</ul>

### Errors

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">Throws if the existing rebase was not found.</p>
  </li>
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">Throws if sparse checkout is enabled, because continuing or aborting a rebase does not respect it.<br>Call <code>sparseCheckoutDisable()</code> first.</p>
  </li>
</ul>

## path {#path}

Returns the path to the `.git` folder for normal repositories or the
repository itself for bare repositories.

```ts
path(): string;
```

### Returns

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">string</span>
    <br>
    <p class="param-description">The path to the <code>.git</code> folder for normal repositories or the repository itself<br>for bare repositories.</p>
  </li>
</ul>

## pull {#pull}

Fetch a branch from a remote and integrate it into the current branch, like `git pull`.

The remote and branch default to the upstream of the current branch
(`branch.<name>.remote` and `branch.<name>.merge`). The strategy defaults to git config
(`pull.ff`, `branch.<name>.rebase`, `pull.rebase`); with none of them set, only a
fast-forward is allowed.

A pull never overwrites local changes: when it would, it throws before the branch is moved.
Like in git, a merge requires that nothing is staged, and ignored files are not protected: if
the pull writes a file at the same path, it replaces the ignored one, also when a rebase
replays a commit that stopped tracking the file. A pull that would have to delete a directory with untracked or ignored files in it, or a submodule that is
checked out, throws instead.

On a merge conflict, `MERGE_HEAD` and the conflicts in the
index are left in place. On a rebase conflict, the rebase is left in progress so it can be
continued with `openRebase()` or aborted. A rebase requires a clean working tree and
index, and only replays local commits: the fork point is computed from the reflog of the
remote-tracking branch, so commits the upstream rewrote or dropped are not replayed.

The work runs on a worker thread with its own handle to the repository; do not use
this repository from JavaScript until the returned promise settles. The index of this
`Repository` is re-read when it settles, so save changes to it with `Index.write()` first:
`pull()` throws if it finds unsaved ones. It cannot find them if another process has written
the index file in the meantime, and they are lost. With `index.skipHash` set, `pull()` also
throws if another process has written the index file since this `Repository` read it; call
`Index.read(true)` first.

```ts
pull(options?: PullOptions | undefined | null, signal?: AbortSignal | undefined | null): Promise<PullResult>;
```

### Parameters

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">options</span><span class="param-type">PullOptions | null</span>
    <br>
    <p class="param-description">Options for the pull.</p>
    <ul class="param-ul">
      <li class="param-li">
        <span class="param-name">branch</span><span class="param-type">string</span>
        <br>
        <p class="param-description">Remote branch to fetch and integrate, such as <code>main</code> or <code>refs/heads/main</code>.  Defaults to <code>branch.&lt;name&gt;.merge</code> of the current branch when <code>remote</code> is not given or is the configured remote of the current branch.</p>
      </li>
      <li class="param-li">
        <span class="param-name">committer</span><span class="param-type">SignaturePayload</span>
        <br>
        <p class="param-description">Author and committer of the merge commit, or committer of the rebased commits.  Defaults to the repository&#39;s default signature (<code>user.name</code> / <code>user.email</code>).</p>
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
        <span class="param-name">fetch</span><span class="param-type">FetchOptions</span>
        <br>
        <p class="param-description">Options for the fetch (credentials, proxy, depth, callbacks, ...).</p>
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
        <span class="param-name">mergeOptions</span><span class="param-type">MergeOptions</span>
        <br>
        <p class="param-description">Options for the merge, or for each step of the rebase.  <code>failOnConflict: true</code> is not supported and throws.</p>
        <ul class="param-ul">
          <li class="param-li">
            <span class="param-name">diff3Style</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">Create diff3-style file</p>
          </li>
          <li class="param-li">
            <span class="param-name">failOnConflict</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">If a conflict occurs, exit immediately instead of attempting to continue resolving conflicts</p>
          </li>
          <li class="param-li">
            <span class="param-name">fileFavor</span><span class="param-type">FileFavor</span>
            <br>
            <p class="param-description">Specify a side to favor for resolving conflicts</p>
          </li>
          <li class="param-li">
            <span class="param-name">findRenames</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">Detect file renames</p>
          </li>
          <li class="param-li">
            <span class="param-name">ignoreWhitespace</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">Ignore all whitespace</p>
          </li>
          <li class="param-li">
            <span class="param-name">ignoreWhitespaceChange</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">Ignore changes in amount of whitespace</p>
          </li>
          <li class="param-li">
            <span class="param-name">ignoreWhitespaceEol</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">Ignore whitespace at end of line</p>
          </li>
          <li class="param-li">
            <span class="param-name">minimal</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">Take extra time to find minimal diff</p>
          </li>
          <li class="param-li">
            <span class="param-name">noRecursive</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">If the commits being merged have multiple merge bases, do not build a recursive merge base (by merging the multiple merge bases), instead simply use the first base.</p>
          </li>
          <li class="param-li">
            <span class="param-name">patience</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">Use the &quot;patience diff&quot; algorithm</p>
          </li>
          <li class="param-li">
            <span class="param-name">recursionLimit</span><span class="param-type">number</span>
            <br>
            <p class="param-description">Maximum number of times to merge common ancestors to build a virtual merge base when faced with criss-cross merges.  When this limit is reached, the next ancestor will simply be used instead of attempting to merge it.  The default is unlimited.</p>
          </li>
          <li class="param-li">
            <span class="param-name">renameThreshold</span><span class="param-type">number</span>
            <br>
            <p class="param-description">Similarity to consider a file renamed (default 50)</p>
          </li>
          <li class="param-li">
            <span class="param-name">simplifyAlnum</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">Condense non-alphanumeric regions for simplified diff file</p>
          </li>
          <li class="param-li">
            <span class="param-name">skipReuc</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">Do not write the REUC extension on the generated index.  This has no effect at the moment.</p>
          </li>
          <li class="param-li">
            <span class="param-name">standardStyle</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">Create standard conflicted merge files</p>
          </li>
          <li class="param-li">
            <span class="param-name">targetLimit</span><span class="param-type">number</span>
            <br>
            <p class="param-description">Maximum similarity sources to examine for renames (default 200). If the number of rename candidates (add / delete pairs) is greater than this value, inexact rename detection is aborted. This setting overrides the <code>merge.renameLimit</code> configuration value.</p>
          </li>
        </ul>
      </li>
      <li class="param-li">
        <span class="param-name">remote</span><span class="param-type">string</span>
        <br>
        <p class="param-description">Name of the remote to fetch from.  Defaults to <code>branch.&lt;name&gt;.remote</code> of the current branch.</p>
      </li>
      <li class="param-li">
        <span class="param-name">strategy</span><span class="param-type">PullStrategy</span>
        <br>
        <p class="param-description">How to reconcile the local branch with the fetched branch.  When omitted, git config decides with git&#39;s precedence: <code>pull.ff=only</code> first, then <code>branch.&lt;name&gt;.rebase</code>, then <code>pull.rebase</code>, then <code>pull.ff</code>. With none of them set, only fast-forwards are allowed and diverged branches throw.</p>
        <p class="param-description">How <code>pull()</code> reconciles the local branch with the fetched branch.<br><br>- <code>FfOnly</code>: Only fast-forward. Throws when the branches have diverged.<br>- <code>Merge</code>: Fast-forward when possible, otherwise create a merge commit. With <code>pull.ff=false</code> in git config, a merge commit is created even when a fast-forward is possible.<br>- <code>Rebase</code>: Fast-forward when possible, otherwise replay the local commits on top of the fetched branch.</p>
      </li>
    </ul>
  </li>
  <li class="param-li param-li-root">
    <span class="param-name">signal</span><span class="param-type">AbortSignal | null</span>
    <br>
    <p class="param-description">Abort signal. A merge or rebase that has begun is finished.</p>
  </li>
</ul>

### Returns

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Promise&lt;PullResult&gt;</span>
    <br>
    <p class="param-description">A <code>PullResult</code>: <code>status</code> says what the pull did, <code>head</code> and <code>previousHead</code> are the<br>commit ids of HEAD after and before it (<code>previousHead</code> is not set for an unborn branch),<br><code>fetchHead</code> is the fetched commit id, and <code>strategy</code> is the strategy used after applying git config.</p>
    <ul class="param-ul">
      <li class="param-li">
        <span class="param-name">fetchHead</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">string</span>
        <br>
        <p class="param-description">Commit id fetched from the remote branch.</p>
      </li>
      <li class="param-li">
        <span class="param-name">head</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">string</span>
        <br>
        <p class="param-description">Commit id HEAD points to after the pull.</p>
      </li>
      <li class="param-li">
        <span class="param-name">previousHead</span><span class="param-type">string</span>
        <br>
        <p class="param-description">Commit id HEAD pointed to before the pull. Not set when the branch was unborn.</p>
      </li>
      <li class="param-li">
        <span class="param-name">status</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">PullStatus</span>
        <br>
        <p class="param-description">What <code>pull()</code> did.</p>
        <p class="param-description">Outcome of <code>pull()</code>.<br><br>- <code>UpToDate</code>: The local branch already contains the fetched commit. Nothing changed.<br>- <code>FastForward</code>: The local branch was moved forward to the fetched commit, or created when it was unborn.<br>- <code>Merge</code>: A merge commit was created.<br>- <code>Rebase</code>: The local commits were replayed on top of the fetched commit.<br>- <code>Conflict</code>: The merge or rebase stopped on conflicts. For a merge, <code>MERGE_HEAD</code> and the conflicts in the index are left in place. For a rebase, the rebase is left in progress so it can be continued with <code>openRebase()</code> or aborted.</p>
      </li>
      <li class="param-li">
        <span class="param-name">strategy</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">PullStrategy</span>
        <br>
        <p class="param-description">Strategy that was used, after applying git config.</p>
        <p class="param-description">How <code>pull()</code> reconciles the local branch with the fetched branch.<br><br>- <code>FfOnly</code>: Only fast-forward. Throws when the branches have diverged.<br>- <code>Merge</code>: Fast-forward when possible, otherwise create a merge commit. With <code>pull.ff=false</code> in git config, a merge commit is created even when a fast-forward is possible.<br>- <code>Rebase</code>: Fast-forward when possible, otherwise replay the local commits on top of the fetched branch.</p>
      </li>
    </ul>
  </li>
</ul>

### Errors

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">Throws without changing the local branch when the repository is bare, another<br>operation (merge, rebase, ...) is in progress, the index has conflicts, sparse checkout is<br>enabled, HEAD is detached and <code>remote</code> or <code>branch</code> is missing, the current branch has no upstream, <code>branch</code> is not a valid<br>branch name, <code>mergeOptions.failOnConflict</code> is <code>true</code>, <code>pull.rebase</code> is <code>merges</code> or<br><code>interactive</code>, the fetch fails, the branches have diverged with the <code>FfOnly</code> strategy, a<br>rebase is requested with uncommitted changes, a merge is needed and something is staged or<br>the histories have no common ancestor, local changes would be overwritten, a file that needs an<br>update is read-only, a conflict cannot be written because <code>&lt;path&gt;.lock</code> exists (such as<br><code>Gemfile.lock</code> for <code>Gemfile</code>), the index is locked or has unsaved changes, HEAD or its branch changes during the fetch, the repository was opened with<br><code>fromEnv</code>, or a signature is needed and none is configured. When the index has conflicts, or uncommitted changes<br>are in the way, the error is a <code>PullConflictError</code> and its <code>conflicts</code> lists the files.</p>
  </li>
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">Throws after something changed when a later step fails; nothing is rolled back and<br>the message says what is left: a rebase that stops with an error is still in progress and<br>should be aborted, a checkout that fails halfway leaves some files changed, and a<br>merge whose commit cannot be created leaves <code>MERGE_HEAD</code> and the merged index in place.</p>
  </li>
</ul>

### Examples

```ts
import { openRepository } from 'es-git';

const repo = await openRepository('/path/to/repo');

// Pull the upstream of the current branch, following git config.
const result = await repo.pull();
console.log(result.status); // "FastForward"

// Pull "main" from "origin" with a rebase.
const rebased = await repo.pull({ remote: 'origin', branch: 'main', strategy: 'Rebase' });
if (rebased.status === 'Conflict') {
  // Resolve the conflicts, then continue or abort the rebase.
  const rebase = repo.openRebase();
  rebase.abort();
}
```

## rebase {#rebase}

Initializes a rebase operation to rebase the changes in `branch`
relative to `upstream` onto another branch. To begin the rebase process,
call iterator.

```ts
rebase(
  branch?: AnnotatedCommit | undefined | null,
  upstream?: AnnotatedCommit | undefined | null,
  onto?: AnnotatedCommit | undefined | null,
  options?: RebaseOptions | undefined | null,
): Rebase;
```

### Parameters

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">branch</span><span class="param-type">AnnotatedCommit | null</span>
    <br>
    <p class="param-description">Annotated commit representing the branch to rebase. Typically, the branch&#39;s head commit. If omitted, the currently checked-out branch is used.</p>
  </li>
  <li class="param-li param-li-root">
    <span class="param-name">upstream</span><span class="param-type">AnnotatedCommit | null</span>
    <br>
    <p class="param-description">Annotated commit that defines the &quot;original base&quot; of the commits to be rebased. If omitted, the repository will typically try to use the branch&#39;s configured upstream.</p>
  </li>
  <li class="param-li param-li-root">
    <span class="param-name">onto</span><span class="param-type">AnnotatedCommit | null</span>
    <br>
    <p class="param-description">Specified the &quot;new base&quot; onto which the selected commits will be reapplied.</p>
  </li>
  <li class="param-li param-li-root">
    <span class="param-name">options</span><span class="param-type">RebaseOptions | null</span>
    <br>
    <p class="param-description">Fine-grained control of the rebase behavior, such as checkout options, merge options, and in-memory rebase.</p>
    <ul class="param-ul">
      <li class="param-li">
        <span class="param-name">checkoutOptions</span><span class="param-type">CheckoutOptions</span>
        <br>
        <p class="param-description">Options to control how files are written during <code>Repository::rebase</code>, <code>next()</code> and <code>abort()</code>. Note that a minimum strategy of <code>GIT_CHECKOUT_SAFE</code> is defaulted in <code>init</code> and <code>next</code>, and a minimum strategy of <code>GIT_CHECKOUT_FORCE</code> is defaulted in <code>abort</code> to match git semantics.  <code>dryRun</code> works only in <code>rebase()</code> with <code>inMemory</code>. Otherwise it throws an <code>InvalidArg</code> error, because each step needs the files of the one before.</p>
        <ul class="param-ul">
          <li class="param-li">
            <span class="param-name">allowConflicts</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">In safe mode, apply safe file updates even when there are conflicts instead of canceling the checkout.  Defaults to false.</p>
          </li>
          <li class="param-li">
            <span class="param-name">ancestorLabel</span><span class="param-type">string</span>
            <br>
            <p class="param-description">The name of the common ancestor side of conflicts</p>
          </li>
          <li class="param-li">
            <span class="param-name">conflictStyleDiff3</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">Indicates whether to include common ancestor data in diff3 format files for conflicts.  Defaults to false.</p>
          </li>
          <li class="param-li">
            <span class="param-name">conflictStyleMerge</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">Indicate whether a normal merge file should be written for conflicts.  Defaults to false.</p>
          </li>
          <li class="param-li">
            <span class="param-name">dirPerm</span><span class="param-type">number</span>
            <br>
            <p class="param-description">Set the mode with which new directories are created.  Default is 0755</p>
          </li>
          <li class="param-li">
            <span class="param-name">disableFilters</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">Indicate whether to apply filters like CRLF conversion.</p>
          </li>
          <li class="param-li">
            <span class="param-name">disablePathspecMatch</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">Treat paths specified in <code>path</code> as exact file paths instead of as pathspecs.</p>
          </li>
          <li class="param-li">
            <span class="param-name">dryRun</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">Do not change any file in the working directory.  <code>merge()</code>, <code>cherrypick()</code> and <code>revert()</code> still change the repository with this option: conflicts in the paths of the checkout go into the index unless <code>updateIndex</code> is <code>false</code> or <code>skipUnmerged</code> is <code>true</code>, and <code>state()</code> changes until <code>cleanupState()</code>. Use <code>mergeCommits()</code>, <code>cherrypickCommit()</code> or <code>revertCommit()</code> to compute the result without a change to the working directory, the index or the state. They can still write objects.</p>
          </li>
          <li class="param-li">
            <span class="param-name">filePerm</span><span class="param-type">number</span>
            <br>
            <p class="param-description">Set the mode with which new files are created.  The default is 0644 or 0755 as dictated by the blob.</p>
          </li>
          <li class="param-li">
            <span class="param-name">force</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">Take any action necessary to get the working directory to match the target including potentially discarding modified files.</p>
          </li>
          <li class="param-li">
            <span class="param-name">ourLabel</span><span class="param-type">string</span>
            <br>
            <p class="param-description">The name of the common our side of conflicts</p>
          </li>
          <li class="param-li">
            <span class="param-name">overwriteIgnored</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">Indicate whether ignored files should be overwritten during the checkout.  Defaults to true.</p>
          </li>
          <li class="param-li">
            <span class="param-name">path</span><span class="param-type">string</span>
            <br>
            <p class="param-description">Add a path to be checked out.  The path is a <a href="https://git-scm.com/docs/gitglossary.html#Documentation/gitglossary.txt-aiddefpathspecapathspec">pathspec</a> pattern, unless <code>disablePathspecMatch</code> is set.  If no paths are specified, then all files are checked out. Otherwise only these specified paths are checked out.</p>
          </li>
          <li class="param-li">
            <span class="param-name">recreateMissing</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">In safe mode, create files that don&#39;t exist.  Defaults to false.</p>
          </li>
          <li class="param-li">
            <span class="param-name">refresh</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">Indicate whether the index and git attributes should be refreshed from disk before any operations.  Defaults to true,</p>
          </li>
          <li class="param-li">
            <span class="param-name">removeIgnored</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">Remove ignored files from the working dir.  Defaults to false.</p>
          </li>
          <li class="param-li">
            <span class="param-name">removeUntracked</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">Remove untracked files from the working dir.  Defaults to false.</p>
          </li>
          <li class="param-li">
            <span class="param-name">safe</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">Indicate that the checkout should be performed safely, allowing new files to be created but not overwriting existing files or changes.  This is the default.</p>
          </li>
          <li class="param-li">
            <span class="param-name">skipUnmerged</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">Skip files with unmerged index entries.  Defaults to false.</p>
          </li>
          <li class="param-li">
            <span class="param-name">targetDir</span><span class="param-type">string</span>
            <br>
            <p class="param-description">Set the directory to check out to</p>
          </li>
          <li class="param-li">
            <span class="param-name">theirLabel</span><span class="param-type">string</span>
            <br>
            <p class="param-description">The name of the common their side of conflicts</p>
          </li>
          <li class="param-li">
            <span class="param-name">updateIndex</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">Prevents checkout from writing the updated files&#39; information to the index.  Defaults to true.</p>
          </li>
          <li class="param-li">
            <span class="param-name">updateOnly</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">Only update the contents of files that already exist.  If set, files will not be created or deleted.  Defaults to false.</p>
          </li>
          <li class="param-li">
            <span class="param-name">useOurs</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">Indicate whether the checkout should proceed on conflicts by using the stage 2 version of the file (&quot;ours&quot;).  Defaults to false.</p>
          </li>
          <li class="param-li">
            <span class="param-name">useTheirs</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">Indicate whether the checkout should proceed on conflicts by using the stage 3 version of the file (&quot;theirs&quot;).  Defaults to false.</p>
          </li>
        </ul>
      </li>
      <li class="param-li">
        <span class="param-name">inMemory</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">This will begin an in-memory rebase, which will allow callers to step through the rebase operations and commit the rebased changes, but will not rewind HEAD or update the repository to be in a rebasing state.  This will not interfere with the working directory (if there is one). It has no effect in <code>openRebase()</code>, because it only applies when a rebase is started.</p>
      </li>
      <li class="param-li">
        <span class="param-name">mergeOptions</span><span class="param-type">MergeOptions</span>
        <br>
        <p class="param-description">Options to control how trees are merged during <code>next()</code>.</p>
        <ul class="param-ul">
          <li class="param-li">
            <span class="param-name">diff3Style</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">Create diff3-style file</p>
          </li>
          <li class="param-li">
            <span class="param-name">failOnConflict</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">If a conflict occurs, exit immediately instead of attempting to continue resolving conflicts</p>
          </li>
          <li class="param-li">
            <span class="param-name">fileFavor</span><span class="param-type">FileFavor</span>
            <br>
            <p class="param-description">Specify a side to favor for resolving conflicts</p>
          </li>
          <li class="param-li">
            <span class="param-name">findRenames</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">Detect file renames</p>
          </li>
          <li class="param-li">
            <span class="param-name">ignoreWhitespace</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">Ignore all whitespace</p>
          </li>
          <li class="param-li">
            <span class="param-name">ignoreWhitespaceChange</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">Ignore changes in amount of whitespace</p>
          </li>
          <li class="param-li">
            <span class="param-name">ignoreWhitespaceEol</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">Ignore whitespace at end of line</p>
          </li>
          <li class="param-li">
            <span class="param-name">minimal</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">Take extra time to find minimal diff</p>
          </li>
          <li class="param-li">
            <span class="param-name">noRecursive</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">If the commits being merged have multiple merge bases, do not build a recursive merge base (by merging the multiple merge bases), instead simply use the first base.</p>
          </li>
          <li class="param-li">
            <span class="param-name">patience</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">Use the &quot;patience diff&quot; algorithm</p>
          </li>
          <li class="param-li">
            <span class="param-name">recursionLimit</span><span class="param-type">number</span>
            <br>
            <p class="param-description">Maximum number of times to merge common ancestors to build a virtual merge base when faced with criss-cross merges.  When this limit is reached, the next ancestor will simply be used instead of attempting to merge it.  The default is unlimited.</p>
          </li>
          <li class="param-li">
            <span class="param-name">renameThreshold</span><span class="param-type">number</span>
            <br>
            <p class="param-description">Similarity to consider a file renamed (default 50)</p>
          </li>
          <li class="param-li">
            <span class="param-name">simplifyAlnum</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">Condense non-alphanumeric regions for simplified diff file</p>
          </li>
          <li class="param-li">
            <span class="param-name">skipReuc</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">Do not write the REUC extension on the generated index.  This has no effect at the moment.</p>
          </li>
          <li class="param-li">
            <span class="param-name">standardStyle</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">Create standard conflicted merge files</p>
          </li>
          <li class="param-li">
            <span class="param-name">targetLimit</span><span class="param-type">number</span>
            <br>
            <p class="param-description">Maximum similarity sources to examine for renames (default 200). If the number of rename candidates (add / delete pairs) is greater than this value, inexact rename detection is aborted. This setting overrides the <code>merge.renameLimit</code> configuration value.</p>
          </li>
        </ul>
      </li>
      <li class="param-li">
        <span class="param-name">quiet</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">This will instruct other clients working on this rebase that you want a quiet rebase experience, which they may choose to provide in an application-specific manner. This has no effect upon libgit2 directly, but is provided for interoperability between Git tools.</p>
      </li>
      <li class="param-li">
        <span class="param-name">rewriteNotesRef</span><span class="param-type">string</span>
        <br>
        <p class="param-description">Used by <code>finish()</code>, this is the name of the notes reference used to rewrite notes for rebased commits when finishing the rebase; if NULL, the contents of the configuration option <code>notes.rewriteRef</code> is examined, unless the configuration option <code>notes.rewrite.rebase</code> is set to false. If <code>notes.rewriteRef</code> is also NULL, notes will not be rewritten.</p>
      </li>
    </ul>
  </li>
</ul>

### Returns

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Rebase</span>
    <br>
    <p class="param-description">The initialized rebase handle to iterate and apply steps.</p>
  </li>
</ul>

### Errors

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">Throws if sparse checkout is enabled and <code>options.inMemory</code> is not <code>true</code>, because<br>rebasing in the working directory does not respect it. Call <code>sparseCheckoutDisable()</code> first.</p>
  </li>
</ul>

### Examples

```ts
import { openRepository } from 'es-git';

const repo = await openRepository('.');
const branchRef = repo.getReference('refs/heads/other');
const upstreamRef = repo.getReference('refs/heads/main');
const branch = repo.getAnnotatedCommitFromReference(branchRef);
const upstream = repo.getAnnotatedCommitFromReference(upstreamRef);

const sig = { name: 'Seokju Na', email: 'seokju.me@toss.im' };

const rebase = repo.rebase(branch, upstream);
for (const op of rebase) {
  rebase.commit({ committer: sig });
}
rebase.finish(sig);
```

## reflog {#reflog}

Lookup a reflog by its name.

```ts
reflog(name: string): Reflog;
```

### Parameters

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">name</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">string</span>
    <br>
    <p class="param-description">Name of the reference whose reflog to lookup (e.g., &quot;HEAD&quot;, &quot;refs/heads/main&quot;).</p>
  </li>
</ul>

### Returns

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Reflog</span>
    <br>
    <p class="param-description">Reflog instance for the given reference name.</p>
  </li>
</ul>

### Errors

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">Throws error if the reflog does not exist or cannot be opened.</p>
  </li>
</ul>

## reflogDelete {#reflogDelete}

Delete a reflog.

```ts
reflogDelete(name: string): void;
```

### Parameters

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">name</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">string</span>
    <br>
    <p class="param-description">Name of the reference whose reflog to delete.</p>
  </li>
</ul>

### Errors

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">Throws error if deletion fails.</p>
  </li>
</ul>

## reflogRename {#reflogRename}

Rename a reflog.

```ts
reflogRename(oldName: string, newName: string): void;
```

### Parameters

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">oldName</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">string</span>
    <br>
    <p class="param-description">Old name of the reference.</p>
  </li>
  <li class="param-li param-li-root">
    <span class="param-name">newName</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">string</span>
    <br>
    <p class="param-description">New name of the reference.</p>
  </li>
</ul>

### Errors

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">Throws error if renaming fails.</p>
  </li>
</ul>

## remoteNames {#remoteNames}

List all remotes for a given repository

```ts
remoteNames(): string[];
```

### Returns

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">string[]</span>
    <br>
    <p class="param-description">All remote names for this repository.</p>
  </li>
</ul>

### Examples

```ts
import { openRepository } from 'es-git';

const repo = await openRepository('/path/to/repo');
console.log(repo.remoteNames()); // ["origin"]
```

## revert {#revert}

Reverts the given commit, applying the inverse of its changes to the
HEAD commit and the working directory.

```ts
revert(
  commit: Commit,
  options?: RevertOptions | undefined | null,
): void;
```

### Parameters

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">commit</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">Commit</span>
    <br>
    <p class="param-description">The commit to revert.</p>
  </li>
  <li class="param-li param-li-root">
    <span class="param-name">options</span><span class="param-type">RevertOptions | null</span>
    <br>
    <p class="param-description">Options for the revert operation.</p>
    <ul class="param-ul">
      <li class="param-li">
        <span class="param-name">checkoutOptions</span><span class="param-type">CheckoutOptions</span>
        <br>
        <p class="param-description">Options for checkout behavior when updating working directory.</p>
        <ul class="param-ul">
          <li class="param-li">
            <span class="param-name">allowConflicts</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">In safe mode, apply safe file updates even when there are conflicts instead of canceling the checkout.  Defaults to false.</p>
          </li>
          <li class="param-li">
            <span class="param-name">ancestorLabel</span><span class="param-type">string</span>
            <br>
            <p class="param-description">The name of the common ancestor side of conflicts</p>
          </li>
          <li class="param-li">
            <span class="param-name">conflictStyleDiff3</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">Indicates whether to include common ancestor data in diff3 format files for conflicts.  Defaults to false.</p>
          </li>
          <li class="param-li">
            <span class="param-name">conflictStyleMerge</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">Indicate whether a normal merge file should be written for conflicts.  Defaults to false.</p>
          </li>
          <li class="param-li">
            <span class="param-name">dirPerm</span><span class="param-type">number</span>
            <br>
            <p class="param-description">Set the mode with which new directories are created.  Default is 0755</p>
          </li>
          <li class="param-li">
            <span class="param-name">disableFilters</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">Indicate whether to apply filters like CRLF conversion.</p>
          </li>
          <li class="param-li">
            <span class="param-name">disablePathspecMatch</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">Treat paths specified in <code>path</code> as exact file paths instead of as pathspecs.</p>
          </li>
          <li class="param-li">
            <span class="param-name">dryRun</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">Do not change any file in the working directory.  <code>merge()</code>, <code>cherrypick()</code> and <code>revert()</code> still change the repository with this option: conflicts in the paths of the checkout go into the index unless <code>updateIndex</code> is <code>false</code> or <code>skipUnmerged</code> is <code>true</code>, and <code>state()</code> changes until <code>cleanupState()</code>. Use <code>mergeCommits()</code>, <code>cherrypickCommit()</code> or <code>revertCommit()</code> to compute the result without a change to the working directory, the index or the state. They can still write objects.</p>
          </li>
          <li class="param-li">
            <span class="param-name">filePerm</span><span class="param-type">number</span>
            <br>
            <p class="param-description">Set the mode with which new files are created.  The default is 0644 or 0755 as dictated by the blob.</p>
          </li>
          <li class="param-li">
            <span class="param-name">force</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">Take any action necessary to get the working directory to match the target including potentially discarding modified files.</p>
          </li>
          <li class="param-li">
            <span class="param-name">ourLabel</span><span class="param-type">string</span>
            <br>
            <p class="param-description">The name of the common our side of conflicts</p>
          </li>
          <li class="param-li">
            <span class="param-name">overwriteIgnored</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">Indicate whether ignored files should be overwritten during the checkout.  Defaults to true.</p>
          </li>
          <li class="param-li">
            <span class="param-name">path</span><span class="param-type">string</span>
            <br>
            <p class="param-description">Add a path to be checked out.  The path is a <a href="https://git-scm.com/docs/gitglossary.html#Documentation/gitglossary.txt-aiddefpathspecapathspec">pathspec</a> pattern, unless <code>disablePathspecMatch</code> is set.  If no paths are specified, then all files are checked out. Otherwise only these specified paths are checked out.</p>
          </li>
          <li class="param-li">
            <span class="param-name">recreateMissing</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">In safe mode, create files that don&#39;t exist.  Defaults to false.</p>
          </li>
          <li class="param-li">
            <span class="param-name">refresh</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">Indicate whether the index and git attributes should be refreshed from disk before any operations.  Defaults to true,</p>
          </li>
          <li class="param-li">
            <span class="param-name">removeIgnored</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">Remove ignored files from the working dir.  Defaults to false.</p>
          </li>
          <li class="param-li">
            <span class="param-name">removeUntracked</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">Remove untracked files from the working dir.  Defaults to false.</p>
          </li>
          <li class="param-li">
            <span class="param-name">safe</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">Indicate that the checkout should be performed safely, allowing new files to be created but not overwriting existing files or changes.  This is the default.</p>
          </li>
          <li class="param-li">
            <span class="param-name">skipUnmerged</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">Skip files with unmerged index entries.  Defaults to false.</p>
          </li>
          <li class="param-li">
            <span class="param-name">targetDir</span><span class="param-type">string</span>
            <br>
            <p class="param-description">Set the directory to check out to</p>
          </li>
          <li class="param-li">
            <span class="param-name">theirLabel</span><span class="param-type">string</span>
            <br>
            <p class="param-description">The name of the common their side of conflicts</p>
          </li>
          <li class="param-li">
            <span class="param-name">updateIndex</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">Prevents checkout from writing the updated files&#39; information to the index.  Defaults to true.</p>
          </li>
          <li class="param-li">
            <span class="param-name">updateOnly</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">Only update the contents of files that already exist.  If set, files will not be created or deleted.  Defaults to false.</p>
          </li>
          <li class="param-li">
            <span class="param-name">useOurs</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">Indicate whether the checkout should proceed on conflicts by using the stage 2 version of the file (&quot;ours&quot;).  Defaults to false.</p>
          </li>
          <li class="param-li">
            <span class="param-name">useTheirs</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">Indicate whether the checkout should proceed on conflicts by using the stage 3 version of the file (&quot;theirs&quot;).  Defaults to false.</p>
          </li>
        </ul>
      </li>
      <li class="param-li">
        <span class="param-name">mainline</span><span class="param-type">number</span>
        <br>
        <p class="param-description">Parent number for merge commits (1-based).  The changes to undo are the ones the merge made relative to this parent. For a branch merged into main, <code>1</code> is main, so <code>1</code> undoes the changes of the branch.</p>
      </li>
      <li class="param-li">
        <span class="param-name">mergeOptions</span><span class="param-type">MergeOptions</span>
        <br>
        <p class="param-description">Options for merge conflict resolution.</p>
        <ul class="param-ul">
          <li class="param-li">
            <span class="param-name">diff3Style</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">Create diff3-style file</p>
          </li>
          <li class="param-li">
            <span class="param-name">failOnConflict</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">If a conflict occurs, exit immediately instead of attempting to continue resolving conflicts</p>
          </li>
          <li class="param-li">
            <span class="param-name">fileFavor</span><span class="param-type">FileFavor</span>
            <br>
            <p class="param-description">Specify a side to favor for resolving conflicts</p>
          </li>
          <li class="param-li">
            <span class="param-name">findRenames</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">Detect file renames</p>
          </li>
          <li class="param-li">
            <span class="param-name">ignoreWhitespace</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">Ignore all whitespace</p>
          </li>
          <li class="param-li">
            <span class="param-name">ignoreWhitespaceChange</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">Ignore changes in amount of whitespace</p>
          </li>
          <li class="param-li">
            <span class="param-name">ignoreWhitespaceEol</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">Ignore whitespace at end of line</p>
          </li>
          <li class="param-li">
            <span class="param-name">minimal</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">Take extra time to find minimal diff</p>
          </li>
          <li class="param-li">
            <span class="param-name">noRecursive</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">If the commits being merged have multiple merge bases, do not build a recursive merge base (by merging the multiple merge bases), instead simply use the first base.</p>
          </li>
          <li class="param-li">
            <span class="param-name">patience</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">Use the &quot;patience diff&quot; algorithm</p>
          </li>
          <li class="param-li">
            <span class="param-name">recursionLimit</span><span class="param-type">number</span>
            <br>
            <p class="param-description">Maximum number of times to merge common ancestors to build a virtual merge base when faced with criss-cross merges.  When this limit is reached, the next ancestor will simply be used instead of attempting to merge it.  The default is unlimited.</p>
          </li>
          <li class="param-li">
            <span class="param-name">renameThreshold</span><span class="param-type">number</span>
            <br>
            <p class="param-description">Similarity to consider a file renamed (default 50)</p>
          </li>
          <li class="param-li">
            <span class="param-name">simplifyAlnum</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">Condense non-alphanumeric regions for simplified diff file</p>
          </li>
          <li class="param-li">
            <span class="param-name">skipReuc</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">Do not write the REUC extension on the generated index.  This has no effect at the moment.</p>
          </li>
          <li class="param-li">
            <span class="param-name">standardStyle</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">Create standard conflicted merge files</p>
          </li>
          <li class="param-li">
            <span class="param-name">targetLimit</span><span class="param-type">number</span>
            <br>
            <p class="param-description">Maximum similarity sources to examine for renames (default 200). If the number of rename candidates (add / delete pairs) is greater than this value, inexact rename detection is aborted. This setting overrides the <code>merge.renameLimit</code> configuration value.</p>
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
    <p class="param-description">If the commit is a merge commit and no mainline is specified.</p>
  </li>
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">If there are conflicts during the revert operation.</p>
  </li>
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">If sparse checkout is enabled, because reverting does not respect it. Call<br><code>sparseCheckoutDisable()</code> first.</p>
  </li>
</ul>

### Examples

```ts
import { openRepository } from 'es-git';

const repo = await openRepository('./path/to/repo');
const last = repo.head().target()!;
const commit = repo.getCommit(last);

// Revert and update working tree
repo.revert(commit);
repo.cleanupState();

// Revert a merge commit: specify the mainline parent
// repo.revert(mergeCommit, { mainline: 1 });
// repo.cleanupState();
```

## revertCommit {#revertCommit}

Reverts the given commit against the given "our" commit, producing an
index that reflects the result of the revert.

The returned index must be written to disk for the changes to take effect.

```ts
revertCommit(
  revertCommit: Commit,
  ourCommit: Commit,
  options?: RevertCommitOptions | undefined | null,
): Index;
```

### Parameters

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">revertCommit</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">Commit</span>
    <br>
    <p class="param-description">The commit to revert.</p>
  </li>
  <li class="param-li param-li-root">
    <span class="param-name">ourCommit</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">Commit</span>
    <br>
    <p class="param-description">The commit to revert against (usually HEAD).</p>
  </li>
  <li class="param-li param-li-root">
    <span class="param-name">options</span><span class="param-type">RevertCommitOptions | null</span>
    <br>
    <p class="param-description">Options for the revert.</p>
    <ul class="param-ul">
      <li class="param-li">
        <span class="param-name">mainline</span><span class="param-type">number</span>
        <br>
        <p class="param-description">Parent number for merge commits (1-based).  The changes to undo are the ones the merge made relative to this parent. For a branch merged into main, <code>1</code> is main, so <code>1</code> undoes the changes of the branch.</p>
      </li>
      <li class="param-li">
        <span class="param-name">mergeOptions</span><span class="param-type">MergeOptions</span>
        <br>
        <p class="param-description">Options for merge conflict resolution.</p>
        <ul class="param-ul">
          <li class="param-li">
            <span class="param-name">diff3Style</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">Create diff3-style file</p>
          </li>
          <li class="param-li">
            <span class="param-name">failOnConflict</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">If a conflict occurs, exit immediately instead of attempting to continue resolving conflicts</p>
          </li>
          <li class="param-li">
            <span class="param-name">fileFavor</span><span class="param-type">FileFavor</span>
            <br>
            <p class="param-description">Specify a side to favor for resolving conflicts</p>
          </li>
          <li class="param-li">
            <span class="param-name">findRenames</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">Detect file renames</p>
          </li>
          <li class="param-li">
            <span class="param-name">ignoreWhitespace</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">Ignore all whitespace</p>
          </li>
          <li class="param-li">
            <span class="param-name">ignoreWhitespaceChange</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">Ignore changes in amount of whitespace</p>
          </li>
          <li class="param-li">
            <span class="param-name">ignoreWhitespaceEol</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">Ignore whitespace at end of line</p>
          </li>
          <li class="param-li">
            <span class="param-name">minimal</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">Take extra time to find minimal diff</p>
          </li>
          <li class="param-li">
            <span class="param-name">noRecursive</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">If the commits being merged have multiple merge bases, do not build a recursive merge base (by merging the multiple merge bases), instead simply use the first base.</p>
          </li>
          <li class="param-li">
            <span class="param-name">patience</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">Use the &quot;patience diff&quot; algorithm</p>
          </li>
          <li class="param-li">
            <span class="param-name">recursionLimit</span><span class="param-type">number</span>
            <br>
            <p class="param-description">Maximum number of times to merge common ancestors to build a virtual merge base when faced with criss-cross merges.  When this limit is reached, the next ancestor will simply be used instead of attempting to merge it.  The default is unlimited.</p>
          </li>
          <li class="param-li">
            <span class="param-name">renameThreshold</span><span class="param-type">number</span>
            <br>
            <p class="param-description">Similarity to consider a file renamed (default 50)</p>
          </li>
          <li class="param-li">
            <span class="param-name">simplifyAlnum</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">Condense non-alphanumeric regions for simplified diff file</p>
          </li>
          <li class="param-li">
            <span class="param-name">skipReuc</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">Do not write the REUC extension on the generated index.  This has no effect at the moment.</p>
          </li>
          <li class="param-li">
            <span class="param-name">standardStyle</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">Create standard conflicted merge files</p>
          </li>
          <li class="param-li">
            <span class="param-name">targetLimit</span><span class="param-type">number</span>
            <br>
            <p class="param-description">Maximum similarity sources to examine for renames (default 200). If the number of rename candidates (add / delete pairs) is greater than this value, inexact rename detection is aborted. This setting overrides the <code>merge.renameLimit</code> configuration value.</p>
          </li>
        </ul>
      </li>
    </ul>
  </li>
</ul>

### Returns

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Index</span>
    <br>
    <p class="param-description">The index result.</p>
  </li>
</ul>

### Errors

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">If the revert commit is a merge and <code>mainline</code> is not set.</p>
  </li>
</ul>

### Examples

```ts
import { openRepository } from 'es-git';

const repo = await openRepository('./path/to/repo');
const head = repo.head().target()!;
const our = repo.getCommit(head);
const target = repo.getCommit(head);

// Compute a revert index and apply to working tree
const idx = repo.revertCommit(target, our);
repo.checkoutIndex(idx);
```

## revparse {#revparse}

Execute a rev-parse operation against the `spec` listed.

The resulting revision specification is returned, or an error is
returned if one occurs.

```ts
revparse(spec: string): Revspec;
```

### Parameters

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">spec</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">string</span>
    <br>
    <p class="param-description">Revision string.</p>
  </li>
</ul>

### Returns

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Revspec</span>
    <br>
    <ul class="param-ul">
      <li class="param-li">
        <span class="param-name">from</span><span class="param-type">string</span>
        <br>
        <p class="param-description">Access the <code>from</code> range of this revspec.</p>
      </li>
      <li class="param-li">
        <span class="param-name">mode</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">number</span>
        <br>
        <p class="param-description">Returns the intent of the revspec.</p>
      </li>
      <li class="param-li">
        <span class="param-name">to</span><span class="param-type">string</span>
        <br>
        <p class="param-description">Access the <code>to</code> range of this revspec.</p>
      </li>
    </ul>
  </li>
</ul>

## revparseSingle {#revparseSingle}

Find a single object, as specified by a revision string.

```ts
revparseSingle(spec: string): string;
```

### Parameters

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">spec</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">string</span>
    <br>
    <p class="param-description">Revision string.</p>
  </li>
</ul>

### Returns

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">string</span>
    <br>
    <p class="param-description">OID of single object.</p>
  </li>
</ul>

### Errors

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">Throws error if the object does not exist.</p>
  </li>
</ul>

## revwalk {#revwalk}

Create a revwalk that can be used to traverse the commit graph.

```ts
revwalk(): Revwalk;
```

### Returns

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Revwalk</span>
    <br>
    <p class="param-description">Revwalk to traverse the commit graph in this repository.</p>
  </li>
</ul>

## setHead {#setHead}

Make the repository `HEAD` point to the specified reference.

If the provided reference points to a tree or a blob, the `HEAD` is
unaltered and an error is returned.

If the provided reference points to a branch, the `HEAD` will point to
that branch, staying attached, or become attached if it isn't yet. If
the branch doesn't exist yet, no error will be returned. The `HEAD` will
then be attached to an unborn branch.

Otherwise, the `HEAD` will be detached and will directly point to the
commit.

```ts
setHead(refname: string): void;
```

### Parameters

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">refname</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">string</span>
    <br>
    <p class="param-description">Specified reference to point into <code>HEAD</code>.</p>
  </li>
</ul>

## setHeadDetached {#setHeadDetached}

Make the repository HEAD directly point to the commit.

If the provided commitish cannot be found in the repository, the HEAD
is unaltered and an error is returned.

If the provided commitish cannot be peeled into a commit, the HEAD is
unaltered and an error is returned.

Otherwise, the HEAD will eventually be detached and will directly point
to the peeled commit.

```ts
setHeadDetached(commitish: Commit): void;
```

### Parameters

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">commit</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">Commit</span>
    <br>
    <p class="param-description">A Commit which the HEAD should point to.</p>
  </li>
</ul>

## setHeadDetachedFromAnnotated {#setHeadDetachedFromAnnotated}

Make the repository HEAD directly point to the commit.

If the provided commitish cannot be found in the repository, the HEAD
is unaltered and an error is returned.
If the provided commitish cannot be peeled into a commit, the HEAD is
unaltered and an error is returned.
Otherwise, the HEAD will eventually be detached and will directly point
to the peeled commit.

```ts
setHeadDetachedFromAnnotated(commitish: AnnotatedCommit): void;
```

### Parameters

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">commitish</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">AnnotatedCommit</span>
    <br>
    <p class="param-description">An Annotated Commit which the HEAD should point to.</p>
  </li>
</ul>

## sparseCheckoutAdd {#sparseCheckoutAdd}

Add directories to the current cone-mode sparse checkout.

This is the equivalent of `git sparse-checkout add <directories>`.

Experimental: this API may change in a minor release.

```ts
sparseCheckoutAdd(directories: string[]): SparseCheckoutResult;
```

### Parameters

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">directories</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">string[]</span>
    <br>
    <p class="param-description">Directories to add, relative to the repository root and separated by <code>/</code>.</p>
  </li>
</ul>

### Returns

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">SparseCheckoutResult</span>
    <br>
    <p class="param-description">Files that were left in the working directory because they have local<br>modifications.</p>
    <ul class="param-ul">
      <li class="param-li">
        <span class="param-name">keptPaths</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">string[]</span>
        <br>
        <p class="param-description">Tracked files outside the sparse checkout that were left in the working directory because they have local modifications. They are not marked skip-worktree. Commit or discard the changes, then call <code>sparseCheckoutReapply()</code> to remove them. Also has files that are in the way of a directory to check out. Move them away, then call <code>sparseCheckoutReapply()</code> to check out the directory.  A modified file that is inside the new sparse checkout is not listed. It stays as it is, and <code>statuses()</code> reports it.</p>
      </li>
    </ul>
  </li>
</ul>

### Errors

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">Throws if sparse checkout is not enabled.</p>
  </li>
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">Throws &quot;non-cone sparse checkout is not supported&quot; if the existing sparse checkout<br>is not in cone mode.</p>
  </li>
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">Throws for the same reasons as <code>sparseCheckoutSet()</code>.</p>
  </li>
</ul>

## sparseCheckoutDisable {#sparseCheckoutDisable}

Turn off sparse checkout and check out every file.

This is the equivalent of `git sparse-checkout disable`: it clears the skip-worktree bit on
every index entry, checks out the files that were excluded and sets `core.sparseCheckout`
to `false`. The pattern file is left in place.

Experimental: this API may change in a minor release.

```ts
sparseCheckoutDisable(): void;
```

### Errors

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">Throws if the repository is bare, the index has unresolved conflicts, or a file is in the way of a<br>directory to check out.</p>
  </li>
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">Throws if the repository has linked worktrees and <code>extensions.worktreeConfig</code> is<br>not enabled.</p>
  </li>
</ul>

## sparseCheckoutList {#sparseCheckoutList}

List the directories of the current cone-mode sparse checkout.

This is the equivalent of `git sparse-checkout list`. Ancestor directories, whose direct
files are checked out implicitly, are not listed.

Experimental: this API may change in a minor release.

```ts
sparseCheckoutList(): string[];
```

### Returns

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">string[]</span>
    <br>
    <p class="param-description">Directories checked out in full, sorted.</p>
  </li>
</ul>

### Errors

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">Throws if sparse checkout is not enabled.</p>
  </li>
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">Throws &quot;non-cone sparse checkout is not supported&quot; if the sparse checkout is not in<br>cone mode.</p>
  </li>
</ul>

## sparseCheckoutReapply {#sparseCheckoutReapply}

Update the working directory and the skip-worktree bits to match the current sparse
checkout patterns again.

This is the equivalent of `git sparse-checkout reapply`. Use it to remove files that were
kept because they had local modifications, once those changes are committed or discarded.

Experimental: this API may change in a minor release.

```ts
sparseCheckoutReapply(): SparseCheckoutResult;
```

### Returns

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">SparseCheckoutResult</span>
    <br>
    <p class="param-description">Files that were left in the working directory because they have local<br>modifications.</p>
    <ul class="param-ul">
      <li class="param-li">
        <span class="param-name">keptPaths</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">string[]</span>
        <br>
        <p class="param-description">Tracked files outside the sparse checkout that were left in the working directory because they have local modifications. They are not marked skip-worktree. Commit or discard the changes, then call <code>sparseCheckoutReapply()</code> to remove them. Also has files that are in the way of a directory to check out. Move them away, then call <code>sparseCheckoutReapply()</code> to check out the directory.  A modified file that is inside the new sparse checkout is not listed. It stays as it is, and <code>statuses()</code> reports it.</p>
      </li>
    </ul>
  </li>
</ul>

### Errors

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">Throws if sparse checkout is not enabled.</p>
  </li>
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">Throws &quot;non-cone sparse checkout is not supported&quot; if the sparse checkout is not in<br>cone mode.</p>
  </li>
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">Throws if the repository is bare, the index has unresolved conflicts, or a rebase is in progress.</p>
  </li>
</ul>

## sparseCheckoutSet {#sparseCheckoutSet}

Check out only the given directories, using a cone-mode sparse checkout.

This is the equivalent of `git sparse-checkout set --cone <directories>`, and writes the
same state: `core.sparseCheckout` and `core.sparseCheckoutCone` in the config,
`info/sparse-checkout` in the git directory, and the skip-worktree bit on every index entry
outside the cone. Files at the repository root, files directly inside each ancestor of a
given directory, and everything under the given directories stay checked out.

The config is written to `config.worktree` when `extensions.worktreeConfig` is enabled, and
to the repository config otherwise. This method never enables the extension itself.

Excluded files with local modifications stay in the working directory and are returned in
`keptPaths`, like git does.

Experimental: this API may change in a minor release.

```ts
sparseCheckoutSet(directories: string[]): SparseCheckoutResult;
```

### Parameters

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">directories</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">string[]</span>
    <br>
    <p class="param-description">Directories to check out, relative to the repository root and separated by <code>/</code>. Pass an empty array to check out only the files at the root.</p>
  </li>
</ul>

### Returns

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">SparseCheckoutResult</span>
    <br>
    <p class="param-description">Files that were left in the working directory because they have local<br>modifications.</p>
    <ul class="param-ul">
      <li class="param-li">
        <span class="param-name">keptPaths</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">string[]</span>
        <br>
        <p class="param-description">Tracked files outside the sparse checkout that were left in the working directory because they have local modifications. They are not marked skip-worktree. Commit or discard the changes, then call <code>sparseCheckoutReapply()</code> to remove them. Also has files that are in the way of a directory to check out. Move them away, then call <code>sparseCheckoutReapply()</code> to check out the directory.  A modified file that is inside the new sparse checkout is not listed. It stays as it is, and <code>statuses()</code> reports it.</p>
      </li>
    </ul>
  </li>
</ul>

### Errors

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">Throws if a directory is absolute, empty, contains a backslash, or contains <code>.</code> or<br><code>..</code> segments.</p>
  </li>
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">Throws if the repository is bare, the index has unresolved conflicts, or a rebase is in progress.</p>
  </li>
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">Throws if the repository has linked worktrees and <code>extensions.worktreeConfig</code> is<br>not enabled.</p>
  </li>
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">Throws if git wrote the index with <code>index.skipHash</code> and the index has unsaved changes, or another process<br>changed it. Call <code>write()</code> on the index, or <code>read(true)</code> to discard its unsaved changes, first.</p>
  </li>
</ul>

### Examples

```ts
import { openRepository } from 'es-git';

const repo = await openRepository('.');
const { keptPaths } = repo.sparseCheckoutSet(['packages/app', 'packages/shared']);
```

## stashApply {#stashApply}

Apply a single stashed state from the stash list.

This method applies the changes from a stash entry to your working directory.
Unlike `stashPop`, this does not remove the stash from the list after applying.
Conflicts may occur if the stashed changes conflict with the current working directory.

```ts
stashApply(index: number, options?: StashApplyOptions): void;
```

### Parameters

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">index</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">number</span>
    <br>
    <p class="param-description">The index of the stash to apply (0 is the most recent).</p>
  </li>
  <li class="param-li param-li-root">
    <span class="param-name">options</span><span class="param-type">StashApplyOptions | null</span>
    <br>
    <p class="param-description">Options for applying the stash.</p>
    <ul class="param-ul">
      <li class="param-li">
        <span class="param-name">reinstantiateIndex</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Whether to reinstall the index from the stash. If true, the index state recorded in the stash is also restored. Default: false</p>
      </li>
    </ul>
  </li>
</ul>

### Errors

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">If the stash index is invalid or if there are conflicts during application.</p>
  </li>
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">If sparse checkout is enabled, because applying a stash does not respect it.<br>Call <code>sparseCheckoutDisable()</code> first.</p>
  </li>
</ul>

### Examples

```ts
import { openRepository } from 'es-git';

const repo = await openRepository('./path/to/repo');

// Apply the most recent stash
repo.stashApply(0);

// Apply with options
repo.stashApply(0, { reinstantiateIndex: true });
```

## stashDrop {#stashDrop}

Remove a single stashed state from the stash list.

This permanently deletes a stash entry. The stash is removed from the list and
cannot be recovered. All subsequent stashes will be reindexed (e.g., stash@{2}
becomes stash@{1} after dropping stash@{1}).

```ts
stashDrop(index: number): void;
```

### Parameters

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">index</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">number</span>
    <br>
    <p class="param-description">The index of the stash to drop (0 is the most recent).</p>
  </li>
</ul>

### Errors

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">If the stash index is invalid.</p>
  </li>
</ul>

### Examples

```ts
import { openRepository } from 'es-git';

const repo = await openRepository('./path/to/repo');

// Drop the most recent stash
repo.stashDrop(0);

// Drop the third stash
repo.stashDrop(2);
```

## stashList {#stashList}

Get the list of stash states in the repository.

Returns a StashList object that provides access to all stashes in the repository.
The list is ordered with the most recent stash at index 0.

```ts
stashList(): StashList;
```

### Returns

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">StashList</span>
    <br>
    <p class="param-description">A container providing access to all stash entries in the repository.</p>
  </li>
</ul>

### Examples

```ts
import { openRepository } from 'es-git';

const repo = await openRepository('./path/to/repo');
const stashList = repo.stashList();

if (!stashList.isEmpty()) {
  console.log(`Found ${stashList.len()} stashes`);
  for (const stash of stashList.iter()) {
    console.log(`${stash.index()}: ${stash.message()}`);
  }
}
```

## stashPop {#stashPop}

Apply a single stashed state from the stash list and remove it from the list if successful.

This method combines `stashApply` and `stashDrop` into a single operation. It applies
the stash to your working directory and, if successful, removes it from the stash list.
If the application fails (e.g., due to conflicts), the stash remains in the list.

```ts
stashPop(index: number, options?: StashApplyOptions): void;
```

### Parameters

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">index</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">number</span>
    <br>
    <p class="param-description">The index of the stash to pop (0 is the most recent).</p>
  </li>
  <li class="param-li param-li-root">
    <span class="param-name">options</span><span class="param-type">StashApplyOptions | null</span>
    <br>
    <p class="param-description">Options for applying the stash.</p>
    <ul class="param-ul">
      <li class="param-li">
        <span class="param-name">reinstantiateIndex</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Whether to reinstall the index from the stash. If true, the index state recorded in the stash is also restored. Default: false</p>
      </li>
    </ul>
  </li>
</ul>

### Errors

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">If the stash index is invalid or if there are conflicts during application.</p>
  </li>
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">If sparse checkout is enabled, because applying a stash does not respect it.<br>Call <code>sparseCheckoutDisable()</code> first.</p>
  </li>
</ul>

### Examples

```ts
import { openRepository } from 'es-git';

const repo = await openRepository('./path/to/repo');

// Pop the most recent stash
repo.stashPop(0);

// Pop with options
repo.stashPop(0, { reinstantiateIndex: true });
```

## stashSave {#stashSave}

Save the local modifications to a new stash.

This method saves your current working directory and index state to a new stash entry,
allowing you to temporarily store changes and work on something else. The working directory
is reverted to match the HEAD commit after stashing.

```ts
stashSave(options?: StashSaveOptions): string;
```

### Parameters

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">options</span><span class="param-type">StashSaveOptions | null</span>
    <br>
    <p class="param-description">Options for saving the stash.</p>
    <ul class="param-ul">
      <li class="param-li">
        <span class="param-name">includeIgnored</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Whether to stash ignored files. Default: false</p>
      </li>
      <li class="param-li">
        <span class="param-name">includeUntracked</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Whether to stash untracked files. Default: false</p>
      </li>
      <li class="param-li">
        <span class="param-name">keepIndex</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Whether to retain the index after stashing. If true, staged changes remain in the index after stashing. Default: false</p>
      </li>
      <li class="param-li">
        <span class="param-name">message</span><span class="param-type">string</span>
        <br>
        <p class="param-description">Description along with the stashed state. If not provided, a default message will be generated.</p>
      </li>
      <li class="param-li">
        <span class="param-name">stasher</span><span class="param-type">SignaturePayload</span>
        <br>
        <p class="param-description">The identity of the person performing the stashing. If not provided, uses the repository&#39;s default signature.</p>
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
  </li>
</ul>

### Returns

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">string</span>
    <br>
    <p class="param-description">The object ID of the commit containing the stashed state.</p>
  </li>
</ul>

### Errors

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">If there are no local changes to stash or if the stash operation fails.</p>
  </li>
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">If sparse checkout is enabled, because stashing does not respect it. Call<br><code>sparseCheckoutDisable()</code> first.</p>
  </li>
</ul>

### Examples

```ts
import { openRepository } from 'es-git';

const repo = await openRepository('./path/to/repo');

// Simple stash
const stashId = repo.stashSave({
  stasher: { name: 'Seokju Na', email: 'seokju.me@toss.im' },
  message: 'WIP: implementing new feature'
});

// Stash including untracked files
repo.stashSave({
  stasher: { name: 'Seokju Na', email: 'seokju.me@toss.im' },
  includeUntracked: true
});
```

## state {#state}

Returns the current state of this repository.

```ts
state(): RepositoryState;
```

### Returns

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">RepositoryState</span>
    <br>
    <p class="param-description">The current state of this repository.</p>
    <p class="param-description">Available states are <code>Clean</code>, <code>Merge</code>, <code>Revert</code>, <code>RevertSequence</code>, <code>CherryPick</code>,<br><code>CherryPickSequence</code>, <code>Bisect</code>, <code>Rebase</code>, <code>RebaseInteractive</code>, <code>RebaseMerge</code>,<br><code>ApplyMailbox</code>, <code>ApplyMailboxOrRebase</code>.</p>
  </li>
</ul>

### Examples

```ts
import { openRepository } from 'es-git';

const repo = await openRepository('./repo');
console.log(repo.state()); // e.g., 'Clean'
// After a revert/merge/cherry-pick, state can be 'Revert'/'Merge' etc.
// Use repo.cleanupState() to return to 'Clean' when done handling.
```

## statuses {#statuses}

Gather file status information and populate the returned structure.

Note that if a pathspec is given in the options to filter the
status, then the results from rename detection (if you enable it) may
not be accurate. To do rename detection properly, this must be called
with no pathspec so that all files can be considered.

A file with the skip-worktree bit set that is missing from the working
directory, such as a file outside a sparse checkout, is not reported as
deleted, matching git.

```ts
statuses(options?: StatusOptions | null): Statuses;
```

### Parameters

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">options</span><span class="param-type">StatusOptions | null</span>
    <br>
    <p class="param-description">Which files to report and how. Without options, reports the index and working directory, including untracked and ignored files, without rename detection.</p>
    <ul class="param-ul">
      <li class="param-li">
        <span class="param-name">disablePathspecMatch</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Treat <code>pathspecs</code> as literal paths instead of patterns. Default: <code>false</code>.</p>
      </li>
      <li class="param-li">
        <span class="param-name">excludeSubmodules</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Skip submodules unless their type changed. Default: <code>false</code>.</p>
      </li>
      <li class="param-li">
        <span class="param-name">includeIgnored</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Report ignored files. Only applies when the working directory is shown. Default: <code>true</code>.</p>
      </li>
      <li class="param-li">
        <span class="param-name">includeUnmodified</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Report unmodified files too. Default: <code>false</code>.</p>
      </li>
      <li class="param-li">
        <span class="param-name">includeUnreadable</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Report files whose information (<code>stat</code>) cannot be read, as <code>wtUnreadable</code>, instead of skipping them. This does not cover files that only lack read permission: if the content of one has to be compared, the call throws. Cannot be combined with <code>includeUnreadableAsUntracked</code>. Default: <code>false</code>.</p>
      </li>
      <li class="param-li">
        <span class="param-name">includeUnreadableAsUntracked</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Report files whose information (<code>stat</code>) cannot be read as untracked (<code>wtNew</code>) instead of skipping them. Cannot be combined with <code>includeUnreadable</code>. Default: <code>false</code>.</p>
      </li>
      <li class="param-li">
        <span class="param-name">includeUntracked</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Report untracked files. Only applies when the working directory is shown. Default: <code>true</code>.</p>
      </li>
      <li class="param-li">
        <span class="param-name">noRefresh</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Do not reload the index from disk when it changed outside this process. Cannot be combined with <code>updateIndex</code>. Default: <code>false</code>.</p>
      </li>
      <li class="param-li">
        <span class="param-name">pathspecs</span><span class="param-type">string[]</span>
        <br>
        <p class="param-description">Only report paths matching one of these fnmatch-style patterns, or with <code>disablePathspecMatch</code>, equal to one of these paths. Default: every path.</p>
      </li>
      <li class="param-li">
        <span class="param-name">recurseIgnoredDirs</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Report each file inside an ignored directory instead of the directory alone, like <code>git ls-files -o -i --exclude-standard</code>. Default: <code>false</code>.</p>
      </li>
      <li class="param-li">
        <span class="param-name">recurseUntrackedDirs</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Report each file inside an untracked directory instead of the directory alone (with a trailing slash). Default: <code>true</code>.</p>
      </li>
      <li class="param-li">
        <span class="param-name">renamesFromRewrites</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Let rename detection also consider files rewritten in place. Default: <code>false</code>.</p>
      </li>
      <li class="param-li">
        <span class="param-name">renamesHeadToIndex</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Detect renames between HEAD and the index, reported as <code>indexRenamed</code>. Default: <code>false</code>.</p>
      </li>
      <li class="param-li">
        <span class="param-name">renamesIndexToWorkdir</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Detect renames between the index and the working directory, reported as <code>wtRenamed</code>. Default: <code>false</code>.</p>
      </li>
      <li class="param-li">
        <span class="param-name">renameThreshold</span><span class="param-type">number</span>
        <br>
        <p class="param-description">Similarity, from 0 to 100, at which a pair of files counts as a rename when rename detection is on. <code>0</code> uses the default. Default: <code>50</code>.</p>
      </li>
      <li class="param-li">
        <span class="param-name">show</span><span class="param-type">StatusShow</span>
        <br>
        <p class="param-description">Which comparisons to report: <code>Index</code> (HEAD to index only), <code>Workdir</code> (index to working directory only) or <code>IndexAndWorkdir</code>. Default: <code>IndexAndWorkdir</code>.</p>
        <p class="param-description">- <code>Index</code> : Only gives status based on HEAD to index comparison, not looking at<br>working directory changes.<br>- <code>Workdir</code> : Only gives status based on index to working directory comparison, not<br>comparing the index to the HEAD.<br>- <code>IndexAndWorkdir</code> : The default, this roughly matches <code>git status --porcelain</code> regarding<br>which files are included and in what order.</p>
      </li>
      <li class="param-li">
        <span class="param-name">sortCaseInsensitively</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Sort paths case-insensitively regardless of the file system. Cannot be combined with <code>sortCaseSensitively</code>. Default: <code>false</code>, which sorts as the file system does.</p>
      </li>
      <li class="param-li">
        <span class="param-name">sortCaseSensitively</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Sort paths case-sensitively regardless of the file system. Cannot be combined with <code>sortCaseInsensitively</code>. Default: <code>false</code>, which sorts as the file system does.</p>
      </li>
      <li class="param-li">
        <span class="param-name">updateIndex</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Write refreshed stat information for unchanged files back to the index file, which speeds up later calls. Cannot be combined with <code>noRefresh</code>. Has no effect while a file outside a sparse checkout is in the working directory. Default: <code>false</code>.</p>
      </li>
    </ul>
  </li>
</ul>

### Returns

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Statuses</span>
    <br>
    <p class="param-description">A container for a list of status information about a repository.</p>
  </li>
</ul>

### Errors

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">If two options that cannot be combined are both <code>true</code>, or <code>renameThreshold</code> is above 100.</p>
  </li>
</ul>

### Examples

```ts
import { openRepository } from 'es-git';

const repo = await openRepository('.');
const statuses = repo.statuses({ includeIgnored: false, renamesHeadToIndex: true });
for (const entry of statuses.iter()) {
  console.log(entry.path(), entry.status());
}
```

## statusShouldIgnore {#statusShouldIgnore}

Test if the ignore rules apply to a given file.

This function checks the ignore rules to see if they would apply to the
given file. This indicates if the file would be ignored regardless of
whether the file is already in the index or committed to the repository.

One way to think of this is if you were to do "git add ." on the
directory containing the file, would it be added or not?

```ts
statusShouldIgnore(path: string): boolean;
```

### Parameters

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">path</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">string</span>
    <br>
    <p class="param-description">A given file path.</p>
  </li>
</ul>

### Returns

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">boolean</span>
    <br>
    <p class="param-description">Returns <code>true</code> if the ignore rules apply to a given file.</p>
  </li>
</ul>

## submodule {#submodule}

Set up a new git submodule for checkout.

This does "git submodule add" up to the fetch and checkout of the
submodule contents. It preps a new submodule, creates an entry in
`.gitmodules` and creates an empty initialized repository either at the
given path in the working directory or in `.git/modules` with a gitlink
from the working directory to the new repo.

To fully emulate "git submodule add" call this function, then `open()`
the submodule repo and perform the clone step as needed. Lastly, call
`addFinalize()` to wrap up adding the new submodule and `.gitmodules`
to the index to be ready to commit.

```ts
submodule(
  url: string,
  path: string,
  useGitlink?: boolean | null | undefined,
): Submodule;
```

### Parameters

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">url</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">string</span>
    <br>
    <p class="param-description">URL for the submodule&#39;s remote.</p>
  </li>
  <li class="param-li param-li-root">
    <span class="param-name">path</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">string</span>
    <br>
    <p class="param-description">Path at which the submodule should be created.</p>
  </li>
  <li class="param-li param-li-root">
    <span class="param-name">useGitlink</span><span class="param-type">boolean | null</span>
    <br>
    <p class="param-description">Should workdir contain a gitlink to the repo in <code>.git/modules</code> vs. repo directly in workdir.</p>
  </li>
</ul>

### Returns

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Submodule</span>
    <br>
    <p class="param-description">The submodule.</p>
  </li>
</ul>

## submodules {#submodules}

Load all submodules for this repository and return them.

```ts
submodules(): Submodule[];
```

### Returns

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Submodule[]</span>
    <br>
    <p class="param-description">for this repository.</p>
  </li>
</ul>

## submoduleSetBranch {#submoduleSetBranch}

Set the branch for the submodule in the configuration

After calling this, you may wish to call `Submodule#sync()` to write
the changes to the checked out submodule repository.

```ts
submoduleSetBranch(name: string, branchName: string): void;
```

### Parameters

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">name</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">string</span>
    <br>
    <p class="param-description">The name of the submodule to configure.</p>
  </li>
  <li class="param-li param-li-root">
    <span class="param-name">branchName</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">string</span>
    <br>
    <p class="param-description">Branch that should be used for the submodule</p>
  </li>
</ul>

## submoduleSetIgnore {#submoduleSetIgnore}

Set the ignore rule for the submodule in the configuration

This does not affect any currently-loaded instances.

```ts
submoduleSetIgnore(name: string, ignore: SubmoduleIgnore): void;
```

### Parameters

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">name</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">string</span>
    <br>
    <p class="param-description">The name of the submodule.</p>
  </li>
  <li class="param-li param-li-root">
    <span class="param-name">ignore</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">SubmoduleIgnore</span>
    <br>
    <p class="param-description">The new value for the ignore rule.</p>
    <p class="param-description">Submodule ignore values<br><br>These values represent settings for the <code>submodule.$name.ignore</code><br>configuration value which says how deeply to look at the working<br>directory when getting the submodule status.</p>
  </li>
</ul>

## submoduleSetUpdate {#submoduleSetUpdate}

Set the update rule for the submodule in the configuration

This setting won't affect any existing instances.

```ts
submoduleSetUpdate(name: string, update: SubmoduleUpdate): void;
```

### Parameters

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">name</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">string</span>
    <br>
    <p class="param-description">The name of the submodule.</p>
  </li>
  <li class="param-li param-li-root">
    <span class="param-name">update</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">SubmoduleUpdate</span>
    <br>
    <p class="param-description">The new value to use.</p>
    <p class="param-description">Submodule update values<br><br>These values represent settings for the <code>submodule.$name.update</code><br>configuration value which says how to handle <code>git submodule update</code><br>for this submodule. The value is usually set in the &quot;.gitmodules&quot;<br>file and copied to &quot;.git/config&quot; when the submodule is initialized.</p>
  </li>
</ul>

## submoduleSetUrl {#submoduleSetUrl}

Set the URL for the submodule in the configuration

After calling this, you may wish to call `Submodule#sync()` to write
the changes to the checked out submodule repository.

```ts
submoduleSetUrl(name: string, url: string): void;
```

### Parameters

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">name</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">string</span>
    <br>
    <p class="param-description">The name of the submodule to configure.</p>
  </li>
  <li class="param-li param-li-root">
    <span class="param-name">url</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">string</span>
    <br>
    <p class="param-description">URL that should be used for the submodule.</p>
  </li>
</ul>

## submoduleStatus {#submoduleStatus}

Get the status for a submodule.

This looks at a submodule and tries to determine the status.  It
will return a combination of the `SubmoduleStatus` values.

```ts
submoduleStatus(name: string, ignore: SubmoduleIgnore): number;
```

### Parameters

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">name</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">string</span>
    <br>
    <p class="param-description">The name of the submodule.</p>
  </li>
  <li class="param-li param-li-root">
    <span class="param-name">ignore</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">SubmoduleIgnore</span>
    <br>
    <p class="param-description">The ignore rules to follow.</p>
    <p class="param-description">Submodule ignore values<br><br>These values represent settings for the <code>submodule.$name.ignore</code><br>configuration value which says how deeply to look at the working<br>directory when getting the submodule status.</p>
  </li>
</ul>

### Returns

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">number</span>
    <br>
    <p class="param-description">The combination of the <code>SubmoduleStatus</code> values.</p>
  </li>
</ul>

### Examples

```ts
import { openRepository, submoduleStatusContains, SubmoduleStatus } from 'es-git';

const repo = await openRepository('...');
const status = repo.submoduleStatus('mysubmodule', 'None');

console.log(
  submoduleStatusContains(status, SubmoduleStatus.InHead | SubmoduleStatus.InIndex)
); // true
```

## tagForeach {#tagForeach}

Iterate over all tags calling `callback` on each.
The callback is provided the tag id and name.

Like `tagNames()`, this leaves out tags whose name is not valid utf8 and tags that do not
resolve to an object id, such as a symbolic reference to a missing tag.

```ts
tagForeach(callback: (oid: string, name: string) => boolean | 'stop' | null | void): void;
```

### Parameters

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">callback</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">(oid: string, name: string) =&gt; boolean | void | &#39;stop&#39; | null</span>
    <br>
    <p class="param-description">Return nothing, <code>null</code> or <code>true</code> to continue, and <code>&#39;stop&#39;</code> or <code>false</code> to stop the iteration. Any other value throws a <code>TypeError</code>.</p>
  </li>
</ul>

### Examples

```ts
import { openRepository } from 'es-git';

const repo = await openRepository('.');
const tags = [];
repo.tagForeach((sha, name) => {
  tags.push([name, sha]);
});

console.log(tags);
// [['aa0040546ed22b8bb33f3bd621e8d10ed849b02c', 'refs/tags/v0'],
//  ['674e3327707fcf32a348ecfc0cb6b93e57398b8c', 'refs/tags/v1'],
//  ['567aa5c6b219312dc7758ab88ebb7a1e5d36d26b', 'refs/tags/v2']]
```

## tagNames {#tagNames}

Get a list with all the tags in the repository.

Tags whose name is not valid utf8 are left out, and so are tags that do not resolve to an
object id, such as a symbolic reference to a missing tag.

```ts
tagNames(pattern?: string | null | undefined): string[];
```

### Parameters

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">pattern</span><span class="param-type">string | null</span>
    <br>
    <p class="param-description">An optional fnmatch pattern can also be specified.</p>
  </li>
</ul>

## workdir {#workdir}

Get the path of the working directory for this repository.

```ts
workdir(): string | null;
```

### Returns

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">string | null</span>
    <br>
    <p class="param-description">The path of the working directory for this repository.<br>If this repository is bare, then <code>null</code> is returned.<br>```</p>
  </li>
</ul>

## worktree {#worktree}

Add a new worktree to the repository.

```ts
worktree(name: string, path: string, options?: WorktreeAddOptions | null | undefined): Worktree;
```

### Parameters

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">name</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">string</span>
    <br>
    <p class="param-description">Name of the worktree to add.</p>
  </li>
  <li class="param-li param-li-root">
    <span class="param-name">path</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">string</span>
    <br>
    <p class="param-description">Path where the worktree should be created.</p>
  </li>
  <li class="param-li param-li-root">
    <span class="param-name">options</span><span class="param-type">WorktreeAddOptions | null</span>
    <br>
    <p class="param-description">Options for adding the worktree.</p>
    <ul class="param-ul">
      <li class="param-li">
        <span class="param-name">checkoutExisting</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">If enabled, this will checkout the existing branch matching the worktree name.  Defaults to <code>false</code>.</p>
      </li>
      <li class="param-li">
        <span class="param-name">lock</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">If enabled, this will cause the newly added worktree to be locked.  Defaults to <code>false</code>.</p>
      </li>
      <li class="param-li">
        <span class="param-name">refName</span><span class="param-type">string</span>
        <br>
        <p class="param-description">reference name to use for the new worktree HEAD  Defaults to <code>null</code>.</p>
      </li>
    </ul>
  </li>
</ul>

### Returns

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Worktree</span>
    <br>
    <p class="param-description">New worktree instance.</p>
  </li>
</ul>

### Errors

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">Throws error if adding the worktree fails (e.g., path already exists, invalid reference name, or filesystem errors).</p>
  </li>
</ul>

## worktreeNames {#worktreeNames}

List the names of all worktrees in the repository.

```ts
worktreeNames(): string[];
```

### Returns

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">string[]</span>
    <br>
    <p class="param-description">Array of worktree names.</p>
  </li>
</ul>

### Errors

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">Throws error if listing worktrees fails (e.g., filesystem errors or repository corruption).</p>
  </li>
</ul>
