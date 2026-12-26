# Index

## addAll {#addAll}

Add or update index entries matching files in the working directory.

Entries with the skip-worktree bit set, such as the files outside a
sparse checkout, are skipped and `onMatch` is not called for them.
A file is also skipped if adding it would remove such an entry, for example
a file `docs` while `docs/a.md` is excluded.

```ts
addAll(pathspecs: string[], options?: IndexAddAllOptions | null | undefined): void;
```

### Parameters

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">pathspecs</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">string[]</span>
    <br>
    <p class="param-description">A List of file names of shell glob patterns that will matched against files in the repository&#39;s working directory. Each file that matches will be added to the index (either updating an existing entry or adding a new entry).</p>
  </li>
  <li class="param-li param-li-root">
    <span class="param-name">options</span><span class="param-type">IndexAddAllOptions | null</span>
    <br>
    <p class="param-description">Options for add or update index entries.</p>
    <ul class="param-ul">
      <li class="param-li">
        <span class="param-name">checkPathspec</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">To emulate <code>git add -A</code> and generate an error if the pathspec contains the exact path of an ignored file (when not using <code>force</code>), add the <code>checkPathspec</code> flag. This checks that each entry in <code>pathspecs</code> that is an exact match to a filename on disk is either not ignored or already in the index. If this check fails, the function will return an error.</p>
      </li>
      <li class="param-li">
        <span class="param-name">disablePathspecMatch</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">The <code>pathspecs</code> are a list of file names or shell glob patterns that will matched against files in the repository&#39;s working directory. Each file that matches will be added to the index (either updating an existing entry or adding a new entry). You can disable glob expansion and force exact matching with the <code>disablePathspecMatch</code> flag.</p>
      </li>
      <li class="param-li">
        <span class="param-name">force</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Files that are ignored will be skipped (unlike <code>addPath</code>). If a file is already tracked in the index, then it will be updated even if it is ignored. Pass the <code>force</code> flag to skip the checking of ignore rules.</p>
      </li>
      <li class="param-li">
        <span class="param-name">onMatch</span><span class="param-type">(args: IndexOnMatchCallbackArgs) =&gt; number | void | &#39;skip&#39; | &#39;stop&#39; | null</span>
        <br>
        <p class="param-description">If you provide a callback function, it will be invoked on each matching item in the working directory immediately before it is added to / updated in the index. Return nothing, <code>null</code> or <code>0</code> to add the item, <code>&#39;skip&#39;</code> or a positive number to skip it, and <code>&#39;stop&#39;</code> to end the scan before it. A negative number ends the scan by throwing an error. Either way, items that were already handled stay changed in the index. Any other value throws a <code>TypeError</code>. In the argument, <code>pathspec</code> can lack <code>./</code> at the start and a slash at the end.</p>
      </li>
    </ul>
  </li>
</ul>

### Errors

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">This method will fail in bare index instances.</p>
  </li>
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">Throws if another process changed the sparse checkout after the index was read. Call <code>read(true)</code> first,<br>which discards unsaved changes.</p>
  </li>
</ul>

### Examples

Emulate `git add *`:

```ts
import { openRepository } from 'es-git';

const repo = await openRepository('.');
const index = repo.index();
index.addAll(['*']);
index.write();
```

## addPath {#addPath}

Add or update an index entry from a file on disk.

This forces the file to be added to the index, not looking at gitignore
rules.

If this file currently is the result of a merge conflict, this file will
no longer be marked as conflicting. The data about the conflict will be
moved to the "resolve undo" (REUC) section.

```ts
addPath(path: string): void;
```

### Parameters

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">path</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">string</span>
    <br>
    <p class="param-description">Relative file path to the repository&#39;s working directory and must be readable.</p>
  </li>
</ul>

### Errors

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">This method will fail in bare index instances.</p>
  </li>
</ul>

## count {#count}

Get the count of entries currently in the index.

```ts
count(): number;
```

### Returns

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">number</span>
    <br>
    <p class="param-description">The count of entries currently in the index.</p>
  </li>
</ul>

## entries {#entries}

Get an iterator over the entries in this index.

```ts
entries(): IndexEntries;
```

### Returns

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">IndexEntries</span>
    <br>
    <p class="param-description">An iterator over the entries in this index.</p>
  </li>
</ul>

### Errors

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">The iterator throws an <code>InvalidTime</code> error at an entry whose time cannot be represented as a <code>Date</code>. To go on<br>with the entries after it, loop over the same iterator again.</p>
  </li>
</ul>

## getByPath {#getByPath}

Get one of the entries in the index by its path.

