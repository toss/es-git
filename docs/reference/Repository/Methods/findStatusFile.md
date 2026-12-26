# findStatusFile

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

## Signature

```ts
class Repository {
  findStatusFile(path: string): Status | null;
}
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
    <p class="param-description">The  <code>Status</code>  of this single file. If the status file does not exists, returns  <code>null</code> .</p>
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
      <li class="param-li">
        <span class="param-name">wtUnreadable</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">boolean</span>
        <br>
      </li>
    </ul>
  </li>
</ul>

### Errors

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">Throws the same error as  <code>getStatusFile</code>  for any other failure, such as a path that names<br>a directory with files in it.</p>
  </li>
</ul>