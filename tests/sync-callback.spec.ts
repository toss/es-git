import { mkdir, rm, writeFile } from 'node:fs/promises';
import path from 'node:path';
import { describe, expect, it, vi } from 'vitest';
import { type IndexOnMatchCallbackArgs, openRepository } from '../index';
import { useFixture } from './fixtures';

type Traverse = (callback: () => any) => void;

async function openWithTwoModifiedFiles() {
  const dir = await useFixture('commits');
  await writeFile(path.join(dir, 'first'), 'first-modified');
  await writeFile(path.join(dir, 'second'), 'second-modified');
  return openRepository(dir);
}

const sites: Array<[string, () => Promise<Traverse>]> = [
  [
    'Tree.walk',
    async () => {
      const tree = (await openWithTwoModifiedFiles()).head().peelToTree();
      return callback => tree.walk('PreOrder', callback);
    },
  ],
  [
    'Index.addAll',
    async () => {
      const index = (await openWithTwoModifiedFiles()).index();
      return onMatch => index.addAll(['*'], { onMatch });
    },
  ],
  [
    'Index.removeAll',
    async () => {
      const index = (await openWithTwoModifiedFiles()).index();
      return onMatch => index.removeAll(['*'], { onMatch });
    },
  ],
  [
    'Index.updateAll',
    async () => {
      const index = (await openWithTwoModifiedFiles()).index();
      return onMatch => index.updateAll(['*'], { onMatch });
    },
  ],
  [
    'Repository.tagForeach',
    async () => {
      const repo = await openRepository(await useFixture('tag'));
      return callback => repo.tagForeach(callback);
    },
  ],
];

function catchThrown(run: () => void): { thrown: unknown } | undefined {
  try {
    run();
  } catch (thrown) {
    return { thrown };
  }
  return undefined;
}

