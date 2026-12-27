import './no-git-config';
import fs from 'node:fs/promises';
import path from 'node:path';
import { describe, expect, it } from 'vitest';
import { openRepository } from '../index';
import { commitFiles, signature, switchBranch, useFixture } from './fixtures';

async function setup() {
  const p = await useFixture('empty');
  const repo = await openRepository(p);
  const readFile = (name: string) => fs.readFile(path.join(p, name), 'utf8');
  return { p, repo, readFile };
}

/** HEAD is a merge of a commit that adds `a.txt` (first parent) and one that adds `b.txt`. */
async function createMerge() {
  const { p, repo } = await setup();
  const base = repo.head().target()!;
  switchBranch(repo, 'b', base);
  const b = await commitFiles(repo, { 'b.txt': 'B' });
  switchBranch(repo, 'a', base);
  const a = await commitFiles(repo, { 'a.txt': 'A' });
  const merge = await commitFiles(repo, { 'b.txt': 'B' }, 'merge', { updateRef: 'HEAD', parents: [a, b] });
  return { p, repo, merge: repo.getCommit(merge) };
}

/** HEAD changes the same line of `conflict.txt` that `middle` changed before it. */
async function createConflict() {
  const { repo } = await setup();
  await commitFiles(repo, { 'conflict.txt': '1\n2\n3' });
  const middle = await commitFiles(repo, { 'conflict.txt': '1\nA\n3' });
  const last = await commitFiles(repo, { 'conflict.txt': '1\nB\n3' });
  return { repo, middle: repo.getCommit(middle), last: repo.getCommit(last) };
}

describe('revert', () => {
  it.each([
    undefined,
    { mergeOptions: { findRenames: true, failOnConflict: false } },
  ])('restores the content before the commit and leaves HEAD on it, with %j', async options => {
    const { repo, readFile } = await setup();
    await commitFiles(repo, { 'file.txt': 'v1' });
    const second = await commitFiles(repo, { 'file.txt': 'v2' });

    repo.revert(repo.getCommit(second), options);

    expect(await readFile('file.txt')).toBe('v1');
    expect(repo.head().target()).toBe(second);
  });

  it('removes a file that the commit added', async () => {
    const { p, repo, readFile } = await setup();
    await commitFiles(repo, { 'existing.txt': 'existing' });
    const added = await commitFiles(repo, { 'added.txt': 'added' });

    repo.revert(repo.getCommit(added));

    expect((await fs.readdir(p)).sort()).toEqual(['.git', 'existing.txt']);
    expect(await readFile('existing.txt')).toBe('existing');
  });

  it('restores a file that the commit deleted', async () => {
    const { p, repo, readFile } = await setup();
    const base = await commitFiles(repo, { 'deleted.txt': 'content' });
    await fs.unlink(path.join(p, 'deleted.txt'));
    const index = repo.index();
    index.removePath('deleted.txt');
    const deletion = repo.commit(repo.getTree(index.writeTree()), 'delete file', {
      updateRef: 'HEAD',
      author: signature,
      committer: signature,
      parents: [base],
    });

    repo.revert(repo.getCommit(deletion));

    expect(await readFile('deleted.txt')).toBe('content');
  });

  it.each([
    { mainline: 1, kept: 'a.txt' },
    { mainline: 2, kept: 'b.txt' },
  ])('goes back to parent $mainline of a merge commit', async ({ mainline, kept }) => {
    const { p, repo, merge } = await createMerge();

    repo.revert(merge, { mainline });

    expect((await fs.readdir(p)).sort()).toEqual(['.git', kept]);
  });

  it('rejects a merge commit without mainline', async () => {
    const { repo, merge } = await createMerge();

    expect(() => repo.revert(merge)).toThrow(/mainline branch is not specified/);
  });

  it('throws on a conflict with failOnConflict', async () => {
    const { repo, middle, last } = await createConflict();

    const options = { mergeOptions: { failOnConflict: true } };
    const mergeConflict = expect.objectContaining({ code: 'MergeConflict', errorClass: 'Merge' });
    expect(() => repo.revert(middle, options)).toThrow(mergeConflict);
    expect(() => repo.revertCommit(middle, last, options)).toThrow(mergeConflict);
  });

  it('leaves conflicts in the index without failOnConflict', async () => {
    const { repo, middle } = await createConflict();

    repo.revert(middle, { mergeOptions: { failOnConflict: false } });

    expect(repo.index().hasConflicts()).toBe(true);
  });

  it('does not touch the working tree with checkoutOptions.dryRun', async () => {
    const { repo, readFile } = await setup();
    await commitFiles(repo, { 'file.txt': 'v1' });
    const second = await commitFiles(repo, { 'file.txt': 'v2' });

    repo.revert(repo.getCommit(second), { checkoutOptions: { dryRun: true } });

    expect(await readFile('file.txt')).toBe('v2');
    expect(repo.state()).toBe('Revert');
    repo.cleanupState();
    expect(repo.state()).toBe('Clean');
    repo.cleanupState();
    expect(repo.state()).toBe('Clean');
  });

  it('revertCommit returns an index that can be checked out', async () => {
    const { repo, readFile } = await setup();
    await commitFiles(repo, { 'file.txt': 'v1' });
    const second = repo.getCommit(await commitFiles(repo, { 'file.txt': 'v2' }));

    const index = repo.revertCommit(second, second);

    expect(await readFile('file.txt')).toBe('v2');
    expect(repo.state()).toBe('Clean');
    repo.checkoutIndex(index);
    expect(await readFile('file.txt')).toBe('v1');
  });

  it.each([
    undefined,
    { mergeOptions: { failOnConflict: false } },
  ])('revertCommit returns an index with conflicts with %j', async options => {
    const { repo, middle, last } = await createConflict();

    const index = repo.revertCommit(middle, last, options);

    expect(index.hasConflicts()).toBe(true);
  });
});
