import './no-git-config';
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
  repo.config().setBool('core.autocrlf', false);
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

  it('rebases in memory without touching the branch or the working directory', async () => {
    const { p, repo, main, feature } = await createBranches({ main: { A: 'A' }, feature: [{ B: 'B' }, { C: 'C' }] });
    await fs.writeFile(path.join(p, 'B'), 'not committed');
    const author: Signature = { name: 'Author', email: 'author@example.com', timestamp: 1678886400, offset: 0 };

    const rebase = startRebase(repo, { inMemory: true });
    const paths: string[][] = [];
    const rebased: string[] = [];
    for (const _ of rebase) {
      paths.push([...rebase.inMemoryIndex().entries()].map(entry => entry.path));
      rebased.push(rebase.commit({ committer: signature, author, message: `rebased ${rebased.length}` }));
    }
    rebase.finish(signature);

    expect(paths).toEqual([
      ['A', 'B'],
      ['A', 'B', 'C'],
    ]);
    const last = repo.getCommit(rebased[1]!);
    expect([last.message(), last.author()]).toEqual(['rebased 1', author]);
    expect(repo.revparseSingle(`${last.id()}~2`)).toBe(main);
    expect(branchTip(repo, 'feature')).toBe(feature[1]);
    expect(repo.state()).toBe('Clean');
    expect((await fs.readdir(p)).sort()).toEqual(['.git', 'B', 'C']);
    expect(await fs.readFile(path.join(p, 'B'), 'utf8')).toBe('not committed');
  });

  it('moves only the commits after upstream when onto is given', async () => {
    const { p, repo, main, feature } = await createBranches({ main: { A: 'A' }, feature: [{ B: 'B' }, { C: 'C' }] });
    const annotated = (branch: string) =>
      repo.getAnnotatedCommitFromReference(repo.getReference(`refs/heads/${branch}`));

    const upstream = repo.getAnnotatedCommit(repo.getCommit(feature[0]!));
    const rebase = repo.rebase(annotated('feature'), upstream, annotated('main'));
    expect([rebase.len(), rebase.originHeadName(), rebase.originHeadId()]).toEqual([
      1,
      'refs/heads/feature',
      feature[1],
    ]);
    for (const _ of rebase) {
      rebase.commit({ committer: signature });
    }
    rebase.finish(signature);

    expect(repo.revparseSingle('feature^')).toBe(main);
    expect((await fs.readdir(p)).sort()).toEqual(['.git', 'A', 'C']);
  });

  it('copies the notes of rebased commits with rewriteNotesRef', async () => {
    const { repo, feature } = await createBranches({ main: { A: 'A' }, feature: [{ B: 'B' }] });
    repo.note(feature[0]!, 'reviewed', { author: signature, committer: signature });
    const rebase = startRebase(repo, { rewriteNotesRef: 'refs/notes/commits' });
    rebase.next();
    const rebased = rebase.commit({ committer: signature });
    rebase.finish(signature);
    expect(repo.findNote(rebased)?.message()).toBe('reviewed');
  });

  it('merges with mergeOptions and writes conflicts with checkoutOptions', async () => {
    const branches = {
      base: { file: 'base\n' },
      main: { file: 'main\n' },
      feature: [{ file: 'feature\n' }],
    };
    const resolved = await createBranches(branches);
    startRebase(resolved.repo, { mergeOptions: { fileFavor: 'Theirs' } }).next();
    expect(await fs.readFile(path.join(resolved.p, 'file'), 'utf8')).toBe('feature\n');
    expect(resolved.repo.index().hasConflicts()).toBe(false);

    const conflicted = await createBranches(branches);
    startRebase(conflicted.repo, { checkoutOptions: { ourLabel: 'our label' } }).next();
    expect(await fs.readFile(path.join(conflicted.p, 'file'), 'utf8')).toContain('<<<<<<< our label\n');
  });
});
