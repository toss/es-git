import { describe, expect, it } from 'vitest';
import { openRepository } from '../index';
import { commitFiles, useFixture } from './fixtures';

describe('blob', () => {
  it('get blob from git object', async () => {
    const p = await useFixture('commits');
    const repo = await openRepository(p);
    const commit = repo.getCommit('a01e9888e46729ef4aa68953ba19b02a7a64eb82');
    const blob = commit.tree().getName('second')?.toObject(repo)?.peelToBlob();
    expect(blob?.content()).toEqual(new TextEncoder().encode('second\n'));
    expect(blob?.id()).toBe('e019be006cf33489e2d0177a3837a2384eddebc5');
    expect(blob?.size()).toBe('second\n'.length);
    expect(blob?.isBinary()).toBe(false);
  });

  it('is binary if it has a NUL byte', async () => {
    const repo = await openRepository(await useFixture('commits'));
    await commitFiles(repo, { binary: 'a\0b' });
    const blob = repo.head().peelToTree().getName('binary')!.toObject(repo).peelToBlob();
    expect(blob.isBinary()).toBe(true);
    expect(blob.size()).toBe(3);
  });
});
