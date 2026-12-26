import { createHash, X509Certificate } from 'node:crypto';
import path from 'node:path';
import { beforeAll, beforeEach, describe, expect, it, vi } from 'vitest';
import { type CertificateCheckArgs, cloneRepository, isGitError, openRepository } from '../index';
import { useFixture } from './fixtures';
import { createGitHttpsServer, createSelfSignedCertificate, hasGit, type TlsCertificate } from './http-server';
import { createSshServer, type SshServer } from './ssh-server';
import { makeTmpDir } from './tmp';

describe('certificate check callback over SSH (needs sshd and ssh-keygen)', () => {
  let ssh: SshServer | null = null;
  beforeAll(async () => {
    ssh = await createSshServer();
  });

  it('passes the host key and fails with the reason the callback gives', async ({ skip }) => {
    skip(ssh == null, 'sshd does not start');
    const certificateCheck = vi.fn((_args: CertificateCheckArgs) => {
      throw new Error('pin mismatch');
    });
    await expect(
      cloneRepository(ssh!.url, await makeTmpDir('clone'), { fetch: { callbacks: { certificateCheck } } })
    ).rejects.toThrow(/certificate check callback threw: Error: pin mismatch/);

    expect(certificateCheck).toHaveBeenCalledTimes(1);
    const { host, certificate } = certificateCheck.mock.calls[0]![0];
    expect(host).toEqual('127.0.0.1');
    expect(certificate).toMatchObject({ type: 'HostKey', hostKeyType: 'Ed25519' });
    const sha256 = certificate.type === 'HostKey' ? certificate.sha256 : undefined;
    expect(
      Buffer.from(sha256 ?? [])
        .toString('base64')
        .replace(/=+$/, '')
    ).toEqual(ssh!.fingerprint);
  });
});

let tls: TlsCertificate | null = null;

async function serveOverHttps() {
  const root = await makeTmpDir('https-root');
  const source = await openRepository(await useFixture('commits'));
  await cloneRepository(source.path(), path.join(root, 'repo.git'), { bare: true });
  const url = await createGitHttpsServer(root, tls!);
  return { head: source.head().target()!, url: `${url}/repo.git` };
}

describe('certificate check callback (needs openssl and git http-backend)', () => {
  beforeAll(async () => {
    tls = hasGit ? await createSelfSignedCertificate() : null;
  });

  beforeEach(({ skip }) => {
    skip(tls == null, 'needs git and openssl');
  });

  it('accepts a self-signed certificate only when the callback returns true', async () => {
    const { head, url } = await serveOverHttps();
    // SecureTransport and OpenSSL report class Ssl; WinHTTP reports class Http with code Certificate.
    const untrusted = (e: unknown) => isGitError(e) && (e.errorClass === 'Ssl' || e.code === 'Certificate');
    await expect(cloneRepository(url, await makeTmpDir('clone'))).rejects.toSatisfy(untrusted);
    await expect(
      cloneRepository(url, await makeTmpDir('clone'), { fetch: { callbacks: { certificateCheck: () => undefined } } })
    ).rejects.toSatisfy(untrusted);

    for (const certificateCheck of [() => true, async () => true]) {
      const repo = await cloneRepository(url, await makeTmpDir('clone'), {
        fetch: { callbacks: { certificateCheck } },
      });
      expect(repo.head().target()).toEqual(head);
    }
  });

  it.each([
    ['returns false', () => false, /certificate check callback rejected the certificate of 127\.0\.0\.1/],
    [
      'throws',
      () => {
        throw new Error('pin mismatch');
      },
      /certificate check callback threw: Error: pin mismatch/,
    ],
    [
      'rejects',
      () => Promise.reject(new Error('pin store is locked')),
      /certificate check callback rejected: Error: pin store is locked/,
    ],
    ['returns a non-boolean', () => 'yes', /certificate check callback must return true, false or undefined/],
  ])('fails with the reason when the callback %s', async (_, certificateCheck, reason) => {
    const { url } = await serveOverHttps();
    await expect(
      cloneRepository(url, await makeTmpDir('clone'), {
        fetch: { callbacks: { certificateCheck: certificateCheck as () => boolean } },
      })
    ).rejects.toThrow(reason);
  });

  it('passes the host and the DER encoded certificate', async () => {
    const { url } = await serveOverHttps();
    const certificateCheck = vi.fn((_args: CertificateCheckArgs) => true);
    await cloneRepository(url, await makeTmpDir('clone'), { fetch: { callbacks: { certificateCheck } } });

    expect(certificateCheck).toHaveBeenCalled();
    const { host, certificate } = certificateCheck.mock.calls[0]![0];
    expect(host).toEqual('127.0.0.1');
    expect(certificate.type).toEqual('X509');
    const data = certificate.type === 'X509' ? certificate.data : new Uint8Array();
    const fingerprint = new X509Certificate(tls!.cert).fingerprint256.replaceAll(':', '').toLowerCase();
    expect(createHash('sha256').update(data).digest('hex')).toEqual(fingerprint);
  });

  it('is called by fetch, push, defaultBranch, clone and submodule clone', async () => {
    const { url } = await serveOverHttps();
    const certificateCheck = vi.fn(() => false);
    const rejected = /certificate check callback rejected/;

    const repo = await openRepository(await useFixture('commits'));
    const remote = repo.createRemote('origin', url);
    await expect(remote.fetch([], { fetch: { callbacks: { certificateCheck } } })).rejects.toThrow(rejected);
    await expect(remote.push(['refs/heads/main:refs/heads/main'], { callbacks: { certificateCheck } })).rejects.toThrow(
      rejected
    );
    await expect(remote.defaultBranch({ callbacks: { certificateCheck } })).rejects.toThrow(rejected);
    await expect(
      cloneRepository(url, await makeTmpDir('clone'), { fetch: { callbacks: { certificateCheck } } })
    ).rejects.toThrow(rejected);
    const submodule = repo.submodule(url, 'sub', true);
    await expect(submodule.clone({ fetch: { callbacks: { certificateCheck } } })).rejects.toThrow(rejected);

    expect(certificateCheck).toHaveBeenCalledTimes(5);
  });
});
