# StashList

## get {#get}

Gets a stash entry from this list at the specified index.

```ts
get(index: number): StashEntry | null;
```

### Parameters

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">index</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">number</span>
    <br>
    <p class="param-description">Index of the stash entry to get (0-based, where 0 is the most recent).</p>
  </li>
</ul>

### Returns

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">StashEntry | null</span>
    <br>
    <p class="param-description">A stash entry from this list at the specified index, or <code>null</code> if the index is out of bounds.</p>
  </li>
</ul>

### Examples

```ts
import { openRepository } from 'es-git';

const repo = await openRepository('./path/to/repo');
const stashList = repo.stashList();

// Get the most recent stash
const stash = stashList.get(0);
if (stash) {
  console.log(stash.message());
}
```

## isEmpty {#isEmpty}

Check if the stash list is empty.

```ts
isEmpty(): boolean;
```

### Returns

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">boolean</span>
    <br>
    <p class="param-description">Returns <code>true</code> if there are no stash entries in this repository.</p>
  </li>
</ul>

### Examples

```ts
import { openRepository } from 'es-git';

const repo = await openRepository('./path/to/repo');
const stashList = repo.stashList();

if (stashList.isEmpty()) {
  console.log('No stashes found');
} else {
  console.log(`Found ${stashList.len()} stashes`);
}
```

## iter {#iter}

Returns an iterator over the stash entries in this list.

The iterator yields stash entries in order from newest (index 0) to oldest.

```ts
iter(): StashListIter;
```

### Returns

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">StashListIter</span>
    <br>
    <p class="param-description">An iterator that yields StashEntry objects.</p>
  </li>
</ul>

### Examples

```ts
import { openRepository } from 'es-git';

const repo = await openRepository('./path/to/repo');
const stashList = repo.stashList();

// Iterate over stashes
for (const stash of stashList.iter()) {
  console.log(`${stash.index()}: ${stash.message()}`);
}
```

## len {#len}

Gets the count of stash entries in this list.

```ts
len(): number;
```

### Returns

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">number</span>
    <br>
    <p class="param-description">If there are no stashes in the repository, this should return 0.</p>
  </li>
</ul>
