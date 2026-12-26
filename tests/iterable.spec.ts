import { createHash } from 'node:crypto';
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
        entry => entry.path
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
        entry => entry.newId()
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

/** What `iterator` gives when the caller goes on after an error: the key of each item, or the code of the error. */
function collectWithErrors<I>(iterator: Iterator<I>, key: (item: I) => unknown) {
  const collected: unknown[] = [];
  for (let i = 0; i < 100; i += 1) {
    try {
      const result = iterator.next();
      if (result.done) {
        return collected;
      }
      collected.push(key(result.value));
    } catch (e) {
      collected.push((e as { code: string }).code);
    }
  }
  throw new Error('the iterator does not end');
}

describe('an iterator that fails', () => {
  const invalidByte = Buffer.from([0xff]);

  it('of config entries throws at a value that is not UTF-8, and can go on after it', async () => {
    const dir = await useFixture('commits');
    const lines = [Buffer.from('[a]\n\tone = 1\n\tbad = '), invalidByte, Buffer.from('\n\ttwo = 2\n')];
    await fs.appendFile(path.join(dir, '.git/config'), Buffer.concat(lines));
    const config = (await openRepository(dir)).config();

    expect(() => [...config.entries('^a\\.')]).toThrow(expect.objectContaining({ code: 'InvalidUtf8' }));
    expect(collectWithErrors(config.entries('^a\\.'), x => x.name)).toEqual(['a.one', 'InvalidUtf8', 'a.two']);
  });

  it('of branches throws at a name that is not UTF-8, and can go on after it', async () => {
    const dir = await useFixture('commits');
    const oid = (await openRepository(dir)).head().target();
    const lines = [
      Buffer.from(`# pack-refs with: peeled fully-peeled sorted \n${oid} refs/heads/x`),
      invalidByte,
      Buffer.from(`\n${oid} refs/heads/z\n`),
    ];
    await fs.writeFile(path.join(dir, '.git/packed-refs'), Buffer.concat(lines));

    const branches = (await openRepository(dir)).branches({ type: 'Local' });

    expect(collectWithErrors(branches, x => x.name)).toEqual(['main', 'InvalidUtf8', 'z']);
  });

  it('of index entries throws at a time it cannot represent, and can go on after it', async () => {
    const CHECKSUM_LENGTH = 20;
    const MTIME_NANOSECONDS_BEFORE_PATH = 50;
    const dir = await useFixture('commits');
    const indexPath = path.join(dir, '.git/index');
    const content = (await fs.readFile(indexPath)).subarray(0, -CHECKSUM_LENGTH);
    content.writeUInt32BE(0xffffffff, content.indexOf('first\0') - MTIME_NANOSECONDS_BEFORE_PATH);
    await fs.writeFile(indexPath, Buffer.concat([content, createHash('sha1').update(content).digest()]));
    const index = (await openRepository(dir)).index();

    expect(collectWithErrors(index.entries(), x => x.path)).toEqual(['InvalidTime', 'second']);
    expect(() => index.getByPath('first')).toThrow(expect.objectContaining({ code: 'InvalidTime' }));
  });

  it('of notes throws when a part of the notes tree is missing, and ends there', async () => {
    const dir = await useFixture('empty');
    const repo = await openRepository(dir);
    const index = repo.index();
    await fs.mkdir(path.join(dir, 'ff'));
    for (const file of ['0'.repeat(40), '1'.repeat(40), `ff/${'f'.repeat(38)}`]) {
      await fs.writeFile(path.join(dir, file), 'note');
      index.addPath(file);
    }
    const tree = repo.getTree(index.writeTree());
    repo.commit(tree, 'notes', {
      updateRef: 'refs/notes/commits',
      parents: [],
      author: signature,
      committer: signature,
    });
    const missing = tree.getName('ff')!.id();
    await fs.rm(path.join(dir, '.git/objects', missing.slice(0, 2), missing.slice(2)));

    const notes = (await openRepository(dir)).notes();

    expect(collectWithErrors(notes, x => x.annotatedId)).toEqual(['0'.repeat(40), 'NotFound']);
  });
});
