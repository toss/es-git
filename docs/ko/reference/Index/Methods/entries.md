# entries

이 인덱스에 있는 항목들을 순회할 수 있는 iterator를 가져와요.

## 시그니처

```ts
class Index {
  entries(): IndexEntries;
}
```

### 반환 값

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">IndexEntries</span>
    <br>
    <p class="param-description">이 인덱스에 있는 항목들을 순회할 수 있는 iterator를 반환해요.</p>
  </li>
</ul>

### 에러

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">시각을 <code>Date</code>로 나타낼 수 없는 항목에서 이터레이터가 <code>InvalidTime</code> 오류를 던져요. 같은 이터레이터를 다시 순회하면 그다음 항목부터 이어져요.</p>
  </li>
</ul>
