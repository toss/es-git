# getMergeBasesMany

Find all merge bases given a list of commits

Given three or more commits, this compares the first one with a hypothetical merge of all the
others, as `getMergeBaseMany` does. A merge base is then not always an ancestor of every commit.

## Signature

```ts
class Repository {
  getMergeBasesMany(oids: string[]): string[];
}
```

### Parameters

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">oids</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">string[]</span>
    <br>
    <p class="param-description">Oids of the commits.</p>
  </li>
</ul>

### Returns

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">string[]</span>
    <br>
    <p class="param-description">OIDs of the merge bases. Empty if the first commit has no common ancestor with any of the others.</p>
  </li>
</ul>