# Reflog

## append {#append}

reflog에 새 항목을 추가해요.

```ts
append(newOid: string, committer: SignaturePayload, msg?: string | null | undefined): void;
```

### 파라미터

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">newOid</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">string</span>
    <br>
    <p class="param-description">이 reflog 항목의 새 개체 ID(SHA1)</p>
  </li>
  <li class="param-li param-li-root">
    <span class="param-name">committer</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">SignaturePayload</span>
    <br>
    <p class="param-description">이 reflog 항목의 커미터 서명</p>
    <ul class="param-ul">
      <li class="param-li">
        <span class="param-name">email</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">string</span>
        <br>
        <p class="param-description">서명에 포함된 이메일</p>
      </li>
      <li class="param-li">
        <span class="param-name">name</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">string</span>
        <br>
        <p class="param-description">서명에 포함된 이름</p>
      </li>
      <li class="param-li">
        <span class="param-name">offset</span><span class="param-type">number</span>
        <br>
        <p class="param-description">UTC 기준 동쪽으로 앞선 시간대 오프셋(분 단위)이에요. 예를 들어 <code>+09:00</code>은 <code>540</code>, <code>-05:00</code>은 <code>-300</code>이에요. <code>-899</code>부터 <code>899</code>(<code>-14:59</code>부터 <code>+14:59</code>)까지의 정수여야 해요. <code>timestamp</code>도 생략하면 로컬 시간대의 오프셋을, 그렇지 않으면 <code>0</code>을 기본값으로 써요.</p>
      </li>
      <li class="param-li">
        <span class="param-name">timestamp</span><span class="param-type">number</span>
        <br>
        <p class="param-description">Unix epoch(UTC) 기준 초 단위 시간이에요. <code>0</code>부터 <code>4294967295</code>까지의 정수여야 해요. 기본값은 현재 시각이에요.</p>
      </li>
    </ul>
  </li>
  <li class="param-li param-li-root">
    <span class="param-name">msg</span><span class="param-type">null | string</span>
    <br>
    <p class="param-description">이 reflog 항목의 선택적 메시지</p>
  </li>
</ul>

### 에러

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">OID나 커미터 서명이 유효하지 않거나 추가에 실패하면 오류를 던져요.</p>
  </li>
</ul>

## get {#get}

인덱스로 reflog 항목을 가져와요.

```ts
get(i: number): ReflogEntry | null;
```

### 파라미터

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">i</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">number</span>
    <br>
    <p class="param-description">가져올 항목의 인덱스</p>
  </li>
</ul>

### 반환 값

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">null | ReflogEntry</span>
    <br>
    <p class="param-description">지정한 인덱스의 reflog 항목이에요. 인덱스가 범위를 벗어나면 <code>null</code>을 반환해요.</p>
  </li>
</ul>

## isEmpty {#isEmpty}

reflog가 비어 있는지 확인해요.

```ts
isEmpty(): boolean;
```

### 반환 값

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">boolean</span>
    <br>
    <p class="param-description">reflog가 비어 있으면 <code>true</code>, 그렇지 않으면 <code>false</code>인 값</p>
  </li>
</ul>

## iter {#iter}

reflog 항목에 대한 이터레이터를 만들어요.

```ts
iter(): ReflogIter;
```

### 반환 값

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">ReflogIter</span>
    <br>
    <p class="param-description">reflog 항목에 대한 이터레이터</p>
  </li>
</ul>

### 에러

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">reflog에 접근할 수 없으면 오류를 던져요.</p>
  </li>
</ul>

## len {#len}

reflog의 항목 수를 가져와요.

```ts
len(): number;
```

### 반환 값

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">number</span>
    <br>
    <p class="param-description">reflog의 항목 수</p>
  </li>
</ul>

## remove {#remove}

reflog에서 항목을 제거해요.

```ts
remove(i: number, rewritePreviousEntry?: boolean): void;
```

### 파라미터

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">i</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">number</span>
    <br>
    <p class="param-description">제거할 항목의 인덱스</p>
  </li>
  <li class="param-li param-li-root">
    <span class="param-name">rewritePreviousEntry</span><span class="param-type">null | boolean</span>
    <br>
    <p class="param-description">이전 항목을 다시 쓸지 여부예요. 기본값은 <code>false</code>예요.</p>
  </li>
</ul>

### 에러

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">인덱스가 유효하지 않거나 제거에 실패하면 오류를 던져요.</p>
  </li>
</ul>

## write {#write}

reflog를 디스크에 써요.

```ts
write(): void;
```

### 에러

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">쓰기 실패 시 오류를 던져요.</p>
  </li>
</ul>
