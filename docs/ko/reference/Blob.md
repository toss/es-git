# Blob

## content {#content}

이 블롭의 내용을 가져와요.

```ts
content(): Uint8Array;
```

### 반환 값

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Uint8Array</span>
    <br>
    <p class="param-description">블롭 내용을 반환해요.</p>
  </li>
</ul>

## id {#id}

리포지토리 블롭의 ID(SHA1 해시)를 가져와요.

```ts
id(): string;
```

### 반환 값

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">string</span>
    <br>
    <p class="param-description">블롭의 ID(SHA1 해시)를 반환해요.</p>
  </li>
</ul>

## isBinary {#isBinary}

블롭의 내용이 바이너리 데이터인지 확인해요.

```ts
isBinary(): boolean;
```

### 반환 값

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">boolean</span>
    <br>
    <p class="param-description">블롭의 내용이 바이너리이면 <code>true</code>를 반환해요.</p>
  </li>
</ul>

## size {#size}

이 블롭의 크기(바이트 단위)를 가져와요.

```ts
size(): number;
```

### 반환 값

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">number</span>
    <br>
    <p class="param-description">바이트 단위의 크기를 반환해요.</p>
  </li>
</ul>
