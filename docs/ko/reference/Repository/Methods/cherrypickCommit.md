# cherrypickCommit

`ourCommit`에 대해 `cherrypickCommit`의 체리픽을 적용하고, 그 결과로 생성되는 Index를 반환해요.
작업 디렉터리나 리포지토리 상태는 수정하지 않아요.
이 메서드는 디스크에 어떤 변경도 기록하지 않고 HEAD도 업데이트하지 않아요.
실제로 적용하지 않고도 체리픽 결과가 어떻게 보일지 계산하는 데 유용해요.

## 시그니처

```ts
class Repository {
  cherrypickCommit(
    cherrypickCommit: Commit,
    ourCommit: Commit,
    options?: CherrypickCommitOptions | undefined | null,
  ): Index;
}
```

### 파라미터

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">cherrypickCommit</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">Commit</span>
    <br>
    <p class="param-description">체리픽할 커밋</p>
  </li>
  <li class="param-li param-li-root">
    <span class="param-name">ourCommit</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">Commit</span>
    <br>
    <p class="param-description">체리픽을 적용할 대상 커밋(보통 HEAD)</p>
  </li>
  <li class="param-li param-li-root">
    <span class="param-name">options</span><span class="param-type">CherrypickCommitOptions | null</span>
    <br>
    <p class="param-description">체리픽 옵션</p>
    <ul class="param-ul">
      <li class="param-li">
        <span class="param-name">mainline</span><span class="param-type">number</span>
        <br>
        <p class="param-description">병합 커밋의 부모 번호(1부터 시작). 병합이 이 부모를 기준으로 만든 변경사항을 적용해요. main에 병합한 브랜치라면 <code>1</code>이 main이므로, <code>1</code>을 넘기면 브랜치의 변경사항을 적용해요.</p>
      </li>
      <li class="param-li">
        <span class="param-name">mergeOptions</span><span class="param-type">MergeOptions</span>
        <br>
        <p class="param-description">병합 충돌 해결 옵션.</p>
        <ul class="param-ul">
          <li class="param-li">
            <span class="param-name">diff3Style</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">diff3 스타일 파일 생성 여부.</p>
          </li>
          <li class="param-li">
            <span class="param-name">failOnConflict</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">충돌 발생 시 충돌 해결을 계속 시도하지 않고 즉시 종료 여부.</p>
          </li>
          <li class="param-li">
            <span class="param-name">fileFavor</span><span class="param-type">FileFavor</span>
            <br>
            <p class="param-description">충돌 해결 시 우선할 측면 지정.</p>
          </li>
          <li class="param-li">
            <span class="param-name">findRenames</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">파일 이름 변경 감지 여부.</p>
          </li>
          <li class="param-li">
            <span class="param-name">ignoreWhitespace</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">모든 공백 무시 여부.</p>
          </li>
          <li class="param-li">
            <span class="param-name">ignoreWhitespaceChange</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">공백 양의 변경 무시 여부.</p>
          </li>
          <li class="param-li">
            <span class="param-name">ignoreWhitespaceEol</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">줄 끝 공백 무시 여부.</p>
          </li>
          <li class="param-li">
            <span class="param-name">minimal</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">최소 diff를 찾기 위해 추가 시간 투입 여부.</p>
          </li>
          <li class="param-li">
            <span class="param-name">noRecursive</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">병합할 커밋에 여러 병합 베이스가 있는 경우, 여러 병합 베이스를 병합하여 재귀적 병합 베이스를 구성하지 않고 단순히 첫 번째 베이스를 사용 여부.</p>
          </li>
          <li class="param-li">
            <span class="param-name">patience</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">&quot;patience diff&quot; 알고리즘 사용 여부.</p>
          </li>
          <li class="param-li">
            <span class="param-name">recursionLimit</span><span class="param-type">number</span>
            <br>
            <p class="param-description">크리스크로스 병합 시 가상 병합 베이스를 구성하기 위해 공통 조상을 병합하는 최대 횟수. 이 한도에 도달하면 다음 조상은 병합 시도 없이 그대로 사용돼요. 기본값은 무제한.</p>
          </li>
          <li class="param-li">
            <span class="param-name">renameThreshold</span><span class="param-type">number</span>
            <br>
            <p class="param-description">파일 이름 변경으로 간주하는 유사도 (기본값 50).</p>
          </li>
          <li class="param-li">
            <span class="param-name">simplifyAlnum</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">간소화된 diff 파일을 위해 영숫자가 아닌 영역 압축 여부.</p>
          </li>
          <li class="param-li">
            <span class="param-name">skipReuc</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">생성된 인덱스에 REUC 확장을 쓰지 않을지 여부.</p>
          </li>
          <li class="param-li">
            <span class="param-name">standardStyle</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">표준 충돌 병합 파일 생성 여부.</p>
          </li>
          <li class="param-li">
            <span class="param-name">targetLimit</span><span class="param-type">number</span>
            <br>
            <p class="param-description">이름 변경 감지를 위해 검사할 최대 유사도 소스 수 (기본값 200). 이름 변경 후보(추가/삭제 쌍)의 수가 이 값보다 크면 부정확한 이름 변경 감지가 중단돼요. 이 설정은 <code>merge.renameLimit</code> 구성 값을 재정의해요.</p>
          </li>
        </ul>
      </li>
    </ul>
  </li>
</ul>

### 반환 값

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Index</span>
    <br>
    <p class="param-description">인덱스 결과</p>
  </li>
</ul>

### 에러

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">체리픽 커밋이 머지인데 <code>mainline</code>을 지정하지 않은 경우예요.</p>
  </li>
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">충돌이 있고 <code>mergeOptions.failOnConflict</code>가 <code>true</code>인 경우예요. 그 외에는 반환된 인덱스에 충돌이 들어 있어요.</p>
  </li>
</ul>

## 예제

```ts
// This is an example for cherrypick_commit
import { openRepository } from "es-git";

const repo = await openRepository("./path/to/repo");
const cherry = repo.getCommit("cherrypick-commit");
const target = repo.getCommit("onto-commit");

// Returns the Index resulting from the cherrypick in memory,
// without affecting HEAD or the working tree.
const idx = repo.cherrypickCommit(cherry, target);

// For a merge commit, `mainline` says which parent to use as the baseline (1 or 2).
const merge = repo.getCommit("merge-commit");
const mergeIdx = repo.cherrypickCommit(merge, target, { mainline: 1 });

// You can check for conflicts with idx.hasConflicts()
```