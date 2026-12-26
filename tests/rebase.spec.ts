import fs from 'node:fs/promises';
import path from 'node:path';
import { describe, expect, it } from 'vitest';
import {
  openRepository,
  type Rebase,
  type RebaseOperation,
  type RebaseOptions,
  type Repository,
  type Signature,
} from '../index';
import { commitFiles, signature, switchBranch, useFixture } from './fixtures';

/** `main` commits `main`, and `feature` commits each of `feature`, on top of the same base. HEAD is on `feature`. */
async function createBranches(options: {
  base?: Record<string, string>;
  main: Record<string, string>;
  feature: Array<Record<string, string>>;
}) {
  const p = await useFixture('empty');
  const repo = await openRepository(p);
  const base = await commitFiles(repo, options.base ?? {}, 'base');
  const main = await commitFiles(repo, options.main, 'main');
  switchBranch(repo, 'feature', base);
  const feature: string[] = [];
  for (const [i, files] of options.feature.entries()) {
    feature.push(await commitFiles(repo, files, `feature-${i + 1}`));
  }
  return { p, repo, main, feature };
}

function startRebase(repo: Repository, options?: RebaseOptions) {
  const [feature, main] = ['refs/heads/feature', 'refs/heads/main'].map(name =>
    repo.getAnnotatedCommitFromReference(repo.getReference(name))
  );
  return repo.rebase(feature!, main!, undefined, options);
}

function branchTip(repo: Repository, branch: string) {
  return repo.getReference(`refs/heads/${branch}`).target()!;
}

describe('rebase', () => {
  const iterateWithNext = function* (rebase: Rebase) {
    let op: RebaseOperation | null = rebase.next();
    while (op != null) {
      yield op;
      op = rebase.next();
    }
  };
  const iterateWithForOf = function* (rebase: Rebase) {
    for (const op of rebase) {
      yield op;
    }
  };

  it.each([
    ['next()', iterateWithNext],
    ['for...of', iterateWithForOf],
  ])('replays a branch without conflicts, iterating with %s', async (_, iterate) => {
    const { p, repo, main, feature } = await createBranches({
      main: { 'main.txt': 'main' },
      feature: [{ 'feature.txt': 'feature' }],
    });
    const committer: Signature = { ...signature, timestamp: 1678886400, offset: 0 };

    const rebase = startRebase(repo);
    expect(rebase.len()).toBe(1);
    const operations: RebaseOperation[] = [];
    for (const op of iterate(rebase)) {
      operations.push(op);
      rebase.commit({ committer });
    }
    rebase.finish(committer);

    expect(operations).toEqual([expect.objectContaining({ id: feature[0], type: 'Pick' })]);
    const tip = repo.getCommit(branchTip(repo, 'feature'));
    expect(tip.message()).toBe('feature-1');
    expect(tip.committer()).toEqual(committer);
    expect(repo.revparseSingle('feature^')).toBe(main);
    expect((await fs.readdir(p)).sort()).toEqual(['.git', 'feature.txt', 'main.txt']);
    expect(repo.statuses().isEmpty()).toBe(true);
  });

  it('continues after a conflict is resolved', async () => {
    const { p, repo, main, feature } = await createBranches({
      base: { 'conflict.txt': 'base' },
      main: { 'conflict.txt': 'main' },
      feature: [{ 'conflict.txt': 'feature' }],
    });

    const rebase = startRebase(repo);
    expect(rebase.next()).toMatchObject({ type: 'Pick', id: feature[0] });
    const index = repo.index();
    expect(index.hasConflicts()).toBe(true);
    await fs.writeFile(path.join(p, 'conflict.txt'), 'resolved');
    index.addPath('conflict.txt');
    index.write();
    const resolved = rebase.commit({ committer: signature, message: 'resolved' });
    expect(rebase.next()).toBeNull();
    rebase.finish(signature);

    expect(repo.state()).toBe('Clean');
    expect(branchTip(repo, 'feature')).toBe(resolved);
    expect(repo.getCommit(resolved).message()).toBe('resolved');
    expect(repo.revparseSingle('feature^')).toBe(main);
    expect(await fs.readFile(path.join(p, 'conflict.txt'), 'utf8')).toBe('resolved');
  });

  it('abort restores the original state', async () => {
    const { p, repo, main, feature } = await createBranches({
      base: { 'conflict.txt': 'base' },
      main: { 'conflict.txt': 'main' },
      feature: [{ 'conflict.txt': 'feature' }],
    });

    const rebase = startRebase(repo);
    rebase.next();
    expect(repo.state()).toBe('RebaseMerge');
    rebase.abort();

    expect(repo.state()).toBe('Clean');
    expect(repo.head().name()).toBe('refs/heads/feature');
    expect(branchTip(repo, 'feature')).toBe(feature[0]);
    expect(branchTip(repo, 'main')).toBe(main);
    expect(await fs.readFile(path.join(p, 'conflict.txt'), 'utf8')).toBe('feature');
  });

  it('leaves `quiet` in the state of the rebase for other tools', async () => {
    const { p, repo } = await createBranches({ main: { A: 'A' }, feature: [{ B: 'B' }] });

    startRebase(repo, { quiet: true });

    expect(await fs.readFile(path.join(p, '.git/rebase-merge/quiet'), 'utf8')).toBe('t\n');
  });

  it('openRebase resumes an ongoing rebase', async () => {
    const { repo, main, feature } = await createBranches({ main: { A: 'A' }, feature: [{ B: 'B' }, { C: 'C' }] });
    const started = startRebase(repo);
    started.next();
    started.commit({ committer: signature });

    const resumed = repo.openRebase();
    expect(resumed.len()).toBe(2);
    expect(resumed.next()).toMatchObject({ id: feature[1] });
    resumed.commit({ committer: signature });
    expect(resumed.next()).toBeNull();
    resumed.finish(signature);

    expect(repo.state()).toBe('Clean');
    const messages = ['feature', 'feature^'].map(spec => repo.getCommit(repo.revparseSingle(spec)).message());
    expect(messages).toEqual(['feature-2', 'feature-1']);
    expect(repo.revparseSingle('feature~2')).toBe(main);
  });

  it('accepts dryRun only in rebase() with inMemory', async () => {
    const repo = await openRepository(await useFixture('commits'));
    const options = { checkoutOptions: { dryRun: true } };
    const invalid = expect.objectContaining({ code: 'InvalidArg' });
    const head = repo.getAnnotatedCommit(repo.getCommit(repo.head().target()!));

    expect(() => repo.rebase(head, head, undefined, options)).toThrowError(invalid);
    expect(() => repo.openRebase(options)).toThrowError(invalid);
    expect(() => repo.openRebase({ ...options, inMemory: true })).toThrowError(invalid);
    expect(repo.state()).toBe('Clean');
    expect(repo.rebase(head, head, undefined, { ...options, inMemory: true }).len()).toBe(0);
  });
});
