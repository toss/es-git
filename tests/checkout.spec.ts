import fs from 'node:fs/promises';
import path from 'node:path';
import { describe, expect, it } from 'vitest';
import { openRepository } from '../index';
import { commitFiles, useFixture } from './fixtures';

describe('checkout', () => {
  it('checkoutHead writes the files of the branch that HEAD moved to', async () => {
    const p = await useFixture('empty');
    const repo = await openRepository(p);
    const base = repo.head().target()!;
    const tip = await commitFiles(repo, { file: 'main' }, 'main');
    repo.createBranch('other', repo.getCommit(base));

    repo.setHead('refs/heads/other');
    repo.checkoutHead({ force: true });
    expect(await fs.readdir(p)).toEqual(['.git']);

    repo.setHead('refs/heads/main');
    repo.checkoutHead({ force: true });

    repo.checkoutHead();
    expect(repo.head().target()).toBe(tip);
    expect(await fs.readFile(path.join(p, 'file'), 'utf8')).toBe('main');
  });

  it('conflict error when index is changed', async () => {
    const p = await useFixture('commits');
    const repo = await openRepository(p);
    await fs.writeFile(path.join(p, 'added.txt'), 'added');
    const index = repo.index();
    index.addPath('added.txt');
    index.write();

    const conflict = expect.objectContaining({ code: 'Conflict', errorClass: 'Checkout' });
    expect(() => repo.checkoutIndex()).toThrowError(conflict);
    expect(() => repo.checkoutIndex(index)).toThrowError(conflict);
  });
});
