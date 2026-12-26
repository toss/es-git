# Branch

## isValidBranchName {#isValidBranchName}

Ensure the branch name is well-formed.

```ts
function isValidBranchName(name: string): boolean;
```

### Parameters

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">name</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">string</span>
    <br>
    <p class="param-description">Branch name to check is valid.</p>
  </li>
</ul>

### Returns

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">boolean</span>
    <br>
    <p class="param-description">Returns <code>true</code> if the given branch name is well-formed.</p>
  </li>
</ul>

## delete {#delete}

Delete an existing branch reference.

```ts
delete(): void;
```

## findUpstream {#findUpstream}

Return the reference supporting the remote tracking branch, given a
local branch reference.

```ts
findUpstream(): Branch | null;
```

### Returns

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Branch | null</span>
    <br>
    <p class="param-description">The reference supporting the remote tracking branch. Returns <code>null</code> if there is none:<br>no upstream is configured, the upstream does not exist in this repository, the remote is<br>configured as a URL, or this branch is itself a remote tracking branch.</p>
  </li>
</ul>

### Errors

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">Throws the same error as <code>getUpstream</code> for any other failure, such as an invalid upstream name.</p>
  </li>
</ul>

## getUpstream {#getUpstream}

Return the reference supporting the remote tracking branch, given a
local branch reference.

```ts
getUpstream(): Branch;
```

### Returns

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Branch</span>
    <br>
    <p class="param-description">The reference supporting the remote tacking branch.</p>
  </li>
</ul>

### Errors

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">Throws error if upstream does not exist.</p>
  </li>
</ul>

## isHead {#isHead}

Determine if the current local branch is pointed at by `HEAD`.

```ts
isHead(): boolean;
```

### Returns

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">boolean</span>
    <br>
    <p class="param-description">Returns <code>true</code> if the current local branch is pointed at by <code>HEAD</code>.</p>
  </li>
</ul>

## name {#name}

Return the name of the given local or remote branch.

```ts
name(): string;
```

### Returns

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">string</span>
    <br>
    <p class="param-description">The name of the given local or remote branch.</p>
  </li>
</ul>

### Errors

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">If the name is not valid utf-8.</p>
  </li>
</ul>

## referenceTarget {#referenceTarget}

Get the OID pointed to by a reference which is this branch.

```ts
referenceTarget(): string | null;
```

### Returns

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">string | null</span>
    <br>
    <p class="param-description">The OID pointed to by a reference which is this branch.</p>
  </li>
</ul>

## rename {#rename}

Move/rename an existing local branch reference.

```ts
rename(newBranchName: string, options?: BranchRenameOptions | null | undefined): Branch;
```

### Parameters

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">newBranchName</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">string</span>
    <br>
    <p class="param-description">Branch name to move/rename.</p>
  </li>
  <li class="param-li param-li-root">
    <span class="param-name">options</span><span class="param-type">BranchRenameOptions | null</span>
    <br>
    <p class="param-description">Options for move/rename branch.</p>
    <ul class="param-ul">
      <li class="param-li">
        <span class="param-name">force</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">If the force flag is not enabled, and there&#39;s already a branch with the given name, the renaming will fail.</p>
      </li>
    </ul>
  </li>
</ul>

### Returns

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Branch</span>
    <br>
    <p class="param-description">Move/renamed branch.</p>
  </li>
</ul>

## setUpstream {#setUpstream}

Set the upstream configuration for a given local branch.

```ts
setUpstream(upstreamName: string): void;
```

### Parameters

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">upstreamName</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">string</span>
    <br>
    <p class="param-description">Branch name to set as upstream.</p>
  </li>
</ul>

## unsetUpstream {#unsetUpstream}

Unset the upstream configuration for a given local branch.

```ts
unsetUpstream(): void;
```