describe('synchronous callbacks', () => {
  describe.each(sites)('%s', (_, prepare) => {
    it.each([
      ['an Error', new Error('user error')],
      ['a string', 'user error'],
      ['a symbol', Symbol('user error')],
      ['undefined', undefined],
    ])('stops and throws the same value when the callback throws %s', async (_, value) => {
      const traverse = await prepare();
      const callback = vi.fn(() => {
        throw value;
      });

      const caught = catchThrown(() => traverse(callback));

      expect(caught).toBeDefined();
      expect(caught?.thrown).toBe(value);
      expect(callback).toHaveBeenCalledTimes(1);
    });
  });

  const unknownValues: Array<[unknown, string]> = [
    ['Stop', '"Stop"'],
    ['', '""'],
    [Number.NaN, 'NaN'],
    [Promise.resolve(), 'object'],
  ];

  it.each(
    sites.flatMap(([name, prepare]) => {
      const [expected, rejected]: [string, typeof unknownValues] =
        name === 'Repository.tagForeach'
          ? [
              "nothing, a boolean or 'stop'",
              [
                ['skip', '"skip"'],
                [1, '1'],
              ],
            ]
          : [
              "nothing, a number, 'skip' or 'stop'",
              [
                [true, 'true'],
                [false, 'false'],
              ],
            ];
      return [...unknownValues, ...rejected].map(([value, returned]) => ({ name, prepare, value, returned, expected }));
    })
  )('$name stops and throws a TypeError when the callback returns $returned', async ({
    prepare,
    value,
    returned,
    expected,
  }) => {
    const traverse = await prepare();
    const callback = vi.fn(() => value);

    const caught = catchThrown(() => traverse(callback));

    expect(caught?.thrown).toBeInstanceOf(TypeError);
    expect(caught?.thrown).toHaveProperty('message', `callback must return ${expected}, but returned ${returned}`);
    expect(callback).toHaveBeenCalledTimes(1);
  });

  const indexReturns = [
    { returns: [undefined, undefined], changed: ['first', 'second'] },
    { returns: [null, null], changed: ['first', 'second'] },
    { returns: [0, 0], changed: ['first', 'second'] },
    { returns: ['skip', undefined], changed: ['second'] },
    { returns: [1, 0], changed: ['second'] },
    { returns: [undefined, 'stop'], changed: ['first'] },
    { returns: ['stop'], changed: [] },
    { returns: [0, -1], changed: ['first'], throws: true },
    { returns: [0.5, -0.5], changed: [], throws: true },
  ] as const;

  it.each(
    (['addAll', 'removeAll', 'updateAll'] as const).flatMap(method => indexReturns.map(row => ({ method, ...row })))
  )('Index.$method changes $changed when onMatch returns $returns', async ({ method, returns, changed, ...row }) => {
    const index = (await openWithTwoModifiedFiles()).index();
    const list = () => new Map([...index.entries()].map(entry => [entry.path.toString(), entry.id]));
    const before = list();
    const pending = [...returns];
    const onMatch = vi.fn(() => pending.shift());

    const caught = catchThrown(() => index[method](['*'], { onMatch }));

    expect(caught !== undefined).toBe('throws' in row);
    expect(onMatch).toHaveBeenCalledTimes(returns.length);
    const after = list();
    expect([...before.keys()].filter(name => before.get(name) !== after.get(name))).toEqual(changed);
  });

  const preOrder = ['dir', 'dir/a', 'dir/b', 'last'];
  const postOrder = ['dir/a', 'dir/b', 'dir', 'last'];

  it.each([
    { mode: 'PreOrder', on: 'dir', value: undefined, visited: preOrder },
    { mode: 'PreOrder', on: 'dir', value: null, visited: preOrder },
    { mode: 'PreOrder', on: 'dir', value: 0, visited: preOrder },
    { mode: 'PreOrder', on: 'dir', value: 'skip', visited: ['dir', 'last'] },
    { mode: 'PreOrder', on: 'dir', value: 1, visited: ['dir', 'last'] },
    { mode: 'PreOrder', on: 'dir/a', value: 'stop', visited: ['dir', 'dir/a'] },
    { mode: 'PreOrder', on: 'dir/a', value: -1, visited: ['dir', 'dir/a'], throws: true },
    { mode: 'PostOrder', on: 'dir/a', value: 'skip', visited: postOrder },
    { mode: 'PostOrder', on: 'dir/a', value: 'stop', visited: ['dir/a'] },
  ] as const)('Tree.walk in $mode visits $visited when the callback returns $value on $on', async ({
    mode,
    on,
    value,
    visited,
    ...row
  }) => {
    const dir = await useFixture('empty');
    const repo = await openRepository(dir);
    await mkdir(path.join(dir, 'dir'));
    for (const name of ['dir/a', 'dir/b', 'last']) {
      await writeFile(path.join(dir, name), name);
    }
    const index = repo.index();
    index.addAll(['*']);
    const tree = repo.getTree(index.writeTree());
    const names = new Map(preOrder.map(name => [tree.getPath(name)?.id(), name]));
    const seen: Array<string | undefined> = [];

    const caught = catchThrown(() =>
      tree.walk(mode, entry => {
        const name = names.get(entry.id());
        seen.push(name);
        return name === on ? value : 0;
      })
    );

    expect(caught !== undefined).toBe('throws' in row);
    expect(seen).toEqual(visited);
  });

  const emptyPathspecs = (['addAll', 'removeAll', 'updateAll'] as const).flatMap(method =>
    [[], [''], ['/']].map(pathspecs => ({ method, pathspecs }))
  );

  it.each(emptyPathspecs)('Index.$method($pathspecs) selects the same files with onMatch as without it', async ({
    method,
    pathspecs,
  }) => {
    const select = async (options?: { onMatch: (args: IndexOnMatchCallbackArgs) => number }) => {
      const dir = await useFixture('commits');
      const index = (await openRepository(dir)).index();
      await writeFile(path.join(dir, 'first'), 'first-modified');
      await rm(path.join(dir, 'second'));
      await mkdir(path.join(dir, 'nested'));
      for (const name of ['.dotfile', 'nested/[a]', 'ignored']) {
        await writeFile(path.join(dir, name), name);
      }
      await writeFile(path.join(dir, '.gitignore'), 'ignored');
      index[method](pathspecs, options);
      return [...index.entries()].map(entry => `${entry.path} ${entry.id}`);
    };
    const onMatch = vi.fn((_: IndexOnMatchCallbackArgs) => 0);

    expect(await select({ onMatch })).toEqual(await select());

    const added = method === 'addAll' ? ['.dotfile', '.gitignore', 'nested/[a]'] : [];
    expect(onMatch.mock.calls.map(([args]) => args)).toEqual(
      [...added, 'first', 'second'].sort().map(path => ({ path, pathspec: '.' }))
    );
  });
});
