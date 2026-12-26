# Tree

## asObject {#asObject}

이 트리를 `GitObject` 타입으로 변환해 사용할 수 있게 해요.

```ts
asObject(): GitObject;
```

### 반환 값

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">GitObject</span>
    <br>
    <p class="param-description">Git 개체예요.</p>
  </li>
</ul>

## get {#get}

트리에서 특정 위치의 트리 항목을 찾아와요.

```ts
get(index: number): TreeEntry | null;
```

### 파라미터

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">index</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">number</span>
    <br>
    <p class="param-description">가져오려는 트리 항목의 위치(인덱스)입니다.</p>
  </li>
</ul>

### 반환 값

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">null | TreeEntry</span>
    <br>
    <p class="param-description">해당 위치에 존재하는 트리 항목이에요. 해당 위치에 항목이 없으면 <code>null</code>이 반환돼요.</p>
  </li>
</ul>

## getId {#getId}

SHA 값을 이용해 트리 항목을 찾아와요.

```ts
getId(id: string): TreeEntry | null;
```

### 파라미터

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">id</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">string</span>
    <br>
    <p class="param-description">트리 항목의 SHA 값이에요.</p>
  </li>
</ul>

### 반환 값

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">null | TreeEntry</span>
    <br>
    <p class="param-description">지정된 SHA(ID)를 갖는 트리 항목이에요. 해당 ID를 가진 항목이 없다면 <code>null</code>이 반환돼요.</p>
  </li>
</ul>

## getName {#getName}

파일 이름을 이용해 트리 항목을 찾아와요.

```ts
getName(filename: string): TreeEntry | null;
```

### 파라미터

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">filename</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">string</span>
    <br>
    <p class="param-description">찾아올 트리 항목의 파일 이름이에요.</p>
  </li>
</ul>

### 반환 값

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">null | TreeEntry</span>
    <br>
    <p class="param-description">주어진 파일 이름에 해당하는 트리 항목이에요. 일치하는 항목이 없으면 <code>null</code>이 반환돼요.</p>
  </li>
</ul>

## getPath {#getPath}

상대 경로를 사용하여 트리 또는 하위 트리에 포함된 트리 항목을 가져와요.

```ts
getPath(path: string): TreeEntry | null;
```

### 파라미터

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">path</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">string</span>
    <br>
    <p class="param-description">트리 항목의 상대 경로예요.</p>
  </li>
</ul>

### 반환 값

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">null | TreeEntry</span>
    <br>
    <p class="param-description">상대 경로와 일치하는 트리 항목이에요. 일치하는 항목이 없으면 <code>null</code>이 반환돼요.</p>
  </li>
</ul>

### 에러

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">항목까지 가는 길에 있는 하위 트리를 읽을 수 없는 경우</p>
  </li>
</ul>

## id {#id}

리포지토리 개체의 ID(SHA1)를 반환해요.

```ts
id(): string;
```

### 반환 값

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">string</span>
    <br>
    <p class="param-description">리포지토리 개체의 ID(SHA1) 값이에요.</p>
  </li>
</ul>

## isEmpty {#isEmpty}

트리에 항목이 비어있는지 확인해요.

```ts
isEmpty(): boolean;
```

### 반환 값

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">boolean</span>
    <br>
    <p class="param-description">트리에 항목이 하나도 없으면 <code>true</code>를 반환하고, 하나라도 있으면 <code>false</code>를 반환해요.</p>
  </li>
</ul>

## iter {#iter}

트리 내 항목들을 순회할 수 있는 반복자(iterator)를 반환해요.

```ts
iter(): TreeIter;
```

### 반환 값

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">TreeIter</span>
    <br>
    <p class="param-description">이 트리의 항목들을 순회하는 반복자(iterator) 객체예요.</p>
  </li>
</ul>

## len {#len}

트리에 포함된 항목(entry)의 개수를 반환해요.

```ts
len(): number;
```

### 반환 값

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">number</span>
    <br>
    <p class="param-description">현재 트리에 포함된 항목들의 개수예요.</p>
  </li>
</ul>

## walk {#walk}

트리(tree)와 해당 서브 트리(subtree)의 각 항목을 전위(pre-order) 또는 후위(post-order) 순서로 순회해요.

```ts
walk(mode: TreeWalkMode, callback: (entry: TreeEntry) => number | 'skip' | 'stop' | null | void): void;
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
