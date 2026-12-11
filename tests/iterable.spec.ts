import fs from 'node:fs/promises';
import path from 'node:path';
import { describe, expect, it } from 'vitest';
import { openRepository, type Repository } from '../index';
import { useFixture } from './fixtures';

const signature = { name: 'Test User', email: 'test@example.com' };

function collectBoth<C extends Iterable<I>, I>(
  collection: C,
  iterate: (collection: C) => Iterable<I>,
  key: (item: I) => unknown
) {
  const viaMethod = [...iterate(collection)].map(key);
  const viaForOf: unknown[] = [];
  for (const item of collection) {
    viaForOf.push(key(item));
  }
  return { viaMethod, viaForOf };
}

const cases: Array<{
  name: string;
  fixture: string;
  collect: (repo: Repository, dir: string) => Promise<ReturnType<typeof collectBoth>>;
}> = [
  {
    name: 'Statuses',
    fixture: 'commits',
    collect: async (repo, dir) => {
      await fs.writeFile(path.join(dir, 'added'), 'added');
      await fs.writeFile(path.join(dir, 'first'), 'first-modified');
      return collectBoth(
        repo.statuses(),
        statuses => statuses.iter(),
        entry => entry.path()
      );
    },
  },
  {
    name: 'Tree',
    fixture: 'commits',
    collect: async repo =>
      collectBoth(
        repo.head().peelToTree(),
        tree => tree.iter(),
        entry => entry.name()
      ),
  },
  {
    name: 'Index',
    fixture: 'commits',
    collect: async repo =>
      collectBoth(
        repo.index(),
        index => index.entries(),
        entry => entry.path.toString('utf8')
      ),
  },
  {
    name: 'Config',
    fixture: 'commits',
    collect: async repo =>
      collectBoth(
        repo.config(),
        config => config.entries(),
        entry => entry
      ),
  },
  {
    name: 'Reflog',
    fixture: 'empty',
    collect: async repo => {
      const tree = repo.getTree(repo.index().writeTree());
      for (const message of ['c1', 'c2']) {
        repo.commit(tree, message, {
          updateRef: 'HEAD',
          author: signature,
          committer: signature,
          parents: [repo.head().target()!],
        });
      }
      return collectBoth(
        repo.reflog('HEAD'),
        reflog => reflog.iter(),
        entry => entry.idNew()
      );
    },
  },
  {
    name: 'StashList',
    fixture: 'commits',
    collect: async (repo, dir) => {
      for (const content of ['first stash', 'second stash']) {
        await fs.writeFile(path.join(dir, 'second'), content);
        repo.stashSave({ stasher: signature });
      }
      return collectBoth(
        repo.stashList(),
        stashList => stashList.iter(),
        entry => entry.id()
      );
    },
  },
  {
    name: 'Blame',
    fixture: 'blame',
    collect: async repo =>
      collectBoth(
        repo.blameFile('blame'),
        blame => blame.iter(),
        hunk => hunk
      ),
  },
];

describe('iterable collections', () => {
  it.each(cases)('for...of over $name yields what its iterator method yields', async ({ fixture, collect }) => {
    const dir = await useFixture(fixture);
    const repo = await openRepository(dir);

    const { viaMethod, viaForOf } = await collect(repo, dir);

    expect(viaMethod.length).toBeGreaterThan(0);
    expect(viaForOf).toEqual(viaMethod);
  });
});
