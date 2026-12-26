// Runs one case in a child process so that an abort fails the spec instead of the runner.
// Usage: node panic-probe.cjs <case> <empty directory>
const { createHash } = require('node:crypto');
const fs = require('node:fs');
const http = require('node:http');
const path = require('node:path');
const { pathToFileURL } = require('node:url');
const git = require('../index.js');

const NUL = 'a\0b';
const SIGNATURE = { name: 'es-git', email: 'es-git@example.com' };

/** Gives the only index entry a file mode that git does not know. */
function writeUnknownFileMode({ dir }) {
  const indexPath = path.join(dir, '.git', 'index');
  const content = fs.readFileSync(indexPath).subarray(0, -20);
  // The header takes 12 bytes, and the mode is the seventh 32-bit field of an entry.
  content.writeUInt32BE(0o100600, 12 + 6 * 4);
  fs.writeFileSync(indexPath, Buffer.concat([content, createHash('sha1').update(content).digest()]));
}

function errorOf(call) {
  try {
    return call();
  } catch (e) {
    return [e.code, e.message];
  }
}

function addOtherFile(index, dir) {
  fs.writeFileSync(path.join(dir, 'other.txt'), '');
  index.addPath('other.txt');
  index.write();
}

function packetLine(content) {
  const body = Buffer.from(content, 'latin1');
  return Buffer.concat([Buffer.from((body.length + 4).toString(16).padStart(4, '0')), body]);
}

/** Runs `use` with a remote that rejects a push with a message that is not valid UTF-8, which panics in git2. */
async function withRejectingRemote({ repo, head }, use) {
  const flush = Buffer.from('0000');
  const refname = repo.head().name();
  const responses = {
    'GET /repo.git/info/refs?service=git-upload-pack': [
      packetLine('# service=git-upload-pack\n'),
      flush,
      packetLine(`${head.id()} ${refname}\0ofs-delta\n`),
      flush,
    ],
    'GET /repo.git/info/refs?service=git-receive-pack': [
      packetLine('# service=git-receive-pack\n'),
      flush,
      packetLine(`${'0'.repeat(40)} capabilities^{}\0report-status\n`),
      flush,
    ],
    'POST /repo.git/git-receive-pack': [packetLine('unpack ok\n'), packetLine(`ng ${refname} \xff\n`), flush],
  };
  const server = http.createServer((req, res) => {
    const service = /git-(?:upload|receive)-pack/.exec(req.url)[0];
    res.setHeader('Content-Type', `application/x-${service}-${req.method === 'GET' ? 'advertisement' : 'result'}`);
    req.resume().on('end', () => res.end(Buffer.concat(responses[`${req.method} ${req.url}`])));
  });
  await new Promise(resolve => server.listen(0, '127.0.0.1', resolve));
  try {
    const remote = repo.createRemote('http', `http://127.0.0.1:${server.address().port}/repo.git`);
    const push = callbacks =>
      remote.push([`${refname}:${refname}`], { callbacks: { pushUpdateReference: () => {}, ...callbacks } });
    return await use(remote, push);
  } finally {
    server.closeAllConnections();
    server.close();
  }
}

function fetchThrowing(remote, error) {
  const updateTips = () => {
    throw error;
  };
  return remote.fetch([], { fetch: { callbacks: { updateTips } } });
}

/** Commits `names` next to `file.txt`, leaves the working directory as it was and returns the commit id. */
function commitFiles({ repo, dir }, parent, names) {
  const index = repo.index();
  for (const name of names) {
    fs.writeFileSync(path.join(dir, name), '');
    index.addPath(name);
    fs.rmSync(path.join(dir, name));
  }
  const tree = repo.getTree(index.writeTree());
  index.read(true);
  return repo.commit(tree, names.join(), { parents: [parent], author: SIGNATURE, committer: SIGNATURE });
}

/** Adds a repository inside the working directory to the index, which records it as a submodule. */
async function addGitlink({ repo, dir }, name) {
  const nested = await git.initRepository(path.join(dir, name));
  const tree = nested.getTree(nested.index().writeTree());
  nested.commit(tree, 'nested', { updateRef: 'HEAD', author: SIGNATURE, committer: SIGNATURE });
  const index = repo.index();
  index.addPath(name);
  index.write();
}

