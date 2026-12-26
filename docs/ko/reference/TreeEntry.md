# TreeEntry

## filemode {#filemode}

트리 항목(tree entry)의 UNIX 파일 속성(attribute)을 가져와요.

```ts
filemode(): number;
```

### 반환 값

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">number</span>
    <br>
    <p class="param-description">트리 항목의 UNIX 파일 속성 값이에요.</p>
  </li>
</ul>

## id {#id}

트리 항목(entry)이 가리키는 개체의 ID를 반환해요.

```ts
id(): string;
```

### 반환 값

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">string</span>
    <br>
    <p class="param-description">트리 항목이 참조하는 개체의 ID예요.</p>
  </li>
</ul>

## name {#name}

트리 항목(tree entry)의 파일 이름을 반환해요.

```ts
name(): string;
```

### 반환 값

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">string</span>
    <br>
    <p class="param-description">트리 항목의 파일 이름이에요.</p>
  </li>
</ul>

### 에러

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">파일 이름이 올바른 UTF-8 형식이 아닐 때 오류를 발생시켜요.</p>
  </li>
</ul>

## toObject {#toObject}

트리 항목(tree entry)을 해당 항목이 가리키는 GitObject로 변환해요.

```ts
toObject(repo: Repository): GitObject;
```

### 파라미터

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">repo</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">Repository</span>
    <br>
    <p class="param-description">이 트리 항목(tree entry)이 속한 리포지토리예요.</p>
  </li>
</ul>

### 반환 값

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">GitObject</span>
    <br>
    <p class="param-description">이 항목이 가리키고 있는 Git 개체예요.</p>
  </li>
</ul>

## type {#type}

트리 항목이 가리키는 개체의 타입을 가져와요.

```ts
type(): ObjectType | null;
```

### 반환 값

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">null | ObjectType</span>
    <br>
    <p class="param-description">항목이 가리키는 개체의 타입이에요.</p>
    <p class="param-description">- <code>Any</code> : 모든 종류의 Git 개체<br>- <code>Commit</code> : Git 커밋(commit)에 해당하는 개체<br>- <code>Tree</code> : Git 트리(tree)에 해당하는 개체<br>- <code>Blob</code> : Git 블롭(blob)에 해당하는 개체<br>- <code>Tag</code> : Git 태그(tag)에 해당하는 개체</p>
  </li>
</ul>
