import { mkdir, rename, writeFile } from 'node:fs/promises';
import path from 'node:path';
import { describe, expect, it } from 'vitest';
import { openRepository, type Repository, type Statuses, type StatusOptions } from '../index';
import { isTarget } from './env';
import { useFixture } from './fixtures';

describe('status', () => {
  it('get status entries', { skip: isTarget('win32') }, async () => {
    const p = await useFixture('commits');
    const repo = await openRepository(p);
    await writeFile(path.join(p, 'added'), 'added', 'utf8');
    await writeFile(path.join(p, 'first'), 'first-modified', 'utf8');
    await writeFile(path.join(p, 'added-to-index'), 'added-to-index', 'utf8');

    const index = repo.index();
    index.addPath('added-to-index');
    index.write();

    const statuses = repo.statuses();
    expect(statuses.len()).toBe(3n);
    const entries = [...statuses.iter()];
    expect(entries).toHaveLength(3);
    const getEntry = (path: string) => entries.find(x => x.path() === path)!;
    expect(getEntry('added').status()).toEqual(
      expect.objectContaining({
        current: false,
        indexNew: false,
        wtNew: true,
      })
    );
    expect(getEntry('added-to-index').status()).toEqual(
      expect.objectContaining({
        current: false,
        indexNew: true,
        wtNew: false,
      })
    );
    expect(getEntry('first').status()).toEqual(
      expect.objectContaining({
        current: false,
        indexNew: false,
        wtNew: false,
        wtModified: true,
      })
    );
  });

  it('reports an unchanged file as current and nothing else', async () => {
    const dir = await useFixture('commits');
    const repo = await openRepository(dir);
    // Git for Windows may check the fixture out with CRLF, which differs from the committed blob.
    await writeFile(path.join(dir, 'second'), 'second\n');

    const flags = Object.entries(repo.getStatusFile('second')).filter(([, set]) => set);

    expect(flags).toEqual([['current', true]]);
  });

  it('get status entries (for win32)', { skip: !isTarget('win32') }, async () => {
    const p = await useFixture('empty');
    const repo = await openRepository(p);
    await writeFile(path.join(p, 'added'), 'added', 'utf8');
    const index = repo.index();
    index.addPath('added');
    index.write();

    const statuses = repo.statuses();
    expect(statuses.len()).toBe(1n);
    const entries = [...statuses.iter()];
    expect(entries).toHaveLength(1);
    const getEntry = (path: string) => entries.find(x => x.path() === path)!;
    expect(getEntry('added').status()).toEqual(
      expect.objectContaining({
        current: false,
        indexNew: true,
        wtNew: false,
      })
    );
  });
});

function summarize(statuses: Statuses): string[] {
  return [...statuses.iter()].map(entry => {
    const flags = Object.entries(entry.status())
      .filter(([flag, set]) => set && flag !== 'current')
      .map(([flag]) => flag);
    return `${entry.path()} ${flags.join(',')}`;
  });
}

async function renameStaged(repo: Repository, dir: string, from: string, to: string) {
  await rename(path.join(dir, from), path.join(dir, to));
  const index = repo.index();
  index.removePath(from);
  index.addPath(to);
  index.write();
}