const cases = {
  isValidTagName: () => git.isValidTagName(NUL),
  isValidReferenceName: () => git.isValidReferenceName(`refs/heads/${NUL}`),
  isValidBranchName: () => git.isValidBranchName(NUL),
  treeGetName: ({ tree }) => tree.getName(NUL),
  indexGetByPath: ({ repo }) => repo.index().getByPath(NUL),
  indexGetByPathEmpty: ({ repo }) => repo.index().getByPath(''),
  indexGetByPathCurrentDir: ({ repo }) => repo.index().getByPath('./file.txt'),
  indexGetByPathParentDir: ({ repo }) => repo.index().getByPath('../file.txt'),
  indexGetByPathAbsolute: ({ repo }) => repo.index().getByPath('/file.txt'),

  checkoutPath: ({ repo }) => repo.checkoutHead({ path: NUL }),
  checkoutTargetDir: ({ repo }) => repo.checkoutHead({ targetDir: NUL }),
  checkoutAncestorLabel: ({ repo }) => repo.checkoutHead({ ancestorLabel: NUL }),
  checkoutOurLabel: ({ repo }) => repo.checkoutHead({ ourLabel: NUL }),
  checkoutTheirLabel: ({ repo }) => repo.checkoutHead({ theirLabel: NUL }),
  cherrypickCheckoutPath: ({ repo, head }) => repo.cherrypick(head, { checkoutOptions: { path: NUL } }),
  revertCheckoutPath: ({ repo, head }) => repo.revert(head, { checkoutOptions: { path: NUL } }),
  rebaseNotesRef: ({ repo }) => repo.rebase(null, null, null, { rewriteNotesRef: NUL }),
  rebaseCheckoutPath: ({ repo }) => repo.openRebase({ checkoutOptions: { path: NUL } }),
  describeNotACommit: ({ repo, tree }) =>
    [tree.id(), repo.index().getByPath('file.txt').id].map(id => {
      try {
        return repo.getObject(id).describe();
      } catch (e) {
        return e.message;
      }
    }),
  describePattern: ({ repo }) => repo.describe({ pattern: NUL }),
  describeDirtySuffix: ({ repo }) => repo.describe({ showCommitOidAsFallback: true }).format({ dirtySuffix: NUL }),
  diffOldPrefix: ({ repo }) => repo.diffIndexToWorkdir(null, { oldPrefix: NUL }),
  diffNewPrefix: ({ repo }) => repo.diffIndexToWorkdir(null, { newPrefix: NUL }),
  diffPathspecs: ({ repo }) => repo.diffIndexToWorkdir(null, { pathspecs: [NUL] }),
  statusesPathspecs: ({ repo }) => repo.statuses({ pathspecs: [NUL] }),
  initTemplatePath: ({ target }) => git.initRepository(target, { templatePath: NUL }),
  initWorkdirPath: ({ target }) => git.initRepository(target, { workdirPath: NUL }),
  initDescription: ({ target }) => git.initRepository(target, { description: NUL }),
  initInitialHead: ({ target }) => git.initRepository(target, { initialHead: NUL }),
  initOriginUrl: ({ target }) => git.initRepository(target, { originUrl: NUL }),
  cloneBranch: ({ url, target }) => git.cloneRepository(url, target, { branch: NUL }),
  cloneCustomHeaders: ({ url, target }) => git.cloneRepository(url, target, { fetch: { customHeaders: [NUL] } }),
  fetchProxyUrl: ({ remote }) => remote.fetch([], { fetch: { proxy: { url: NUL } } }),
  fetchCustomHeaders: ({ remote }) => remote.fetch([], { fetch: { customHeaders: [NUL] } }),
  pushProxyUrl: ({ remote }) => remote.push([], { proxy: { url: NUL } }),
  pushCustomHeaders: ({ remote }) => remote.push([], { customHeaders: [NUL] }),
  pushRemoteOptions: ({ remote }) => remote.push([], { remoteOptions: [NUL] }),

  statusesUnknownFileMode: context => {
    writeUnknownFileMode(context);
    const statuses = context.repo.statuses();
    const paths = [statuses.get(0), ...statuses].map(entry => entry.path());
    return [paths, errorOf(() => statuses.get(0).headToIndex().newFile().mode())];
  },
  deltasUnknownFileMode: async context => {
    const index = context.repo.index();
    writeUnknownFileMode(context);
    const changed = await git.openRepository(context.dir);
    const deltas = [...changed.diffIndexToIndex(index, changed.index()).deltas()];
    const [delta] = deltas;
    return [deltas.map(x => x.newFile().path()), delta.oldFile().mode(), errorOf(() => delta.newFile().mode())];
  },
  indexIteratorAfterRemove: ({ repo, dir }) => {
    const index = repo.index();
    addOtherFile(index, dir);
    const entries = index.entries();
    index.removePath('file.txt');
    index.removePath('other.txt');
    const first = entries.next();
    index.read(true);
    return [first, entries.next()];
  },
  removeAllCallbackReadsIndex: ({ repo, dir }) => {
    const index = repo.index();
    addOtherFile(index, dir);
    const paths = [];
    index.removeAll(['*'], {
      onMatch: args => {
        paths.push(args.path);
        index.read(true);
        return paths.length > 5 ? 'stop' : 0;
      },
    });
    return paths;
  },
  pushCallback: context => withRejectingRemote(context, (_, push) => push()),
  pruneAfterPushCallback: context =>
    withRejectingRemote(context, async (remote, push) => {
      await remote.fetch([]);
      const error = await push().catch(e => e);
      await remote.prune();
      return error.message;
    }),
  pushCallbackAfterThrow: context => {
    const error = new Error('stop');
    const packProgress = () => {
      throw error;
    };
    return withRejectingRemote(context, (_, push) => push({ packProgress }).catch(rejection => rejection === error));
  },
  updateTipsThrowsCyclicCause: ({ remote }) => {
    const error = new Error('stop');
    error.cause = new Error('inner', { cause: error });
    return fetchThrowing(remote, error);
  },
  updateTipsThrowsChangingCause: ({ remote }) => {
    const error = new Error('stop');
    let reads = 0;
    Object.defineProperty(error, 'cause', { get: () => (reads++ === 0 ? undefined : error) });
    return fetchThrowing(remote, error);
  },
  updateTipsThrowsInheritedCause: async ({ remote }) => {
    class StopError extends Error {}
    StopError.prototype.cause = new Error('inherited');
    const error = new StopError('stop');
    return fetchThrowing(remote, error).catch(rejection => rejection === error);
  },
  updateTipsThrowsNaNCause: async ({ remote }) => {
    const error = new Error('stop', { cause: Number.NaN });
    return fetchThrowing(remote, error).catch(rejection => rejection === error);
  },
  updateTipsThrowsCauseGetter: async ({ remote }) => {
    const cause = new Error('from a getter');
    class StopError extends Error {
      get cause() {
        return cause;
      }
    }
    const error = new StopError('stop');
    return fetchThrowing(remote, error).catch(rejection => rejection === error);
  },
  rebaseKeepsCheckoutPath: async context => {
    const { dir, head } = context;
    const branchName = context.repo.head().name();
    const upstream = commitFiles(context, head.id(), ['upstream.txt']);
    const branch = commitFiles(context, head.id(), ['branch.txt', 'branch.md']);
    const repo = await git.openRepository(dir);
    const annotated = id => repo.getAnnotatedCommit(repo.getCommit(id));
    const options = { checkoutOptions: { path: '*.txt' } };
    const rebase = repo.rebase(annotated(branch), annotated(upstream), null, options);
    const started = rebase.next().type;
    const checkedOut = ['branch.txt', 'branch.md'].filter(x => fs.existsSync(path.join(dir, x)));
    repo.openRebase(options).abort();
    repo.setHead(branchName);
    return [started, checkedOut, repo.state()];
  },
  submodulesWithStraySection: async context => {
    await addGitlink(context, 'lib');
    await addGitlink(context, 'unlisted');
    const modules = '[submodule "named"]\n\tpath = lib\n\turl = ./lib\n[submodule "stray"]\n\tshallow = true\n';
    fs.writeFileSync(path.join(context.dir, '.gitmodules'), modules);
    return context.repo.submodules().map(x => [x.name(), x.path()]);
  },
  submodulesWithStraySectionAndSharedPath: context => submodulesSharing(context, Buffer.from('lib')),
  submodulesWithStraySectionAndSharedNonUtf8Path: context => submodulesSharing(context, Buffer.from([0x6c, 0xff])),
};

