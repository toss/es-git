# 상태

`git status`처럼 어떤 파일이 바뀌었는지 보려면 [`statuses()`](../reference/Repository/Methods/statuses.md)를 사용해요. `HEAD`와 인덱스, 인덱스와 작업 디렉토리를 비교해서 달라진 경로마다 항목을 돌려줘요.

```ts
import { openRepository } from 'es-git';

const repo = await openRepository('/path/to/repo');
const statuses = repo.statuses();

for (const entry of statuses.iter()) {
  const status = entry.status();
  if (status.indexModified) {
    console.log(`staged:   ${entry.path()}`);
  }
  if (status.wtModified) {
    console.log(`modified: ${entry.path()}`);
  }
  if (status.wtNew) {
    console.log(`new:      ${entry.path()}`);
  }
}
```

옵션 없이 호출하면 추적하지 않는 파일(추적하지 않는 디렉토리 안의 파일 포함)과 무시된 파일도 함께 알려주고, 이름 변경은 감지하지 않아요.

## 알려줄 항목 고르기

[`StatusOptions`](../reference/Repository/Methods/statuses.md)를 넘기면 이 동작을 바꿀 수 있어요. 아래 예제는 `src/` 아래만 보고, 무시된 파일은 빼요.

```ts
const statuses = repo.statuses({ pathspecs: ['src/*'], includeIgnored: false });
console.log([...statuses.iter()].map(entry => entry.path()));
```

이름이 바뀐 파일을 찾으려면 이름 변경 감지를 켜요. 이때는 `pathspecs`를 빼요. 일치하는 경로 안팎으로 옮긴 파일은 한쪽만 일치해서 이름 변경으로 보이지 않아요.

```ts
const statuses = repo.statuses({
  renamesHeadToIndex: true,
  renamesIndexToWorkdir: true,
});

for (const entry of statuses.iter()) {
  const { indexRenamed, wtRenamed } = entry.status();
  if (indexRenamed) {
    const delta = entry.headToIndex();
    console.log(`renamed: ${delta?.oldFile().path()} -> ${delta?.newFile().path()}`);
  }
  if (wtRenamed) {
    const delta = entry.indexToWorkdir();
    console.log(`renamed: ${delta?.oldFile().path()} -> ${delta?.newFile().path()}`);
  }
}
```

`show`를 `'Index'`로 두면 스테이징된 변경만, `'Workdir'`로 두면 스테이징되지 않은 변경만 알려줘요.

```ts
const staged = repo.statuses({ show: 'Index' });
console.log(staged.len()); // 스테이징된 변경이 있는 파일 수
```
