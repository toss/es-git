import './no-git-config';
import fs from 'node:fs/promises';
import path from 'node:path';
import { describe, expect, it } from 'vitest';
import { openRepository } from '../index';
import { commitFiles, signature, useFixture } from './fixtures';

async function setup() {
  const p = await useFixture('commits');
  const repo = await openRepository(p);
  const readFile = (name: string) => fs.readFile(path.join(p, name), 'utf8');
  const writeFile = (name: string, content: string) => fs.writeFile(path.join(p, name), content);
  const stash = async (content: string, message?: string) => {
    await writeFile('second', content);
    return repo.stashSave({ stasher: signature, message });
  };
  const messages = () => [...repo.stashList().iter()].map(entry => entry.message());
  return { p, repo, readFile, writeFile, stash, messages };
}

describe('stash', () => {
  it('saves the changes and removes them from the working directory', async () => {
    const { repo, readFile, stash } = await setup();

    const oid = await stash('stashed');

    expect(repo.stashList().get(0)!.id()).toBe(oid);
    expect((await readFile('second')).trim()).toBe('second');
  });

  it('lists stashes from the newest', async () => {
    const { repo, stash } = await setup();
    const older = await stash('older', 'older');
    const newer = await stash('newer', 'newer');

    const list = repo.stashList();

    expect(list.len()).toBe(2);
    expect(list.isEmpty()).toBe(false);
    const entries = [0, 1].map(i => list.get(i)!).map(entry => [entry.index(), entry.id(), entry.message()]);
    expect(entries).toEqual([
      [0, newer, 'On main: newer'],
      [1, older, 'On main: older'],
    ]);
    expect(list.get(2)).toBeNull();
    expect([...list.iter()].map(entry => entry.index())).toEqual([0, 1]);
  });

  it('lists nothing without a stash', async () => {
    const { repo } = await setup();
    const list = repo.stashList();
    expect(list.len()).toBe(0);
    expect(list.isEmpty()).toBe(true);
    expect(list.get(0)).toBeNull();
  });

  it('stashList throws if refs/stash is corrupted', async () => {
    const { repo, stash } = await setup();
    await stash('stashed');
    await fs.writeFile(path.join(repo.path(), 'refs', 'stash'), 'garbage\n');
    expect(() => repo.stashList()).toThrow(expect.objectContaining({ errorClass: 'Reference' }));
  });

  it('describes HEAD in the message by default', async () => {
    const { stash, messages } = await setup();
    await stash('stashed');
    expect(messages()).toEqual(['WIP on main: a01e988 second']);
  });

  it('apply restores the changes and keeps the stash', async () => {
    const { repo, readFile, stash } = await setup();
    await stash('stashed');

    repo.stashApply(0);

    expect(await readFile('second')).toBe('stashed');
    expect(repo.stashList().len()).toBe(1);
  });

  it('pop restores the changes and removes the stash', async () => {
    const { repo, readFile, stash } = await setup();
    await stash('stashed');

    repo.stashPop(0);

    expect(await readFile('second')).toBe('stashed');
    expect(repo.stashList().len()).toBe(0);
  });

  it('drop removes only the given stash', async () => {
    const { repo, stash, messages } = await setup();
    await stash('older', 'older');
    await stash('newer', 'newer');

    repo.stashDrop(0);

    expect(messages()).toEqual(['On main: older']);
  });

  it.each(['stashApply', 'stashPop', 'stashDrop'] as const)('%s throws if there is no such stash', async method => {
    const { repo, stash } = await setup();
    const notFound = expect.objectContaining({ code: 'NotFound' });
    expect(() => repo[method](0)).toThrow(notFound);
    await stash('stashed');

    expect(() => repo[method](1)).toThrow(notFound);
    expect(repo.stashList().len()).toBe(1);
  });

  it.each([
    { options: { includeUntracked: true }, stashed: ['untracked.txt'], left: ['ignored.log'] },
    { options: { includeUntracked: true, includeIgnored: true }, stashed: ['ignored.log', 'untracked.txt'], left: [] },
  ])('stashes $stashed with $options', async ({ options, stashed, left }) => {
    const { p, repo, readFile, writeFile } = await setup();
    const tracked = ['.git', 'first', 'second'];
    await writeFile('.git/info/exclude', '*.log\n');
    await writeFile('ignored.log', 'content of ignored.log');
    await writeFile('untracked.txt', 'content of untracked.txt');

    repo.stashSave({ stasher: signature, ...options });
    expect((await fs.readdir(p)).sort()).toEqual([...tracked, ...left].sort());

    repo.stashApply(0);
    expect((await fs.readdir(p)).sort()).toEqual([...tracked, ...left, ...stashed].sort());
    expect(await Promise.all(stashed.map(readFile))).toEqual(stashed.map(name => `content of ${name}`));
  });

  it('keeps staged changes with keepIndex', async () => {
    const { repo, readFile, writeFile } = await setup();
    await commitFiles(repo, { 'test.txt': 'original' });
    await writeFile('test.txt', 'staged');
    const index = repo.index();
    index.addPath('test.txt');
    index.write();
    await writeFile('test.txt', 'staged and unstaged');

    repo.stashSave({ stasher: signature, keepIndex: true });

    expect(await readFile('test.txt')).toBe('staged');
    expect(repo.getStatusFile('test.txt')).toMatchObject({ indexModified: true, wtModified: false });
  });

  it.each(['stashApply', 'stashPop'] as const)('%s stages what was staged with reinstantiateIndex', async method => {
    const { repo, writeFile } = await setup();
    await writeFile('second', 'staged');
    const index = repo.index();
    index.addPath('second');
    index.write();
    repo.stashSave({ stasher: signature });

    repo[method](0, { reinstantiateIndex: true });

    expect(repo.getStatusFile('second').indexModified).toBe(true);
  });

  it('replaces invalid utf8 in stash messages', async () => {
    const { p, stash, messages } = await setup();
    await stash('older', 'older');
    await stash('newer', 'a?b');
    const reflog = path.join(p, '.git', 'logs', 'refs', 'stash');
    const content = await fs.readFile(reflog, 'latin1');
    await fs.writeFile(reflog, Buffer.from(content.replace('a?b', 'a\xffb'), 'latin1'));

    expect(messages()).toEqual(['On main: a\uFFFDb', 'On main: older']);
  });
});