```ts
getByPath(path: string, stage?: IndexStage | null | undefined): IndexEntry | null;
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
    <p class="param-description">- <code>Any</code> : Match any index stage. <code>getByPath()</code> returns the first entry of the path, <code>removePath()</code> removes all.<br>- <code>Normal</code> : A normal staged file in the index.<br>- <code>Ancestor</code> : The ancestor side of a conflict.<br>- <code>Ours</code> : The &quot;ours&quot; side of a conflict.<br>- <code>Theirs</code> : The &quot;theirs&quot; side of a conflict.</p>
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
        <p class="param-description">Device number, cut to 32 bits. es-git records 0 for ordinary files, while git records the device that holds the file.</p>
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
    <p class="param-description">Throws an <code>InvalidTime</code> error if a time of the entry cannot be represented as a <code>Date</code>.</p>
  </li>
</ul>

## hasConflicts {#hasConflicts}

Does this index have conflicts?

```ts
hasConflicts(): boolean;
```

### Returns

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">boolean</span>
    <br>
    <p class="param-description">Returns <code>true</code> if the index contains conflicts, <code>false</code> if it does not.</p>
  </li>
</ul>

## isEmpty {#isEmpty}

Return `true` is there is no entry in the index.

```ts
isEmpty(): boolean;
```

### Returns

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">boolean</span>
    <br>
    <p class="param-description">Return <code>true</code> is there is no entry in the index.</p>
  </li>
</ul>

## path {#path}

Get the full path to the index file on disk.

```ts
path(): string | null;
```

### Returns

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">string | null</span>
    <br>
    <p class="param-description">Returns <code>null</code> if this is an in-memory index.</p>
  </li>
</ul>

## read {#read}

Update the contents of an existing index object in memory by reading
from the hard disk.

```ts
read(force?: boolean | null | undefined): void;
```

### Parameters

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">force</span><span class="param-type">boolean | null</span>
    <br>
    <p class="param-description">If force is <code>true</code>, this performs a &quot;hard&quot; read that discards in-memory changes and always reloads the on-disk index data. If there is no on-disk version, the index will be cleared.  If force is <code>false</code>, this does a &quot;soft&quot; read that reloads the index data from disk only if it has changed since the last time it was loaded. Purely in-memory index data will be untouched. Be aware: if there are changes on disk, unwritten in-memory changes are discarded.</p>
  </li>
</ul>

## removeAll {#removeAll}

Remove all matching index entries.

Entries with the skip-worktree bit set, such as the files outside a
sparse checkout, are skipped and `onMatch` is not called for them.

```ts
removeAll(pathspecs: string[], options?: IndexRemoveAllOptions | null | undefined): void;
```

### Parameters

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">pathspecs</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">string[]</span>
    <br>
    <p class="param-description">A List of file names of shell glob patterns that will matched against files in the repository&#39;s working directory</p>
  </li>
  <li class="param-li param-li-root">
    <span class="param-name">options</span><span class="param-type">IndexRemoveAllOptions | null</span>
    <br>
    <p class="param-description">Options for remove all matching index entry.</p>
    <ul class="param-ul">
      <li class="param-li">
        <span class="param-name">onMatch</span><span class="param-type">(args: IndexOnMatchCallbackArgs) =&gt; number | void | &#39;skip&#39; | &#39;stop&#39; | null</span>
        <br>
        <p class="param-description">If you provide a callback function, it will be invoked on each matching item in the index immediately before it is removed. Return nothing, <code>null</code> or <code>0</code> to remove the item, <code>&#39;skip&#39;</code> or a positive number to skip it, and <code>&#39;stop&#39;</code> to end the scan before it. A negative number ends the scan by throwing an error. Either way, items that were already handled stay changed in the index. Any other value throws a <code>TypeError</code>. In the argument, <code>pathspec</code> can lack <code>./</code> at the start and a slash at the end.</p>
      </li>
    </ul>
  </li>
</ul>

### Errors

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">Throws if another process changed the sparse checkout after the index was read. Call <code>read(true)</code> first,<br>which discards unsaved changes.</p>
  </li>
</ul>

## removePath {#removePath}

Remove an index entry corresponding to a file on disk.

If this file currently is the result of a merge conflict, this file will
no longer be marked as conflicting. The data about the conflict will be
moved to the "resolve undo" (REUC) section.

```ts
removePath(path: string, options?: IndexRemoveOptions | null | undefined): void;
```

### Parameters

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">path</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">string</span>
    <br>
    <p class="param-description">Relative file path to the repository&#39;s working directory.</p>
  </li>
  <li class="param-li param-li-root">
    <span class="param-name">options</span><span class="param-type">IndexRemoveOptions | null</span>
    <br>
    <p class="param-description">Options for remove an index entry.</p>
    <ul class="param-ul">
      <li class="param-li">
        <span class="param-name">stage</span><span class="param-type">IndexStage</span>
        <br>
        <p class="param-description">- <code>Any</code> : Match any index stage. <code>getByPath()</code> returns the first entry of the path, <code>removePath()</code> removes all.<br>- <code>Normal</code> : A normal staged file in the index.<br>- <code>Ancestor</code> : The ancestor side of a conflict.<br>- <code>Ours</code> : The &quot;ours&quot; side of a conflict.<br>- <code>Theirs</code> : The &quot;theirs&quot; side of a conflict.</p>
      </li>
    </ul>
  </li>
</ul>

## setVersion {#setVersion}

Set index on-disk version.

```ts
setVersion(version: number): void;
```

### Parameters

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">version</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">number</span>
    <br>
    <p class="param-description">Version to set. Valid values are 2, 3, or 4. If 2 is given, git_index_write may write an index with version 3 instead, if necessary to accurately represent the index.</p>
  </li>
</ul>

## updateAll {#updateAll}

Update all index entries to match the working directory.

This scans the existing index entries and synchronizes them with the
working directory, deleting them if the corresponding working directory
file no longer exists otherwise updating the information (including
adding the latest version of file to the ODB if needed).

Entries with the skip-worktree bit set, such as the files outside a
sparse checkout, are skipped and `onMatch` is not called for them.

```ts
updateAll(pathspecs: string[], options?: IndexUpdateAllOptions | null | undefined): void;
```

### Parameters

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">pathspecs</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">string[]</span>
    <br>
    <p class="param-description">A List of file names of shell glob patterns that will matched against files in the repository&#39;s working directory</p>
  </li>
  <li class="param-li param-li-root">
    <span class="param-name">options</span><span class="param-type">IndexUpdateAllOptions | null</span>
    <br>
    <p class="param-description">Options for update all matching index entry.</p>
    <ul class="param-ul">
      <li class="param-li">
        <span class="param-name">onMatch</span><span class="param-type">(args: IndexOnMatchCallbackArgs) =&gt; number | void | &#39;skip&#39; | &#39;stop&#39; | null</span>
        <br>
        <p class="param-description">If you provide a callback function, it will be invoked on each matching item in the index immediately before it is updated (either refreshed or removed depending on working directory state). Return nothing, <code>null</code> or <code>0</code> to update the item, <code>&#39;skip&#39;</code> or a positive number to skip it, and <code>&#39;stop&#39;</code> to end the scan before it. A negative number ends the scan by throwing an error. Either way, items that were already handled stay changed in the index. Any other value throws a <code>TypeError</code>. In the argument, <code>pathspec</code> can lack <code>./</code> at the start and a slash at the end.</p>
      </li>
    </ul>
  </li>
</ul>

### Errors

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">This method will fail in bare index instances.</p>
  </li>
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">Throws if another process changed the sparse checkout after the index was read. Call <code>read(true)</code> first,<br>which discards unsaved changes.</p>
  </li>
</ul>

## version {#version}

Get index on-disk version.

```ts
version(): number;
```

### Returns

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">number</span>
    <br>
    <p class="param-description">Index on-disk version.<br>Valid return values are 2, 3, or 4. If 3 is returned, an index<br>with version 2 may be written instead, if the extension data in<br>version 3 is not necessary.</p>
  </li>
</ul>

## write {#write}

Write an existing index object from memory back to disk using an atomic
file lock.

```ts
write(): void;
```

### Errors

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">Throws if another process changed the sparse checkout after the index was read, because this would undo it.<br>Call <code>read(true)</code> first, which discards unsaved changes.</p>
  </li>
</ul>

## writeTree {#writeTree}

Write the index as a tree.

This method will scan the index and write a representation of its
current state back to disk; it recursively creates tree objects for each
of the subtrees stored in the index, but only returns the OID of the
root tree. This is the OID that can be used e.g. to create a commit.

The index instance cannot be bare, and needs to be associated to an
existing repository. For an in-memory index, such as the result of
`mergeTrees()` or `mergeCommits()`, use `writeTreeTo()`.

The index must not contain any file in conflict.

```ts
writeTree(): string;
```

## writeTreeTo {#writeTreeTo}

Write the index as a tree to the given repository.

This is the same as `writeTree()`, except that the tree objects are
written to `repo`. The index does not need to be associated to a
repository, so this also works for in-memory indexes, such as the
result of `mergeTrees()` or `mergeCommits()`.

The index must not contain any file in conflict.

```ts
writeTreeTo(repo: Repository): string;
```

### Parameters

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">repo</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">Repository</span>
    <br>
    <p class="param-description">Repository to write the tree objects to.</p>
  </li>
</ul>

### Returns

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">string</span>
    <br>
    <p class="param-description">Object ID (SHA1) of the root tree.</p>
  </li>
</ul>

### Errors

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">Throws error if the index has conflicts.</p>
  </li>
</ul>

### Examples

```ts
import { openRepository } from 'es-git';

const repo = await openRepository('.');
const ours = repo.getCommit(repo.revparseSingle('main'));
const theirs = repo.getCommit(repo.revparseSingle('feature'));

const index = repo.mergeCommits(ours, theirs);
if (!index.hasConflicts()) {
  const tree = repo.getTree(index.writeTreeTo(repo));
}
```
