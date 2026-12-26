# pull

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

## Signature

```ts
class Repository {
  pull(options?: PullOptions | undefined | null, signal?: AbortSignal | undefined | null): Promise<PullResult>;
}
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
            <p class="param-description">Do not write the REUC extension on the generated index</p>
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
    <p class="param-description">A  <code>PullResult</code> :  <code>status</code>  says what the pull did,  <code>head</code>  and  <code>previousHead</code>  are the<br>commit ids of HEAD after and before it ( <code>previousHead</code>  is not set for an unborn branch),<br> <code>fetchHead</code>  is the fetched commit id, and  <code>strategy</code>  is the strategy used after applying git config.</p>
  </li>
</ul>

### Errors

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">Throws without changing the local branch when the repository is bare, another<br>operation (merge, rebase, ...) is in progress, the index has conflicts, sparse checkout is<br>enabled, HEAD is detached and  <code>remote</code>  or  <code>branch</code>  is missing, the current branch has no upstream,  <code>branch</code>  is not a valid<br>branch name,  <code>mergeOptions.failOnConflict</code>  is  <code>true</code> ,  <code>pull.rebase</code>  is  <code>merges</code>  or<br> <code>interactive</code> , the fetch fails, the branches have diverged with the  <code>FfOnly</code>  strategy, a<br>rebase is requested with uncommitted changes, a merge is needed and something is staged or<br>the histories have no common ancestor, local changes would be overwritten, a file that needs an<br>update is read-only, a conflict cannot be written because  <code>&lt;path&gt;.lock</code>  exists (such as<br> <code>Gemfile.lock</code>  for  <code>Gemfile</code> ), the index is locked or has unsaved changes, HEAD or its branch changes during the fetch, the repository was opened with<br> <code>fromEnv</code> , or a signature is needed and none is configured. When the index has conflicts, or uncommitted changes<br>are in the way, the error is a  <code>PullConflictError</code>  and its  <code>conflicts</code>  lists the files.</p>
  </li>
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">Throws after something changed when a later step fails; nothing is rolled back and<br>the message says what is left: a rebase that stops with an error is still in progress and<br>should be aborted, a checkout that fails halfway leaves some files changed, and a<br>merge whose commit cannot be created leaves  <code>MERGE_HEAD</code>  and the merged index in place.</p>
  </li>
</ul>

## Examples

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