# type

개체의 타입을 가져와요.

## 시그니처

```ts
class GitObject {
  type(): ObjectType | null;
}
```

### 반환 값

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">null | ObjectType</span>
    <br>
    <p class="param-description">타입을 알 수 없으면 <code>null</code>을 반환해요.</p>
    <p class="param-description">
      - <code>any</code> : 모든 종류의 Git 개체<br>
      - <code>commit</code> : Git 커밋에 해당하는 개체<br>
      - <code>tree</code> : Git 트리에 해당하는 개체<br>
      - <code>blob</code> : Git 블롭(blob)에 해당하는 개체<br>
      - <code>tag</code> : Git 태그에 해당하는 개체
    </p>
  </li>
</ul>