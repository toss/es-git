import fs from 'node:fs/promises';
import path from 'node:path';
import { describe, expect, it } from 'vitest';
import { type MergeOptions, openRepository, type RebaseOptions, type Repository } from '../index';
import { useFixture } from './fixtures';

const signature = { name: 'Test User', email: 'test@example.com' };

/** `ours` and `theirs` both change `file.txt` on top of the same commit. HEAD is on `ours`. */
async function createConflictingBranches() {
  const p = await useFixture('empty');
  const repo = await openRepository(p);
  const commitFile = async (content: string, updateRef: string, parent: string) => {
    await fs.writeFile(path.join(p, 'file.txt'), content);
    const index = repo.index();
    index.addPath('file.txt');
    index.write();
    return repo.commit(repo.getTree(index.writeTree()), content, {
      updateRef,
      author: signature,
      committer: signature,
      parents: [parent],
    });
  };
  const head = repo.head().target()!;
  const base = await commitFile('base\n', 'HEAD', head);
  repo.createBranch('ours', repo.getCommit(base));
  repo.createBranch('theirs', repo.getCommit(base));
  const theirs = await commitFile('theirs\n', 'refs/heads/theirs', base);
  const ours = await commitFile('ours\n', 'refs/heads/ours', base);
  repo.setHead('refs/heads/ours');
  repo.checkoutHead({ force: true });
  return { repo, head, base, ours, theirs };
}

function startRebase(repo: Repository, branch: string, upstream: string, options: RebaseOptions) {
  return repo.rebase(
    repo.getAnnotatedCommit(repo.getCommit(branch)),
    repo.getAnnotatedCommit(repo.getCommit(upstream)),
    undefined,
    options
  );
}

describe('renamed API', () => {
  it.each<{ options: RebaseOptions; state: string }>([
    { options: { inMemory: true }, state: 'Clean' },
    { options: { inmemory: true }, state: 'Clean' },
    { options: { inMemory: true, inmemory: false }, state: 'Clean' },
    { options: { inMemory: false, inmemory: true }, state: 'RebaseMerge' },
  ])('rebase with $options leaves the repository in $state', async ({ options, state }) => {
    const { repo, ours, theirs } = await createConflictingBranches();
    const rebase = startRebase(repo, ours, theirs, options);
    rebase.next();
    expect(repo.state()).toBe(state);
  });

  it.each<{ options: MergeOptions; content: string }>([
    { options: { fileFavor: 'Theirs' }, content: 'theirs\n' },
    { options: { filFavor: 'Theirs' }, content: 'theirs\n' },
    { options: { fileFavor: 'Theirs', filFavor: 'Ours' }, content: 'theirs\n' },
  ])('merge with $options resolves the conflict', async ({ options, content }) => {
    const { repo, ours, theirs } = await createConflictingBranches();
    const index = repo.mergeCommits(repo.getCommit(ours), repo.getCommit(theirs), options);
    expect(index.hasConflicts()).toBe(false);
    const blob = repo.getObject(index.getByPath('file.txt')!.id).peelToBlob();
    expect(Buffer.from(blob.content()).toString()).toBe(content);
  });

  it('methods return the same value under the new and the deprecated name', async () => {
    const { repo, head, base, ours, theirs } = await createConflictingBranches();

    const entry = repo.reflog('refs/heads/main').get(0)!;
    expect([entry.newId(), entry.idNew()]).toEqual([base, base]);
    expect([entry.oldId(), entry.idOld()]).toEqual([head, head]);

    repo.createRemote('origin', 'https://example.com/fetch.git');
    expect([repo.getRemote('origin').pushUrl(), repo.getRemote('origin').pushurl()]).toEqual([null, null]);
    repo.config().setString('remote.origin.pushurl', 'https://example.com/push.git');
    const remote = repo.getRemote('origin');
    expect([remote.pushUrl(), remote.pushurl()]).toEqual(Array(2).fill('https://example.com/push.git'));

    expect([repo.isHeadDetached(), repo.headDetached()]).toEqual([false, false]);
    repo.setHeadDetached(repo.getCommit(ours));
    expect([repo.isHeadDetached(), repo.headDetached()]).toEqual([true, true]);

    const rebase = startRebase(repo, ours, theirs, { inMemory: true });
    rebase.next();
    expect([rebase.inMemoryIndex().hasConflicts(), rebase.inmemoryIndex().hasConflicts()]).toEqual([true, true]);
  });
});
