# notes

이 리포지토리에서 노트용 새 이터레이터를 만들어요.

`notesRef` 인수는 사용할 참조의 표준 이름이고,
기본값은 "refs/notes/commits"예요.

## 시그니처

```ts
class Repository {
  notes(notesRef?: string | null | undefined): Notes;
}
```

### 파라미터

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">notesRef</span><span class="param-type">null | string</span>
    <br>
    <p class="param-description">사용할 참조의 표준 이름이에요.</p>
  </li>
</ul>

### 반환 값

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Notes</span>
    <br>
    <p class="param-description">모든 노트에 대한 이터레이터예요. 각 항목에는 노트의 ID인 <code>noteId</code>와 노트가 달린 객체의 ID인 <code>annotatedId</code>가 있어요. <code>getNote()</code>에는 <code>annotatedId</code>를 넘기세요.</p>
  </li>
</ul>

### 에러

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">노트 트리의 일부를 읽을 수 없으면 이터레이터가 오류를 던지고 끝나요.</p>
  </li>
</ul>

## 예제

```ts
import { openRepository } from 'es-git';

const repo = await openRepository('.');
for (const { annotatedId } of repo.notes()) {
  const note = repo.getNote(annotatedId);
  console.log(annotatedId, note.message());
}
```