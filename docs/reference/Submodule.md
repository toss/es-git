# Submodule

## submoduleStatusContains {#submoduleStatusContains}

Check submodule status contains given value.

```ts
function submoduleStatusContains(source: number, target: number): boolean;
```

### Parameters

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">source</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">number</span>
    <br>
    <p class="param-description">Source status.</p>
  </li>
  <li class="param-li param-li-root">
    <span class="param-name">target</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">number</span>
    <br>
    <p class="param-description">Target status.</p>
  </li>
</ul>

### Returns

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">boolean</span>
    <br>
    <p class="param-description">Returns <code>true</code> is source status contains target status.</p>
  </li>
</ul>

## addFinalize {#addFinalize}

Resolve the setup of a new git submodule.

This should be called on a submodule once you have called add setup and
done the clone of the submodule. This adds the `.gitmodules` file and the
newly cloned submodule to the index to be ready to be committed (but
doesn't actually do the commit).

```ts
addFinalize(): void;
```

## addToIndex {#addToIndex}

Add current submodule HEAD commit to index of superproject.

```ts
addToIndex(writeIndex?: boolean | null | undefined): void;
```

### Parameters

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">writeIndex</span><span class="param-type">boolean | null</span>
    <br>
    <p class="param-description">If is true, then the index file will be immediately written. Otherwise, you must explicitly call <code>write()</code> on an <code>Index</code> later on.</p>
  </li>
</ul>

## clone {#clone}

Perform the clone step for a newly created submodule.

This performs the necessary `git clone` to setup a newly-created submodule.

```ts
clone(
  options?: SubmoduleUpdateOptions | null | undefined,
  signal?: AbortSignal | null | undefined,
): Promise<Repository>;
```

### Parameters

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">options</span><span class="param-type">SubmoduleUpdateOptions | null</span>
    <br>
    <p class="param-description">The options to use.</p>
    <ul class="param-ul">
      <li class="param-li">
        <span class="param-name">allowFetch</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Allow fetching from the submodule&#39;s default remote if the target commit isn&#39;t found. Default: <code>true</code>.</p>
      </li>
      <li class="param-li">
        <span class="param-name">checkout</span><span class="param-type">CheckoutOptions</span>
        <br>
        <p class="param-description">These options are passed to the checkout step.</p>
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
        <span class="param-name">fetch</span><span class="param-type">FetchOptions</span>
        <br>
        <p class="param-description">Options which control the fetch, including callbacks.</p>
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
        <span class="param-name">init</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Initialize the submodule first if it has not been initialized yet, as <code>init()</code> does. <code>clone()</code> ignores it. Default: <code>false</code>.</p>
      </li>
    </ul>
  </li>
  <li class="param-li param-li-root">
    <span class="param-name">signal</span><span class="param-type">AbortSignal | null</span>
    <br>
    <p class="param-description">Optional AbortSignal to cancel the operation.</p>
  </li>
</ul>

### Returns

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Promise&lt;Repository&gt;</span>
    <br>
    <p class="param-description">The newly created repository object.</p>
  </li>
</ul>

### Errors

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">Throws an <code>InvalidArg</code> error if <code>options.fetch.credential</code> is missing a field required by its <code>type</code><br>(<code>privateKeyPath</code> for <code>SSHKeyFromPath</code>, <code>privateKey</code> for <code>SSHKey</code>, <code>password</code> for <code>Plain</code>,<br><code>username</code> for <code>Username</code>),<br>even if the remote does not require authentication. Throws an error if the clone fails.<br>The first checkout of a submodule also throws an error, and changes no file, if its directory has a file that<br>differs from the one to check out. <code>options.checkout.force</code> overwrites such files.</p>
  </li>
</ul>

## headId {#headId}

Get the OID for the submodule in the current `HEAD` tree.

```ts
headId(): string | null;
```

### Returns

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">string | null</span>
    <br>
    <p class="param-description">The OID for the submodule in the current <code>HEAD</code> tree.</p>
  </li>
</ul>

## ignoreRule {#ignoreRule}

Get the ignore rule that will be used for the submodule.

```ts
ignoreRule(): SubmoduleIgnore;
```

### Returns

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">SubmoduleIgnore</span>
    <br>
    <p class="param-description">The ignore rule that will be used for the submodule.</p>
    <p class="param-description">Submodule ignore values<br><br>These values represent settings for the <code>submodule.$name.ignore</code><br>configuration value which says how deeply to look at the working<br>directory when getting the submodule status.</p>
  </li>
</ul>

## indexId {#indexId}

Get the OID for the submodule in the index.

```ts
indexId(): string | null;
```

### Returns

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">string | null</span>
    <br>
    <p class="param-description">The OID for the submodule in the index.</p>
  </li>
</ul>

## init {#init}

Copy submodule info into ".git/config" file.

Just like "git submodule init", this copies information about the
submodule into ".git/config". You can use the accessor functions above
to alter the in-memory git_submodule object and control what is written
to the config, overriding what is in .gitmodules.

By default, existing entries will not be overwritten, but the `overwrite`
option forces them to be updated.

```ts
init(
  options?: SubmoduleInitOptions | null | undefined,
  signal?: AbortSignal | null | undefined,
): Promise<void>;
```

### Parameters

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">options</span><span class="param-type">SubmoduleInitOptions | null</span>
    <br>
    <p class="param-description">Options for the initialization.</p>
    <ul class="param-ul">
      <li class="param-li">
        <span class="param-name">overwrite</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Overwrite entries that <code>.git/config</code> already has, and remove an update rule that <code>.gitmodules</code> does not have. Default: <code>false</code>.</p>
      </li>
    </ul>
  </li>
  <li class="param-li param-li-root">
    <span class="param-name">signal</span><span class="param-type">AbortSignal | null</span>
    <br>
    <p class="param-description">Optional AbortSignal to cancel the operation.</p>
  </li>
</ul>

## name {#name}

Get the name for the submodule.

```ts
name(): string;
```

## open {#open}

Open the repository for a submodule.

This will only work if the submodule is checked out into the working
directory.

```ts
open(options?: null | undefined, signal?: AbortSignal | null | undefined): Promise<Repository>;
```

### Parameters

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">options</span><span class="param-type">null</span>
    <br>
    <p class="param-description">Reserved for options. There are none yet, so pass <code>null</code> before a signal.</p>
  </li>
  <li class="param-li param-li-root">
    <span class="param-name">signal</span><span class="param-type">AbortSignal | null</span>
    <br>
    <p class="param-description">Optional AbortSignal to cancel the operation.</p>
  </li>
</ul>

### Returns

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Promise&lt;Repository&gt;</span>
    <br>
    <p class="param-description">The repository.</p>
  </li>
</ul>

## path {#path}

Get the path for the submodule.

```ts
path(): string;
```

### Returns

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">string</span>
    <br>
    <p class="param-description">The path for the submodule.</p>
  </li>
</ul>

## reload {#reload}

Reread submodule info from config, index, and `HEAD`.

Call this to reread cached submodule information for this submodule if
you have reason to believe that it has changed.

```ts
reload(
  options?: SubmoduleReloadOptions | null | undefined,
  signal?: AbortSignal | null | undefined,
): Promise<void>;
```

### Parameters

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">options</span><span class="param-type">SubmoduleReloadOptions | null</span>
    <br>
    <p class="param-description">Options for the reload.</p>
    <ul class="param-ul">
      <li class="param-li">
        <span class="param-name">force</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Reload the data even if it doesn&#39;t seem out of date. Default: <code>false</code>.</p>
      </li>
    </ul>
  </li>
  <li class="param-li param-li-root">
    <span class="param-name">signal</span><span class="param-type">AbortSignal | null</span>
    <br>
    <p class="param-description">Optional AbortSignal to cancel the operation.</p>
  </li>
</ul>

## repoInit {#repoInit}

Set up the subrepository for a submodule in preparation for clone.

This function can be called to init and set up a submodule repository
from a submodule in preparation to clone it from its remote.

```ts
repoInit(
  options?: SubmoduleRepoInitOptions | null | undefined,
  signal?: AbortSignal | null | undefined,
): Promise<Repository>;
```

### Parameters

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">options</span><span class="param-type">SubmoduleRepoInitOptions | null</span>
    <br>
    <p class="param-description">Options for the repository.</p>
    <ul class="param-ul">
      <li class="param-li">
        <span class="param-name">useGitlink</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Whether the working directory contains a gitlink to a repository in <code>.git/modules</code>, instead of the repository itself. Default: <code>false</code>.</p>
      </li>
    </ul>
  </li>
  <li class="param-li param-li-root">
    <span class="param-name">signal</span><span class="param-type">AbortSignal | null</span>
    <br>
    <p class="param-description">Optional AbortSignal to cancel the operation.</p>
  </li>
</ul>

### Returns

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Promise&lt;Repository&gt;</span>
    <br>
    <p class="param-description">The repository.</p>
  </li>
</ul>

## sync {#sync}

Copy submodule remote info into submodule repo.

This copies the information about the submodules URL into the checked
out submodule config, acting like "git submodule sync". This is useful
if you have altered the URL for the submodule (or it has been altered
by a fetch of upstream changes) and you need to update your local repo.

```ts
sync(options?: null | undefined, signal?: AbortSignal | null | undefined): Promise<void>;
```

### Parameters

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">options</span><span class="param-type">null</span>
    <br>
    <p class="param-description">Reserved for options. There are none yet, so pass <code>null</code> before a signal.</p>
  </li>
  <li class="param-li param-li-root">
    <span class="param-name">signal</span><span class="param-type">AbortSignal | null</span>
    <br>
    <p class="param-description">Optional AbortSignal to cancel the operation.</p>
  </li>
</ul>

## update {#update}

Update submodule.

This will clone a missing submodule and check out the subrepository to
the commit specified in the index of the containing repository. If
the submodule repository doesn't contain the target commit, then the
submodule is fetched using the fetch options supplied in options.

Like `git submodule update --checkout`, this always checks out the commit,
whatever `updateStrategy()` returns. It also updates a submodule whose
strategy is `None`.

With `options.checkout.dryRun`, it still creates the repository of a submodule that has none, and moves the HEAD of
the submodule. Only the submodule's files stay as they are.

```ts
update(
  options?: SubmoduleUpdateOptions | null | undefined,
  signal?: AbortSignal | null | undefined,
): Promise<void>;
```

### Parameters

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">options</span><span class="param-type">SubmoduleUpdateOptions | null</span>
    <br>
    <p class="param-description">Configuration options for the update.</p>
    <ul class="param-ul">
      <li class="param-li">
        <span class="param-name">allowFetch</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Allow fetching from the submodule&#39;s default remote if the target commit isn&#39;t found. Default: <code>true</code>.</p>
      </li>
      <li class="param-li">
        <span class="param-name">checkout</span><span class="param-type">CheckoutOptions</span>
        <br>
        <p class="param-description">These options are passed to the checkout step.</p>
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
        <span class="param-name">fetch</span><span class="param-type">FetchOptions</span>
        <br>
        <p class="param-description">Options which control the fetch, including callbacks.</p>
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
        <span class="param-name">init</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Initialize the submodule first if it has not been initialized yet, as <code>init()</code> does. <code>clone()</code> ignores it. Default: <code>false</code>.</p>
      </li>
    </ul>
  </li>
  <li class="param-li param-li-root">
    <span class="param-name">signal</span><span class="param-type">AbortSignal | null</span>
    <br>
    <p class="param-description">Optional AbortSignal to cancel the operation.</p>
  </li>
</ul>

### Errors

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">Throws an <code>InvalidArg</code> error if <code>options.fetch.credential</code> is missing a field required by its <code>type</code><br>(<code>privateKeyPath</code> for <code>SSHKeyFromPath</code>, <code>privateKey</code> for <code>SSHKey</code>, <code>password</code> for <code>Plain</code>,<br><code>username</code> for <code>Username</code>),<br>even if the remote does not require authentication. Throws an error if the update fails.<br>Throws an error with the code <code>SparseCheckout</code>, and changes no file, if the submodule has a sparse checkout and the<br>update would write files outside it, as <code>options.checkout.force</code> and <code>options.checkout.recreateMissing</code> always do.<br>The first checkout of a submodule also throws an error, and changes no file, if its directory has a file that<br>differs from the one to check out. <code>options.checkout.force</code> overwrites such files.</p>
  </li>
</ul>

## updateStrategy {#updateStrategy}

Get the update rule that will be used for the submodule.

```ts
updateStrategy(): SubmoduleUpdate;
```

### Returns

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">SubmoduleUpdate</span>
    <br>
    <p class="param-description">The update rule that will be used for the submodule.</p>
    <p class="param-description">Submodule update values<br><br>These values represent settings for the <code>submodule.$name.update</code><br>configuration value which says how to handle <code>git submodule update</code><br>for this submodule. The value is usually set in the &quot;.gitmodules&quot;<br>file and copied to &quot;.git/config&quot; when the submodule is initialized.</p>
  </li>
</ul>

## url {#url}

Get the submodule's URL.

```ts
url(): string | null;
```

### Returns

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">string | null</span>
    <br>
    <p class="param-description">The URL of the submodule. Returns <code>null</code> if the URL isn&#39;t present.</p>
  </li>
</ul>

## workdirId {#workdirId}

Get the OID for the submodule in the current working directory.

This returns the OID that corresponds to looking up `HEAD` in the
checked out submodule. If there are pending changes in the index or
anything else, this won't notice that.

```ts
workdirId(): string | null;
```

### Returns

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">string | null</span>
    <br>
    <p class="param-description">The OID for the submodule in the current working directory.</p>
  </li>
</ul>
