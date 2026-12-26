import { execFileSync } from 'node:child_process';
import fs from 'node:fs/promises';
import path from 'node:path';
import { describe, expect, it, vi } from 'vitest';
import { type Index, type IndexOnMatchCallbackArgs, openRepository, type Repository } from '../index';
import { isTarget } from './env';
import { commitFiles, signature, useFixture } from './fixtures';
import { hasGit } from './http-server';

// Windows does not allow these names.
const backslashNames = isTarget('win32') ? [] : ['b\\s/f', '#\\s/f', '#a\\'];
const whitespaceNames = isTarget('win32') ? [] : [' ', '\t', '\n', 'a ', 'a\nb', 'a\r'];
const names = [
  '!',
  '!b',
  '#a',
  '#ab',
  '#d/f',
  '[x]/f',
  '[[]x]',
  'a',
  'b',
  'bs/f',
  '#s/f',
  ...backslashNames,
  ...whitespaceNames,
];

const pathspecLists = [
  ['#a'],
  ['#d'],
  ['#d/'],
  ['#*'],
  ['#a', 'b'],
  ['#a', '#d/f'],
  ['b', '!'],
  ['!'],
  ['.'],
  ['./'],
  ['./a'],
  ['././/a', 'b'],
  ['./#a'],
  ['./#d/'],
  ['./[ab]/'],
  ['./*/'],
  ['./!b'],
  ['!./b'],
  ...whitespaceNames.flatMap(name => [[name], ['b', name]]),
  ...(isTarget('win32') ? [] : [['*\n*'], ['a\\ '], ['[\n]'], ['#a\\'], ['./b\\s/'], ['#\\s/'], ['b\\'], ['#*\\']]),
];

const literalLists = [['[x]'], ['./[x]'], ['[x]/', '#a'], ...(isTarget('win32') ? [] : [['b\\s', '#a']])];

function git(cwd: string, ...args: string[]) {
  return execFileSync('git', args, { cwd, encoding: 'utf8' });
}

/** Commits a file for each name, and then changes them all. */
async function createRepository() {
  const dir = await useFixture('empty');
  const repo = await openRepository(dir);
  const write = async (content: string) => {
    for (const name of names) {
      await fs.mkdir(path.dirname(path.join(dir, name)), { recursive: true });
      await fs.writeFile(path.join(dir, name), content);
    }
  };
  await write('old');
  const index = repo.index();
  for (const name of names) {
    index.addPath(name);
  }
  index.write();
  repo.commit(repo.getTree(index.writeTree()), 'files', {
    updateRef: 'HEAD',
    author: signature,
    committer: signature,
    parents: [repo.head().target()!],
  });
  const change = () => write('changed');
  await change();
  return { dir, change };
}

function changedEntries(repo: Repository, change: (index: ReturnType<Repository['index']>) => void, files = names) {
  const index = repo.index();
  const ids = () => new Map([...index.entries()].map(entry => [entry.path, entry.id]));
  const before = ids();
  change(index);
  const after = ids();
  return files.filter(name => before.get(name) !== after.get(name));
}

function addConflict(dir: string, index: Index, name: string) {
  const { id } = index.getByPath(name)!;
  index.removePath(name);
  index.write();
  execFileSync('git', ['update-index', '-z', '--index-info'], {
    cwd: dir,
    input: [1, 2, 3].map(stage => `100644 ${id} ${stage}\t${name}\0`).join(''),
  });
  index.read(true);
}

type Select = (
  repo: Repository,
  pathspecs: string[],
  disablePathspecMatch: boolean,
  files?: string[]
) => string[] | Promise<string[]>;

