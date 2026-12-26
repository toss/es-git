# Tag

## isValidTagName {#isValidTagName}

태그 이름이 유효한지 확인해요. 즉, 태그 이름이 `refs/tags/`로 시작했을 때 올바른 참조 이름인지, 그리고 추가적인 태그 이름 제한 사항(예: `-`로 시작 불가)을 충족하는지 판단해요.

```ts
function isValidTagName(tagName: string): boolean;
```

### 파라미터

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">tagName</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">string</span>
    <br>
    <p class="param-description">유효성을 검사할 태그 이름이에요.</p>
  </li>
</ul>

### 반환 값

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">boolean</span>
    <br>
    <p class="param-description">태그 이름이 유효하면 <code>true</code>를 반환해요.</p>
  </li>
</ul>

## id {#id}

리포지토리 태그의 id(SHA1)를 가져와요.

```ts
id(): string;
```

### 반환 값

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">string</span>
    <br>
    <p class="param-description">이 태그의 ID(SHA1) 값이에요.</p>
  </li>
</ul>

## message {#message}

태그의 메시지를 가져와요.

```ts
message(): string | null;
```

### 반환 값

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">null | string</span>
    <br>
    <p class="param-description">메시지가 없거나 유효한 UTF-8 형식이 아닌 경우 <code>null</code>을 반환해요.</p>
  </li>
</ul>

## name {#name}

태그의 이름을 가져와요.

```ts
name(): string;
```

### 반환 값

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">string</span>
    <br>
    <p class="param-description">태그의 이름이에요.</p>
  </li>
</ul>

### 에러

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">유효한 UTF-8 형식이 아닐 경우 에러를 발생시켜요.</p>
  </li>
</ul>

## peel {#peel}

태그가 아닌 Git 개체가 나올 때까지 태그를 재귀적으로 벗겨내요.

```ts
peel(): GitObject;
```

### 반환 값

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">GitObject</span>
    <br>
    <p class="param-description">이 태그의 Git 개체를 반환해요.</p>
  </li>
</ul>

## tagger {#tagger}

태그를 작성한 사람(저자)의 정보를 가져와요.

```ts
tagger(): Signature | null;
```

### 반환 값

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">null | Signature</span>
    <br>
    <p class="param-description">저자가 지정되지 않은 경우 <code>null</code>을 반환해요.</p>
    <ul class="param-ul">
      <li class="param-li">
        <span class="param-name">email</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">string</span>
        <br>
        <p class="param-description">저자의 이메일이에요.</p>
      </li>
      <li class="param-li">
        <span class="param-name">name</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">string</span>
        <br>
        <p class="param-description">저자의 이름이에요.</p>
      </li>
      <li class="param-li">
        <span class="param-name">offset</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">number</span>
        <br>
        <p class="param-description">UTC 기준 동쪽으로 앞선 시간대 오프셋(분 단위)이에요. 예를 들어 <code>+09:00</code>은 <code>540</code>, <code>-05:00</code>은 <code>-300</code>이에요.</p>
      </li>
      <li class="param-li">
        <span class="param-name">timestamp</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">number</span>
        <br>
        <p class="param-description">Unix epoch(UTC) 기준 초 단위 시간이에요.</p>
      </li>
    </ul>
  </li>
</ul>

## target {#target}

태그가 가리키는 Git 개체를 가져와요.

이 메서드는 주어진 개체를 리포지토리에서 조회하고 반환해요.

```ts
target(): GitObject;
```

### 반환 값

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">GitObject</span>
    <br>
    <p class="param-description">태그가 가리키는 Git 개체예요.</p>
  </li>
</ul>

## targetId {#targetId}

태그가 가리키는 Git 개체의 OID를 가져와요.

```ts
targetId(): string;
```

### 반환 값

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">string</span>
    <br>
    <p class="param-description">태그가 가리키는 Git 개체의 OID예요.</p>
  </li>
</ul>

## targetType {#targetType}

태그가 가리키는 Git 개체의 타입을 가져와요.

```ts
targetType(): ObjectType | null;
```

### 반환 값

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">null | ObjectType</span>
    <br>
    <p class="param-description">태그가 가리키는 Git 개체의 타입이에요.</p>
    <p class="param-description">- <code>Any</code> : 모든 종류의 Git 개체<br>- <code>Commit</code> : Git 커밋에 해당하는 개체<br>- <code>Tree</code> : Git 트리에 해당하는 개체<br>- <code>Blob</code> : Git 블롭에 해당하는 개체<br>- <code>Tag</code> : Git 태그에 해당하는 개체</p>
  </li>
</ul>
