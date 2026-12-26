import { execFileSync } from 'node:child_process';
import fs from 'node:fs/promises';
import path from 'node:path';
import { fileURLToPath, pathToFileURL } from 'node:url';
import { afterAll, beforeEach, describe, expect, it, vi } from 'vitest';
import { cloneRepository, openRepository, type SubmoduleUpdate } from '../index';
import { commitFiles, useFixture } from './fixtures';
import { hasGit } from './http-server';
import { makeTmpDir } from './tmp';

// libgit2 looks up the home directory once, when it is loaded.
const home = await vi.hoisted(async () => {
  const fs = await import('node:fs');
  const os = await import('node:os');
  const path = await import('node:path');
  const home = fs.mkdtempSync(path.join(os.tmpdir(), 'es-git-submodule-home-'));
  process.env.HOME = home;
  process.env.USERPROFILE = home;
  process.env.XDG_CONFIG_HOME = home;
  return home;
});

afterAll(() => fs.rm(home, { recursive: true, force: true }));

/** Creates a repository that has the repository at `url` as the submodule `name`, and returns its URL. */
async function createParent(url: string, name: string, update?: SubmoduleUpdate) {
  const parent = await openRepository(await useFixture('commits'));
  const submodule = parent.submodule(url, name, true);
  await submodule.clone();
  if (update != null) {
    parent.submoduleSetUpdate(name, update);
  }
  submodule.addFinalize();
  await commitFiles(parent, {}, 'add submodule');
  return pathToFileURL(parent.workdir()!).href;
}

async function readState(directory: string) {
  const config = (await openRepository(directory)).config();
  return {
    sub: (await fs.readdir(path.join(directory, 'sub'))).sort(),
    nested: await fs.readdir(path.join(directory, 'sub/nested')).catch(() => null),
    url: config.findString('submodule.sub.url'),
    update: config.findString('submodule.sub.update'),
  };
}

const FILES = ['.git', 'first', 'second'];

// Without the variables of the caller, which could replace the config in `home`.
const gitEnv = Object.fromEntries(Object.entries(process.env).filter(([name]) => !name.startsWith('GIT_')));

describe('a submodule with `update = none`', () => {
  let middleUrl: string;

  beforeEach(async () => {
    await fs.rm(path.join(home, '.gitconfig'), { force: true });
    const leafUrl = pathToFileURL(await useFixture('commits')).href;
    middleUrl = await createParent(leafUrl, 'nested', 'None');
  });

  it.each<{
    name: string;
    gitmodules?: SubmoduleUpdate;
    globalConfig?: string;
    sub: string[];
    nested: string[] | null;
    update: string | null;
  }>([
    { name: 'none in .gitmodules', gitmodules: 'None', sub: [], nested: null, update: 'none' },
    { name: 'none in the config', globalConfig: 'none', sub: [], nested: null, update: 'none' },
    {
      name: 'checkout in the config, none in .gitmodules',
      gitmodules: 'None',
      globalConfig: 'checkout',
      sub: ['.git', '.gitmodules', 'first', 'nested', 'second'],
      nested: [],
      update: 'checkout',
    },
    {
      name: 'none only in the submodule',
      sub: ['.git', '.gitmodules', 'first', 'nested', 'second'],
      nested: [],
      update: null,
    },
  ])('a recursive clone skips it like git: $name', async ({ gitmodules, globalConfig, ...state }) => {
    const url = await createParent(middleUrl, 'sub', gitmodules);
    const rule = globalConfig == null ? '' : `[submodule "sub"]\n\tupdate = ${globalConfig}\n`;
    await fs.writeFile(path.join(home, '.gitconfig'), `[protocol "file"]\n\tallow = always\n${rule}`);
    const root = await makeTmpDir('submodule-update-none');
    const expected = { sub: state.sub, nested: state.nested, url: middleUrl, update: state.update };

    await cloneRepository(url, path.join(root, 'es-git'), { recursive: true });

    expect(await readState(path.join(root, 'es-git'))).toEqual(expected);
    if (hasGit) {
      const args = ['clone', '-q', '--recurse-submodules', url, 'git'];
      execFileSync('git', args, { cwd: root, stdio: 'pipe', env: gitEnv });
      expect(await readState(path.join(root, 'git'))).toEqual(expected);
    }
  });

  it('a recursive clone that fails for a missing URL leaves the config as it was', async () => {
    const parent = await openRepository(fileURLToPath(await createParent(middleUrl, 'sub', 'None')));
    await commitFiles(
      parent,
      { '.gitmodules': '[submodule "sub"]\n\tpath = sub\n\tupdate = none\n' },
      'remove the URL'
    );
    const directory = path.join(await makeTmpDir('submodule-update-none'), 'clone');

    await expect(
      cloneRepository(pathToFileURL(parent.workdir()!).href, directory, { recursive: true })
    ).rejects.toThrow("no URL configured for submodule 'sub'");

    const config = (await openRepository(directory)).config();
    expect(config.findString('submodule.sub.url')).toBeNull();
    expect(config.findString('submodule.sub.update')).toBeNull();
  });

  it('init({ overwrite: true }) leaves a rule in the global config alone', async () => {
    const url = await createParent(middleUrl, 'sub');
    const repo = await cloneRepository(url, path.join(await makeTmpDir('submodule-update-none'), 'clone'));
    await fs.writeFile(path.join(home, '.gitconfig'), '[submodule "sub"]\n\tupdate = none\n');

    await repo.getSubmodule('sub').init({ overwrite: true });

    const config = (await openRepository(repo.workdir()!)).config();
    expect(config.findString('submodule.sub.url')).toBe(middleUrl);
    expect(config.findEntry('submodule.sub.update')).toMatchObject({ value: 'none', level: 'Global' });
  });

  it('update() checks it out after a recursive clone skipped it', async () => {
    const url = await createParent(middleUrl, 'sub', 'None');
    const directory = path.join(await makeTmpDir('submodule-update-none'), 'clone');
    const repo = await cloneRepository(url, directory, { recursive: true });
    await expect(fs.readdir(path.join(directory, 'sub'))).resolves.toEqual([]);

    await repo.getSubmodule('sub').update();

    await expect(fs.readdir(path.join(directory, 'sub'))).resolves.toEqual(expect.arrayContaining(FILES));
  });
});
