import './no-git-config';
import fs from 'node:fs/promises';
import path from 'node:path';
import { describe, expect, it } from 'vitest';
import { openRepository, type Revwalk, RevwalkSort } from '../index';
import { signature, useFixture } from './fixtures';

describe('revwalk', () => {
  it('list commits from head', async () => {
    const p = await useFixture('commits');
    const repo = await openRepository(p);
    const revwalk = repo.revwalk();
    revwalk.pushHead();
    expect(revwalk.next()).toEqual('a01e9888e46729ef4aa68953ba19b02a7a64eb82');
    expect(revwalk.next()).toEqual('b33e0101b828225f77eeff4dfa31259dcf379002');
    expect(revwalk.next()).toBeNull();
  });

  it('list commits from specific oid', async () => {
    const p = await useFixture('commits');
    const repo = await openRepository(p);
    const revwalk = repo.revwalk();
    revwalk.push('b33e0101b828225f77eeff4dfa31259dcf379002');
    expect(revwalk.next()).toEqual('b33e0101b828225f77eeff4dfa31259dcf379002');
    expect(revwalk.next()).toBeNull();
  });

  it('list commits from range', async () => {
    const p = await useFixture('commits');
    const repo = await openRepository(p);
    const revwalk = repo.revwalk();
    revwalk.pushRange('b33e010..a01e988');
    expect(revwalk.next()).toEqual('a01e9888e46729ef4aa68953ba19b02a7a64eb82');
    expect(revwalk.next()).toBeNull();
  });

  it('list commits from reference', async () => {
    const p = await useFixture('commits');
    const repo = await openRepository(p);
    const revwalk = repo.revwalk();
    revwalk.pushRef('refs/heads/main');
    expect(revwalk.next()).toEqual('a01e9888e46729ef4aa68953ba19b02a7a64eb82');
    expect(revwalk.next()).toEqual('b33e0101b828225f77eeff4dfa31259dcf379002');
    expect(revwalk.next()).toBeNull();
  });

  it('hide specific oid', async () => {
    const p = await useFixture('commits');
    const repo = await openRepository(p);
    const revwalk = repo.revwalk();
    revwalk.pushHead().hide('b33e0101b828225f77eeff4dfa31259dcf379002');
    expect(revwalk.next()).toEqual('a01e9888e46729ef4aa68953ba19b02a7a64eb82');
    expect(revwalk.next()).toBeNull();
  });

  it('iterates with for...of from the position shared with next()', async () => {
    const p = await useFixture('commits');
    const repo = await openRepository(p);

    const all: string[] = [];
    for (const oid of repo.revwalk().pushHead()) {
      all.push(oid);
    }
    expect(all).toEqual(['a01e9888e46729ef4aa68953ba19b02a7a64eb82', 'b33e0101b828225f77eeff4dfa31259dcf379002']);

    const revwalk = repo.revwalk().pushHead();
    expect(revwalk.next()).toEqual('a01e9888e46729ef4aa68953ba19b02a7a64eb82');
    expect([...revwalk.iter()]).toEqual(['b33e0101b828225f77eeff4dfa31259dcf379002']);
    expect(revwalk.next()).toBeNull();
  });

  it('throws from for...of when the walk fails', async () => {
    const p = await useFixture('commits');
    const repo = await openRepository(p);
    const revwalk = repo.revwalk().pushHead();
    await fs.rm(path.join(p, '.git/objects/b3/3e0101b828225f77eeff4dfa31259dcf379002'));

    expect(() => [...revwalk]).toThrow(/object not found/);
  });

  // a(100) --- b(400) --- m(500, HEAD)     a --- d(200)
  //      \\--- c(300) ---/
  async function createHistory() {
    const repo = await openRepository(await useFixture('empty'));
    const tree = repo.head().peelToTree();
    const commit = (message: string, timestamp: number, parents: string[]) =>
      repo.commit(tree, message, { author: signature, committer: { ...signature, timestamp, offset: 0 }, parents });
    const a = commit('a', 100, []);
    const b = commit('b', 400, [a]);
    const c = commit('c', 300, [a]);
    const m = commit('m', 500, [b, c]);
    const d = commit('d', 200, [a]);
    repo.createBranch('history', repo.getCommit(m));
    repo.setHead('refs/heads/history');
    repo.getBranch('main', 'Local').delete();
    repo.createBranch('topic/b', repo.getCommit(b));
    repo.createBranch('topic/d', repo.getCommit(d));
    const walk = (configure: (revwalk: Revwalk) => Revwalk) =>
      [...configure(repo.revwalk())].map(oid => repo.getCommit(oid).message()).join('');
    return { walk, commit };
  }

  it('visits the commits in the order of setSorting()', async () => {
    const { walk, commit } = await createHistory();
    // Without `Time`, a walk finds the newer parent `3` only after its older child `1`.
    const newer = commit('4', 400, [commit('2', 200, [])]);
    const older = commit('1', 100, [commit('3', 300, [])]);
    const tip = commit('5', 500, [newer, older]);
    expect(walk(x => x.setSorting(RevwalkSort.Time).push(tip))).toBe('54321');
    expect(walk(x => x.setSorting(RevwalkSort.Time | RevwalkSort.Reverse).push(tip))).toBe('12345');
  });

  it('visits a child before its parent with Topological, even if the child is older', async () => {
    const { walk, commit } = await createHistory();
    const parent = commit('p', 400, []);
    const older = commit('o', 50, [parent]);
    const tip = commit('t', 500, [parent, older]);
    expect(walk(x => x.setSorting(RevwalkSort.Topological).push(tip))).toBe('top');
  });

  it.each<[string, (revwalk: Revwalk) => Revwalk, string]>([
    ['simplifyFirstParent()', x => x.pushHead().simplifyFirstParent(), 'mba'],
    ['pushGlob()', x => x.pushGlob('heads/topic'), 'bda'],
    ['hideGlob()', x => x.pushHead().hideGlob('refs/heads/topic/*'), 'mc'],
    ['hideHead()', x => x.pushGlob('heads').hideHead(), 'd'],
    ['hideRef()', x => x.pushHead().hideRef('refs/heads/topic/b'), 'mc'],
    ['reset()', x => x.pushHead().reset().pushRef('refs/heads/topic/d'), 'da'],
  ])('visits only the commits that %s leaves', async (_, configure, expected) => {
    const { walk } = await createHistory();
    expect(walk(x => configure(x.setSorting(RevwalkSort.Time)))).toBe(expected);
  });
});
