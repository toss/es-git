import './no-git-config';
import { execFileSync } from 'node:child_process';
import fs from 'node:fs/promises';
import path from 'node:path';
import { pathToFileURL } from 'node:url';
import { describe, expect, it } from 'vitest';
import { type Config, cloneRepository, openRepository, type Repository, type SubmoduleUpdate } from '../index';
import { commitFiles, useFixture } from './fixtures';
import { hasGit } from './http-server';
import { makeTmpDir } from './tmp';

const RULES = ['Checkout', 'Rebase', 'Merge', 'None'] as const;

/** `git submodule` before 2.51 uses `origin` even if another remote is the only one. */
function gitUsesOnlyRemote() {
  const [, major, minor] = /(\d+)\.(\d+)/.exec(execFileSync('git', ['--version'], { encoding: 'utf8' }))!;
  return Number(major) > 2 || (Number(major) === 2 && Number(minor) >= 51);
}

/** Creates a repository with the submodule `sub`, which has a commit, and returns the URLs of both. */
async function createParent(rule: SubmoduleUpdate) {
  const url = pathToFileURL(await useFixture('commits')).href;
  const parent = await openRepository(await useFixture('commits'));
  const submodule = parent.submodule(url, 'sub', true);
  await submodule.clone();
  if (rule !== 'Checkout') {
    parent.submoduleSetUpdate('sub', rule);
  }
  submodule.addFinalize();
  await commitFiles(parent, {}, 'add submodule');
  return { url, parentUrl: pathToFileURL(parent.workdir()!).href };
}

async function cloneParent(parentUrl: string, options?: { recursive: boolean }) {
  return await cloneRepository(parentUrl, path.join(await makeTmpDir('submodule-init'), 'clone'), options);
}

/** The entries about submodules, without the one that only git writes and that libgit2 does not know. */
async function submoduleEntries(repo: Repository) {
  const config = (await openRepository(repo.workdir()!)).config();
  return [...config.entries()]
    .filter(entry => entry.name.startsWith('submodule.') && !entry.name.endsWith('.active'))
    .map(entry => `${entry.name}=${entry.value}`)
    .sort();
}

function expectedEntries(url: string, rule: SubmoduleUpdate) {
  const update = rule === 'Checkout' ? [] : [`submodule.sub.update=${rule.toLowerCase()}`];
  return [...update, `submodule.sub.url=${url}`];
}

