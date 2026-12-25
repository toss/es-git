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

const numberSites: Array<[string, () => Promise<Traverse>]> = [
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
];

const sites: typeof numberSites = [
  ...numberSites,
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

  it.each(
    numberSites
  )('%s stops and throws a TypeError when the callback does not return a number', async (_, prepare) => {
    const traverse = await prepare();
    const callback = vi.fn(() => undefined);

    const caught = catchThrown(() => traverse(callback));

    expect(caught?.thrown).toBeInstanceOf(TypeError);
    expect(caught?.thrown).toHaveProperty('message', 'callback must return a number, but returned undefined');
    expect(callback).toHaveBeenCalledTimes(1);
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
