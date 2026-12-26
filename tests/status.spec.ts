import './no-git-config';
import { mkdir, rename, rm, symlink, utimes, writeFile } from 'node:fs/promises';
import path from 'node:path';
import { describe, expect, it } from 'vitest';
import {
  type DiffDelta,
  initRepository,
  openRepository,
  type Repository,
  type Statuses,
  type StatusOptions,
} from '../index';
import { isTarget } from './env';
import { commitFiles, switchBranch, useFixture } from './fixtures';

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
    expect(statuses.len()).toBe(3);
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
    expect(statuses.len()).toBe(1);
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

function stage(repo: Repository, file: string) {
  const index = repo.index();
  index.addPath(file);
  index.write();
}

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

describe('status entry', () => {
  it.each<{ flag: string; change: (repo: Repository, dir: string) => Promise<void> }>([
    {
      flag: 'indexTypechange',
      change: async (repo, dir) => {
        await rm(path.join(dir, 'first'));
        await symlink('second', path.join(dir, 'first'));
        stage(repo, 'first');
      },
    },
    {
      flag: 'wtTypechange',
      change: async (_, dir) => {
        await rm(path.join(dir, 'first'));
        await symlink('second', path.join(dir, 'first'));
      },
    },
  ])('is $flag', { skip: isTarget('win32') }, async ({ flag, change }) => {
    const dir = await useFixture('commits');
    const repo = await openRepository(dir);
    await change(repo, dir);
    expect(summarize(repo.statuses())).toEqual([`first ${flag}`]);
  });

  it('is conflicted after a merge with conflicts', async () => {
    const repo = await openRepository(await useFixture('empty'));
    const base = await commitFiles(repo, { file: 'base' });
    const theirs = await commitFiles(repo, { file: 'theirs' });
    switchBranch(repo, 'ours', base);
    await commitFiles(repo, { file: 'ours' });
    repo.merge([repo.getAnnotatedCommit(repo.getCommit(theirs))]);
    expect(summarize(repo.statuses())).toEqual(['file conflicted']);
  });

  it('gives the staged and the unstaged difference', async () => {
    const dir = await useFixture('empty');
    const repo = await openRepository(dir);
    await commitFiles(repo, { both: 'committed', staged: 'committed' });
    for (const file of ['both', 'staged']) {
      await writeFile(path.join(dir, file), 'staged');
      stage(repo, file);
    }
    await writeFile(path.join(dir, 'both'), 'unstaged');

    const statuses = repo.statuses();
    expect(statuses.get(2)).toBeNull();
    const [both, staged] = [statuses.get(0)!, statuses.get(1)!];
    const [committedId, stagedId] = [
      repo.head().peelToTree().getName('both')!.id(),
      repo.index().getByPath('both')!.id,
    ];
    const idsOf = (delta: DiffDelta | null) => delta && [delta.oldFile().id(), delta.newFile().id()];

    expect([both.path(), staged.path()]).toEqual(['both', 'staged']);
    expect(idsOf(both.headToIndex())).toEqual([committedId, stagedId]);
    expect(both.indexToWorkdir()!.oldFile().id()).toBe(stagedId);
    expect(both.indexToWorkdir()!.newFile().size()).toBe('unstaged'.length);
    expect(idsOf(staged.headToIndex())).toEqual([committedId, stagedId]);
    expect(staged.indexToWorkdir()).toBeNull();
  });

  it('tells which files the ignore rules apply to, even tracked ones', async () => {
    const dir = await useFixture('commits');
    const repo = await openRepository(dir);
    await writeFile(path.join(dir, '.gitignore'), 'first\n*.log\n');
    const names = ['first', 'second', 'missing.log'];
    expect(names.filter(name => repo.statusShouldIgnore(name))).toEqual(['first', 'missing.log']);
  });
});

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
      group: 'disablePathspecMatch',
      setup: async (_, dir) => {
        await writeFile(path.join(dir, 'first'), 'first-modified');
        await writeFile(path.join(dir, 'f*'), '');
      },
      options: { pathspecs: ['f*'], disablePathspecMatch: true },
      without: ['f* wtNew', 'first wtModified'],
      with: ['f* wtNew'],
    },
    {
      group: 'recurseIgnoredDirs',
      setup: async (_, dir) => {
        await writeFile(path.join(dir, '.git', 'info', 'exclude'), 'logs/\n');
        await mkdir(path.join(dir, 'logs'));
        await writeFile(path.join(dir, 'logs', 'a'), '');
        await writeFile(path.join(dir, 'logs', 'b'), '');
      },
      options: { recurseIgnoredDirs: true },
      without: ['logs/ ignored'],
      with: ['logs/a ignored', 'logs/b ignored'],
    },
    {
      group: 'renameThreshold',
      setup: async (repo, dir) => {
        const lines = Array.from({ length: 10 }, (_, i) => `line ${i}\n`);
        await commitFiles(repo, { lines: lines.join('') });
        await rm(path.join(dir, 'lines'));
        await writeFile(
          path.join(dir, 'renamed'),
          [...lines.slice(0, 3), ...lines.slice(3).map(x => `new ${x}`)].join('')
        );
      },
      options: { renamesIndexToWorkdir: true, renameThreshold: 20 },
      without: ['lines wtDeleted', 'renamed wtNew'],
      with: ['lines wtModified,wtRenamed'],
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
      group: 'includeUnmodified',
      setup: async () => {},
      options: { includeUnmodified: true },
      without: [],
      with: ['first ', 'second '],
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

  it('leaves out submodules with excludeSubmodules', async () => {
    const dir = await useFixture('empty');
    const repo = await openRepository(dir);
    const submodule = await initRepository(path.join(dir, 'sub'));
    const commit = () => commitFiles(submodule, {}, 'commit', { updateRef: 'HEAD', parents: heads });
    const heads: string[] = [];
    heads.push(await commit());
    repo.index().addPath('sub');
    await commitFiles(repo, {});
    await commit();

    expect(summarize(repo.statuses())).toEqual(['sub wtModified']);
    expect(summarize(repo.statuses({ excludeSubmodules: true }))).toEqual([]);
  });

  it('does not read what another handle staged with noRefresh', async () => {
    const dir = await useFixture('empty');
    const repo = await openRepository(dir);
    await writeFile(path.join(dir, 'file'), 'content');
    expect(summarize(repo.statuses())).toEqual(['file wtNew']);

    stage(await openRepository(dir), 'file');

    expect(summarize(repo.statuses({ noRefresh: true }))).toEqual(['file wtNew']);
    expect(summarize(repo.statuses())).toEqual(['file indexNew']);
  });

  it('writes the refreshed stat data of an unchanged file with updateIndex', async () => {
    const dir = await useFixture('empty');
    const repo = await openRepository(dir);
    await commitFiles(repo, { file: 'content' });
    const touched = new Date('2020-01-02T03:04:05Z');
    await utimes(path.join(dir, 'file'), touched, touched);
    const recorded = async () => (await openRepository(dir)).index().getByPath('file')!.mtime;

    repo.statuses();
    expect(await recorded()).not.toEqual(touched);
    repo.statuses({ updateIndex: true });
    expect(await recorded()).toEqual(touched);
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
