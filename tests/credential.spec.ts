import './no-git-config';

import fs from 'node:fs/promises';
import os from 'node:os';
import path from 'node:path';
import { pathToFileURL } from 'node:url';
import { beforeAll, beforeEach, describe, expect, it, onTestFinished, vi } from 'vitest';
import {
  type Credential,
  type CredentialCallbackArgs,
  cloneRepository,
  initRepository,
  isPushRejectedError,
  openRepository,
} from '../index';
import { useFixture } from './fixtures';
import { basicAuthorization, createGitHttpServer, createRejectingServer, hasGit } from './http-server';
import { canUseGit, createSshAgent, createSshKey, createSshServer, type SshServer } from './ssh-server';
import { makeTmpDir } from './tmp';

const auth = { username: 'alice', password: 'secret' };

async function serveBareRepository() {
  const root = await makeTmpDir('http-root');
  const source = await openRepository(await useFixture('commits'));
  await cloneRepository(source.path(), path.join(root, 'repo.git'), { bare: true });
  const head = source.head().target()!;
  const server = await createGitHttpServer(root, auth);
  return { root, head, server, url: `${server.url}/repo.git` };
}

describe('credential callback', () => {
  it('passes the url, the username in the url and the allowed types', async () => {
    const server = await createRejectingServer();
    const credential = vi.fn((_args: CredentialCallbackArgs) => null);

    await expect(
      cloneRepository(`${server.url.replace('http://', 'http://bob@')}/repo.git`, await makeTmpDir('clone'), {
        fetch: { credential },
      })
    ).rejects.toThrow(/credential callback returned no credential/);
    await expect(
      cloneRepository(`${server.url}/repo.git`, await makeTmpDir('clone'), { fetch: { credential } })
    ).rejects.toThrow(/credential callback returned no credential/);

    expect(credential).toHaveBeenCalledTimes(2);
    expect(credential.mock.calls[0]![0]).toEqual({
      url: `${server.url.replace('http://', 'http://bob@')}/repo.git`,
      usernameFromUrl: 'bob',
      allowedTypes: expect.arrayContaining(['Plain']),
    });
    expect(credential.mock.calls[1]![0]).toEqual({
      url: `${server.url}/repo.git`,
      usernameFromUrl: null,
      allowedTypes: expect.arrayContaining(['Plain']),
    });
  });

  it('aborts when the callback returns undefined', async () => {
    const server = await createRejectingServer();
    const credential = vi.fn(() => undefined);
    await expect(
      cloneRepository(`${server.url}/repo.git`, await makeTmpDir('clone'), { fetch: { credential } })
    ).rejects.toThrow(/credential callback returned no credential for http:\/\/127\.0\.0\.1:\d+\/repo\.git/);
    expect(credential).toHaveBeenCalledTimes(1);
  });

  it('aborts with the reason when the callback throws', async () => {
    const server = await createRejectingServer();
    const credential = vi.fn(() => {
      throw new Error('no token for this host');
    });
    await expect(
      cloneRepository(`${server.url}/repo.git`, await makeTmpDir('clone'), { fetch: { credential } })
    ).rejects.toThrow(/credential callback threw: Error: no token for this host/);
    expect(credential).toHaveBeenCalledTimes(1);
  });

  it('aborts with the reason when the returned promise rejects', async () => {
    const server = await createRejectingServer();
    const credential = vi.fn(async () => {
      throw new Error('keychain is locked');
    });
    await expect(
      cloneRepository(`${server.url}/repo.git`, await makeTmpDir('clone'), { fetch: { credential } })
    ).rejects.toThrow(/credential callback rejected: Error: keychain is locked/);
    expect(credential).toHaveBeenCalledTimes(1);
  });

  it('aborts when the promise resolves to null', async () => {
    const server = await createRejectingServer();
    const credential = vi.fn(async () => null);
    await expect(
      cloneRepository(`${server.url}/repo.git`, await makeTmpDir('clone'), { fetch: { credential } })
    ).rejects.toThrow(/credential callback returned no credential/);
    expect(credential).toHaveBeenCalledTimes(1);
  });

  it('aborts when the callback returns a credential type the remote does not accept', async () => {
    const server = await createRejectingServer();
    await expect(
      cloneRepository(`${server.url}/repo.git`, await makeTmpDir('clone'), {
        fetch: { credential: () => ({ type: 'SSHKeyFromAgent' }) },
      })
    ).rejects.toThrow(/credential callback returned a SSHKeyFromAgent credential, but .* accepts only .*Plain/);
  });

  it.each([
    ['returned by the callback', () => ({ type: 'Plain' }), /credential\.password is required for Plain credentials/],
    ['given as an object', { type: 'Username' }, /credential\.username is required for Username credentials/],
  ])('aborts on a credential without its required field %s', async (_, credential, reason) => {
    const server = await createRejectingServer();
    await expect(
      cloneRepository(`${server.url}/repo.git`, await makeTmpDir('clone'), {
        fetch: { credential: credential as any },
      })
    ).rejects.toThrow(reason);
  });

  it('aborts with the reason when the callback throws a non-error value', async () => {
    const server = await createRejectingServer();
    await expect(
      cloneRepository(`${server.url}/repo.git`, await makeTmpDir('clone'), {
        fetch: {
          credential: () => {
            throw 'no token';
          },
        },
      })
    ).rejects.toThrow(/credential callback threw: no token/);
    await expect(
      cloneRepository(`${server.url}/repo.git`, await makeTmpDir('clone'), {
        fetch: {
          credential: () => {
            throw 'no\0token';
          },
        },
      })
    ).rejects.toThrow(/credential callback threw: no\\0token/);
  });

  it('aborts when the thrown or rejected value cannot be turned into a string', async () => {
    const server = await createRejectingServer();
    await expect(
      cloneRepository(`${server.url}/repo.git`, await makeTmpDir('clone'), {
        fetch: {
          credential: () => {
            throw Symbol('no token');
          },
        },
      })
    ).rejects.toThrow(/credential callback threw: unknown error/);
    await expect(
      cloneRepository(`${server.url}/repo.git`, await makeTmpDir('clone'), {
        fetch: { credential: () => Promise.reject(Symbol('no token')) },
      })
    ).rejects.toThrow(/credential callback rejected: unknown error/);
  });

  it('aborts when reading the returned credential throws', async () => {
    const server = await createRejectingServer();
    const credential = () => ({
      get type(): 'Plain' {
        throw new Error('getter failed');
      },
      password: 'secret',
    });
    await expect(
      cloneRepository(`${server.url}/repo.git`, await makeTmpDir('clone'), { fetch: { credential } })
    ).rejects.toThrow(/credential callback returned an invalid credential/);
  });

  it('aborts when the callback returns an invalid credential', async () => {
    const server = await createRejectingServer();
    await expect(
      cloneRepository(`${server.url}/repo.git`, await makeTmpDir('clone'), {
        fetch: { credential: () => ({ type: 'Unknown' }) as any },
      })
    ).rejects.toThrow(/credential callback returned an invalid credential/);
  });

  it.each([
    ['returns no credential', () => null],
    ['returns a type the remote does not accept', () => ({ type: 'SSHKeyFromAgent' })],
    ['keeps returning a rejected credential', () => ({ type: 'Plain', username: 'bob', password: 'wrong' })],
    ['returns a password of the wrong type', () => ({ type: 'Plain', username: 'bob', password: 987654 })],
  ])('keeps secrets out of the error when the callback %s', async (_, credential) => {
    const server = await createRejectingServer();
    const url = `${server.url.replace('http://', 'http://bob:hunter2@')}/repo.git`;
    const error = await cloneRepository(url, await makeTmpDir('clone'), {
      fetch: { credential: credential as any },
    }).catch((e: Error) => e);
    expect(error).toBeInstanceOf(Error);
    expect((error as Error).message).toMatch(/credential callback/);
    expect((error as Error).message).not.toMatch(/hunter2|987654/);
  });

  it('gives up after 10 rejected credentials', async () => {
    const server = await createRejectingServer();
    const credential = vi.fn(() => ({ type: 'Plain' as const, username: 'alice', password: 'wrong' }));
    await expect(
      cloneRepository(`${server.url}/repo.git`, await makeTmpDir('clone'), { fetch: { credential } })
    ).rejects.toThrow(/credential callback was called 10 times .* giving up/);
    expect(credential).toHaveBeenCalledTimes(10);
    expect(server.authorizations).toContain(basicAuthorization({ username: 'alice', password: 'wrong' }));
  });

  it('is called by fetch, push, clone and submodule clone', async () => {
    const server = await createRejectingServer();
    const url = `${server.url}/repo.git`;
    const credential = vi.fn((_args: CredentialCallbackArgs) => null);

    const repo = await openRepository(await useFixture('commits'));
    const remote = repo.createRemote('origin', url);
    await expect(remote.fetch([], { fetch: { credential } })).rejects.toThrow(/returned no credential/);
    await expect(remote.push(['refs/heads/main:refs/heads/main'], { credential })).rejects.toThrow(
      /returned no credential/
    );
    await expect(cloneRepository(url, await makeTmpDir('clone'), { fetch: { credential } })).rejects.toThrow(
      /returned no credential/
    );
    const submodule = repo.submodule(url, 'sub', true);
    await expect(submodule.clone({ fetch: { credential } })).rejects.toThrow(/returned no credential/);

    expect(credential).toHaveBeenCalledTimes(4);
    expect(credential.mock.calls.every(([args]) => args.url === url)).toBe(true);
  });

  it('is called by submodule update', async () => {
    const server = await createRejectingServer();
    const url = `${server.url}/repo.git`;
    const parentPath = await useFixture('commits');
    const parent = await openRepository(parentPath);
    const source = pathToFileURL(await useFixture('commits')).toString();
    const added = parent.submodule(source, 'sub', true);
    await added.clone();
    added.addToIndex(true);
    added.addFinalize();
    parent.submoduleSetUrl('sub', url);
    const index = parent.index();
    index.addPath('.gitmodules');
    index.write();
    const signature = { name: 'es-git', email: 'es-git@example.com' };
    parent.commit(parent.getTree(index.writeTree()), 'add sub', {
      updateRef: 'HEAD',
      author: signature,
      committer: signature,
      parents: [parent.head().target()!],
    });
    // Cloning leaves the submodule uninitialized without deleting files the cloned submodule repository
    // still holds open, which Windows refuses to unlink.
    const repo = await cloneRepository(pathToFileURL(parentPath).toString(), await makeTmpDir('superproject'));

    const submodule = repo.getSubmodule('sub');
    await submodule.sync();
    const credential = vi.fn((_args: CredentialCallbackArgs) => null);
    await expect(submodule.update({ init: true, fetch: { credential } })).rejects.toThrow(/returned no credential/);
    expect(credential).toHaveBeenCalledTimes(1);
    expect(credential.mock.calls[0]![0].url).toEqual(url);
  });

  it('is accepted but not called by prune, which does not connect', async () => {
    const remotePath = await makeTmpDir('remote-bare');
    await initRepository(remotePath, { bare: true });
    const repo = await openRepository(await useFixture('commits'));
    const remote = repo.createRemote('origin', remotePath);
    await remote.fetch([]);
    const credential = vi.fn(() => null);
    await remote.prune({ credential });
    expect(credential).not.toHaveBeenCalled();
  });
});

