# Reference

## isValidReferenceName {#isValidReferenceName}

Ensure the reference name is well-formed.

Validation is performed as if `ReferenceFormat.AllowOnelevel`
was given to `normalizeReferenceName`  No normalization is performed, however.

```ts
function isValidReferenceName(refname: string): boolean;
```

### Parameters

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">refname</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">string</span>
    <br>
    <p class="param-description">Reference name to check if it is valid.</p>
  </li>
</ul>

### Returns

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">boolean</span>
    <br>
    <p class="param-description">Returns <code>true</code> if reference name is valid.</p>
  </li>
</ul>

### Examples

```ts
import { isValidReferenceName } from 'es-git';

console.assert(isValidReferenceName("HEAD"));
console.assert(isValidReferenceName("refs/heads/main"));

// But:
console.assert(!isValidReferenceName("main"));
console.assert(!isValidReferenceName("refs/heads/*"));
console.assert(!isValidReferenceName("foo//bar"));
```

## normalizeReferenceName {#normalizeReferenceName}

Normalize reference name and check validity.

This will normalize the reference name by collapsing runs of adjacent
slashes between name components into a single slash. It also validates
the name according to the following rules:

1. If `ReferenceFormat.AllowOnelevel` is given, the name may
   contain only capital letters and underscores, and must begin and end
   with a letter. (e.g. "HEAD", "ORIG_HEAD").
2. The flag `ReferenceFormat.RefspecShorthand` has an effect
   only when combined with `ReferenceFormat.AllowOnelevel`. If
   it is given, "shorthand" branch names (i.e. those not prefixed by
   `refs/`, but consisting of a single word without `/` separators)
   become valid. For example, "main" would be accepted.
3. If `ReferenceFormat.RefspecPattern` is given, the name may
   contain a single `*`, for a pathname component or a part of one (e.g.
   `foo/*/bar`, `foo/bar*`).
4. Names prefixed with "refs/" can be almost anything. You must avoid
   the characters '~', '^', ':', '\\', '?', '[', and '*', and the
   sequences ".." and "@{" which have special meaning to revparse.

```ts
function normalizeReferenceName(refname: string, format?: number | null | undefined): string | null;
```

### Parameters

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">refname</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">string</span>
    <br>
    <p class="param-description">Reference name to normalize.</p>
  </li>
  <li class="param-li param-li-root">
    <span class="param-name">format</span><span class="param-type">number | null</span>
    <br>
    <p class="param-description">Reference format flags which used for normalize.</p>
  </li>
</ul>

### Returns

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">string | null</span>
    <br>
    <p class="param-description">If the reference passes validation, it is returned in normalized form,<br>otherwise an <code>null</code> is returned.</p>
  </li>
</ul>

### Examples

```ts
import { normalizeReferenceName, ReferenceFormat } from 'es-git';

console.assert(
  normalizeReferenceName('foo//bar'),
  'foo/bar'
);
console.assert(
  normalizeReferenceName(
    'HEAD',
    ReferenceFormat.AllowOnelevel
  ),
  'HEAD'
);
console.assert(
  normalizeReferenceName(
    'refs/heads/*',
    ReferenceFormat.RefspecPattern
  ),
  'refs/heads/*'
);
console.assert(
  normalizeReferenceName(
    'main',
    ReferenceFormat.AllowOnelevel | ReferenceFormat.RefspecShorthand
  ),
  'main'
);
```

## delete {#delete}

Delete an existing reference.

This method works for both direct and symbolic references. The reference
will be immediately removed on disk.

```ts
delete(): void;
```

### Errors

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">This method will throws an error if the reference has changed from the<br>time it was looked up.</p>
  </li>
</ul>

## isBranch {#isBranch}

Check if a reference is a local branch.

```ts
isBranch(): boolean;
```

### Returns

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">boolean</span>
    <br>
    <p class="param-description">Returns <code>true</code> if a reference is a local branch.</p>
  </li>
</ul>

## isNote {#isNote}

Check if a reference is a note.

```ts
isNote(): boolean;
```

### Returns

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">boolean</span>
    <br>
    <p class="param-description">Returns <code>true</code> if a reference is a note.</p>
  </li>
</ul>

## isRemote {#isRemote}

Check if a reference is a remote tracking branch.

```ts
isRemote(): boolean;
```