const operations: Array<{ name: string; select: Select; hasLiteral: boolean }> = [
  {
    name: 'Index.addAll()',
    select: (repo, pathspecs, disablePathspecMatch, files) =>
      changedEntries(repo, index => index.addAll(pathspecs, { disablePathspecMatch }), files),
    hasLiteral: true,
  },
  {
    name: 'Index.updateAll()',
    select: (repo, pathspecs) => changedEntries(repo, index => index.updateAll(pathspecs)),
    hasLiteral: false,
  },
  {
    name: 'Index.removeAll()',
    select: (repo, pathspecs) => changedEntries(repo, index => index.removeAll(pathspecs)),
    hasLiteral: false,
  },
  {
    name: 'Repository.statuses()',
    select: (repo, pathspecs, disablePathspecMatch) =>
      [...repo.statuses({ pathspecs, disablePathspecMatch }).iter()].map(entry => entry.path()),
    hasLiteral: true,
  },
  {
    name: 'Repository.diffIndexToWorkdir()',
    select: (repo, pathspecs, disablePathspecMatch) =>
      [...repo.diffIndexToWorkdir(null, { pathspecs, disablePathspecMatch }).deltas()].map(x => x.newFile().path()!),
    hasLiteral: true,
  },
  {
    name: 'Repository.checkoutHead()',
    select: async (repo, pathspecs, disablePathspecMatch, files = names) => {
      for (const pathspec of pathspecs) {
        repo.checkoutHead({ force: true, path: pathspec, disablePathspecMatch });
      }
      const contents = await Promise.all(files.map(name => fs.readFile(path.join(repo.workdir()!, name), 'utf8')));
      return files.filter((_, i) => contents[i] === 'old');
    },
    hasLiteral: true,
  },
];

const modes = operations.flatMap(({ hasLiteral, ...operation }) =>
  (hasLiteral ? [false, true] : [false]).map(isLiteral => ({ ...operation, isLiteral }))
);