describe.skipIf(!hasGit)('credential over authenticated HTTP', () => {
  it('keeps accepting a credential object', async () => {
    const { head, url } = await serveBareRepository();
    const repo = await cloneRepository(url, await makeTmpDir('clone'), {
      fetch: { credential: { type: 'Plain', ...auth } },
    });
    expect(repo.head().target()).toEqual(head);
  });

  it('clones and fetches with a credential returned by the callback', async () => {
    const { head, server, url } = await serveBareRepository();
    const credential = vi.fn(({ usernameFromUrl }: CredentialCallbackArgs) => ({
      type: 'Plain' as const,
      username: usernameFromUrl ?? auth.username,
      password: auth.password,
    }));
    const repo = await cloneRepository(url, await makeTmpDir('clone'), { fetch: { credential } });
    expect(repo.head().target()).toEqual(head);
    expect(server.authorizations).toContain(basicAuthorization(auth));

    await repo.getRemote('origin').fetch([], { fetch: { credential } });
    expect(credential).toHaveBeenCalled();
  });

  it('waits for a credential from a promise', async () => {
    const { head, url } = await serveBareRepository();
    const credential = vi.fn(async () => {
      // The waiting thread checks every 100 ms whether JavaScript is still running.
      await new Promise(resolve => setTimeout(resolve, 500));
      return { type: 'Plain' as const, ...auth };
    });
    const repo = await cloneRepository(url, await makeTmpDir('clone'), { fetch: { credential } });
    expect(repo.head().target()).toEqual(head);
    expect(credential).toHaveBeenCalled();
  });

  it('retries with the next credential after a rejected one', async () => {
    const { head, url } = await serveBareRepository();
    const passwords = ['wrong', auth.password];
    const credential = vi.fn(() => ({ type: 'Plain' as const, username: auth.username, password: passwords.shift()! }));
    const repo = await cloneRepository(url, await makeTmpDir('clone'), { fetch: { credential } });
    expect(repo.head().target()).toEqual(head);
    expect(credential).toHaveBeenCalledTimes(2);
  });

  it.each([
    ['a credential object', { type: 'Plain' as const, ...auth }],
    ['a credential callback', async () => ({ type: 'Plain' as const, ...auth })],
  ])('reads the default branch with %s', async (_, credential) => {
    const { url } = await serveBareRepository();
    const repo = await initRepository(await makeTmpDir('default-branch'));
    const remote = repo.createRemote('origin', url);
    await expect(remote.defaultBranch({ credential })).resolves.toEqual('refs/heads/main');
  });

  it('reports the references the remote rejects', async () => {
    const { root, head, url } = await serveBareRepository();
    const hook = path.join(root, 'repo.git', 'hooks', 'update');
    await fs.mkdir(path.dirname(hook), { recursive: true });
    await fs.writeFile(hook, '#!/bin/sh\n[ "$1" != refs/heads/protected ]\n', { mode: 0o755 });
    const repo = await openRepository(await useFixture('commits'));
    const remote = repo.createRemote('origin', url);
    const refspecs = ['refs/heads/main:refs/heads/protected', 'refs/heads/main:refs/heads/topic'];
    const credential = { type: 'Plain' as const, ...auth };

    const rejection = await remote.push(refspecs, { credential }).catch((e: unknown) => e);
    expect(isPushRejectedError(rejection)).toBe(true);
    expect(rejection).toMatchObject({
      message: 'the remote rejected 1 of 2 references: refs/heads/protected (hook declined)',
      code: 'PushRejected',
      references: [{ refname: 'refs/heads/protected', status: 'hook declined' }],
    });
    const served = await openRepository(path.join(root, 'repo.git'));
    expect(served.findReference('refs/heads/protected')).toBeNull();
    expect(served.getReference('refs/heads/topic').target()).toEqual(head);
    expect(repo.findReference('refs/remotes/origin/protected')).toBeNull();

    const pushUpdateReference = vi.fn();
    const result = await remote.push(refspecs, {
      credential,
      allowRejected: true,
      callbacks: { pushUpdateReference },
    });
    expect(result.references).toHaveLength(2);
    expect(result.references).toEqual(
      expect.arrayContaining([
        { refname: 'refs/heads/protected', status: 'hook declined' },
        { refname: 'refs/heads/topic', status: null },
      ])
    );
    expect(pushUpdateReference.mock.calls).toEqual(result.references.map(x => [x.refname, x.status]));
  });

  it('pushes with a credential returned by the callback', async () => {
    const { root, url } = await serveBareRepository();
    const repo = await openRepository(await useFixture('commits'));
    const head = repo.head().target()!;
    const remote = repo.createRemote('origin', url);
    await remote.push(['refs/heads/main:refs/heads/pushed'], {
      credential: () => ({ type: 'Plain', ...auth }),
    });
    const served = await openRepository(path.join(root, 'repo.git'));
    expect(served.getReference('refs/heads/pushed').target()).toEqual(head);
  });

  it.each([
    ['a credential object', { type: 'CredentialHelper' as const }],
    ['a credential callback', () => ({ type: 'CredentialHelper' as const })],
  ])('fetches with the credential helper configured in the repository, given %s', async (_, credential) => {
    const { head, url } = await serveBareRepository();
    const repo = await openRepository(await useFixture('commits'));
    const remote = repo.createRemote('served', url);
    await expect(remote.fetch([], { fetch: { credential } })).rejects.toThrow(
      /credential helper gave no username and password for http:\/\/127\.0\.0\.1:\d+\/repo\.git/
    );

    repo
      .config()
      .setString('credential.helper', `!f() { echo username=${auth.username}; echo password=${auth.password}; }; f`);
    await remote.fetch([], { fetch: { credential } });
    expect(repo.getReference('refs/remotes/served/main').target()).toEqual(head);
  });

  it('picks a credential per url', async () => {
    const first = await serveBareRepository();
    const secondRoot = await makeTmpDir('http-root');
    await fs.cp(path.join(first.root, 'repo.git'), path.join(secondRoot, 'repo.git'), { recursive: true });
    const secondAuth = { username: 'carol', password: 'other-secret' };
    const second = await createGitHttpServer(secondRoot, secondAuth);
    const credentials = new Map([
      [new URL(first.server.url).host, { type: 'Plain' as const, ...auth }],
      [new URL(second.url).host, { type: 'Plain' as const, ...secondAuth }],
    ]);
    const credential = ({ url }: CredentialCallbackArgs) => credentials.get(new URL(url).host) ?? null;

    const repo = await cloneRepository(first.url, await makeTmpDir('clone'), { fetch: { credential } });
    const remote = repo.createRemote('second', `${second.url}/repo.git`);
    await remote.fetch([], { fetch: { credential } });

    expect(repo.getReference('refs/remotes/second/main').target()).toEqual(first.head);
    expect(second.authorizations).toContain(basicAuthorization(secondAuth));
  });
});

