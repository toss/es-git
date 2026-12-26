# GitObject

## asCommit {#asCommit}

Attempt to view this object as a commit.

```ts
asCommit(): Commit | null;
```

### Returns

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Commit | null</span>
    <br>
    <p class="param-description">Returns <code>null</code> if the object is not actually a commit.</p>
  </li>
</ul>

## describe {#describe}

Describes a commit

Performs a describe operation on this commitish object.

```ts
describe(options?: DescribeOptions | null | undefined): Describe;
```

### Parameters

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">options</span><span class="param-type">DescribeOptions | null</span>
    <br>
    <p class="param-description">Options for describe operation.</p>
    <ul class="param-ul">
      <li class="param-li">
        <span class="param-name">describeAll</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Sets the reference lookup strategy  This behaves like the <code>--all</code> option to git-describe.</p>
      </li>
      <li class="param-li">
        <span class="param-name">describeTags</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Sets the reference lookup strategy  This behaves like the <code>--tags</code> option to git-describe.</p>
      </li>
      <li class="param-li">
        <span class="param-name">maxCandidatesTags</span><span class="param-type">number</span>
        <br>
      </li>
      <li class="param-li">
        <span class="param-name">onlyFollowFirstParent</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Indicates when calculating the distance from the matching tag or reference whether to only walk down the first-parent ancestry.</p>
      </li>
      <li class="param-li">
        <span class="param-name">pattern</span><span class="param-type">string</span>
        <br>
      </li>
      <li class="param-li">
        <span class="param-name">showCommitOidAsFallback</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">If no matching tag or reference is found whether a describe option would normally fail. This option indicates, however, that it will instead fall back to showing the full id of the commit.</p>
      </li>
    </ul>
  </li>
</ul>

### Returns

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Describe</span>
    <br>
    <p class="param-description">Instance of describe.</p>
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

## peel {#peel}

Recursively peel an object until an object of the specified type is met.

```ts
peel(objType: ObjectType): GitObject;
```

### Parameters

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">objType</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">ObjectType</span>
    <br>
    <p class="param-description">If you pass <code>Any</code> as the target type, then the object will be peeled until the type changes (e.g. a tag will be chased until the referenced object is no longer a tag).</p>
    <p class="param-description">- <code>Any</code> : Any kind of git object<br>- <code>Commit</code> : An object which corresponds to a git commit<br>- <code>Tree</code> : An object which corresponds to a git tree<br>- <code>Blob</code> : An object which corresponds to a git blob<br>- <code>Tag</code> : An object which corresponds to a git tag</p>
  </li>
</ul>

### Returns

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">GitObject</span>
    <br>
    <p class="param-description">Git object which recursively peeled.</p>
  </li>
</ul>

## peelToBlob {#peelToBlob}

Recursively peel an object until a blob is found.

```ts
peelToBlob(): Blob;
```

### Returns

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Blob</span>
    <br>
    <p class="param-description">Git blob.</p>
  </li>
</ul>

## peelToCommit {#peelToCommit}

Recursively peel an object until a commit is found.

```ts
peelToCommit(): Commit;
```

### Returns

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Commit</span>
    <br>
    <p class="param-description">Git commit.</p>
  </li>
</ul>

## type {#type}

Get the object type of object.

```ts
type(): ObjectType | null;
```

### Returns

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">ObjectType | null</span>
    <br>
    <p class="param-description">If the type is unknown, then <code>null</code> is returned.</p>
    <p class="param-description">- <code>Any</code> : Any kind of git object<br>- <code>Commit</code> : An object which corresponds to a git commit<br>- <code>Tree</code> : An object which corresponds to a git tree<br>- <code>Blob</code> : An object which corresponds to a git blob<br>- <code>Tag</code> : An object which corresponds to a git tag</p>
  </li>
</ul>
