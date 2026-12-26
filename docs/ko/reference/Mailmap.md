# Mailmap

## createMailmapFromBuffer {#createMailmapFromBuffer}

문자열의 내용으로 mailmap을 생성해요.

문자열의 형식은 mailmap 파일의 규칙을 따라야 해요:
```
# Comment line (ignored)
Seokju Me <seokju.me@toss.im> Seokju Na <seokju.me@gmail.com>
```

```ts
function createMailmapFromBuffer(content: string): Mailmap;
```

### 파라미터

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">content</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">string</span>
    <br>
    <p class="param-description">mailmap 파일의 내용</p>
  </li>
</ul>

### 반환 값

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Mailmap</span>
    <br>
    <p class="param-description">새로운 mailmap 개체</p>
  </li>
</ul>

### 에러

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">작업이 실패하면 오류</p>
  </li>
</ul>

## addEntry {#addEntry}

새 Mailmap 항목을 추가해요.

작성자/커미터(`replace_name` 및 `replace_email`로 지정)를 지정된 실제 이름 및 이메일에 매핑해요. `replace_email`은 필수이지만 다른 매개변수는 null일 수 있어요.

`replace_name`과 `replace_email`이 모두 제공되면 항목은 두 가지 모두 일치하는 사람에게 적용돼요. `replace_name`만 제공되면 이메일에 관계없이 해당 이름을 가진 모든 사람에게 적용돼요. `replace_email`만 제공되면 이름에 관계없이 해당 이메일을 가진 모든 사람에게 적용돼요.

```ts
addEntry(entry: AddMailmapEntryData): void;
```

### 파라미터

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">entry</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">AddMailmapEntryData</span>
    <br>
    <p class="param-description">Mailmap 항목 데이터.</p>
    <ul class="param-ul">
      <li class="param-li">
        <span class="param-name">realEmail</span><span class="param-type">string</span>
        <br>
      </li>
      <li class="param-li">
        <span class="param-name">realName</span><span class="param-type">string</span>
        <br>
      </li>
      <li class="param-li">
        <span class="param-name">replaceEmail</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">string</span>
        <br>
      </li>
      <li class="param-li">
        <span class="param-name">replaceName</span><span class="param-type">string</span>
        <br>
      </li>
    </ul>
  </li>
</ul>

### 반환 값

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">void</span>
    <br>
  </li>
</ul>

### 에러

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">작업이 실패한 경우 오류.</p>
  </li>
</ul>

## resolveSignature {#resolveSignature}

mailmap을 사용하여 서명을 정규 형식으로 확인해요.

정규 이름과 이메일이 포함된 새 서명을 반환해요.

```ts
resolveSignature(signature: SignaturePayload): Signature;
```

### 파라미터

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">signature</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">SignaturePayload</span>
    <br>
    <p class="param-description">확인할 서명</p>
    <ul class="param-ul">
      <li class="param-li">
        <span class="param-name">email</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">string</span>
        <br>
        <p class="param-description">서명의 이메일.</p>
      </li>
      <li class="param-li">
        <span class="param-name">name</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">string</span>
        <br>
        <p class="param-description">서명의 이름.</p>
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
</ul>

### 반환 값

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Signature</span>
    <br>
    <p class="param-description">정규 이름과 이메일이 포함된 확인된 서명</p>
    <ul class="param-ul">
      <li class="param-li">
        <span class="param-name">email</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">string</span>
        <br>
        <p class="param-description">서명의 이메일.</p>
      </li>
      <li class="param-li">
        <span class="param-name">name</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">string</span>
        <br>
        <p class="param-description">서명의 이름.</p>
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

### 에러

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">작업이 실패한 경우 오류.</p>
  </li>
</ul>
