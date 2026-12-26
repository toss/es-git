import fs from 'node:fs/promises';
import path from 'node:path';
import { describe, expect, it } from 'vitest';
import {
  type CherrypickCommitOptions,
  type Index,
  type MergeOptions,
  openRepository,
  type PullOptions,
  type RebaseOptions,
  type Repository,
  type RevertCommitOptions,
} from '../index';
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

function readFile(repo: Repository, index: Index) {
  return Buffer.from(repo.getObject(index.getByPath('file.txt')!.id).peelToBlob().content()).toString();
}

describe('renamed API', () => {
  it.each<{ options: RebaseOptions; state: string }>([
    { options: { inMemory: true }, state: 'Clean' },
    { options: { inMemory: false }, state: 'RebaseMerge' },
  ])('rebase with $options leaves the repository in $state', async ({ options, state }) => {
    const { repo, ours, theirs } = await createConflictingBranches();
    const rebase = startRebase(repo, ours, theirs, options);
    rebase.next();
    expect(repo.state()).toBe(state);
  });

  it.each<{ options: MergeOptions; content: string }>([
    { options: { fileFavor: 'Theirs' }, content: 'theirs\n' },
    { options: { fileFavor: 'Ours' }, content: 'ours\n' },
  ])('merge with $options resolves the conflict', async ({ options, content }) => {
    const { repo, ours, theirs } = await createConflictingBranches();
    const index = repo.mergeCommits(repo.getCommit(ours), repo.getCommit(theirs), options);
    expect(index.hasConflicts()).toBe(false);
    expect(readFile(repo, index)).toBe(content);
  });

  it.each<{
    method: 'cherrypickCommit' | 'revertCommit';
    options: CherrypickCommitOptions & RevertCommitOptions;
    content: string;
  }>([
    { method: 'cherrypickCommit', options: { mainline: 1 }, content: 'merged\n' },
    {
      method: 'cherrypickCommit',
      options: { mainline: 2, mergeOptions: { fileFavor: 'Ours' } },
      content: 'ours\n',
    },
    { method: 'revertCommit', options: { mainline: 1 }, content: 'ours\n' },
    {
      method: 'revertCommit',
      options: { mainline: 2, mergeOptions: { fileFavor: 'Theirs' } },
      content: 'theirs\n',
    },
  ])('$method of a merge commit follows $options', async ({ method, options, content }) => {
    const { repo, ours, theirs } = await createConflictingBranches();
    await fs.writeFile(path.join(repo.workdir()!, 'file.txt'), 'merged\n');
    const merged = repo.index();
    merged.addPath('file.txt');
    const merge = repo.commit(repo.getTree(merged.writeTree()), 'merge', {
      author: signature,
      committer: signature,
      parents: [ours, theirs],
    });
    const index = repo[method](repo.getCommit(merge), repo.getCommit(ours), options);
    expect(index.hasConflicts()).toBe(false);
    expect(readFile(repo, index)).toBe(content);
  });

  it.each<{ name: string; call: (repo: Repository, ours: string, theirs: string) => unknown; replacement: string }>([
    {
      name: 'inmemory in rebase()',
      call: (repo, ours, theirs) => startRebase(repo, ours, theirs, { inmemory: true } as RebaseOptions),
      replacement: 'inMemory',
    },
    {
      name: 'filFavor in mergeCommits()',
      call: (repo, ours, theirs) =>
        repo.mergeCommits(repo.getCommit(ours), repo.getCommit(theirs), { filFavor: 'Ours' } as MergeOptions),
      replacement: 'fileFavor',
    },
    {
      name: 'filFavor in the merge options of rebase()',
      call: (repo, ours, theirs) =>
        startRebase(repo, ours, theirs, { mergeOptions: { filFavor: 'Ours' } as MergeOptions }),
      replacement: 'fileFavor',
    },
    {
      name: 'signature in pull()',
      call: repo => repo.pull({ signature } as PullOptions),
      replacement: 'committer',
    },
    {
      name: 'mainline as a number in cherrypickCommit()',
      call: (repo, ours, theirs) =>
        repo.cherrypickCommit(repo.getCommit(ours), repo.getCommit(theirs), 0 as CherrypickCommitOptions),
      replacement: '{ mainline: 1 }',
    },
    {
      name: 'mainline as a number in revertCommit()',
      call: (repo, ours, theirs) =>
        repo.revertCommit(repo.getCommit(ours), repo.getCommit(theirs), 0 as RevertCommitOptions),
      replacement: '{ mainline: 1 }',
    },
  ])('rejects the removed option $name', async ({ call, replacement }) => {
    const { repo, ours, theirs } = await createConflictingBranches();
    expect(() => call(repo, ours, theirs)).toThrow(
      expect.objectContaining({ code: 'InvalidArg', message: expect.stringContaining(`use \`${replacement}\``) })
    );
    expect(repo.state()).toBe('Clean');
  });

  it('accepts a removed option when it is undefined', async () => {
    const { repo, ours, theirs } = await createConflictingBranches();
    startRebase(repo, ours, theirs, { inMemory: true, inmemory: undefined } as RebaseOptions);
    expect(repo.state()).toBe('Clean');
  });

  it('methods work under their new names', async () => {
    const { repo, head, base, ours, theirs } = await createConflictingBranches();

    const entry = repo.reflog('refs/heads/main').get(0)!;
    expect(entry.newId()).toBe(base);
    expect(entry.oldId()).toBe(head);

    repo.createRemote('origin', 'https://example.com/fetch.git');
    expect(repo.getRemote('origin').pushUrl()).toBe(null);
    repo.config().setString('remote.origin.pushurl', 'https://example.com/push.git');
    const remote = repo.getRemote('origin');
    expect(remote.pushUrl()).toBe('https://example.com/push.git');

    expect(repo.isHeadDetached()).toBe(false);
    repo.setHeadDetached(repo.getCommit(ours));
    expect(repo.isHeadDetached()).toBe(true);

    const rebase = startRebase(repo, ours, theirs, { inMemory: true });
    rebase.next();
    expect(rebase.inMemoryIndex().hasConflicts()).toBe(true);
  });
});
