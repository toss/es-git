# Diff

## diffFlagsContains {#diffFlagsContains}

Check diff flags contains given flags.

```ts
function diffFlagsContains(source: number, target: number): boolean;
```

### Parameters

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">source</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">number</span>
    <br>
    <p class="param-description">Source flags.</p>
  </li>
  <li class="param-li param-li-root">
    <span class="param-name">target</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">number</span>
    <br>
    <p class="param-description">Target flags.</p>
  </li>
</ul>

### Returns

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">boolean</span>
    <br>
    <p class="param-description">Returns <code>true</code> is source flags contains target flags.</p>
  </li>
</ul>

### Examples

```ts
import { DiffDelta, DiffFlags, diffFlagsContains } from 'es-git';

const delta: DiffDelta;
console.assert(diffFlagsContains(delta.flags(), DiffFlags.Binary | DiffFlags.ValidId));
```

## deltas {#deltas}

Returns an iterator over the deltas in this diff.

```ts
deltas(): Deltas;
```

### Returns

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Deltas</span>
    <br>
    <p class="param-description">An iterator over the deltas in this diff.</p>
  </li>
</ul>

## findSimilar {#findSimilar}

Transform a diff marking file renames, copies, etc.

This modifies a diff in place, replacing old entries that look like
renames or copies with new entries reflecting those changes. This also
will, if requested, break modified files into add/remove pairs if the
amount of change is above a threshold.

```ts
findSimilar(options?: DiffFindOptions | null | undefined): void;
```

