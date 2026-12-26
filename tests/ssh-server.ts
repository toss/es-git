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
   * exchanges host keys and turns down every login, unless `authorizedKeys` was given.
   */
  url: string;
  /** SHA-256 of the server's host key blob, as `ssh-keygen -l` prints it without the `SHA256:` prefix (base64). */
  fingerprint: string;
}

/**
 * SSH server with a fresh host key of the type and size `hostKeyType`, which accepts only logins of the current user
 * with a key of the public key file `authorizedKeys`.
 *
 * Runs the system `sshd` as the current user. `null` when `sshd` or `ssh-keygen` is not installed or does not start.
 */
export async function createSshServer(
  authorizedKeys = 'none',
  hostKeyType: [type: string, bits?: number] = ['ed25519']
): Promise<SshServer | null> {
  const sshd = await findSshd();
  if (sshd == null) {
    return null;
  }
  const dir = await makeTmpDir('sshd');
  const hostKey = path.join(dir, 'host_key');
  const [type, bits] = hostKeyType;
  const size = bits == null ? [] : ['-b', String(bits)];
  const keygen = spawnSync('ssh-keygen', ['-q', '-t', type, ...size, '-N', '', '-f', hostKey]);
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
    [
      `HostKey ${hostKey}`,
      'PidFile none',
      'StrictModes no',
      'UsePAM no',
      'AuthenticationMethods publickey',
      `AuthorizedKeysFile ${authorizedKeys}`,
      '',
    ].join('\n')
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

/**
 * Makes an ed25519 key pair and returns the path of the private key. The public key is in `<path>.pub`. `null` when
 * `ssh-keygen` is not installed.
 */
export async function createSshKey(passphrase = ''): Promise<string | null> {
  const keyPath = path.join(await makeTmpDir('ssh-key'), 'id_ed25519');
  const { status } = spawnSync('ssh-keygen', ['-q', '-t', 'ed25519', '-N', passphrase, '-f', keyPath]);
  return status === 0 ? keyPath : null;
}

/**
 * Whether the current user can log in to `server` with the key file `keyPath` and find git there. Neither is certain:
 * the account may be locked or have no shell.
 */
export function canUseGit(server: SshServer, keyPath: string): boolean {
  const { hostname, port } = new URL(server.url);
  const options = [
    'BatchMode=yes',
    'IdentitiesOnly=yes',
    'IdentityAgent=none',
    'StrictHostKeyChecking=no',
    'UserKnownHostsFile=/dev/null',
  ];
  const args = ['-F', 'none', '-i', keyPath, '-p', port, ...options.flatMap(x => ['-o', x]), hostname];
  return spawnSync('ssh', [...args, 'command -v git-upload-pack'], { timeout: 20_000 }).status === 0;
}

/** Starts an `ssh-agent` with the key file `keyPath` and returns its socket. `null` when it does not start. */
export async function createSshAgent(keyPath: string): Promise<string | null> {
  // The path of a socket has a limit of about 100 characters.
  const socket = path.join(await makeTmpDir('agent'), 's');
  const child = spawn('ssh-agent', ['-D', '-a', socket], { stdio: 'ignore' });
  child.on('error', () => {});
  processes.push(child);
  const add = () => spawnSync('ssh-add', ['-q', keyPath], { env: { ...process.env, SSH_AUTH_SOCK: socket } }).status;
  for (let attempt = 0; attempt < 50; attempt += 1) {
    if (add() === 0) {
      return socket;
    }
    await new Promise(resolve => setTimeout(resolve, 100));
  }
  return null;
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
