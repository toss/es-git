import './no-git-config';
import { chmod, mkdir, symlink, writeFile } from 'node:fs/promises';
import path from 'node:path';
import { describe, expect, it, vi } from 'vitest';
import { openRepository } from '../index';
import { isTarget } from './env';
import { useFixture } from './fixtures';

describe('tree', () => {
  it('walk tree', async () => {
    const p = await useFixture('commits');
    const repo = await openRepository(p);
    const commit = repo.getCommit('a01e9888e46729ef4aa68953ba19b02a7a64eb82');
    const tree = commit.tree();
    const walk = vi.fn();
    tree.walk('PreOrder', entry => {
      walk(entry.name(), entry.id(), entry.type());
      return 0;
    });
    expect(walk.mock.calls).toEqual([
      ['first', '9c59e24b8393179a5d712de4f990178df5734d99', 'Blob'],
      ['second', 'e019be006cf33489e2d0177a3837a2384eddebc5', 'Blob'],
    ]);
  });

  it('refuses to change the repository while `walk()` reads from it', async () => {
    const repo = await openRepository(await useFixture('commits'));
    const change = () => repo.submoduleSetUrl('name', 'https://example.com/repo.git');

    repo
      .head()
      .peelToTree()
      .walk('PreOrder', () => {
        expect(change).toThrow('the object is in use by a call that has not returned');
        return 0;
      });

    expect.assertions(3);
    expect(change).not.toThrow();
  });

  it('gives the mode and type of each entry', { skip: isTarget('win32') }, async () => {
    const p = await useFixture('empty');
    const repo = await openRepository(p);
    repo.config().setBool('core.fileMode', true);
    await mkdir(path.join(p, 'directory'));
    await writeFile(path.join(p, 'directory', 'file'), '');
    await writeFile(path.join(p, 'executable'), '');
    await chmod(path.join(p, 'executable'), 0o755);
    await writeFile(path.join(p, 'file'), '');
    await symlink('file', path.join(p, 'link'));
    const index = repo.index();
    index.addAll(['*']);
    const tree = repo.getTree(index.writeTree());

    expect([...tree].map(entry => [entry.name(), entry.filemode(), entry.type()])).toEqual([
      ['directory', 0o040000, 'Tree'],
      ['executable', 0o100755, 'Blob'],
      ['file', 0o100644, 'Blob'],
      ['link', 0o120000, 'Blob'],
    ]);
  });

  it('gets an entry by position, name and ID', async () => {
    const repo = await openRepository(await useFixture('commits'));
    const tree = repo.getCommit('a01e9888e46729ef4aa68953ba19b02a7a64eb82').tree();
    const secondId = 'e019be006cf33489e2d0177a3837a2384eddebc5';

    expect(tree.id()).toBe('887efe1f5b0db9f180f98ad6958ee2e0aee198c1');
    expect(tree.isEmpty()).toBe(false);
    expect(tree.asObject().id()).toBe(tree.id());
    expect(tree.get(1)?.name()).toBe('second');
    expect(tree.getName('second')?.id()).toBe(secondId);
    expect(tree.getId(secondId)?.name()).toBe('second');

    expect(tree.get(2)).toBeNull();
    expect(tree.getName('none')).toBeNull();
    expect(tree.getId('d'.repeat(40))).toBeNull();
    expect(() => tree.getId('zz')).toThrow(expect.objectContaining({ errorClass: 'Invalid' }));
  });

  it('is empty for the commit of a repository without files', async () => {
    const repo = await openRepository(await useFixture('empty'));
    expect(repo.head().peelToTree().isEmpty()).toBe(true);
  });
});
