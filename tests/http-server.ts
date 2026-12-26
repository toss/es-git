import { spawn, spawnSync } from 'node:child_process';
import fs from 'node:fs/promises';
import http from 'node:http';
import https from 'node:https';
import type { AddressInfo } from 'node:net';
import path from 'node:path';
import { afterAll } from 'vitest';
import { makeTmpDir } from './tmp';

export const hasGit = spawnSync('git', ['--version']).status === 0;

const servers: Array<http.Server | https.Server> = [];

function close(server: http.Server | https.Server) {
  server.closeAllConnections();
  return new Promise(resolve => server.close(resolve));
}

afterAll(async () => {
  await Promise.all(servers.map(close));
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

/** Serves `handler` on a free port of `127.0.0.1` until `close` is called or the tests of the file end. */
export async function listen(handler: http.RequestListener, tls?: TlsCertificate) {
  const server = tls != null ? https.createServer(tls, handler) : http.createServer(handler);
  servers.push(server);
  await new Promise<void>(resolve => server.listen(0, '127.0.0.1', resolve));
  const { port } = server.address() as AddressInfo;
  return { url: `${tls != null ? 'https' : 'http'}://127.0.0.1:${port}`, server, close: () => close(server) };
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
  const { url } = await listen((req, res) => {
    authorizations.push(req.headers.authorization ?? null);
    req.resume();
    rejectUnauthorized(res);
  });
  return { url, authorizations };
}

/** HTTP proxy that refuses every tunnel. `targets` are the hosts it was asked to connect to, such as `example.com:443`. */
export async function createRefusingProxy(): Promise<{ url: string; targets: string[] }> {
  const targets: string[] = [];
  const { url, server } = await listen((_, res) => res.writeHead(502).end());
  server.on('connect', (req, socket) => {
    targets.push(req.url ?? '');
    socket.end('HTTP/1.1 502 Bad Gateway\r\n\r\n');
  });
  return { url, targets };
}

/** Listener that takes connections but serves no TLS, so a request to its `https://` URL fails after it connected. */
export async function createConnectionCounter(): Promise<{ url: string; count: () => number }> {
  let connections = 0;
  const { url, server } = await listen((_, res) => res.writeHead(400).end());
  server.on('connection', () => {
    connections += 1;
  });
  return { url: url.replace('http://', 'https://'), count: () => connections };
}

/** HTTP server that redirects every request to the same path on `target`. */
export async function createRedirectingServer(target: string): Promise<string> {
  const { url } = await listen((req, res) => {
    req.resume();
    res.writeHead(302, { Location: `${target}${req.url}` });
    res.end();
  });
  return url;
}

/** `data` as a pkt-line of the git protocol. */
export function packet(data: Buffer | string) {
  const body = Buffer.from(data);
  return Buffer.concat([Buffer.from((body.length + 4).toString(16).padStart(4, '0')), body]);
}

/** HTTP git server of an empty repository that rejects a push to `refs/heads/main` with the bytes of `reason`. */
export async function createPushRejectingServer(reason: Buffer): Promise<string> {
  const flush = Buffer.from('0000');
  const { url } = await listen((req, res) => {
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
  return url;
}

/**
 * Smart HTTP git server for the bare repositories under `root`, behind Basic authentication.
 *
 * Serves through `git http-backend`, so it needs the `git` command line installed.
 */
export async function createGitHttpServer(root: string, auth: BasicAuth): Promise<AuthServer> {
  const authorizations: Array<string | null> = [];
  const expected = basicAuthorization(auth);
  const backend = gitHttpBackend(root, auth.username);
  const { url } = await listen((req, res) => {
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
  const { url } = await listen(gitHttpBackend(root, 'anonymous'), tls);
  return url;
}

/**
 * Smart HTTP git server for the repositories under `root`, without authentication.
 *
 * libgit2's local transport (local paths and `file://` URLs) does not support shallow fetches, so tests of those need
 * a real protocol.
 */
export async function serveGitRepositories(root: string): Promise<string> {
  const { url } = await listen(gitHttpBackend(root, 'anonymous'));
  return url;
}

/** The environment without git's variables and without the config and the language of the user. */
export function cleanGitEnv(home: string): NodeJS.ProcessEnv {
  const inherited = Object.entries(process.env).filter(([name]) => !name.toUpperCase().startsWith('GIT_'));
  return {
    ...Object.fromEntries(inherited),
    HOME: home,
    XDG_CONFIG_HOME: home,
    GIT_CONFIG_NOSYSTEM: '1',
    GIT_CONFIG_GLOBAL: '/dev/null',
    LC_ALL: 'C',
    LANGUAGE: '',
  };
}

function gitHttpBackend(root: string, user: string): http.RequestListener {
  return (req, res) => {
    const { pathname, search } = new URL(req.url ?? '/', 'http://localhost');
    const child = spawn('git', ['http-backend'], {
      env: {
        ...cleanGitEnv(root),
        GIT_PROJECT_ROOT: root,
        GIT_HTTP_EXPORT_ALL: '1',
        PATH_INFO: pathname,
        QUERY_STRING: search.slice(1),
        REQUEST_METHOD: req.method,
        CONTENT_TYPE: req.headers['content-type'] ?? '',
        // Setting a user enables `git push` (receive-pack).
        REMOTE_USER: user,
        REMOTE_ADDR: '127.0.0.1',
      },
    });
    res.on('close', () => child.kill());
    child.on('error', error => {
      res.destroy(error);
    });
    // Ignore EPIPE when the backend exits before reading the whole request; 'error' above handles failures.
    child.stdin.on('error', () => {});
    req.pipe(child.stdin);

    // The CGI response is headers, a blank line, then the (binary) body.
    let head: Buffer | null = Buffer.alloc(0);
    child.stdout.on('data', (chunk: Buffer) => {
      if (head == null) {
        res.write(chunk);
        return;
      }
      head = Buffer.concat([head, chunk]);
      const end = head.indexOf('\r\n\r\n');
      if (end === -1) {
        return;
      }
      let status = 200;
      for (const line of head.subarray(0, end).toString('utf8').split('\r\n')) {
        const separator = line.indexOf(':');
        const name = line.slice(0, separator).trim();
        const value = line.slice(separator + 1).trim();
        if (name.toLowerCase() === 'status') {
          status = Number.parseInt(value, 10);
        } else {
          res.setHeader(name, value);
        }
      }
      res.writeHead(status);
      res.write(head.subarray(end + 4));
      head = null;
    });
    child.stdout.on('end', () => {
      if (head != null) {
        res.destroy(new Error('git http-backend exited without a response'));
        return;
      }
      res.end();
    });
  };
}
