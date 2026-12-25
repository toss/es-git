# writeTreeTo

인덱스를 지정한 리포지토리에 트리로 기록해요.

트리 개체를 `repo`에 기록한다는 점을 빼면 `writeTree()`와 같아요. 인덱스가 리포지토리와 연결되어 있지 않아도 되므로, `mergeTrees()`나 `mergeCommits()`의 결과 같은 메모리 내 인덱스에도 사용할 수 있어요.

인덱스에는 충돌 상태인 파일이 없어야 해요.

## 시그니처

```ts
class Index {
  writeTreeTo(repo: Repository): string;
}
```

### 파라미터

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">repo</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">Repository</span>
    <br>
    <p class="param-description">트리 개체를 기록할 리포지토리</p>
  </li>
</ul>

### 반환 값

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">string</span>
    <br>
    <p class="param-description">루트 트리의 개체 ID(SHA1)</p>
  </li>
</ul>

### 에러

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">인덱스에 충돌이 있으면 오류를 발생시켜요.</p>
  </li>
</ul>

## 예제

```ts
import { openRepository } from 'es-git';

const repo = await openRepository('.');
const ours = repo.getCommit(repo.revparseSingle('main'));
const theirs = repo.getCommit(repo.revparseSingle('feature'));

const index = repo.mergeCommits(ours, theirs);
if (!index.hasConflicts()) {
  const tree = repo.getTree(index.writeTreeTo(repo));
}
```