describe('status options', () => {
  it('statuses() with no options reports the index, workdir, untracked dirs recursively and ignored files', {
    skip: isTarget('win32'),
  }, async () => {
    const dir = await useFixture('commits');
    const repo = await openRepository(dir);
    await writeFile(path.join(dir, '.gitignore'), 'ignored.txt\n');
    await writeFile(path.join(dir, 'ignored.txt'), 'ignored');
    await mkdir(path.join(dir, 'dir'));
    await writeFile(path.join(dir, 'dir', 'a'), 'a');
    await writeFile(path.join(dir, 'first'), 'first-modified');
    await writeFile(path.join(dir, 'second'), 'second-staged');
    const index = repo.index();
    index.addPath('second');
    index.write();

    const expected = [
      '.gitignore wtNew',
      'dir/a wtNew',
      'first wtModified',
      'ignored.txt ignored',
      'second indexModified',
    ];
    expect(summarize(repo.statuses())).toEqual(expected);
    expect(summarize(repo.statuses({}))).toEqual(expected);
  });

  const cases: Array<{
    group: string;
    setup: (repo: Repository, dir: string) => Promise<void>;
    options: StatusOptions;
    without: string[];
    with: string[];
  }> = [
    {
      group: 'includeUntracked',
      setup: async (_, dir) => writeFile(path.join(dir, 'untracked'), 'u'),
      options: { includeUntracked: false },
      without: ['untracked wtNew'],
      with: [],
    },
    {
      group: 'includeIgnored',
      setup: async (_, dir) => {
        await writeFile(path.join(dir, '.gitignore'), 'ignored.txt\n');
        await writeFile(path.join(dir, 'ignored.txt'), 'ignored');
      },
      options: { includeIgnored: false },
      without: ['.gitignore wtNew', 'ignored.txt ignored'],
      with: ['.gitignore wtNew'],
    },
    {
      group: 'recurseUntrackedDirs',
      setup: async (_, dir) => {
        await mkdir(path.join(dir, 'dir'));
        await writeFile(path.join(dir, 'dir', 'a'), 'a');
        await writeFile(path.join(dir, 'dir', 'b'), 'b');
      },
      options: { recurseUntrackedDirs: false },
      without: ['dir/a wtNew', 'dir/b wtNew'],
      with: ['dir/ wtNew'],
    },
    {
      group: 'sortCaseSensitively',
      setup: async (_, dir) => {
        await writeFile(path.join(dir, 'a'), 'a');
        await writeFile(path.join(dir, 'B'), 'B');
      },
      options: { sortCaseSensitively: true },
      without: ['a wtNew', 'B wtNew'],
      with: ['B wtNew', 'a wtNew'],
    },
    {
      group: 'pathspecs',
      setup: async (_, dir) => {
        await writeFile(path.join(dir, 'first'), 'first-modified');
        await writeFile(path.join(dir, 'second'), 'second-modified');
      },
      options: { pathspecs: ['sec*'] },
      without: ['first wtModified', 'second wtModified'],
      with: ['second wtModified'],
    },
    {
      group: 'renamesHeadToIndex',
      setup: (repo, dir) => renameStaged(repo, dir, 'first', 'renamed'),
      options: { renamesHeadToIndex: true },
      without: ['first indexDeleted', 'renamed indexNew'],
      with: ['first indexRenamed'],
    },
    {
      group: 'renamesIndexToWorkdir',
      setup: async (_, dir) => rename(path.join(dir, 'first'), path.join(dir, 'renamed')),
      options: { renamesIndexToWorkdir: true, renameThreshold: 100 },
      without: ['first wtDeleted', 'renamed wtNew'],
      with: ['first wtRenamed'],
    },
    {
      group: 'show',
      setup: async (repo, dir) => {
        await writeFile(path.join(dir, 'first'), 'first-modified');
        await writeFile(path.join(dir, 'second'), 'second-staged');
        const index = repo.index();
        index.addPath('second');
        index.write();
      },
      options: { show: 'Index' },
      without: ['first wtModified', 'second indexModified'],
      with: ['second indexModified'],
    },
    {
      group: 'show',
      setup: async (repo, dir) => {
        await writeFile(path.join(dir, 'first'), 'first-modified');
        await writeFile(path.join(dir, 'second'), 'second-staged');
        const index = repo.index();
        index.addPath('second');
        index.write();
      },
      options: { show: 'Workdir' },
      without: ['first wtModified', 'second indexModified'],
      with: ['first wtModified'],
    },
  ];

  it.each(cases)('$group $options changes what is reported', { skip: isTarget('win32') }, async testCase => {
    const dir = await useFixture('commits');
    const repo = await openRepository(dir);
    await testCase.setup(repo, dir);

    expect(summarize(repo.statuses())).toEqual(testCase.without);
    expect(summarize(repo.statuses(testCase.options))).toEqual(testCase.with);
  });

  it.each<[StatusOptions, RegExp]>([
    [{ sortCaseSensitively: true, sortCaseInsensitively: true }, /cannot be combined/],
    [{ noRefresh: true, updateIndex: true }, /cannot be combined/],
    [{ includeUnreadable: true, includeUnreadableAsUntracked: true }, /cannot be combined/],
    [{ renameThreshold: 101 }, /between 0 and 100/],
  ])('statuses(%o) throws', async (options, message) => {
    const repo = await openRepository(await useFixture('commits'));

    expect(() => repo.statuses(options)).toThrow(message);
  });
});