describe('pathspecs', () => {
  it.skipIf(!hasGit).each(modes)(
    '$name selects what git does, disablePathspecMatch=$isLiteral',
    async ({ select, isLiteral }) => {
      const { dir, change } = await createRepository();

      const lists = isLiteral ? [...pathspecLists, ...literalLists] : pathspecLists;

      const expected = lists.map(pathspecs => {
        const mode = isLiteral ? ['--literal-pathspecs'] : [];
        const files = git(dir, ...mode, 'ls-files', '-z', '--', ...pathspecs);
        return { pathspecs, files: files.split('\0').filter(Boolean).sort() };
      });
      const actual: typeof expected = [];
      for (const pathspecs of lists) {
        const files = await select(await openRepository(dir), pathspecs, isLiteral);
        actual.push({ pathspecs, files: [...files].sort() });
        await change();
      }

      expect(actual).toEqual(expected);
    }
  );

  it.each(modes)('$name selects nothing for a pathspec without a name, disablePathspecMatch=$isLiteral', async ({
    select,
    isLiteral,
  }) => {
    const { dir } = await createRepository();
    // As a name, `!/` is a directory.
    for (const pathspec of isLiteral ? ['', '/'] : ['', '/', '!/']) {
      expect({ pathspec, files: await select(await openRepository(dir), [pathspec], isLiteral) }).toEqual({
        pathspec,
        files: [],
      });
    }
  });

  it.each(modes.filter(x => x.isLiteral))('$name selects the directory `!` by name', async ({ select }) => {
    const { dir } = await createRepository();
    await fs.rm(path.join(dir, '!'));
    await fs.mkdir(path.join(dir, '!'));
    await fs.writeFile(path.join(dir, '!', 'f'), 'old');
    const repo = await openRepository(dir);
    const index = repo.index();
    index.removePath('!');
    index.addPath('!/f');
    index.write();
    await commitFiles(repo, {}, 'directory');
    await fs.writeFile(path.join(dir, '!', 'f'), 'changed');

    const selected = await select(await openRepository(dir), ['!/'], true, ['!/f', 'a', 'b']);

    expect(selected).toEqual(['!/f']);
  });

  it.each(
    modes.filter(x => !x.name.startsWith('Index.'))
  )('$name selects no file for the name of a directory, disablePathspecMatch=$isLiteral', async ({
    select,
    isLiteral,
  }) => {
    const { dir } = await createRepository();
    for (const pathspec of ['#a/', './a/', './#a/']) {
      const files = await select(await openRepository(dir), [pathspec], isLiteral);
      expect({ pathspec, files }).toEqual({ pathspec, files: [] });
    }
  });

  it('excludes what follows the exclamation mark', async () => {
    const { dir } = await createRepository();
    const repo = await openRepository(dir);
    const selected = [...repo.statuses({ pathspecs: ['!#a', '#*'] }).iter()].map(entry => entry.path());
    expect(selected).toEqual(names.filter(name => name.startsWith('#') && name !== '#a').sort());
  });

  it.each([
    'addAll',
    'updateAll',
    'removeAll',
  ] as const)('Index.%s() gives onMatch the pathspec without a trailing slash', async method => {
    const { dir } = await createRepository();
    const index = (await openRepository(dir)).index();
    const onMatch = vi.fn((_: IndexOnMatchCallbackArgs) => 0);
    index[method](['./#a', '#d/', ...whitespaceNames], { onMatch });
    expect(onMatch.mock.calls.map(([args]) => args)).toEqual(
      [
        { path: '#a', pathspec: '#a' },
        { path: '#d/f', pathspec: '#d' },
        ...whitespaceNames.map(name => ({ path: name, pathspec: name })),
      ].sort((a, b) => (a.path < b.path ? -1 : 1))
    );
  });

  it.each([
    { pathspecs: ['b', '#new', '!new'], expected: ['!new/', '#new/', 'b'] },
    { pathspecs: ['!new', 'new'], expected: ['!new/', 'new/'] },
  ])('statuses() finds untracked directories by name: $pathspecs', async ({ pathspecs, expected }) => {
    const { dir } = await createRepository();
    const repo = await openRepository(dir);
    for (const name of ['#new', '!new', 'new']) {
      await fs.mkdir(path.join(dir, name));
      await fs.writeFile(path.join(dir, name, 'f'), '');
    }
    const statuses = repo.statuses({
      pathspecs,
      disablePathspecMatch: true,
      recurseUntrackedDirs: false,
    });
    expect([...statuses.iter()].map(entry => entry.path())).toEqual(expected);
  });

  it.skipIf(!hasGit).each([
    { conflict: 'b', selected: '#a', disablePathspecMatch: false },
    { conflict: 'b', selected: '#a', disablePathspecMatch: true },
    ...(isTarget('win32')
      ? []
      : [
          { conflict: 'a', selected: 'a ', disablePathspecMatch: false },
          { conflict: 'a', selected: 'a ', disablePathspecMatch: true },
          { conflict: 'a', selected: 'a\nb', disablePathspecMatch: true },
        ]),
  ])(
    'checkoutIndex() of $selected does not write the conflict of $conflict, disablePathspecMatch=$disablePathspecMatch',
    async ({ conflict, selected, disablePathspecMatch }) => {
      const { dir } = await createRepository();
      const repo = await openRepository(dir);
      const index = repo.index();
      addConflict(dir, index, conflict);

      repo.checkoutIndex(index, { force: true, path: selected, disablePathspecMatch });

      expect(await fs.readFile(path.join(dir, conflict), 'utf8')).toBe('changed');
      expect(await fs.readFile(path.join(dir, selected), 'utf8')).toBe('old');
    }
  );

  it.skipIf(!hasGit).each([
    { path: '*', disablePathspecMatch: true },
    { path: './*', disablePathspecMatch: true },
    { path: './b/', disablePathspecMatch: true },
    { path: './b/', disablePathspecMatch: false },
  ])(
    'checkoutHead() keeps the conflict of a file that $path does not select, disablePathspecMatch=$disablePathspecMatch',
    async options => {
      const { dir } = await createRepository();
      const repo = await openRepository(dir);
      addConflict(dir, repo.index(), 'b');

      repo.checkoutHead({ force: true, ...options });

      expect(repo.index().hasConflicts()).toBe(true);
    }
  );
});
