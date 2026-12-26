# DiffDelta

## flags {#flags}

Returns the flags on the delta.

```ts
flags(): number;
```

### Returns

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">number</span>
    <br>
    <p class="param-description">The flags on the delta.</p>
  </li>
</ul>

### Examples

```ts
import { DiffDelta, DiffFlags, diffFlagsContains } from 'es-git';

const delta: DiffDelta;
console.assert(diffFlagsContains(delta.flags(), DiffFlags.Binary | DiffFlags.ValidId));
```

## newFile {#newFile}

Return the file which represents the "to" side of the diff.

What side this means depends on the function that was used to generate
the diff and will be documented on the function itself.

```ts
newFile(): DiffFile;
```

### Returns

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">DiffFile</span>
    <br>
    <p class="param-description">The file which represents the &quot;to&quot; side of the diff.</p>
  </li>
</ul>

## numFiles {#numFiles}

Returns the number of files in this delta.

```ts
numFiles(): number;
```

### Returns

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">number</span>
    <br>
    <p class="param-description">The number of files in this delta.</p>
  </li>
</ul>

## oldFile {#oldFile}

Return the file which represents the "from" side of the diff.

What side this means depends on the function that was used to generate
the diff and will be documented on the function itself.

```ts
oldFile(): DiffFile;
```

### Returns

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">DiffFile</span>
    <br>
    <p class="param-description">The file which represents the &quot;from&quot; side of the diff.</p>
  </li>
</ul>

## status {#status}

Returns the status of this entry.

```ts
status(): DeltaType;
```

### Returns

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">DeltaType</span>
    <br>
    <p class="param-description">The status of this entry.</p>
    <p class="param-description">- <code>Unmodified</code> : No changes.<br>- <code>Added</code> : Entry does not exist in an old version.<br>- <code>Deleted</code> : Entry does not exist in a new version.<br>- <code>Modified</code> : Entry content changed between old and new.<br>- <code>Renamed</code> : Entry was renamed between old and new.<br>- <code>Copied</code> : Entry was copied from another old entry.<br>- <code>Ignored</code> : Entry is ignored item in workdir.<br>- <code>Untracked</code> : Entry is untracked item in workdir.<br>- <code>Typechange</code> : Type of entry changed between old and new.<br>- <code>Unreadable</code> : Entry is unreadable.<br>- <code>Conflicted</code> : Entry in the index is conflicted.</p>
  </li>
</ul>
