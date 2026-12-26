# Branch

## isValidBranchName {#isValidBranchName}

브랜치 이름이 유효한지 확인해요.

```ts
function isValidBranchName(name: string): boolean;
```

### 파라미터

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">name</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">string</span>
    <br>
    <p class="param-description">유효한지 확인할 브랜치 이름이에요.</p>
  </li>
</ul>

### 반환 값

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">boolean</span>
    <br>
    <p class="param-description">주어진 브랜치 이름이 유효하다면 <code>true</code>를 반환해요.</p>
  </li>
</ul>

## delete {#delete}

기존 브랜치 참조를 삭제해요.

```ts
delete(): void;
```

## findUpstream {#findUpstream}

해당 브랜치의 업스트림을 조회해요.

```ts
findUpstream(): Branch | null;
```

### 반환 값

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">null | Branch</span>
    <br>
    <p class="param-description">이 브랜치의 업스트림이에요. 업스트림이 없으면 <code>null</code>을 반환해요. 업스트림을 설정하지 않았거나, 업스트림이 이 리포지토리에 없거나, 리모트를 URL로 설정했거나, 이 브랜치가 리모트 추적 브랜치인 경우예요.</p>
  </li>
</ul>

### 에러

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">그 밖의 이유로 실패하면 <code>getUpstream</code>과 같은 에러를 던져요. 예: 올바르지 않은 업스트림 이름</p>
  </li>
</ul>

## getUpstream {#getUpstream}

해당 브랜치의 업스트림을 조회해요.

```ts
getUpstream(): Branch;
```

### 반환 값

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Branch</span>
    <br>
    <p class="param-description">이 브랜치의 업스트림이에요.</p>
  </li>
</ul>

### 에러

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">업스트림이 존재하지 않으면 오류를 던져요.</p>
  </li>
</ul>

## isHead {#isHead}

현재 로컬 브랜치가 `HEAD`에 의해 가리켜져 있는지 판단해요.

```ts
isHead(): boolean;
```

### 반환 값

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">boolean</span>
    <br>
    <p class="param-description">현재 로컬 브랜치가 <code>HEAD</code>를 가리키고 있으면 <code>true</code>를 반환해요.</p>
  </li>
</ul>

## name {#name}

주어진 로컬 또는 원격 브랜치의 이름을 반환해요.

```ts
name(): string;
```

### 반환 값

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">string</span>
    <br>
    <p class="param-description">주어진 로컬 또는 원격 브랜치의 이름이에요.</p>
  </li>
</ul>

### 에러

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">이름이 유효한 utf-8이 아니라면 오류가 발생해요.</p>
  </li>
</ul>

## referenceTarget {#referenceTarget}

이 브랜치의 참조가 가리키는 OID를 가져와요.

```ts
referenceTarget(): string | null;
```

### 반환 값

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">null | string</span>
    <br>
    <p class="param-description">이 브랜치의 참조가 가리키는 OID예요.</p>
  </li>
</ul>

## rename {#rename}

기존 로컬 브랜치의 이름을 변경해요.

```ts
rename(newBranchName: string, options?: BranchRenameOptions | null | undefined): Branch;
```

### 파라미터

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">newBranchName</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">string</span>
    <br>
    <p class="param-description">변경할 브랜치 이름이에요.</p>
  </li>
  <li class="param-li param-li-root">
    <span class="param-name">options</span><span class="param-type">null | BranchRenameOptions</span>
    <br>
    <p class="param-description">이름 변경 옵션이에요.</p>
    <ul class="param-ul">
      <li class="param-li">
        <span class="param-name">force</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description"><code>force</code> 옵션이 활성화되지 않았고, 주어진 이름으로 브랜치가 이미 존재하면 이름 변경이 실패해요.</p>
      </li>
    </ul>
  </li>
</ul>

### 반환 값

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Branch</span>
    <br>
    <p class="param-description">이름이 변경된 브랜치에요.</p>
  </li>
</ul>

## setUpstream {#setUpstream}

업스트림을 설정해요.

```ts
setUpstream(upstreamName: string): void;
```

### 파라미터

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">upstreamName</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">string</span>
    <br>
    <p class="param-description">설정할 업스트림 이름이에요.</p>
  </li>
</ul>

## unsetUpstream {#unsetUpstream}

업스트림을 해제해요.

```ts
unsetUpstream(): void;
```
