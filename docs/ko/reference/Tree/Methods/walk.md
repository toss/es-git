# walk

트리(tree)와 해당 서브 트리(subtree)의 각 항목을 전위(pre-order) 또는 후위(post-order) 순서로 순회해요.

## 시그니처

```ts
class Tree {
  walk(mode: TreeWalkMode, callback: (entry: TreeEntry) => number | 'skip' | 'stop' | null | void): void;
}
```

### 파라미터

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">mode</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">TreeWalkMode</span>
    <br>
    <p class="param-description">트리를 순회할 때 전위(pre-order) 순회와 후위(post-order) 순회 중 어떤 순서를 사용할지를 결정해요.</p>
    <p class="param-description">
      - <code>PreOrder</code>: 전위(pre-order) 방식으로 트리를 순회해요.<br>
      - <code>PostOrder</code>: 후위(post-order) 방식으로 트리를 순회해요.
    </p>
  </li>

  <li class="param-li param-li-root">
    <span class="param-name">callback</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">(entry: TreeEntry) =&gt; number | &#39;skip&#39; | &#39;stop&#39; | null | void</span>
    <br>
    <p class="param-description">순회 중 각 항목을 방문할 때마다 실행되는 콜백 함수예요. 이 콜백이 반환하는 값에 따라 순회를 계속 진행할지, 건너뛸지 또는 중단할지가 결정돼요.</p>
    <p class="param-description">
      반환 값의 의미는 다음과 같아요:<br>
      - 반환 값 없음, <code>null</code> 또는 <code>0</code>: 순회를 계속 진행<br>
      - <code>&#39;skip&#39;</code> 또는 양수: 현재 항목의 하위로 내려가지 않고 계속 진행<br>
      - <code>&#39;stop&#39;</code>: 순회를 즉시 중단<br>
      - 음수: 순회를 즉시 중단하고 에러 발생<br>
      - 그 외의 값: <code>TypeError</code> 발생
    </p>
    <p class="param-description">
      후위(post-order) 순회에서는 하위 항목을 먼저 방문하므로 건너뛰기가 효과가 없어요.
    </p>
  </li>
</ul>
