import './no-git-config';
import { describe, expect, it } from 'vitest';
import { isValidBranchName, openRepository } from '../index';
import { useFixture } from './fixtures';

describe('branch', () => {
  it('get branch', async () => {
    const p = await useFixture('commits');
    const repo = await openRepository(p);
    const branch = repo.getBranch('main', 'Local');
    expect(branch.name()).toEqual('main');
  });

  it('find branch', async () => {
    const p = await useFixture('commits');
    const repo = await openRepository(p);
    const branch = repo.findBranch('not_exists', 'Local');
    expect(branch).toBe(null);
  });

  it('create branch', async () => {
    const p = await useFixture('commits');
    const repo = await openRepository(p);
    const target = repo.getCommit('a01e9888e46729ef4aa68953ba19b02a7a64eb82');
    const branch = repo.createBranch('other', target);
    expect(branch.name()).toEqual('other');
    expect(repo.getBranch('other', 'Local').referenceTarget()).toEqual(target.id());
  });

  it('set upstream', async () => {
    const p = await useFixture('commits');
    const repo = await openRepository(p);
    const branch = repo.getBranch('main', 'Local');
    branch.setUpstream('main');
    expect(branch.getUpstream().name()).toEqual('main');
  });

  it('rename branch', async () => {
    const p = await useFixture('commits');
    const repo = await openRepository(p);
    const branch = repo.getBranch('main', 'Local');
    const newBranch = branch.rename('other');
    expect(newBranch.name()).toEqual('other');
    expect([...repo.branches()]).toEqual([{ type: 'Local', name: 'other' }]);
  });

  it('get branch reference target', async () => {
    const p = await useFixture('commits');
    const repo = await openRepository(p);
    const branch = repo.getBranch('main', 'Local');
    expect(branch.referenceTarget()).toEqual('a01e9888e46729ef4aa68953ba19b02a7a64eb82');
  });

  it('renames a branch to an existing name only with the force option', async () => {
    const p = await useFixture('commits');
    const repo = await openRepository(p);
    const parent = 'b33e0101b828225f77eeff4dfa31259dcf379002';
    const branch = repo.createBranch('other', repo.getCommit(parent));

    expect(() => branch.rename('main')).toThrowError(
      expect.objectContaining({ code: 'Exists', errorClass: 'Reference' })
    );
    expect(branch.rename('main', { force: true }).name()).toEqual('main');
    expect(repo.getBranch('main', 'Local').referenceTarget()).toEqual(parent);
  });

  it('iterates branches', async () => {
    const p = await useFixture('commits');
    const repo = await openRepository(p);
    const target = repo.getCommit('a01e9888e46729ef4aa68953ba19b02a7a64eb82');
    repo.createBranch('other1', target);
    repo.createBranch('other2', target);
    expect([...repo.branches()]).toEqual(
      expect.arrayContaining([
        { type: 'Local', name: 'main' },
        { type: 'Local', name: 'other1' },
        { type: 'Local', name: 'other2' },
      ])
    );
  });

  const HEAD = 'a01e9888e46729ef4aa68953ba19b02a7a64eb82';
  const PARENT = 'b33e0101b828225f77eeff4dfa31259dcf379002';

  it('check branch name is valid', () => {
    const names = ['main', 'a/b', '한글', 'a b', '-x', 'HEAD', 'x.lock', 'a..b', ''];
    expect(names.filter(isValidBranchName)).toEqual(['main', 'a/b', '한글']);
  });

  it('moves an existing branch only with the force option', async () => {
    const repo = await openRepository(await useFixture('commits'));
    const target = () => repo.getBranch('dev', 'Local').referenceTarget();
    repo.createBranch('dev', repo.getCommit(PARENT));
    expect(() => repo.createBranch('dev', repo.getCommit(HEAD))).toThrow(expect.objectContaining({ code: 'Exists' }));
    expect(target()).toBe(PARENT);
    repo.createBranch('dev', repo.getCommit(HEAD), { force: true });
    expect(target()).toBe(HEAD);
  });

  it('deletes a branch, but not the one HEAD is on', async () => {
    const repo = await openRepository(await useFixture('commits'));
    const other = repo.createBranch('other', repo.getCommit(HEAD));
    const main = repo.getBranch('main', 'Local');
    expect([main.isHead(), other.isHead()]).toEqual([true, false]);

    expect(() => main.delete()).toThrow(expect.objectContaining({ errorClass: 'Reference' }));
    other.delete();
    expect([...repo.branches()]).toEqual([{ type: 'Local', name: 'main' }]);
  });

  async function openWithRemoteBranch() {
    const repo = await openRepository(await useFixture('commits'));
    const remote = repo.createRemote('origin', await useFixture('commits'));
    await remote.fetch([]);
    return repo;
  }

  it('lists the branches of the given type', async () => {
    const repo = await openWithRemoteBranch();
    const local = { type: 'Local', name: 'main' };
    const remote = { type: 'Remote', name: 'origin/main' };
    expect([...repo.branches({ type: 'Local' })]).toEqual([local]);
    expect([...repo.branches({ type: 'Remote' })]).toEqual([remote]);
    const all = [...repo.branches()].sort((a, b) => a.name.localeCompare(b.name));
    expect(all).toEqual([local, remote]);
  });

  it('sets a remote branch as upstream and unsets it', async () => {
    const repo = await openWithRemoteBranch();
    const branch = repo.getBranch('main', 'Local');
    const configured = () => ['remote', 'merge'].map(key => repo.config().findString(`branch.main.${key}`));

    expect(() => branch.setUpstream('origin/none')).toThrow(expect.objectContaining({ code: 'NotFound' }));
    branch.setUpstream('origin/main');
    expect(branch.getUpstream().name()).toBe('origin/main');
    expect(configured()).toEqual(['origin', 'refs/heads/main']);

    branch.unsetUpstream();
    expect(branch.findUpstream()).toBeNull();
    expect(configured()).toEqual([null, null]);
  });
});
