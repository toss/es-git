import { spawn, spawnSync } from 'node:child_process';
import fs from 'node:fs/promises';
import http from 'node:http';
import https from 'node:https';
import type { AddressInfo } from 'node:net';
import path from 'node:path';
import { afterAll } from 'vitest';
import { makeTmpDir } from './tmp';

const servers: Array<http.Server | https.Server> = [];

afterAll(async () => {
  const closes = servers.map(server => new Promise(resolve => server.close(resolve)));
  await Promise.allSettled(closes);
});

export interface AuthServer {
  url: string;
  /** `Authorization` headers received, in order. `null` for requests without one. */
  authorizations: Array<string | null>;
}

interface BasicAuth {
  username: string;
  password: string;
}

export function basicAuthorization({ username, password }: BasicAuth) {
  return `Basic ${Buffer.from(`${username}:${password}`).toString('base64')}`;
}

export interface TlsCertificate {
  /** PEM encoded private key. */
  key: string;
  /** PEM encoded certificate. */
  cert: string;
}

async function listen(handler: http.RequestListener, tls?: TlsCertificate): Promise<string> {
  const server = tls != null ? https.createServer(tls, handler) : http.createServer(handler);
  servers.push(server);
  await new Promise<void>(resolve => server.listen(0, '127.0.0.1', resolve));
  const { port } = server.address() as AddressInfo;
  return `${tls != null ? 'https' : 'http'}://127.0.0.1:${port}`;
}

/**
 * Self-signed certificate for `127.0.0.1`, made with the `openssl` command line.
 *
 * `null` when `openssl` is not installed.
 */
export async function createSelfSignedCertificate(): Promise<TlsCertificate | null> {
  const dir = await makeTmpDir('tls');
  const keyPath = path.join(dir, 'key.pem');
  const certPath = path.join(dir, 'cert.pem');
  const { status } = spawnSync('openssl', [
    'req',
    '-x509',
    '-newkey',
    'rsa:2048',
    '-nodes',
    '-keyout',
    keyPath,
    '-out',
    certPath,
    '-days',
    '1',
    '-subj',
    '/CN=127.0.0.1',
  ]);
  if (status !== 0) {
    return null;
  }
  const [key, cert] = await Promise.all([fs.readFile(keyPath, 'utf8'), fs.readFile(certPath, 'utf8')]);
  return { key, cert };
}

function rejectUnauthorized(res: http.ServerResponse) {
  res.writeHead(401, { 'WWW-Authenticate': 'Basic realm="es-git"' });
  res.end();
}

/**
 * HTTP server that asks for authentication on every request and never accepts any.
 *
 * Needs nothing but Node.js, so it runs on every test target.
 */
export async function createRejectingServer(): Promise<AuthServer> {
  const authorizations: Array<string | null> = [];
  const url = await listen((req, res) => {
    authorizations.push(req.headers.authorization ?? null);
    req.resume();
    rejectUnauthorized(res);
  });
  return { url, authorizations };
}

/** HTTP server that redirects every request to the same path on `target`. */
export async function createRedirectingServer(target: string): Promise<string> {
  return listen((req, res) => {
    req.resume();
    res.writeHead(302, { Location: `${target}${req.url}` });
    res.end();
  });
}

/** HTTP git server of an empty repository that rejects a push to `refs/heads/main` with the bytes of `reason`. */
export async function createPushRejectingServer(reason: Buffer): Promise<string> {
  const packet = (data: Buffer | string) => {
    const body = Buffer.from(data);
    return Buffer.concat([Buffer.from((body.length + 4).toString(16).padStart(4, '0')), body]);
  };
  const flush = Buffer.from('0000');
  return listen((req, res) => {
    req.resume();
    req.on('end', () => {
      if (req.method === 'GET') {
        res.writeHead(200, { 'Content-Type': 'application/x-git-receive-pack-advertisement' });
        const capabilities = `${'0'.repeat(40)} capabilities^{}\0report-status\n`;
        res.end(Buffer.concat([packet('# service=git-receive-pack\n'), flush, packet(capabilities), flush]));
        return;
      }
      res.writeHead(200, { 'Content-Type': 'application/x-git-receive-pack-result' });
      const status = Buffer.concat([Buffer.from('ng refs/heads/main '), reason, Buffer.from('\n')]);
      res.end(Buffer.concat([packet('unpack ok\n'), packet(status), flush]));
    });
  });
}

export const hasGitHttpBackend =
  spawnSync('git', ['http-backend'], { env: { ...process.env, REQUEST_METHOD: 'GET', PATH_INFO: '/' } }).status !==
  null;

/**
 * Smart HTTP git server for the bare repositories under `root`, behind Basic authentication.
 *
 * Serves through `git http-backend`, so it needs the `git` command line installed.
 */
export async function createGitHttpServer(root: string, auth: BasicAuth): Promise<AuthServer> {
  const authorizations: Array<string | null> = [];
  const expected = basicAuthorization(auth);
  const backend = gitHttpBackend(root, auth.username);
  const url = await listen((req, res) => {
    authorizations.push(req.headers.authorization ?? null);
    if (req.headers.authorization !== expected) {
      req.resume();
      rejectUnauthorized(res);
      return;
    }
    backend(req, res);
  });
  return { url, authorizations };
}

/**
 * Smart HTTPS git server for the bare repositories under `root`, without authentication.
 *
 * Serves through `git http-backend`, so it needs the `git` command line installed.
 */
export async function createGitHttpsServer(root: string, tls: TlsCertificate): Promise<string> {
  return listen(gitHttpBackend(root, 'anonymous'), tls);
}

function gitHttpBackend(root: string, user: string): http.RequestListener {
  return (req, res) => {
    const { pathname, search } = new URL(req.url ?? '/', 'http://localhost');
    const backend = spawn('git', ['http-backend'], {
      env: {
        ...process.env,
        GIT_PROJECT_ROOT: root,
        GIT_HTTP_EXPORT_ALL: '1',
        PATH_INFO: pathname,
        QUERY_STRING: search.slice(1),
        REQUEST_METHOD: req.method ?? 'GET',
        CONTENT_TYPE: req.headers['content-type'] ?? '',
        // Setting a user enables `git push` (receive-pack).
        REMOTE_USER: user,
        REMOTE_ADDR: '127.0.0.1',
      },
    });
    req.pipe(backend.stdin);
    const chunks: Buffer[] = [];
    backend.stdout.on('data', chunk => chunks.push(chunk));
    backend.on('close', () => {
      const output = Buffer.concat(chunks);
      const separator = output.indexOf('\r\n\r\n');
      const headerLines = output.subarray(0, separator).toString().split('\r\n');
      let status = 200;
      const headers: Record<string, string> = {};
      for (const line of headerLines) {
        const index = line.indexOf(':');
        const name = line.slice(0, index).trim();
        const value = line.slice(index + 1).trim();
        if (name.toLowerCase() === 'status') {
          status = Number.parseInt(value, 10);
        } else {
          headers[name] = value;
        }
      }
      res.writeHead(status, headers);
      res.end(output.subarray(separator + 4));
    });
  };
}