### Parameters

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">options</span><span class="param-type">DiffFindOptions | null</span>
    <br>
    <p class="param-description">Options for finding diff.</p>
    <ul class="param-ul">
      <li class="param-li">
        <span class="param-name">all</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Turn on all finding features.</p>
      </li>
      <li class="param-li">
        <span class="param-name">breakRewrites</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Actually split large rewrites into delete/add pairs</p>
      </li>
      <li class="param-li">
        <span class="param-name">breakRewritesForRenamesOnly</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Do not break rewrites unless they contribute to a rename.  Normally, <code>breakRewrites</code> and <code>rewrites</code> will measure the self-similarity of modified files and split the ones that have changed a lot into a delete/add pair. Then the sides of that pair will be considered candidates for rename and copy detection  If you add this flag in and the split pair is not used for an actual rename or copy, then the modified record will be restored to a regular modified record instead of being split.</p>
      </li>
      <li class="param-li">
        <span class="param-name">breakRewriteThreshold</span><span class="param-type">number</span>
        <br>
        <p class="param-description">Similarity to split modify into delete/add pair (default 60)</p>
      </li>
      <li class="param-li">
        <span class="param-name">copies</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Look for copies?</p>
      </li>
      <li class="param-li">
        <span class="param-name">copiesFromUnmodified</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Consider unmodified as copy sources?  For this to work correctly, use <code>includeUnmodified</code> when the initial diff is being generated.</p>
      </li>
      <li class="param-li">
        <span class="param-name">copyThreshold</span><span class="param-type">number</span>
        <br>
        <p class="param-description">Similarity to consider a file copy (default 50)</p>
      </li>
      <li class="param-li">
        <span class="param-name">dontIgnoreWhitespace</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Measure similarity including all data</p>
      </li>
      <li class="param-li">
        <span class="param-name">exactMatchOnly</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Measure similarity only by comparing SHAs (fast and cheap)</p>
      </li>
      <li class="param-li">
        <span class="param-name">forUntracked</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Find renames/copies for untracked items in working directory.  For this to work correctly use the <code>includeUntracked</code> option when the initial diff is being generated.</p>
      </li>
      <li class="param-li">
        <span class="param-name">ignoreLeadingWhitespace</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Measure similarity ignoring leading whitespace (default)</p>
      </li>
      <li class="param-li">
        <span class="param-name">ignoreWhitespace</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Measure similarity ignoring all whitespace</p>
      </li>
      <li class="param-li">
        <span class="param-name">removeUnmodified</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Remove any unmodified deltas after find_similar is done.  Using <code>copiesFromUnmodified</code> to emulate the <code>--find-copies-harder</code> behavior requires building a diff with the <code>includeUnmodified</code> flag. If you do not want unmodified records in the final result, pas this flag to have them removed.</p>
      </li>
      <li class="param-li">
        <span class="param-name">renameFromRewriteThreshold</span><span class="param-type">number</span>
        <br>
        <p class="param-description">Similarity of modified to be eligible rename source (default 50)</p>
      </li>
      <li class="param-li">
        <span class="param-name">renameLimit</span><span class="param-type">number</span>
        <br>
        <p class="param-description">Maximum similarity sources to examine for a file (somewhat like git-diff&#39;s <code>-l</code> option or <code>diff.renameLimit</code> config)  Defaults to 200</p>
      </li>
      <li class="param-li">
        <span class="param-name">renames</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Look for renames?</p>
      </li>
      <li class="param-li">
        <span class="param-name">renamesFromRewrites</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Consider old side of modified for renames?</p>
      </li>
      <li class="param-li">
        <span class="param-name">renameThreshold</span><span class="param-type">number</span>
        <br>
        <p class="param-description">Similarity to consider a file renamed (default 50)</p>
      </li>
      <li class="param-li">
        <span class="param-name">rewrites</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Mark significant rewrites for split.</p>
      </li>
    </ul>
  </li>
</ul>

## isSortedIcase {#isSortedIcase}

Check if deltas are sorted case sensitively or insensitively.

```ts
isSortedIcase(): boolean;
```

### Returns

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">boolean</span>
    <br>
    <p class="param-description">Returns <code>true</code> if deltas are sorted case insensitively.</p>
  </li>
</ul>

## merge {#merge}

Merge one diff into another.

This merges items from the "from" list into the "self" list.  The
resulting diff will have all items that appear in either list.
If an item appears in both lists, then it will be "merged" to appear
as if the old version was from the "onto" list and the new version
is from the "from" list (with the exception that if the item has a
pending DELETE in the middle, then it will show as deleted).

```ts
merge(diff: Diff): void;
```

### Parameters

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">diff</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">Diff</span>
    <br>
    <p class="param-description">Another diff to merge.</p>
  </li>
</ul>

## print {#print}

Iterate over a diff generating formatted text output.

The output follows `git diff`. For the `Patch` and `PatchId` formats, each
content line is prefixed with its origin: `+` for an added line, `-` for a
deleted line and a single space for a context line. File headers, hunk
headers (`@@ ... @@`), binary notices and `\ No newline at end of file`
markers are emitted as-is.

Bytes that are not valid UTF-8, such as the contents of a Latin-1 or Shift-JIS
file, are replaced with U+FFFD. No line is dropped, but the original bytes are
lost, so such a patch may not apply.

```ts
print(options?: DiffPrintOptions | null | undefined): string;
```

### Parameters

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">options</span><span class="param-type">DiffPrintOptions | null</span>
    <br>
    <p class="param-description">Print options for diff.</p>
    <ul class="param-ul">
      <li class="param-li">
        <span class="param-name">format</span><span class="param-type">DiffFormat</span>
        <br>
        <p class="param-description">Possible output formats for diff data.<br><br>- <code>Patch</code>: Full <code>git diff</code> (default)<br>- <code>PatchHeader</code> : Just the headers of the patch<br>- <code>Raw</code> : Like <code>git diff --raw</code> the headers of the patch<br>- <code>NameOnly</code> : Like <code>git diff --name-only</code><br>- <code>NameStatus</code> : Like <code>git diff --name-status</code><br>- <code>PatchId</code> : <code>git diff</code> as used by <code>git patch-id</code></p>
      </li>
    </ul>
  </li>
</ul>

### Returns

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">string</span>
    <br>
    <p class="param-description">Formatted text output. With the default <code>Patch</code> format, this is a unified patch like <code>git diff</code>.</p>
  </li>
</ul>

### Errors

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">If the diff cannot be generated, for example because a file changed or was removed after the diff was created.</p>
  </li>
</ul>

### Examples

```ts
const diff = repo.diffIndexToWorkdir();
console.log(diff.print());
// diff --git a/A b/A
// index f70f10e..784f93d 100644
// --- a/A
// +++ b/A
// @@ -1 +1 @@
// -A
// +A modified
```

## stats {#stats}

Accumulate diff statistics for all patches.

```ts
stats(): DiffStats;
```

### Returns

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">DiffStats</span>
    <br>
    <p class="param-description">Diff statistics for all patches.</p>
  </li>
</ul>
