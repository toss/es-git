# Worktree

## openWorktreeFromRepository {#openWorktreeFromRepository}

리포지토리에서 워크트리를 열어요.

리포지토리가 워크트리인 경우 주어진 리포지토리와 연결된 워크트리를 열어요.

```ts
function openWorktreeFromRepository(repo: Repository): Worktree;
```

### 파라미터

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">repo</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">Repository</span>
    <br>
    <p class="param-description">워크트리를 열 리포지토리.</p>
  </li>
</ul>

### 반환 값

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Worktree</span>
    <br>
    <p class="param-description">Worktree 인스턴스.</p>
  </li>
</ul>

### 에러

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">리포지토리가 워크트리가 아니거나 열기에 실패한 경우 오류를 던져요.</p>
  </li>
</ul>

### 예제

리포지토리에서 워크트리를 열어요.

```ts
import { openRepository, openWorktreeFromRepository } from 'es-git';

const repo = await openRepository('.');
const worktree = openWorktreeFromRepository(repo);
```

## isLocked {#isLocked}

워크트리가 잠겨 있는지 확인해요.

```ts
isLocked(): boolean;
```

### 반환 값

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">boolean</span>
    <br>
    <p class="param-description">워크트리가 잠겨 있으면 <code>true</code>, 아니면 <code>false</code>를 반환해요.</p>
  </li>
</ul>

### 에러

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">잠금 상태 확인에 실패하면 오류를 발생시켜요.</p>
  </li>
</ul>

## isPrunable {#isPrunable}

워크트리가 정리 가능한지 확인해요.

```ts
isPrunable(options?: WorktreePruneOptions | null | undefined): boolean;
```

### 파라미터

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">worktreePruneOptions</span><span class="param-type">WorktreePruneOptions | null</span>
    <br>
    <ul class="param-ul">
      <li class="param-li">
        <span class="param-name">locked</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">잠긴 워크트리를 정리할지 여부를 제어해요. 기본값은 <code>false</code>예요.</p>
      </li>
      <li class="param-li">
        <span class="param-name">valid</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">유효한 (파일 시스템에 여전히 존재하는) 워크트리를 정리할지 여부를 제어해요. 기본값은 <code>false</code>예요.</p>
      </li>
      <li class="param-li">
        <span class="param-name">workingTree</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">파일 시스템의 실제 작업 트리를 재귀적으로 제거할지 여부를 제어해요. 기본값은 <code>false</code>예요.</p>
      </li>
    </ul>
  </li>
</ul>

### 반환 값

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">boolean</span>
    <br>
    <p class="param-description">워크트리가 정리 가능하면 <code>true</code>, 그렇지 않으면 <code>false</code>.</p>
  </li>
</ul>

### 에러

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">확인에 실패하면 오류를 발생시켜요.</p>
  </li>
</ul>

## lock {#lock}

워크트리를 잠가요.

```ts
lock(reason?: string | null | undefined): void;
```

### 파라미터

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">reason</span><span class="param-type">string | null</span>
    <br>
    <p class="param-description">워크트리를 잠그는 선택적 이유.</p>
  </li>
</ul>

### 에러

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">잠금에 실패하면 오류를 발생시켜요.</p>
  </li>
</ul>

## lockStatus {#lockStatus}

워크트리가 잠겨 있는지와 잠근 이유를 가져와요.

```ts
lockStatus(): WorktreeLockStatus;
```

### 반환 값

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">WorktreeLockStatus</span>
    <br>
    <p class="param-description">워크트리의 잠금 상태.</p>
    <ul class="param-ul">
      <li class="param-li">
        <span class="param-name">reason</span><span class="param-type">string</span>
        <br>
        <p class="param-description">워크트리를 잠글 때 남긴 이유예요. 이유가 없으면 값이 없어요. 올바른 UTF-8이 아닌 바이트는 U+FFFD로 바뀌어요.</p>
      </li>
      <li class="param-li">
        <span class="param-name">status</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">WorktreeLockStatusType</span>
        <br>
        <p class="param-description">워크트리가 잠겨 있는지를 나타내요.</p>
        <p class="param-description">워크트리의 잠금 상태.</p>
      </li>
    </ul>
  </li>
</ul>

### 에러

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">잠금 상태 확인에 실패하면 오류를 발생시켜요.</p>
  </li>
</ul>

## name {#name}

이 워크트리의 이름을 가져와요.

```ts
name(): string | null;
```

### 반환 값

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">string | null</span>
    <br>
    <p class="param-description">이 워크트리의 이름. 워크트리에 이름이 없으면 <code>null</code>을 반환해요.</p>
  </li>
</ul>

## path {#path}

이 워크트리의 경로를 가져와요.

```ts
path(): string;
```

### 반환 값

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">string</span>
    <br>
    <p class="param-description">이 워크트리의 경로.</p>
  </li>
</ul>

## prune {#prune}

워크트리를 정리해요.

```ts
prune(options?: WorktreePruneOptions | null | undefined): void;
```

### 파라미터

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">worktreePruneOptions</span><span class="param-type">WorktreePruneOptions | null</span>
    <br>
    <ul class="param-ul">
      <li class="param-li">
        <span class="param-name">locked</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">잠긴 워크트리를 정리할지 여부를 제어해요. 기본값은 <code>false</code>.</p>
      </li>
      <li class="param-li">
        <span class="param-name">valid</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">유효한 (파일 시스템에 여전히 존재하는) 워크트리를 정리할지 여부를 제어해요. 기본값은 <code>false</code>.</p>
      </li>
      <li class="param-li">
        <span class="param-name">workingTree</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">파일 시스템의 실제 작업 트리를 재귀적으로 제거할지 여부를 제어해요. 기본값은 <code>false</code>.</p>
      </li>
    </ul>
  </li>
</ul>

### 에러

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">정리에 실패하면 오류를 발생시켜요.</p>
  </li>
</ul>

## unlock {#unlock}

워크트리의 잠금을 해제해요.

```ts
unlock(): void;
```

### 에러

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">잠금 해제에 실패하면 오류를 발생시켜요.</p>
  </li>
</ul>

## validate {#validate}

워크트리가 유효한 상태인지 검증해요.

```ts
validate(): void;
```

### 에러

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">워크트리가 유효하지 않은 상태이면 오류를 발생시켜요.</p>
  </li>
</ul>
