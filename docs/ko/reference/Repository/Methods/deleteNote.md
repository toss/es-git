# deleteNote

개체에 대한 노트를 제거해요.

`notesRef` 인수는 사용할 참조의 정규 이름이에요.
기본값은 "refs/notes/commits"예요.

지정된 id는 노트를 제거할 Git 개체의 Oid예요.

## 시그니처

```ts
class Repository {
  deleteNote(id: string, options?: DeleteNoteOptions | null | undefined): void;
}
```

### 파라미터

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">id</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">string</span>
    <br>
    <p class="param-description">노트를 제거할 Git 개체의 OID예요.</p>
  </li>
  <li class="param-li param-li-root">
    <span class="param-name">options</span><span class="param-type">null | DeleteNoteOptions</span>
    <br>
    <p class="param-description">노트를 삭제하기 위한 옵션이에요.</p>
    <ul class="param-ul">
      <li class="param-li">
        <span class="param-name">author</span><span class="param-type">SignaturePayload</span>
        <br>
        <p class="param-description">노트 커밋 작성자의 서명이에요. 제공하지 않으면 리포지토리의 기본 서명을 사용해요. 리포지토리에 기본 서명이 설정되어 있지 않으면 오류가 발생해요.</p>
        <ul class="param-ul">
          <li class="param-li">
            <span class="param-name">email</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">string</span>
            <br>
            <p class="param-description">서명에 사용되는 이메일이에요.</p>
          </li>
          <li class="param-li">
            <span class="param-name">name</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">string</span>
            <br>
            <p class="param-description">서명에 사용되는 이름이에요.</p>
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
      <li class="param-li">
        <span class="param-name">committer</span><span class="param-type">SignaturePayload</span>
        <br>
        <p class="param-description">노트 커밋 커미터의 서명이에요. 제공하지 않으면 리포지토리의 기본 서명을 사용해요. 리포지토리에 기본 서명이 설정되어 있지 않으면 오류가 발생해요.</p>
        <ul class="param-ul">
          <li class="param-li">
            <span class="param-name">email</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">string</span>
            <br>
            <p class="param-description">서명에 사용되는 이메일이에요.</p>
          </li>
          <li class="param-li">
            <span class="param-name">name</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">string</span>
            <br>
            <p class="param-description">서명에 사용되는 이름이에요.</p>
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
      <li class="param-li">
        <span class="param-name">notesRef</span><span class="param-type">string</span>
        <br>
        <p class="param-description">사용할 참조의 정규 이름이에요. 기본값은 &quot;refs/notes/commits&quot;예요.</p>
      </li>
    </ul>
  </li>
</ul>