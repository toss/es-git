# getByPath

경로를 기준으로 인덱스 내의 항목 중 하나를 가져와요.

## 시그니처

```ts
class Index {
  getByPath(path: string, stage?: IndexStage | null | undefined): IndexEntry | null;
}
```

### 파라미터

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">path</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">string</span>
    <br>
    <p class="param-description">가져올 항목의 경로를 지정해요.</p>
  </li>
  <li class="param-li param-li-root">
    <span class="param-name">stage</span><span class="param-type">null | IndexStage</span>
    <br>
    <p class="param-description">가져올 인덱스 항목의 스테이지를 설정해요.</p>
    <p class="param-description">- <code>Any</code> : 모든 인덱스 스테이지와 일치.<br>- <code>Normal</code> : 인덱스에 정상적으로 스테이징된 파일.<br>- <code>Ancestor</code> : 충돌 시 조상 측 파일.<br>- <code>Ours</code> : 충돌 시 &quot;우리&quot; 측 파일.<br>- <code>Theirs</code> : 충돌 시 &quot;상대&quot; 측 파일.</p>
  </li>
</ul>

### 반환 값

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">null | IndexEntry</span>
    <br>
    <p class="param-description">Index entry for the path.</p>
    <ul class="param-ul">
      <li class="param-li">
        <span class="param-name">ctime</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">Date</span>
        <br>
        <p class="param-description">파일 메타데이터가 마지막으로 바뀐 시각이에요. 인덱스에 기록된 값이에요.</p>
      </li>
      <li class="param-li">
        <span class="param-name">dev</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">number</span>
        <br>
        <p class="param-description">장치 번호예요. 32비트까지만 저장해요.</p>
      </li>
      <li class="param-li">
        <span class="param-name">fileSize</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">number</span>
        <br>
        <p class="param-description">바이트 단위 크기예요. 32비트까지만 저장해서 4 GiB 이상인 파일은 값이 맞지 않아요.</p>
      </li>
      <li class="param-li">
        <span class="param-name">flags</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">number</span>
        <br>
        <p class="param-description">비트 필드예요. <code>(flags &amp; 0x3000) &gt;&gt; 12</code>는 충돌 스테이지예요. 0은 일반, 1은 공통 조상, 2는 ours, 3은 theirs예요. <code>0x8000</code>은 <code>git update-index --assume-unchanged</code>로 설정돼요.</p>
      </li>
      <li class="param-li">
        <span class="param-name">flagsExtended</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">number</span>
        <br>
        <p class="param-description">비트 필드예요. <code>0x4000</code>은 <code>git update-index --skip-worktree</code>로, <code>0x2000</code>은 <code>git add --intent-to-add</code>로 설정돼요.</p>
      </li>
      <li class="param-li">
        <span class="param-name">gid</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">number</span>
        <br>
        <p class="param-description">파일 소유자의 그룹 ID예요.</p>
      </li>
      <li class="param-li">
        <span class="param-name">id</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">string</span>
        <br>
        <p class="param-description">스테이징된 blob의 ID(SHA1)예요. 서브모듈이면 커밋 ID예요.</p>
      </li>
      <li class="param-li">
        <span class="param-name">ino</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">number</span>
        <br>
        <p class="param-description">inode 번호예요. 32비트까지만 저장해요.</p>
      </li>
      <li class="param-li">
        <span class="param-name">mode</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">number</span>
        <br>
        <p class="param-description">파일 종류와 권한이에요. <code>0o100644</code>(파일), <code>0o100755</code>(실행 파일), <code>0o120000</code>(심볼릭 링크), <code>0o160000</code>(서브모듈) 중 하나예요. 다른 권한 비트는 저장하지 않아요.</p>
      </li>
      <li class="param-li">
        <span class="param-name">mtime</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">Date</span>
        <br>
        <p class="param-description">파일 내용이 마지막으로 바뀐 시각이에요. 인덱스에 기록된 값이에요.</p>
      </li>
      <li class="param-li">
        <span class="param-name">path</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">string</span>
        <br>
        <p class="param-description">이 인덱스 항목의 경로예요. 올바른 UTF-8이 아닌 바이트는 U+FFFD로 바뀌므로 서로 다른 항목의 <code>path</code>가 같을 수 있어요. 이런 항목은 <code>pathBytes</code>로 구분하세요.</p>
      </li>
      <li class="param-li">
        <span class="param-name">pathBytes</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">Uint8Array</span>
        <br>
        <p class="param-description">인덱스에 저장된 그대로의 경로예요. 현재 운영 체제와 관계없이 디렉터리 구분자는 ASCII 슬래시(<code>0x2F</code>)를 사용합니다. 문자열 끝을 나타내는 NUL 문자나 내부에 포함된 NUL 문자는 없으며, 경로 끝에 슬래시가 붙지 않습니다. 대부분의 경우 경로는 유효한 UTF-8이지만, 항상 그렇지는 않습니다. 경로 저장 형식에 대한 자세한 내용은 <a href="https://github.com/git/git/blob/a08a83db2bf27f015bec9a435f6d73e223c21c5e/Documentation/technical/index-format.txt#L107-L124">Git 문서</a>를 참고하세요. 또한, <code>libgit2</code>는 해당 문서에서 설명하는 접두사 압축(prefix compression)을 자동으로 처리합니다.</p>
      </li>
      <li class="param-li">
        <span class="param-name">uid</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">number</span>
        <br>
        <p class="param-description">파일 소유자의 사용자 ID예요.</p>
      </li>
    </ul>
  </li>
</ul>

### 에러

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">항목의 시각을 <code>Date</code>로 나타낼 수 없으면 <code>InvalidTime</code> 오류가 발생해요.</p>
  </li>
</ul>
