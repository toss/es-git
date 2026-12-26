# Statuses

## get {#get}

Gets a status entry from this list at the specified index.

```ts
get(index: number): StatusEntry | null;
```

### Parameters

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">index</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">number</span>
    <br>
    <p class="param-description">Index of the status entry to get.</p>
  </li>
</ul>

### Returns

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">StatusEntry | null</span>
    <br>
    <p class="param-description">A status entry from this list at the specified index. Returns <code>null</code> if the status<br>entry does not exist.</p>
  </li>
</ul>

## isEmpty {#isEmpty}

```ts
isEmpty(): boolean;
```

### Returns

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">boolean</span>
    <br>
    <p class="param-description">Return <code>true</code> if there is no status entry in this list.</p>
  </li>
</ul>

## len {#len}

Gets the count of status entries in this list.

```ts
len(): number;
```

### Returns

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">number</span>
    <br>
    <p class="param-description">If there are no changes in status (according to the options given<br>when the status list was created), this should return 0.</p>
  </li>
</ul>