describe('credential over SSH (needs sshd and ssh-keygen)', () => {
  let ssh: SshServer | null = null;
  beforeAll(async () => {
    ssh = await createSshServer();
  });

  it('asks for the username alone first and takes it from a Username credential', async ({ skip }) => {
    skip(ssh == null, 'sshd does not start');
    const credential = vi.fn(({ allowedTypes }: CredentialCallbackArgs) =>
      allowedTypes.includes('Username') ? { type: 'Username' as const, username: 'alice' } : null
    );
    await expect(
      cloneRepository(ssh!.url, await makeTmpDir('clone'), {
        fetch: { credential, callbacks: { certificateCheck: () => true } },
      })
    ).rejects.toThrow(/credential callback returned no credential/);

    expect(credential.mock.calls.map(([args]) => [args.allowedTypes, args.usernameFromUrl])).toEqual([
      [['Username'], null],
      [expect.not.arrayContaining(['Username']), 'alice'],
    ]);
  });
});

describe('login over SSH (needs git, sshd and an account that can log in)', () => {
  const passphrase = 'correct horse';
  let login: { url: string; username: string; plainKey: string; encryptedKey: string } | null = null;

  beforeAll(async () => {
    const [plainKey, encryptedKey] = [await createSshKey(), await createSshKey(passphrase)];
    if (plainKey == null || encryptedKey == null) {
      return;
    }
    const publicKeys = await Promise.all([plainKey, encryptedKey].map(key => fs.readFile(`${key}.pub`, 'utf8')));
    const authorizedKeys = path.join(await makeTmpDir('ssh-keys'), 'authorized_keys');
    await fs.writeFile(authorizedKeys, publicKeys.join(''));
    const server = await createSshServer(authorizedKeys);
    if (server != null && canUseGit(server, plainKey)) {
      login = { url: server.url, username: os.userInfo().username, plainKey, encryptedKey };
    }
  });

  beforeEach(({ skip }) => {
    skip(login == null, 'nobody can log in to sshd');
  });

  /** A repository on the server, and a function that fetches it and returns the branch it got. */
  async function createSource() {
    const sourcePath = await useFixture('commits');
    const head = (await openRepository(sourcePath)).head().target();
    const url = new URL(login!.url);
    url.username = login!.username;
    url.pathname = `${sourcePath}/.git`;
    const fetchWith = async (credential: Credential) => {
      const repo = await initRepository(await makeTmpDir('ssh-fetch'));
      const fetch = { credential, callbacks: { certificateCheck: () => true } };
      await repo.createRemote('origin', url.href).fetch([], { fetch });
      return repo.getReference('refs/remotes/origin/main').target();
    };
    return { head, fetchWith };
  }

  it('works with a key file', async () => {
    const { head, fetchWith } = await createSource();
    const { username, plainKey, encryptedKey } = login!;
    const credential = { type: 'SSHKeyFromPath', username, privateKeyPath: encryptedKey } as const;

    expect(await fetchWith({ ...credential, passphrase })).toBe(head);
    expect(await fetchWith({ ...credential, passphrase, publicKeyPath: `${encryptedKey}.pub` })).toBe(head);
    expect(await fetchWith({ ...credential, privateKeyPath: plainKey })).toBe(head);
    await expect(fetchWith({ ...credential, passphrase: 'wrong' })).rejects.toThrow(
      'failed to authenticate SSH session'
    );
  });

  it('works with a key in memory', async () => {
    const { head, fetchWith } = await createSource();
    const { username, encryptedKey } = login!;
    const privateKey = await fs.readFile(encryptedKey, 'utf8');
    const publicKey = await fs.readFile(`${encryptedKey}.pub`, 'utf8');
    const credential = { type: 'SSHKey', username, privateKey } as const;

    expect(await fetchWith({ ...credential, passphrase })).toBe(head);
    expect(await fetchWith({ ...credential, passphrase, publicKey })).toBe(head);
    await expect(fetchWith({ ...credential, passphrase: 'wrong' })).rejects.toThrow(
      'failed to authenticate SSH session'
    );
  });

  it('works with a key of the SSH agent', async ({ skip }) => {
    const { head, fetchWith } = await createSource();
    const socket = await createSshAgent(login!.plainKey);
    skip(socket == null, 'ssh-agent does not start');
    vi.stubEnv('SSH_AUTH_SOCK', socket!);
    onTestFinished(() => {
      vi.unstubAllEnvs();
    });

    expect(await fetchWith({ type: 'SSHKeyFromAgent', username: login!.username })).toBe(head);
  });
});
