import './no-git-config';
import fs from 'node:fs/promises';
import path from 'node:path';
import { beforeEach, describe, expect, it } from 'vitest';
import {
  openRepository,
  openRepositoryFromWorktree,
  openWorktreeFromRepository,
  type Repository,
  type Worktree,
} from '../index';
import { commitFiles, useFixture } from './fixtures';
import { makeTmpDir } from './tmp';

describe('worktree', () => {
  let repo: Repository;
  let worktreePath: string;

  beforeEach(async () => {
    repo = await openRepository(await useFixture('empty'));
    worktreePath = path.join(await makeTmpDir('worktree-test'), 'test-dir');
  });

  it('add worktree', async () => {
    const worktree = repo.worktree('test', worktreePath);

    expect(worktree.name()).toBe('test');
    // Normalize paths to handle symlink differences on macOS
    expect(await fs.realpath(worktree.path())).toBe(await fs.realpath(worktreePath));
    const worktreeRepo = openRepositoryFromWorktree(worktree);
    expect(worktreeRepo.head().name()).toBe('refs/heads/test');
    expect(worktreeRepo.isWorktree()).toBe(true);
    expect(repo.isWorktree()).toBe(false);
  });

  it('add worktree with options', () => {
    repo.createBranch('worktree-branch', repo.getCommit(repo.head().target()!));
    const worktree = repo.worktree('test', worktreePath, { lock: true, refName: 'refs/heads/worktree-branch' });
    expect(worktree.isLocked()).toBe(true);
    expect(openRepositoryFromWorktree(worktree).head().name()).toBe('refs/heads/worktree-branch');
  });

  it('add worktree with checkoutExisting option', async () => {
    const head = repo.head().target()!;
    repo.createBranch('existing', repo.getCommit(head));
    const tip = await commitFiles(repo, {}, 'tip', { updateRef: 'refs/heads/existing', parents: [head] });

    const worktree = repo.worktree('existing', worktreePath, { checkoutExisting: true });

    const worktreeHead = openRepositoryFromWorktree(worktree).head();
    expect(worktreeHead.name()).toBe('refs/heads/existing');
    expect(worktreeHead.target()).toBe(tip);
  });

  it('add worktree throws error if path already exists', async () => {
    await fs.writeFile(worktreePath, 'test');
    expect(() => repo.worktree('test', worktreePath)).toThrow(
      expect.objectContaining({ code: 'Exists', errorClass: 'Filesystem' })
    );
  });

  it('add worktree throws error if the reference does not exist', () => {
    expect(() => repo.worktree('test', worktreePath, { refName: 'refs/heads/non-existent' })).toThrow(
      expect.objectContaining({ code: 'NotFound', errorClass: 'Reference' })
    );
  });

  it('list worktrees', () => {
    repo.worktree('worktree1', `${worktreePath}1`);
    repo.worktree('worktree2', `${worktreePath}2`);
    expect(repo.worktreeNames().sort()).toEqual(['worktree1', 'worktree2']);
  });

  it.each([
    { reason: 'test reason', status: { status: 'Locked', reason: 'test reason' } },
    { reason: null, status: { status: 'Locked' } },
  ])('lock with reason $reason and unlock worktree', ({ reason, status }) => {
    const worktree = repo.worktree('test', worktreePath);
    expect(worktree.isLocked()).toBe(false);
    expect(worktree.lockStatus()).toEqual({ status: 'Unlocked' });

    worktree.lock(reason);
    expect(worktree.isLocked()).toBe(true);
    expect(worktree.lockStatus()).toEqual(status);

    worktree.unlock();
    expect(worktree.isLocked()).toBe(false);
    expect(worktree.lockStatus()).toEqual({ status: 'Unlocked' });
  });

  it.each([
    ['worktree', (_: Repository, created: Worktree) => created],
    ['findWorktree', (repo: Repository) => repo.findWorktree('test')!],
    [
      'openWorktreeFromRepository',
      (_: Repository, created: Worktree) => openWorktreeFromRepository(openRepositoryFromWorktree(created)),
    ],
  ] as const)('replaces invalid utf8 in the lock reason of a worktree from %s', async (_, open) => {
    const created = repo.worktree('test', worktreePath);
    const worktree = open(repo, created);
    await fs.writeFile(path.join(repo.path(), 'worktrees', 'test', 'locked'), Buffer.from('a\xffb', 'latin1'));
    expect(worktree.isLocked()).toBe(true);
    expect(worktree.lockStatus()).toEqual({ status: 'Locked', reason: 'a\uFFFDb' });
  });

  it('does not take a worktree for unlocked if it cannot read the lock', async () => {
    const worktree = repo.worktree('test', worktreePath);
    await fs.mkdir(path.join(repo.path(), 'worktrees', 'test', 'locked'));
    expect(() => worktree.isLocked()).toThrow(expect.objectContaining({ errorClass: 'Os' }));
    expect(() => worktree.lockStatus()).toThrow(expect.objectContaining({ errorClass: 'Os' }));
  });

  it('validate worktree', async () => {
    const worktree = repo.worktree('test', worktreePath);
    expect(() => worktree.validate()).not.toThrow();
    await fs.rm(worktreePath, { recursive: true });
    expect(() => worktree.validate()).toThrow(expect.objectContaining({ errorClass: 'Worktree' }));
  });

  it('find worktree by name', async () => {
    repo.worktree('test', worktreePath);
    const found = repo.findWorktree('test')!;
    expect(found.name()).toBe('test');
    // Normalize paths to handle symlink differences on macOS
    expect(await fs.realpath(found.path())).toBe(await fs.realpath(worktreePath));
  });

  it('find worktree returns null if not found', () => {
    expect(repo.findWorktree('non-existent-worktree')).toBeNull();
  });

  it('find worktree throws if the worktree cannot be opened', async () => {
    repo.worktree('test', worktreePath);
    await fs.rm(path.join(repo.path(), 'worktrees', 'test', 'HEAD'));
    expect(() => repo.findWorktree('test')).toThrowError("worktree 'test' has no");
  });

  it('open worktree from repository', () => {
    const created = repo.worktree('test', worktreePath);
    expect(openWorktreeFromRepository(openRepositoryFromWorktree(created)).name()).toBe('test');
  });

  it.each([
    { options: undefined, locked: false, prunable: false },
    { options: { valid: true }, locked: false, prunable: true },
    { options: { valid: true }, locked: true, prunable: false },
    { options: { valid: true, locked: true }, locked: true, prunable: true },
  ])('is prunable $prunable with $options if locked is $locked', ({ options, locked, prunable }) => {
    const worktree = repo.worktree('test', worktreePath, { lock: locked });
    expect(worktree.isPrunable(options)).toBe(prunable);
  });

  it('prune worktree', async () => {
    const worktree = repo.worktree('test', worktreePath);
    worktree.prune({ valid: true, workingTree: true });
    expect(repo.worktreeNames()).toEqual([]);
    await expect(fs.readdir(worktreePath)).rejects.toMatchObject({ code: 'ENOENT' });
  });

  it('lock names the worktree if it is already locked', () => {
    const worktree = repo.worktree('test', worktreePath, { lock: true });
    // libgit2 keeps the message of the last error.
    expect(() => repo.getCommit('d'.repeat(40))).toThrow();

    expect(() => worktree.lock()).toThrowError(
      expect.objectContaining({
        code: 'Locked',
        errorClass: 'Worktree',
        message: "worktree 'test' is already locked",
      })
    );
  });

  it('prune keeps the files of the worktree without workingTree', async () => {
    const worktree = repo.worktree('test', worktreePath, { lock: true });
    const file = path.join(worktreePath, 'mine');
    await fs.writeFile(file, 'unsaved');
    worktree.prune({ valid: true, locked: true });
    expect(repo.worktreeNames()).toEqual([]);
    expect(await fs.readFile(file, 'utf8')).toBe('unsaved');
  });
});
