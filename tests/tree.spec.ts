import { describe, expect, it, vi } from 'vitest';
import { openRepository } from '../index';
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
});
