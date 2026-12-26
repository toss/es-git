# DiffFile

## exists {#exists}

해당 쪽의 파일이 존재하면 `true`를 반환해요.

```ts
exists(): boolean;
```

### 반환 값

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">boolean</span>
    <br>
    <p class="param-description">파일이 존재하면 <code>true</code>를 반환해요.</p>
  </li>
</ul>

## id {#id}

해당 항목의 Oid를 반환해요.

만약 이 항목이 diff의 존재하지 않는 쪽을 나타낸다면 (예: `Added` delta의 `oldFile`), 반환되는 oid는 0으로 채워져 있어요.

```ts
id(): string;
```

### 반환 값

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">string</span>
    <br>
    <p class="param-description">Oid를 반환해요.</p>
  </li>
</ul>

## isBinary {#isBinary}

```ts
isBinary(): boolean;
```

### 반환 값

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">boolean</span>
    <br>
    <p class="param-description">파일이 바이너리 데이터로 처리되는 경우, <code>true</code>를 반환해요.</p>
  </li>
</ul>

## isValidId {#isValidId}

```ts
isValidId(): boolean;
```

### 반환 값

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">boolean</span>
    <br>
    <p class="param-description"><code>id</code> 값이 올바르면 <code>true</code>를 반환해요.</p>
  </li>
</ul>

## mode {#mode}

```ts
mode(): FileMode;
```

### 반환 값

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">FileMode</span>
    <br>
    <p class="param-description">파일 모드를 반환해요.</p>
  </li>
</ul>

## path {#path}

```ts
path(): string | null;
```

### 반환 값

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">null | string</span>
    <br>
    <p class="param-description">리포지토리의 작업 디렉터리를 기준으로 한 항목의 경로를 반환해요.</p>
  </li>
</ul>

## size {#size}

```ts
size(): number;
```

### 반환 값

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">number</span>
    <br>
    <p class="param-description">항목의 크기를 바이트 단위로 반환해요.</p>
  </li>
</ul>