describe('initializing a submodule', () => {
  it.each(RULES)('init() writes what git writes for the update rule %s', async rule => {
    const { url, parentUrl } = await createParent(rule);
    const repo = await cloneParent(parentUrl);

    await repo.getSubmodule('sub').init();

    expect(await submoduleEntries(repo)).toEqual(expectedEntries(url, rule));
    if (hasGit) {
      const byGit = await cloneParent(parentUrl);
      execFileSync('git', ['submodule', 'init'], { cwd: byGit.workdir()!, stdio: 'pipe' });
      expect(await submoduleEntries(byGit)).toEqual(expectedEntries(url, rule));
    }
  });

  it.each(RULES)('update() and a recursive clone write the same for the update rule %s', async rule => {
    const { url, parentUrl } = await createParent(rule);
    const updated = await cloneParent(parentUrl);

    await updated.getSubmodule('sub').update({ init: true });

    expect(await submoduleEntries(updated)).toEqual(expectedEntries(url, rule));
    expect(await submoduleEntries(await cloneParent(parentUrl, { recursive: true }))).toEqual(
      expectedEntries(url, rule)
    );
  });

  it.each(RULES)('replaces the entries of the config only with overwrite: %s', async rule => {
    const { url, parentUrl } = await createParent(rule);
    const repo = await cloneParent(parentUrl, { recursive: true });
    const config = repo.config();
    config.setString('submodule.sub.url', 'https://example.com/own.git');
    config.setString('submodule.sub.update', 'own');
    const submodule = repo.getSubmodule('sub');

    await submodule.init();
    expect(await submoduleEntries(repo)).toEqual([
      'submodule.sub.update=own',
      'submodule.sub.url=https://example.com/own.git',
    ]);

    await submodule.init({ overwrite: true });
    expect(await submoduleEntries(repo)).toEqual(expectedEntries(url, rule));
  });

  it('init({ overwrite: true }) leaves the remote of a submodule that is checked out alone', async () => {
    const { parentUrl } = await createParent('Rebase');
    const repo = await cloneParent(parentUrl, { recursive: true });
    const submodule = repo.getSubmodule('sub');
    (await submodule.open()).config().setString('remote.origin.url', 'https://example.com/own.git');

    await submodule.init({ overwrite: true });

    expect((await submodule.open()).getRemote('origin').url()).toBe('https://example.com/own.git');
  });

  /** Runs `init()` and `git submodule init`, each in the repository that `configure` returns for its own clone. */
  async function initBoth(configure: (repo: Repository) => Promise<Repository>) {
    const { parentUrl } = await createParent('Rebase');
    const run = async (init: (repo: Repository) => unknown) => {
      const repo = await configure(await cloneParent(parentUrl));
      await init(repo);
      return await submoduleEntries(repo);
    };
    const written = await run(repo => repo.getSubmodule('sub').init());
    const byGit = hasGit
      ? await run(repo => execFileSync('git', ['submodule', 'init'], { cwd: repo.workdir()!, stdio: 'pipe' }))
      : written;
    return { written, byGit };
  }

  async function setUrl(repo: Repository, url: string) {
    const file = path.join(repo.workdir()!, '.gitmodules');
    const content = await fs.readFile(file, 'utf8');
    await fs.writeFile(file, content.replace(/url = .*/, `url = ${url}`));
  }

  it.each<{
    name: string;
    url?: string;
    expected: string;
    configure: (config: Config, branch: string) => void;
    differsInGit?: boolean;
  }>([
    ...[
      { origin: 'https://example.com/a/repo.git', url: '../lib.git', expected: 'https://example.com/a/lib.git' },
      { origin: 'https://example.com/a/repo.git', url: './lib/', expected: 'https://example.com/a/repo.git/lib' },
      { origin: 'git@example.com:a/repo.git', url: '../lib.git', expected: 'git@example.com:a/lib.git' },
      { origin: 'git@example.com:repo.git', url: '../lib.git', expected: 'git@example.com:lib.git' },
    ].map(({ origin, ...row }) => ({
      ...row,
      name: `${row.url} against ${origin}`,
      configure: (config: Config) => config.setString('remote.origin.url', origin),
    })),
    {
      name: 'a remote with insteadOf',
      expected: 'https://example.com/lib.git',
      configure: config => {
        config.setString('remote.origin.url', 'https://example.com/repo.git');
        config.setString('url.ssh://git@example.com/.insteadOf', 'https://example.com/');
      },
    },
    {
      name: 'the remote of a branch without an upstream',
      expected: 'https://example.com/fork/lib.git',
      configure: (config, branch) => {
        config.setString('remote.fork.url', 'https://example.com/fork/repo.git');
        config.setString(`branch.${branch}.remote`, 'fork');
        config.remove(`branch.${branch}.merge`);
      },
    },
    {
      name: 'origin next to another remote',
      expected: 'https://example.com/lib.git',
      configure: (config, branch) => {
        config.setString('remote.origin.url', 'https://example.com/repo.git');
        config.setString('remote.fork.url', 'https://example.com/fork/repo.git');
        config.remove(`branch.${branch}.remote`);
      },
    },
    {
      name: 'the only remote',
      expected: 'https://example.com/fork/lib.git',
      configure: (config, branch) => {
        config.remove('remote.origin.url');
        config.remove('remote.origin.fetch');
        config.remove(`branch.${branch}.remote`);
        config.setString('remote.fork.url', 'https://example.com/fork/repo.git');
      },
      differsInGit: hasGit && !gitUsesOnlyRemote(),
    },
  ])('init() resolves a relative URL like git: $name', async ({
    url = '../lib.git',
    expected,
    configure,
    differsInGit = false,
  }) => {
    const { written, byGit } = await initBoth(async repo => {
      await setUrl(repo, url);
      configure(repo.config(), repo.head().shorthand());
      return repo;
    });

    expect(written).toEqual(expectedEntries(expected, 'Rebase'));
    if (!differsInGit) {
      expect(byGit).toEqual(written);
    }
  });

  it('init() resolves a relative URL against a linked worktree if there is no remote', async () => {
    const directories: string[] = [];
    const { written, byGit } = await initBoth(async repo => {
      repo.config().remove('remote.origin.url');
      const directory = await fs.realpath(await makeTmpDir('submodule-worktree'));
      directories.push(directory.replaceAll('\\', '/'));
      const linked = path.join(directory, 'linked');
      repo.worktree('linked', linked);
      const worktree = await openRepository(linked);
      await setUrl(worktree, '../lib');
      return worktree;
    });

    const expected = directories.map(x => expectedEntries(`${x}/lib`, 'Rebase'));
    expect(written).toEqual(expected[0]);
    if (hasGit) {
      expect(byGit).toEqual(expected[1]);
    }
  });

  it('update({ init: true }) writes the rule next to a URL that is already set', async () => {
    const { written, byGit } = await initBoth(async repo => {
      repo.config().setString('submodule.sub.url', 'https://example.com/own.git');
      return repo;
    });
    const { url, parentUrl } = await createParent('Rebase');
    const updated = await cloneParent(parentUrl);
    updated.config().setString('submodule.sub.url', url);

    await updated.getSubmodule('sub').update({ init: true });

    expect(await submoduleEntries(updated)).toEqual(expectedEntries(url, 'Rebase'));
    expect(written).toEqual(expectedEntries('https://example.com/own.git', 'Rebase'));
    expect(byGit).toEqual(written);
  });

  it('needs a URL in .gitmodules only if the config has none', async () => {
    const { url, parentUrl } = await createParent('Rebase');
    const repo = await cloneParent(parentUrl);
    const file = path.join(repo.workdir()!, '.gitmodules');
    await fs.writeFile(file, '[submodule "sub"]\n\tpath = sub\n\tupdate = rebase\n');

    await expect(repo.getSubmodule('sub').init()).rejects.toThrow("no URL configured for submodule 'sub'");
    expect(await submoduleEntries(repo)).toEqual([]);

    repo.config().setString('submodule.sub.url', url);
    await repo.getSubmodule('sub').init({ overwrite: true });
    expect(await submoduleEntries(repo)).toEqual(expectedEntries(url, 'Rebase'));
  });

  it('resolves a relative URL that was written on Windows', async () => {
    const { parentUrl } = await createParent('Checkout');
    const repo = await cloneParent(parentUrl);
    repo.config().setString('remote.origin.url', 'https://example.com/team/repo.git');
    const file = path.join(repo.workdir()!, '.gitmodules');
    await fs.writeFile(file, '[submodule "sub"]\n\tpath = sub\n\turl = "..\\\\lib.git"\n');

    await repo.getSubmodule('sub').init();

    expect(await submoduleEntries(repo)).toEqual(expectedEntries('https://example.com/team/lib.git', 'Checkout'));
  });

  it('never copies a command from .gitmodules', async () => {
    const { parentUrl } = await createParent('Checkout');
    const repo = await cloneParent(parentUrl);
    const file = path.join(repo.workdir()!, '.gitmodules');
    await fs.appendFile(file, '\tupdate = !touch injected\n');

    const init = async () => await repo.getSubmodule('sub').init({ overwrite: true });

    await expect(init()).rejects.toThrow("invalid value for submodule 'update' property: '!touch injected'");
    expect(await submoduleEntries(repo)).toEqual([]);
  });
});
