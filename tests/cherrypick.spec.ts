import './no-git-config';
import fs from 'node:fs/promises';
import path from 'node:path';
import { describe, expect, it } from 'vitest';
import { hashObjectOid, type Index, openRepository } from '../index';
import { commitFiles, switchBranch, useFixture } from './fixtures';

function indexPaths(index: Index) {
  return [...index.entries()].map(entry => entry.path);
}

/** `feature` and `picked` fork from the same commit and add a file each. HEAD is on `feature`. */
async function createBranches() {
  const p = await useFixture('empty');
  const repo = await openRepository(p);
  const base = repo.head().target()!;
  switchBranch(repo, 'picked', base);
  const picked = await commitFiles(repo, { 'picked.txt': 'picked' });
  switchBranch(repo, 'feature', base);
  const feature = await commitFiles(repo, { 'feature.txt': 'feature' });
  return { p, repo, picked: repo.getCommit(picked), feature: repo.getCommit(feature) };
}

/** Like `createBranches()`, but both branches change the same line of `conflict.txt`. */
async function createConflictingBranches() {
  const p = await useFixture('empty');
  const repo = await openRepository(p);
  const base = await commitFiles(repo, { 'conflict.txt': 'line1\nline2\nline3' });
  switchBranch(repo, 'picked', base);
  const picked = await commitFiles(repo, { 'conflict.txt': 'line1\npicked\nline3' });
  switchBranch(repo, 'feature', base);
  const feature = await commitFiles(repo, { 'conflict.txt': 'line1\nfeature\nline3' });
  return { p, repo, picked: repo.getCommit(picked), feature: repo.getCommit(feature) };
}

describe('cherrypick', () => {
  it('applies the commit to the working directory and the index without committing', async () => {
    const { p, repo, picked, feature } = await createBranches();

    repo.cherrypick(picked);

    expect(repo.state()).toBe('CherryPick');
    expect(await fs.readFile(path.join(p, 'picked.txt'), 'utf8')).toBe('picked');
    expect(indexPaths(repo.index())).toEqual(['feature.txt', 'picked.txt']);
    expect(repo.head().target()).toBe(feature.id());
  });

  it.each([
    { mainline: 1, files: { 'b.txt': 'B', 'c.txt': 'C' } },
    { mainline: 2, files: { 'a.txt': 'A', 'c.txt': 'C' } },
  ])('applies what a merge commit changed against parent $mainline', async ({ mainline, files }) => {
    const p = await useFixture('empty');
    const repo = await openRepository(p);
    const base = repo.head().target()!;
    switchBranch(repo, 'b', base);
    const b = await commitFiles(repo, { 'b.txt': 'B' });
    switchBranch(repo, 'a', base);
    const a = await commitFiles(repo, { 'a.txt': 'A' });
    repo.merge([repo.getAnnotatedCommit(repo.getCommit(b))]);
    expect(repo.state()).toBe('Merge');
    const merge = await commitFiles(repo, {}, 'merge', { updateRef: 'HEAD', parents: [a, b] });
    repo.cleanupState();
    switchBranch(repo, 'c', base);
    await commitFiles(repo, { 'c.txt': 'C' });

    repo.cherrypick(repo.getCommit(merge), { mainline });

    expect(repo.state()).toBe('CherryPick');
    const names = (await fs.readdir(p)).filter(name => name !== '.git').sort();
    const contents = await Promise.all(names.map(name => fs.readFile(path.join(p, name), 'utf8')));
    expect(Object.fromEntries(names.map((name, i) => [name, contents[i]]))).toEqual(files);
  });

  it('leaves conflicts in the index if failOnConflict is false', async () => {
    const { repo, picked } = await createConflictingBranches();

    repo.cherrypick(picked, { mergeOptions: { failOnConflict: false } });

    expect(repo.state()).toBe('CherryPick');
    expect(repo.index().hasConflicts()).toBe(true);
  });

  it.each(['cherrypick', 'cherrypickCommit'] as const)('%s throws on a conflict with failOnConflict', async method => {
    const { repo, picked, feature } = await createConflictingBranches();
    const options = { mergeOptions: { failOnConflict: true } };
    expect(() =>
      method === 'cherrypick' ? repo.cherrypick(picked, options) : repo.cherrypickCommit(picked, feature, options)
    ).toThrow(expect.objectContaining({ code: 'MergeConflict' }));
  });

  it('does not change the working directory with checkoutOptions.dryRun', async () => {
    const { p, repo, picked } = await createBranches();
    const files = await fs.readdir(p);

    repo.cherrypick(picked, { checkoutOptions: { dryRun: true } });

    expect(repo.state()).toBe('CherryPick');
    expect(await fs.readdir(p)).toEqual(files);
  });

  it('cherrypickCommit returns the result as an index and leaves the repository alone', async () => {
    const { p, repo, picked, feature } = await createBranches();
    const files = await fs.readdir(p);

    const index = repo.cherrypickCommit(picked, feature);

    expect(indexPaths(index)).toEqual(['feature.txt', 'picked.txt']);
    expect(index.getByPath('picked.txt')!.id).toBe(hashObjectOid('Blob', Buffer.from('picked')));
    expect(repo.state()).toBe('Clean');
    expect(indexPaths(repo.index())).toEqual(['feature.txt']);
    expect(await fs.readdir(p)).toEqual(files);
  });

  it('cherrypickCommit returns an index with conflicts if failOnConflict is false', async () => {
    const { p, repo, picked, feature } = await createConflictingBranches();

    const index = repo.cherrypickCommit(picked, feature, { mergeOptions: { failOnConflict: false } });

    expect(index.hasConflicts()).toBe(true);
    expect(repo.state()).toBe('Clean');
    expect(await fs.readFile(path.join(p, 'conflict.txt'), 'utf8')).toBe('line1\nfeature\nline3');
  });
});
