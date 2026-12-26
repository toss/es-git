# Revwalk

## hide {#hide}

Mark a commit as not of interest to this revwalk.

```ts
hide(oid: string): this;
```

### Parameters

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">oid</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">string</span>
    <br>
    <p class="param-description">Marked commit OID as not of interest of this revwalk.</p>
  </li>
</ul>

## hideGlob {#hideGlob}

Hide matching references.

The OIDs pointed to by the references that match the given glob pattern
and their ancestors will be hidden from the output on the revision walk.

```ts
hideGlob(glob: string): this;
```

### Parameters

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">glob</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">string</span>
    <br>
    <p class="param-description">A leading &#39;refs/&#39; is implied if not present as well as a trailing <code>/ \ *</code> if the glob lacks &#39;?&#39;, &#39; \ *&#39; or &#39;[&#39;. Any references matching this glob which do not point to a commitish will be ignored.</p>
  </li>
</ul>

## hideHead {#hideHead}

Hide the repository's HEAD.

```ts
hideHead(): this;
```

## hideRef {#hideRef}

Hide the OID pointed to by a reference.

```ts
hideRef(reference: string): this;
```

### Parameters

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">reference</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">string</span>
    <br>
    <p class="param-description">The reference must point to a commitish.</p>
  </li>
</ul>

## iter {#iter}

Returns an iterator over the commit IDs of this revwalk.

The iterator advances this revwalk: `next()` and the iterator share the
same position. A `Revwalk` is itself iterable, so `for (const oid of revwalk)`
is equivalent to `for (const oid of revwalk.iter())`.

```ts
iter(): RevwalkIter;
```

### Returns

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">RevwalkIter</span>
    <br>
    <p class="param-description">Iterator over commit IDs. It throws if the walk fails.</p>
  </li>
</ul>

### Examples

```ts
import { openRepository } from 'es-git';

const repo = await openRepository('.');
for (const oid of repo.revwalk().pushHead()) {
  console.log(oid);
}
```

## push {#push}

Mark a commit to start traversal from.

The given OID must belong to a commitish on the walked repository.

The given commit will be used as one of the roots when starting the
revision walk. At least one commit must be pushed onto the walker before
a walk can be started.

```ts
push(oid: string): this;
```

### Parameters

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">oid</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">string</span>
    <br>
    <p class="param-description">OID which belong to a commitish on the walked repository.</p>
  </li>
</ul>

## pushGlob {#pushGlob}

Push matching references.

The OIDs pointed to by the references that match the given glob pattern
will be pushed to the revision walker.

```ts
pushGlob(glob: string): this;
```

### Parameters

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">glob</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">string</span>
    <br>
    <p class="param-description">A leading &#39;refs/&#39; is implied if not present as well as a trailing <code>/ \ *</code> if the glob lacks &#39;?&#39;, &#39; \ *&#39; or &#39;[&#39;. Any references matching this glob which do not point to a commitish will be ignored.</p>
  </li>
</ul>

## pushHead {#pushHead}

Push the repository's HEAD.

```ts
pushHead(): this;
```

## pushRange {#pushRange}

Push and hide the respective endpoints of the given range.

```ts
pushRange(range: string): this;
```

### Parameters

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">range</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">string</span>
    <br>
    <p class="param-description">The range should be of the form <code>&lt;commit&gt;..&lt;commit&gt;</code> where each <code>&lt;commit&gt;</code> is in the form accepted by <code>revparseSingle</code>. The left-hand commit will be hidden and the right-hand commit pushed.</p>
  </li>
</ul>

## pushRef {#pushRef}

Push the OID pointed to by a reference.

```ts
pushRef(reference: string): this;
```

### Parameters

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">reference</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">string</span>
    <br>
    <p class="param-description">The reference must point to a commitish.</p>
  </li>
</ul>

## reset {#reset}

Reset a revwalk to allow re-configuring it.

The revwalk is automatically reset when iteration of its commits
completes.

```ts
reset(): this;
```

## setSorting {#setSorting}

Set the order in which commits are visited.

```ts
setSorting(sort: number): this;
```

### Parameters

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">sort</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">number</span>
    <br>
    <p class="param-description">Orderings that may be specified for Revwalk iteration. - <code>RevwalkSort.None</code> : Sort the repository contents in no particular ordering. This sorting is arbitrary, implementation-specific, and subject to change at any time. This is the default sorting for new walkers. - <code>RevwalkSort.Topological</code> : Sort the repository contents in topological order (children before parents). This sorting mode can be combined with time sorting. - <code>RevwalkSort.Time</code> : Sort the repository contents by commit time. This sorting mode can be combined with topological sorting. - <code>RevwalkSort.Reverse</code> : Iterate through the repository contents in reverse order. This sorting mode can be combined with any others.</p>
  </li>
</ul>

### Examples

```ts
import { openRepository, RevwalkSort } from 'es-git';

const repo = await openRepository('.');
const revwalk = repo.revwalk();
revwalk.setSorting(RevwalkSort.Time | RevwalkSort.Reverse);
```

## simplifyFirstParent {#simplifyFirstParent}

Simplify the history by first-parent.

No parents other than the first for each commit will be enqueued.

```ts
simplifyFirstParent(): this;
```
