import './no-git-config';
import fs from 'node:fs/promises';
import path from 'node:path';
import { describe, expect, it } from 'vitest';
import { type ApplyLocation, openRepository } from '../index';
import { commitFiles, useFixture } from './fixtures';

describe('apply', () => {
  it.each([
    { options: undefined, content: 'A modified' },
    { options: { check: true }, content: 'A\n' },
  ])('apply with $options gives the expected content in the working directory', async ({ options, content }) => {
    const p = await useFixture('diff');
    const repo = await openRepository(p);
    const headTree = repo.head().peelToTree();
    await fs.writeFile(path.join(p, 'A'), 'A modified');
    const index = repo.index();
    index.addPath('A');
    index.write();
    const diff = repo.diffTreeToTree(headTree, repo.getTree(index.writeTree()));
    repo.checkoutHead({ force: true });

    repo.apply(diff, 'WorkDir', options);

    expect(await fs.readFile(path.join(p, 'A'), 'utf8')).toEqual(content);
  });

  async function setup() {
    const p = await useFixture('empty');
    const repo = await openRepository(p);
    repo.config().setBool('core.autocrlf', false);
    const before = repo.getCommit(await commitFiles(repo, { file: 'before\n' })).tree();
    const after = repo.getCommit(await commitFiles(repo, { file: 'after\n' }, 'after', { parents: [] })).tree();
    await commitFiles(repo, { file: 'before\n' });
    const blobs = new Map(
      [before, after].map(tree => [tree.getName('file')!.id(), tree === after ? 'after' : 'before'])
    );
    return { p, repo, before, after, diff: repo.diffTreeToTree(before, after), blobs };
  }

  it.each<[ApplyLocation, string, string]>([
    ['WorkDir', 'after\n', 'before'],
    ['Index', 'before\n', 'after'],
    ['Both', 'after\n', 'after'],
  ])('apply to %s leaves %j in the file and the blob %s in the index', async (location, file, staged) => {
    const { p, repo, diff, blobs } = await setup();
    repo.apply(diff, location);
    expect(await fs.readFile(path.join(p, 'file'), 'utf8')).toBe(file);
    expect(blobs.get(repo.index().getByPath('file')!.id)).toBe(staged);
  });

  it('applyToTree gives the result as an index and leaves the repository alone', async () => {
    const { p, repo, before, after, diff, blobs } = await setup();
    expect(repo.applyToTree(before, diff).writeTreeTo(repo)).toBe(after.id());
    expect(await fs.readFile(path.join(p, 'file'), 'utf8')).toBe('before\n');
    expect(blobs.get(repo.index().getByPath('file')!.id)).toBe('before');
    expect(() => repo.applyToTree(after, diff)).toThrow(expect.objectContaining({ code: 'ApplyFail' }));
  });
});
