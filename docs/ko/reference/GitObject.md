# GitObject

## asCommit {#asCommit}

이 개체를 커밋으로 간주하려고 시도해요.

```ts
asCommit(): Commit | null;
```

### 반환 값

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">null | Commit</span>
    <br>
    <p class="param-description">만약 해당 개체가 실제 커밋이 아니라면 <code>null</code>을 반환해요.</p>
  </li>
</ul>

## describe {#describe}

커밋을 설명해요

이 commitish Git 개체에 대해 describe 연산을 수행해요.

```ts
describe(options?: DescribeOptions | null | undefined): Describe;
```

### 파라미터

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">options</span><span class="param-type">null | DescribeOptions</span>
    <br>
    <p class="param-description">describe 연산에 대한 옵션이에요.</p>
    <ul class="param-ul">
      <li class="param-li">
        <span class="param-name">describeAll</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">참조 조회 전략을 설정해요. git-describe의 <code>--all</code> 옵션처럼 동작해요.</p>
      </li>
      <li class="param-li">
        <span class="param-name">describeTags</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">참조 조회 전략을 설정해요. git-describe의 <code>--tags</code> 옵션처럼 동작해요.</p>
      </li>
      <li class="param-li">
        <span class="param-name">maxCandidatesTags</span><span class="param-type">number</span>
        <br>
        <p class="param-description">태그 후보의 최대 개수예요.</p>
      </li>
      <li class="param-li">
        <span class="param-name">onlyFollowFirstParent</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">일치하는 태그나 참조로부터 거리를 계산할 때, 첫 번째 부모 계보만 따라갈지 여부를 나타내는 값이에요.</p>
      </li>
      <li class="param-li">
        <span class="param-name">pattern</span><span class="param-type">string</span>
        <br>
        <p class="param-description">태그나 참조를 필터링할 때 사용할 패턴 문자열이에요.</p>
      </li>
      <li class="param-li">
        <span class="param-name">showCommitOidAsFallback</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">일치하는 태그나 참조를 찾지 못해 describe 연산이 보통 실패하는 경우에 대한 동작을 결정해요. 이 옵션이 설정되면 실패하는 대신 커밋의 전체 id를 보여줘요.</p>
      </li>
    </ul>
  </li>
</ul>

### 반환 값

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Describe</span>
    <br>
    <p class="param-description">describe 인스턴스예요.</p>
  </li>
</ul>

## id {#id}

리포지토리 개체의 id (SHA1)를 가져와요.

```ts
id(): string;
```

### 반환 값

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">string</span>
    <br>
    <p class="param-description">개체의 ID(SHA1)를 반환해요.</p>
  </li>
</ul>

## peel {#peel}

특정 타입의 개체가 나올 때까지 재귀적으로 개체를 풀어요.

```ts
peel(objType: ObjectType): GitObject;
```

### 파라미터

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">objType</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">ObjectType</span>
    <br>
    <p class="param-description">만약 대상 타입으로 <code>Any</code>를 전달하면, 타입이 바뀔 때까지 (예: 태그인 경우 참조된 개체가 더 이상 태그가 아닐 때까지) 개체를 풀어요.</p>
    <p class="param-description">
  - <code>Any</code> : 모든 종류의 Git 개체<br>
  - <code>Commit</code> : Git 커밋에 해당하는 개체<br>
  - <code>Tree</code> : Git 트리에 해당하는 개체<br>
  - <code>Blob</code> : Git 블롭(blob)에 해당하는 개체<br>
  - <code>Tag</code> : Git 태그에 해당하는 개체
</p>
  </li>
</ul>

### 반환 값

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">GitObject</span>
    <br>
    <p class="param-description">재귀적으로 펼쳐진 Git 개체예요.</p>
  </li>
</ul>

## peelToBlob {#peelToBlob}

블롭이 나올 때까지 재귀적으로 개체를 풀어요.

```ts
peelToBlob(): Blob;
```

### 반환 값

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Blob</span>
    <br>
    <p class="param-description">블롭을 반환해요.</p>
  </li>
</ul>

## peelToCommit {#peelToCommit}

커밋이 나올 때까지 재귀적으로 개체를 풀어요.

```ts
peelToCommit(): Commit;
```

### 반환 값

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Commit</span>
    <br>
    <p class="param-description">커밋을 반환해요.</p>
  </li>
</ul>

## type {#type}

개체의 타입을 가져와요.

```ts
type(): ObjectType | null;
```

### 반환 값

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">null | ObjectType</span>
    <br>
    <p class="param-description">타입을 알 수 없으면 <code>null</code>을 반환해요.</p>
    <p class="param-description">
      - <code>Any</code> : 모든 종류의 Git 개체<br>
      - <code>Commit</code> : Git 커밋에 해당하는 개체<br>
      - <code>Tree</code> : Git 트리에 해당하는 개체<br>
      - <code>Blob</code> : Git 블롭(blob)에 해당하는 개체<br>
      - <code>Tag</code> : Git 태그에 해당하는 개체
    </p>
  </li>
</ul>
