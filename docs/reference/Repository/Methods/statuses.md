# statuses

Gather file status information and populate the returned structure.

Note that if a pathspec is given in the options to filter the
status, then the results from rename detection (if you enable it) may
not be accurate. To do rename detection properly, this must be called
with no pathspec so that all files can be considered.

A file with the skip-worktree bit set that is missing from the working
directory, such as a file outside a sparse checkout, is not reported as
deleted, matching git.

## Signature

```ts
class Repository {
  statuses(options?: StatusOptions | null): Statuses;
}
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
    <p class="param-description">If two options that cannot be combined are both  <code>true</code> , or  <code>renameThreshold</code>  is above 100.</p>
  </li>
</ul>

## Examples

```ts
import { openRepository } from 'es-git';

const repo = await openRepository('.');
const statuses = repo.statuses({ includeIgnored: false, renamesHeadToIndex: true });
for (const entry of statuses.iter()) {
  console.log(entry.path(), entry.status());
}
```