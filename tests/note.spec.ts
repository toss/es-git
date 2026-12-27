import './no-git-config';
import { describe, expect, it } from 'vitest';
import { openRepository } from '../index';
import { useFixture } from './fixtures';

describe('note', () => {
  const signature = {
    name: 'Seokju Na',
    email: 'seokju.me@toss.im',
  };

  it('get default note ref', async () => {
    const p = await useFixture('commits');
    const repo = await openRepository(p);
    const ref = repo.noteDefaultRef();
    expect(ref).toEqual('refs/notes/commits');
  });

  it('create note', async () => {
    const p = await useFixture('commits');
    const repo = await openRepository(p);
    const noteId = repo.note('a01e9888e46729ef4aa68953ba19b02a7a64eb82', 'this is note', {
      author: signature,
      committer: signature,
    });
    const note = repo.getNote('a01e9888e46729ef4aa68953ba19b02a7a64eb82');
    expect(note.id()).toEqual(noteId);
    expect(note.message()).toEqual('this is note');
  });

  it('delete note', async () => {
    const p = await useFixture('commits');
    const repo = await openRepository(p);
    repo.note('a01e9888e46729ef4aa68953ba19b02a7a64eb82', 'this is note', {
      author: signature,
      committer: signature,
    });
    expect(repo.findNote('a01e9888e46729ef4aa68953ba19b02a7a64eb82')).not.toBeNull();
    repo.deleteNote('a01e9888e46729ef4aa68953ba19b02a7a64eb82', {
      author: signature,
      committer: signature,
    });
    expect(repo.findNote('a01e9888e46729ef4aa68953ba19b02a7a64eb82')).toBeNull();
  });

  it('iterate notes', async () => {
    const p = await useFixture('commits');
    const repo = await openRepository(p);
    const first = repo.note('a01e9888e46729ef4aa68953ba19b02a7a64eb82', 'note1', {
      author: signature,
      committer: signature,
    });
    const second = repo.note('b33e0101b828225f77eeff4dfa31259dcf379002', 'note2', {
      author: signature,
      committer: signature,
    });
    expect([...repo.notes()]).toEqual([
      { noteId: first, annotatedId: 'a01e9888e46729ef4aa68953ba19b02a7a64eb82' },
      { noteId: second, annotatedId: 'b33e0101b828225f77eeff4dfa31259dcf379002' },
    ]);
  });

  const COMMIT = 'a01e9888e46729ef4aa68953ba19b02a7a64eb82';

  it('keeps the author and committer apart', async () => {
    const repo = await openRepository(await useFixture('commits'));
    const [author, committer] = ['Author', 'Committer'].map(name => ({ ...signature, name, timestamp: 1, offset: 60 }));
    repo.note(COMMIT, 'note', { author, committer });
    expect(repo.getNote(COMMIT).author()).toEqual(author);
    expect(repo.getNote(COMMIT).committer()).toEqual(committer);
  });

  it('replaces a note only with force', async () => {
    const repo = await openRepository(await useFixture('commits'));
    const options = { author: signature, committer: signature };
    repo.note(COMMIT, 'first', options);
    expect(() => repo.note(COMMIT, 'second', options)).toThrow(expect.objectContaining({ code: 'Exists' }));
    expect(repo.getNote(COMMIT).message()).toBe('first');
    repo.note(COMMIT, 'second', { ...options, force: true });
    expect(repo.getNote(COMMIT).message()).toBe('second');
  });

  it('keeps the notes of each notesRef apart', async () => {
    const repo = await openRepository(await useFixture('commits'));
    const options = { author: signature, committer: signature };
    const notesRef = 'refs/notes/other';
    repo.note(COMMIT, 'default', options);
    const other = repo.note(COMMIT, 'other', { ...options, notesRef });

    expect(repo.getNote(COMMIT).message()).toBe('default');
    expect(repo.getNote(COMMIT, { notesRef }).message()).toBe('other');
    expect([...repo.notes(notesRef)]).toEqual([{ noteId: other, annotatedId: COMMIT }]);

    repo.deleteNote(COMMIT, { ...options, notesRef });
    expect(repo.findNote(COMMIT, { notesRef })).toBeNull();
    expect(repo.getNote(COMMIT).message()).toBe('default');
  });
});
