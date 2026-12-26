# Worktree

## openWorktreeFromRepository {#openWorktreeFromRepository}

Open a worktree from a repository.

This will open the worktree associated with the given repository if the
repository is a worktree.

```ts
function openWorktreeFromRepository(repo: Repository): Worktree;
```

### Parameters

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">repo</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">Repository</span>
    <br>
    <p class="param-description">Repository to open worktree from.</p>
  </li>
</ul>

### Returns

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Worktree</span>
    <br>
    <p class="param-description">Worktree instance.</p>
  </li>
</ul>

### Errors

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">Throws error if the repository is not a worktree or if opening fails.</p>
  </li>
</ul>

### Examples

Open a worktree from a repository.

```ts
import { openRepository, openWorktreeFromRepository } from 'es-git';

const repo = await openRepository('.');
const worktree = openWorktreeFromRepository(repo);
```

## isLocked {#isLocked}

Check if the worktree is locked.

```ts
isLocked(): boolean;
```

### Returns

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">boolean</span>
    <br>
    <p class="param-description"><code>true</code> if the worktree is locked, <code>false</code> otherwise.</p>
  </li>
</ul>

### Errors

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">Throws error if checking the lock status fails.</p>
  </li>
</ul>

## isPrunable {#isPrunable}

Check if the worktree is prunable.

```ts
isPrunable(options?: WorktreePruneOptions | null | undefined): boolean;
```

### Parameters

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">worktreePruneOptions</span><span class="param-type">WorktreePruneOptions | null</span>
    <br>
    <ul class="param-ul">
      <li class="param-li">
        <span class="param-name">locked</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Controls whether locked worktrees will be pruned.  Defaults to <code>false</code>.</p>
      </li>
      <li class="param-li">
        <span class="param-name">valid</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Controls whether valid (still existing on the filesystem) worktrees will be pruned.  Defaults to <code>false</code>.</p>
      </li>
      <li class="param-li">
        <span class="param-name">workingTree</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Controls whether the actual working tree on the filesystem is recursively removed.  Defaults to <code>false</code>.</p>
      </li>
    </ul>
  </li>
</ul>

### Returns

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">boolean</span>
    <br>
    <p class="param-description"><code>true</code> if the worktree is prunable, <code>false</code> otherwise.</p>
  </li>
</ul>

### Errors

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">Throws error if checking fails.</p>
  </li>
</ul>

## lock {#lock}

Lock the worktree.

```ts
lock(reason?: string | null | undefined): void;
```

### Parameters

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">reason</span><span class="param-type">string | null</span>
    <br>
    <p class="param-description">Optional reason for locking the worktree.</p>
  </li>
</ul>

### Errors

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">Throws error if locking fails.</p>
  </li>
</ul>

## lockStatus {#lockStatus}

Get whether the worktree is locked, together with the reason it was locked for.

```ts
lockStatus(): WorktreeLockStatus;
```

### Returns

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">WorktreeLockStatus</span>
    <br>
    <p class="param-description">Lock status of the worktree.</p>
    <ul class="param-ul">
      <li class="param-li">
        <span class="param-name">reason</span><span class="param-type">string</span>
        <br>
        <p class="param-description">Reason given when the worktree was locked, if any. Bytes that are not valid utf8 are replaced with U+FFFD.</p>
      </li>
      <li class="param-li">
        <span class="param-name">status</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">WorktreeLockStatusType</span>
        <br>
        <p class="param-description">Whether the worktree is locked.</p>
        <p class="param-description">Lock Status of a worktree</p>
      </li>
    </ul>
  </li>
</ul>

### Errors

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">Throws error if checking the lock status fails.</p>
  </li>
</ul>

## name {#name}

Get the name of this worktree.

```ts
name(): string | null;
```

### Returns

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">string | null</span>
    <br>
    <p class="param-description">Name of this worktree. Returns <code>null</code> if the worktree has no name.</p>
  </li>
</ul>

## path {#path}

Get the path of this worktree.

```ts
path(): string;
```

### Returns

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">string</span>
    <br>
    <p class="param-description">Path of this worktree.</p>
  </li>
</ul>

## prune {#prune}

Prune the worktree.

```ts
prune(options?: WorktreePruneOptions | null | undefined): void;
```

### Parameters

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">worktreePruneOptions</span><span class="param-type">WorktreePruneOptions | null</span>
    <br>
    <ul class="param-ul">
      <li class="param-li">
        <span class="param-name">locked</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Controls whether locked worktrees will be pruned.  Defaults to <code>false</code>.</p>
      </li>
      <li class="param-li">
        <span class="param-name">valid</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Controls whether valid (still existing on the filesystem) worktrees will be pruned.  Defaults to <code>false</code>.</p>
      </li>
      <li class="param-li">
        <span class="param-name">workingTree</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">Controls whether the actual working tree on the filesystem is recursively removed.  Defaults to <code>false</code>.</p>
      </li>
    </ul>
  </li>
</ul>

### Errors

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">Throws error if pruning fails.</p>
  </li>
</ul>

## unlock {#unlock}

Unlock the worktree.

```ts
unlock(): void;
```

### Errors

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">Throws error if unlocking fails.</p>
  </li>
</ul>

## validate {#validate}

Validate that the worktree is in a valid state.

```ts
validate(): void;
```

### Errors

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">Throws error if the worktree is in an invalid state.</p>
  </li>
</ul>
