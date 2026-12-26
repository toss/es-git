# getByPath

Get one of the entries in the index by its path.

## Signature

```ts
class Index {
  getByPath(path: string, stage?: IndexStage | null | undefined): IndexEntry | null;
}
```

### Parameters

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">path</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">string</span>
    <br>
    <p class="param-description">Path to lookup entry.</p>
  </li>
  <li class="param-li param-li-root">
    <span class="param-name">stage</span><span class="param-type">IndexStage | null</span>
    <br>
    <p class="param-description">Git index stage states.</p>
    <p class="param-description">- <code>Any</code> : Match any index stage.<br>- <code>Normal</code> : A normal staged file in the index.<br>- <code>Ancestor</code> : The ancestor side of a conflict.<br>- <code>Ours</code> : The &quot;ours&quot; side of a conflict.<br>- <code>Theirs</code> : The &quot;theirs&quot; side of a conflict.</p>
  </li>
</ul>

### Returns

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">IndexEntry | null</span>
    <br>
    <p class="param-description">Index entry for the path.</p>
    <ul class="param-ul">
      <li class="param-li">
        <span class="param-name">ctime</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">Date</span>
        <br>
        <p class="param-description">Time of the last change to the file&#39;s metadata, as recorded.</p>
      </li>
      <li class="param-li">
        <span class="param-name">dev</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">number</span>
        <br>
        <p class="param-description">Device number, cut to 32 bits.</p>
      </li>
      <li class="param-li">
        <span class="param-name">fileSize</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">number</span>
        <br>
        <p class="param-description">Size in bytes, cut to 32 bits: wrong for files of 4 GiB or more.</p>
      </li>
      <li class="param-li">
        <span class="param-name">flags</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">number</span>
        <br>
        <p class="param-description">Bit field. <code>(flags &amp; 0x3000) &gt;&gt; 12</code> is the conflict stage: 0 normal, 1 ancestor, 2 ours, 3 theirs. <code>0x8000</code> is set by <code>git update-index --assume-unchanged</code>.</p>
      </li>
      <li class="param-li">
        <span class="param-name">flagsExtended</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">number</span>
        <br>
        <p class="param-description">Bit field. <code>0x4000</code> is set by <code>git update-index --skip-worktree</code> and <code>0x2000</code> by <code>git add --intent-to-add</code>.</p>
      </li>
      <li class="param-li">
        <span class="param-name">gid</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">number</span>
        <br>
        <p class="param-description">Group ID of the file&#39;s owner.</p>
      </li>
      <li class="param-li">
        <span class="param-name">id</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">string</span>
        <br>
        <p class="param-description">ID(SHA1) of the staged blob. For a submodule, ID of its commit.</p>
      </li>
      <li class="param-li">
        <span class="param-name">ino</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">number</span>
        <br>
        <p class="param-description">Inode number, cut to 32 bits.</p>
      </li>
      <li class="param-li">
        <span class="param-name">mode</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">number</span>
        <br>
        <p class="param-description">Type and permission: <code>0o100644</code> (file), <code>0o100755</code> (executable file), <code>0o120000</code> (symbolic link) or <code>0o160000</code> (submodule). Other permission bits are not stored.</p>
      </li>
      <li class="param-li">
        <span class="param-name">mtime</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">Date</span>
        <br>
        <p class="param-description">Time of the last change to the file&#39;s content, as recorded.</p>
      </li>
      <li class="param-li">
        <span class="param-name">path</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">string</span>
        <br>
        <p class="param-description">The path of this index entry. Bytes that are not valid utf-8 are replaced with U+FFFD, so different entries can have the same <code>path</code>; use <code>pathBytes</code> to tell them apart.</p>
      </li>
      <li class="param-li">
        <span class="param-name">pathBytes</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">Uint8Array</span>
        <br>
        <p class="param-description">The path of this index entry as it is stored in the index. Regardless of the current platform, the directory separator is an ASCII forward slash (<code>0x2F</code>). There are no terminating or internal NUL characters, and no trailing slashes. Most of the time, paths will be valid utf-8 — but not always. For more information on the path storage format, see <a href="https://github.com/git/git/blob/a08a83db2bf27f015bec9a435f6d73e223c21c5e/Documentation/technical/index-format.txt#L107-L124">these git docs</a>. Note that libgit2 will take care of handling the prefix compression mentioned there.</p>
      </li>
      <li class="param-li">
        <span class="param-name">uid</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">number</span>
        <br>
        <p class="param-description">User ID of the file&#39;s owner.</p>
      </li>
    </ul>
  </li>
</ul>

### Errors

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">Throws an  <code>InvalidTime</code>  error if a time of the entry cannot be represented as a  <code>Date</code> .</p>
  </li>
</ul>