function submodulesSharing({ dir, repo }, sharedPath) {
  const modules = Buffer.concat([
    Buffer.from('[submodule "a"]\n\tpath = '),
    sharedPath,
    Buffer.from('\n[submodule "b"]\n\tpath = '),
    sharedPath,
    Buffer.from('\n[submodule "stray"]\n\tshallow = true\n'),
  ]);
  fs.writeFileSync(path.join(dir, '.gitmodules'), modules);
  return repo.submodules().map(x => [x.name(), x.path()]);
}

async function createContext(root) {
  const dir = path.join(root, 'repo');
  fs.mkdirSync(dir);
  const repo = await git.initRepository(dir);
  fs.writeFileSync(path.join(dir, 'file.txt'), 'content\n');
  const index = repo.index();
  index.addPath('file.txt');
  index.write();
  const tree = repo.getTree(index.writeTree());
  const id = repo.commit(tree, 'initial', { updateRef: 'HEAD', author: SIGNATURE, committer: SIGNATURE });
  const url = pathToFileURL(dir).href;
  const remote = repo.createRemote('origin', url);
  return { dir, repo, tree, head: repo.getCommit(id), url, remote, target: path.join(root, 'target') };
}

async function main() {
  const [name, root] = process.argv.slice(2);
  const context = await createContext(root);
  let outcome;
  try {
    outcome = { value: await cases[name](context) };
  } catch (e) {
    outcome = { code: e.code, message: e.message };
  }
  // The repository must stay usable after a rejected call.
  outcome.head = context.repo.head().target() === context.head.id();
  process.stdout.write(JSON.stringify(outcome));
}

main();
