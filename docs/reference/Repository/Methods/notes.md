# notes

Creates a new iterator for notes in this repository.

The `notesRef` argument is the canonical name of the reference to use,
defaulting to "refs/notes/commits".

## Signature

```ts
class Repository {
  notes(notesRef?: string | null | undefined): Notes;
}
```

### Parameters

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">notesRef</span><span class="param-type">string | null</span>
    <br>
    <p class="param-description">The canonical name of the reference to use.</p>
  </li>
</ul>

### Returns

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Notes</span>
    <br>
    <p class="param-description">Iterator of all notes. Each item has the  <code>noteId</code>  of the note and the  <code>annotatedId</code>  of the object that the<br>note is on.  <code>getNote()</code>  takes the  <code>annotatedId</code> .</p>
  </li>
</ul>

### Errors

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">The iterator throws an error and ends if a part of the notes tree cannot be read.</p>
  </li>
</ul>

## Examples

```ts
import { openRepository } from 'es-git';

const repo = await openRepository('.');
for (const { annotatedId } of repo.notes()) {
  const note = repo.getNote(annotatedId);
  console.log(annotatedId, note.message());
}
```