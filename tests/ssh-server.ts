import { type ChildProcess, spawn, spawnSync } from 'node:child_process';
import fs from 'node:fs/promises';
import net, { type AddressInfo } from 'node:net';
import path from 'node:path';
import { afterAll } from 'vitest';
import { makeTmpDir } from './tmp';

const processes: ChildProcess[] = [];

afterAll(() => {
  for (const child of processes) {
    child.kill();
  }
});

const SSHD_CANDIDATES = ['/usr/sbin/sshd', '/usr/bin/sshd', '/usr/local/sbin/sshd'];

async function findSshd(): Promise<string | null> {
  for (const candidate of SSHD_CANDIDATES) {
    const found = await fs.access(candidate).then(
      () => true,
      () => false
    );
    if (found) {
      return candidate;
    }
  }
  return null;
}

export interface SshServer {
  /**
   * `ssh://` URL without a username of a repository path on the server. Nothing is served; the server only
   * exchanges host keys and turns down every login.
   */
  url: string;
  /** SHA-256 of the server's host key blob, as `ssh-keygen -l` prints it without the `SHA256:` prefix (base64). */
  fingerprint: string;
}

/**
 * SSH server with a fresh ed25519 host key, which accepts no logins.
 *
 * Runs the system `sshd` as the current user. `null` when `sshd` or `ssh-keygen` is not installed or does not start.
 */
export async function createSshServer(): Promise<SshServer | null> {
  const sshd = await findSshd();
  if (sshd == null) {
    return null;
  }
  const dir = await makeTmpDir('sshd');
  const hostKey = path.join(dir, 'host_ed25519');
  const keygen = spawnSync('ssh-keygen', ['-q', '-t', 'ed25519', '-N', '', '-f', hostKey]);
  if (keygen.status !== 0) {
    return null;
  }
  const listing = spawnSync('ssh-keygen', ['-l', '-E', 'sha256', '-f', `${hostKey}.pub`], { encoding: 'utf8' });
  const fingerprint = /SHA256:([A-Za-z0-9+/]+)/.exec(listing.stdout ?? '')?.[1];
  if (fingerprint == null) {
    return null;
  }
  const port = await freePort();
  const config = path.join(dir, 'sshd_config');
  await fs.writeFile(
    config,
    [`HostKey ${hostKey}`, 'PidFile none', 'StrictModes no', 'UsePAM no', 'AuthenticationMethods publickey', ''].join(
      '\n'
    )
  );
  const child = spawn(sshd, ['-D', '-e', '-f', config, '-p', String(port), '-o', 'ListenAddress=127.0.0.1'], {
    stdio: 'ignore',
  });
  processes.push(child);
  if (!(await waitForPort(port, child))) {
    return null;
  }
  return { url: `ssh://127.0.0.1:${port}/repo.git`, fingerprint };
}

async function freePort(): Promise<number> {
  const server = net.createServer();
  await new Promise<void>(resolve => server.listen(0, '127.0.0.1', resolve));
  const { port } = server.address() as AddressInfo;
  await new Promise(resolve => server.close(resolve));
  return port;
}

async function waitForPort(port: number, child: ChildProcess): Promise<boolean> {
  for (let attempt = 0; attempt < 50; attempt += 1) {
    if (child.exitCode != null) {
      return false;
    }
    const connected = await new Promise<boolean>(resolve => {
      const socket = net.connect(port, '127.0.0.1', () => {
        socket.destroy();
        resolve(true);
      });
      socket.on('error', () => resolve(false));
    });
    if (connected) {
      return true;
    }
    await new Promise(resolve => setTimeout(resolve, 100));
  }
  return false;
}
