# Tree

## asObject {#asObject}

Casts this Tree to be usable as an `GitObject`.

```ts
asObject(): GitObject;
```

### Returns

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">GitObject</span>
    <br>
    <p class="param-description">Git object.</p>
  </li>
</ul>

## get {#get}

Lookup a tree entry by its position in the tree.

```ts
get(index: number): TreeEntry | null;
```

### Parameters

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">index</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">number</span>
    <br>
    <p class="param-description">Index of tree entry.</p>
  </li>
</ul>

### Returns

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">TreeEntry | null</span>
    <br>
    <p class="param-description">Tree entry.</p>
  </li>
</ul>

## getId {#getId}

Lookup a tree entry by SHA value.

```ts
getId(id: string): TreeEntry | null;
```

### Parameters

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">id</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">string</span>
    <br>
    <p class="param-description">SHA value.</p>
  </li>
</ul>

### Returns

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">TreeEntry | null</span>
    <br>
    <p class="param-description">Tree entry with the given ID(SHA1).</p>
  </li>
</ul>

## getName {#getName}

Lookup a tree entry by its filename.

```ts
getName(filename: string): TreeEntry | null;
```

### Parameters

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">filename</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">string</span>
    <br>
    <p class="param-description">Filename of tree entry.</p>
  </li>
</ul>

### Returns

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">TreeEntry | null</span>
    <br>
    <p class="param-description">Tree entry.</p>
  </li>
</ul>

## getPath {#getPath}

Retrieve a tree entry contained in a tree or in any of its subtrees,
given its relative path.

```ts
getPath(path: string): TreeEntry | null;
```

### Parameters

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">path</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">string</span>
    <br>
    <p class="param-description">Relative path to tree entry.</p>
  </li>
</ul>

### Returns

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">TreeEntry | null</span>
    <br>
    <p class="param-description">Tree entry, or <code>null</code> if the path does not exist in the tree.</p>
  </li>
</ul>

### Errors

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">Throws if a subtree on the way to the entry cannot be read.</p>
  </li>
</ul>

## id {#id}

Get the id (SHA1) of a repository object.

```ts
id(): string;
```

### Returns

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">string</span>
    <br>
    <p class="param-description">ID(SHA1) of a repository object.</p>
  </li>
</ul>

## isEmpty {#isEmpty}

```ts
isEmpty(): boolean;
```

### Returns

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">boolean</span>
    <br>
    <p class="param-description">Return <code>true</code> if there is no entry.</p>
  </li>
</ul>

## iter {#iter}

Returns an iterator over the entries in this tree.

```ts
iter(): TreeIter;
```

### Returns

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">TreeIter</span>
    <br>
    <p class="param-description">An iterator over the entries in this tree.</p>
  </li>
</ul>

## len {#len}

Get the number of entries listed in this tree.

```ts
len(): number;
```

### Returns

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">number</span>
    <br>
    <p class="param-description">The number of entries listed in this tree.</p>
  </li>
</ul>

## walk {#walk}

Traverse the entries in a tree and its subtrees in post or pre-order.

```ts
walk(mode: TreeWalkMode, callback: (entry: TreeEntry) => number | 'skip' | 'stop' | null | void): void;
```

### Parameters

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">mode</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">TreeWalkMode</span>
    <br>
    <p class="param-description">A indicator of whether a tree walk should be performed in pre-order or post-order.</p>
    <p class="param-description">- <code>PreOrder</code> : Runs the traversal in pre-order.<br>- <code>PostOrder</code> : Runs the traversal in post-order.</p>
  </li>
  <li class="param-li param-li-root">
    <span class="param-name">callback</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">(entry: TreeEntry) =&gt; number | void | &#39;skip&#39; | &#39;stop&#39; | null</span>
    <br>
    <p class="param-description">The callback function will be run on each node of the tree that&#39;s walked. Return nothing, <code>null</code> or <code>0</code> to continue, <code>&#39;skip&#39;</code> or a positive number to not descend into the entry, and <code>&#39;stop&#39;</code> to end the walk. A negative number ends the walk by throwing an error. Skipping has no effect in post-order, where the entries below a tree are visited before the tree itself. Any other value throws a <code>TypeError</code>.</p>
  </li>
</ul>
