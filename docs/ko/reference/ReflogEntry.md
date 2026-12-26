# ReflogEntry

## committer {#committer}

이 reflog 항목의 커미터를 가져와요.

```ts
committer(): Signature;
```

### 반환 값

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Signature</span>
    <br>
    <p class="param-description">이 reflog 항목의 커미터 서명</p>
    <ul class="param-ul">
      <li class="param-li">
        <span class="param-name">email</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">string</span>
        <br>
        <p class="param-description">서명에 있는 이메일</p>
      </li>
      <li class="param-li">
        <span class="param-name">name</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">string</span>
        <br>
        <p class="param-description">서명에 있는 이름</p>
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

## message {#message}

이 reflog 항목의 메시지를 가져와요.

```ts
message(): string | null;
```

### 반환 값

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">null | string</span>
    <br>
    <p class="param-description">이 reflog 항목의 메시지. 메시지가 없으면 <code>null</code>을 반환해요.</p>
  </li>
</ul>

### 에러

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">메시지가 유효한 utf-8이 아니면 오류를 throw해요.</p>
  </li>
</ul>

## newId {#newId}

이 reflog 항목의 새 개체 ID(SHA1)를 가져와요.

```ts
newId(): string;
```

### 반환 값

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">string</span>
    <br>
    <p class="param-description">이 reflog 항목의 새 개체 ID(SHA1)</p>
  </li>
</ul>

## oldId {#oldId}

이 reflog 항목의 이전 개체 ID(SHA1)를 가져와요.

```ts
oldId(): string;
```

### 반환 값

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">string</span>
    <br>
    <p class="param-description">이 reflog 항목의 이전 개체 ID(SHA1)</p>
  </li>
</ul>