### Returns

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">boolean</span>
    <br>
    <p class="param-description">Returns <code>true</code> if a reference is a remote tracking branch.</p>
  </li>
</ul>

## isTag {#isTag}

Check if a reference is a tag.

```ts
isTag(): boolean;
```

### Returns

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">boolean</span>
    <br>
    <p class="param-description">Returns <code>true</code> if a reference is a tag.</p>
  </li>
</ul>

## name {#name}

Get the full name of a reference.

```ts
name(): string;
```

### Returns

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">string</span>
    <br>
    <p class="param-description">Full name of a reference.</p>
  </li>
</ul>

### Errors

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">Throws error if the name is not valid utf-8.</p>
  </li>
</ul>

## peelToTree {#peelToTree}

Peel a reference to a tree.

This method recursively peels the reference until it reaches
a tree.

```ts
peelToTree(): Tree;
```

### Returns

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Tree</span>
    <br>
    <p class="param-description">Peeled <code>Tree</code> of this reference.</p>
  </li>
</ul>

## rename {#rename}

Rename an existing reference.

This method works for both direct and symbolic references.

```ts
rename(newName: string, options?: RenameReferenceOptions | null | undefined): Reference;
```

### Parameters

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">newName</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">string</span>
    <br>
    <p class="param-description">Name to rename an existing reference.</p>
  </li>
  <li class="param-li param-li-root">
    <span class="param-name">options</span><span class="param-type">RenameReferenceOptions | null</span>
    <br>
    <p class="param-description">Options to rename an existing reference.</p>
    <ul class="param-ul">
      <li class="param-li">
        <span class="param-name">force</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">If the force flag is not enabled, and there&#39;s already a reference with the given name, the renaming will fail.</p>
      </li>
      <li class="param-li">
        <span class="param-name">logMessage</span><span class="param-type">string</span>
        <br>
      </li>
    </ul>
  </li>
</ul>

### Returns

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Reference</span>
    <br>
    <p class="param-description">Renamed reference.</p>
  </li>
</ul>

## resolve {#resolve}

Resolve a symbolic reference to a direct reference.

This method iteratively peels a symbolic reference until it resolves to
a direct reference to an OID.

If a direct reference is passed as an argument, a copy of that
reference is returned.

```ts
resolve(): Reference;
```

### Returns

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Reference</span>
    <br>
    <p class="param-description">Resolved reference.</p>
  </li>
</ul>

## shorthand {#shorthand}

Get the full shorthand of a reference.

This will transform the reference name into a name "human-readable"
version. If no shortname is appropriate, it will return the full name.

```ts
shorthand(): string;
```

### Returns

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">string</span>
    <br>
    <p class="param-description">Full shorthand of a reference.</p>
  </li>
</ul>

### Errors

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">Throws error if the shorthand is not valid utf-8.</p>
  </li>
</ul>

## symbolicTarget {#symbolicTarget}

Get full name to the reference pointed to by a symbolic reference.

Only available if the reference is symbolic.

```ts
symbolicTarget(): string | null;
```

### Returns

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">string | null</span>
    <br>
    <p class="param-description">Full name of the reference pointed to by a symbolic reference.</p>
  </li>
</ul>

## target {#target}

Get the OID pointed to by a direct reference.

Only available if the reference is direct (i.e. an object id reference,
not a symbolic one).

```ts
target(): string | null;
```

### Returns

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">string | null</span>
    <br>
    <p class="param-description">OID pointed to by a direct reference.</p>
  </li>
</ul>

## targetPeel {#targetPeel}

Return the peeled OID target of this reference.

Only a reference to an annotated tag that git has packed (`git pack-refs`) has
one. For a new tag this is `null` as well; use `peel()` of the
`Tag` instead.

```ts
targetPeel(): string | null;
```

### Returns

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">string | null</span>
    <br>
    <p class="param-description">Peeled OID of this reference.</p>
  </li>
</ul>

## type {#type}

Get the reference type of a reference.

```ts
type(): ReferenceType | null;
```

### Returns

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">ReferenceType | null</span>
    <br>
    <p class="param-description">Returns <code>null</code> if the type is unknown.</p>
    <p class="param-description">- <code>Direct</code> : A reference which points at an object id.<br>- <code>Symbolic</code> : A reference which points at another reference.</p>
  </li>
</ul>
