import fs from 'node:fs/promises';
import path from 'node:path';
import { pathToFileURL } from 'node:url';
import { afterAll, beforeEach, describe, expect, it, vi } from 'vitest';
import { cloneRepository, type FetchOptions, openRepository, type Remote, type Repository } from '../index';
import { isTarget } from './env';
import { useFixture } from './fixtures';
import { createRedirectingServer, createRejectingServer } from './http-server';
import { makeTmpDir } from './tmp';

// libgit2 looks up the home directory once, when it is loaded.
const home = await vi.hoisted(async () => {
  const fs = await import('node:fs');
  const os = await import('node:os');
  const path = await import('node:path');
  const home = fs.mkdtempSync(path.join(os.tmpdir(), 'es-git-redirect-home-'));
  process.env.HOME = home;
  process.env.USERPROFILE = home;
  process.env.XDG_CONFIG_HOME = home;
  return home;
});

afterAll(() => fs.rm(home, { recursive: true, force: true }));

const REFSPEC = 'refs/heads/main:refs/heads/main';

type Options = Pick<FetchOptions, 'followRedirects'>;

interface Target {
  repo: Repository;
  dir: string;
  url: string;
  remote: Remote;
}

async function addSubmodule({ repo, url }: Target) {
  const submodule = repo.submodule(pathToFileURL(await useFixture('commits')).toString(), 'child', true);
  await submodule.clone();
  submodule.addToIndex(true);
  submodule.addFinalize();
  repo.config().setString('submodule.child.url', url);
  return submodule;
}

interface Operation {
  name: string;
  /** Config that decides, and the operation to run after it is written. */
  prepare: (target: Target) => Promise<{ config: string; run: (options?: Options) => Promise<unknown> }>;
}

const globalConfig = path.join(home, '.gitconfig');

const operations: Operation[] = [
  {
    name: 'fetch',
    prepare: async ({ dir, remote }) => ({
      config: path.join(dir, '.git', 'config'),
      run: options => remote.fetch([], options && { fetch: options }),
    }),
  },
  {
    name: 'push',
    prepare: async ({ dir, remote }) => ({
      config: path.join(dir, '.git', 'config'),
      run: options => remote.push([REFSPEC], options),
    }),
  },
  {
    name: 'cloneRepository',
    prepare: async ({ url }) => ({
      config: globalConfig,
      run: async options => cloneRepository(url, await makeTmpDir('redirect-clone'), options && { fetch: options }),
    }),
  },
  {
    name: 'submodule update without a repository',
    prepare: async target => {
      await addSubmodule(target);
      await fs.rm(path.join(target.dir, 'child'), { recursive: true });
      await fs.mkdir(path.join(target.dir, 'child'));
      await fs.rm(path.join(target.dir, '.git', 'modules', 'child'), { recursive: true });
      const submodule = target.repo.getSubmodule('child');
      return {
        config: globalConfig,
        run: options => submodule.update(false, options && { fetch: options }),
      };
    },
  },
  {
    name: 'submodule clone with a repository',
    prepare: async ({ repo, dir, url }) => {
      const submodule = repo.submodule(url, 'child', true);
      return {
        config: path.join(dir, '.git', 'modules', 'child', 'config'),
        run: options => submodule.clone(options && { fetch: options }),
      };
    },
  },
];

async function createTarget() {
  const server = await createRejectingServer();
  // libgit2 applies the policy only to redirects to another host.
  const otherHost = server.url.replace('127.0.0.1', 'localhost');
  const url = `${await createRedirectingServer(otherHost)}/repo.git`;
  const dir = await useFixture('commits');
  const repo = await openRepository(dir);
  return { server, target: { repo, dir, url, remote: repo.createRemote('origin', url) } };
}

// On Windows, libgit2 follows redirects only to `https://` URLs.
describe.skipIf(isTarget('win32')).each(operations)('http.followRedirects in $name', ({ prepare }) => {
  beforeEach(() => fs.rm(globalConfig, { force: true }));

  it.each<{ value: string | null; options: Options | undefined; follows: boolean }>([
    { value: 'false', options: undefined, follows: false },
    { value: 'false', options: {}, follows: false },
    { value: 'false', options: { followRedirects: 'Initial' }, follows: true },
    { value: 'true', options: {}, follows: true },
    { value: 'Initial', options: {}, follows: true },
    { value: 'true', options: { followRedirects: 'None' }, follows: false },
    { value: null, options: {}, follows: true },
  ])('$value with options $options', async ({ value, options, follows }) => {
    const { server, target } = await createTarget();
    const { config, run } = await prepare(target);
    if (value != null) {
      if (config !== globalConfig) {
        // The config of the repository wins, so this value must not be read.
        await fs.writeFile(globalConfig, '[http]\n\tfollowRedirects = nonsense\n');
      }
      await fs.appendFile(config, `[http]\n\tfollowRedirects = ${value}\n`);
    }

    await expect(run(options)).rejects.toThrow(follows ? /authentication|401/ : /cannot redirect/);
    expect(server.authorizations.length > 0).toBe(follows);
  });

  it('rejects an invalid value', async () => {
    const { server, target } = await createTarget();
    const { config, run } = await prepare(target);
    await fs.appendFile(config, '[http]\n\tfollowRedirects = nonsense\n');

    await expect(run({})).rejects.toThrow(/nonsense/);
    expect(server.authorizations).toHaveLength(0);
  });
});
