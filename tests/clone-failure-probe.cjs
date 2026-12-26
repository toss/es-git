// Runs in a child process so that the working directory can change without affecting other specs.
// Usage: node clone-failure-probe.cjs <case> <empty directory>
// Prints the error of the failing call, what is left next to the file `precious`, and the result of a retry.
const fs = require('node:fs');
const http = require('node:http');
const path = require('node:path');
const { pathToFileURL } = require('node:url');
const { cloneRepository, initRepository, openRepository } = require('../index.js');

const [name, root] = process.argv.slice(2);
const author = { name: 'es-git', email: 'es-git@example.com' };
const cwd = path.join(root, 'cwd');
const copyPath = path.join(root, 'copy');

let beforeResponse = () => {};

const urlOf = dir => pathToFileURL(dir).toString();

function addPrecious(dir) {
  fs.mkdirSync(dir, { recursive: true });
  fs.writeFileSync(path.join(dir, 'precious'), 'precious');
  return dir;
}

function commit(repo) {
  const tree = repo.getTree(repo.index().writeTree());
  repo.commit(tree, 'commit', { updateRef: 'HEAD', author, committer: author });
}

async function listen() {
  const server = http.createServer((_req, res) => {
    beforeResponse();
    res.writeHead(404).end();
  });
  await new Promise(resolve => server.listen(0, '127.0.0.1', resolve));
  return `http://127.0.0.1:${server.address().port}/child.git`;
}

async function createChild() {
  const dir = path.join(root, 'child');
  const repo = await initRepository(dir);
  fs.writeFileSync(path.join(dir, 'file'), 'file');
  repo.index().addPath('file');
  commit(repo);
  return dir;
}

async function createParent(dirname, submodulePath, childPath, url) {
  const dir = path.join(root, dirname);
  const repo = await initRepository(dir);
  const submodule = repo.submodule(urlOf(childPath), submodulePath, true);
  await submodule.clone();
  submodule.addToIndex(true);
  const gitmodules = path.join(dir, '.gitmodules');
  fs.writeFileSync(gitmodules, fs.readFileSync(gitmodules, 'utf8').replace(urlOf(childPath), url));
  repo.index().addPath('.gitmodules');
  commit(repo);
  return dir;
}

async function updateWithUrl(dir, submodulePath, url) {
  const repo = await openRepository(dir);
  repo.config().setString(`submodule.${submodulePath}.url`, url);
  await repo.getSubmodule(submodulePath).update();
  return fs.readdirSync(path.join(dir, submodulePath)).sort();
}

const cases = {
  async 'update from another directory'(url) {
    const child = await createChild();
    const parent = await createParent('parent', 'vendor/foo', child, url);
    const copy = await cloneRepository(urlOf(parent), copyPath);
    return {
      dir: addPrecious(path.join(cwd, 'vendor/foo')),
      run: () => copy.getSubmodule('vendor/foo').update({ init: true }),
      retry: () => updateWithUrl(copyPath, 'vendor/foo', urlOf(child)),
    };
  },
  async 'update with files in the submodule directory'(url) {
    const child = await createChild();
    const parent = await createParent('parent', 'vendor/foo', child, url);
    const copy = await cloneRepository(urlOf(parent), copyPath);
    process.chdir(copyPath);
    const dir = addPrecious(path.join(copyPath, 'vendor/foo'));
    return {
      dir,
      run: () => copy.getSubmodule('vendor/foo').update({ init: true }),
      retry: () => updateWithUrl(copyPath, 'vendor/foo', urlOf(child)),
    };
  },
  async 'recursive clone from another directory'(url) {
    const child = await createChild();
    const parent = await createParent('parent', 'vendor/foo', child, url);
    return {
      dir: addPrecious(path.join(cwd, 'vendor/foo')),
      run: () => cloneRepository(urlOf(parent), copyPath, { recursive: true }),
      retry: () => updateWithUrl(copyPath, 'vendor/foo', urlOf(child)),
    };
  },
  async 'recursive clone with a nested submodule'(url) {
    const child = await createChild();
    const middle = await createParent('middle', 'nested/foo', child, url);
    const parent = await createParent('parent', 'vendor/middle', middle, urlOf(middle));
    return {
      dir: addPrecious(path.join(cwd, 'nested/foo')),
      run: () => cloneRepository(urlOf(parent), copyPath, { recursive: true }),
      retry: () => updateWithUrl(path.join(copyPath, 'vendor/middle'), 'nested/foo', urlOf(child)),
    };
  },
  async 'relative clone while the working directory changes'(url) {
    const child = await createChild();
    const other = path.join(root, 'other');
    const dir = addPrecious(path.join(other, 'clone'));
    beforeResponse = () => process.chdir(other);
    return {
      dir,
      run: () => cloneRepository(url, './clone'),
      retry: async () => {
        process.chdir(cwd);
        await cloneRepository(urlOf(child), './clone');
        return fs.readdirSync(path.join(cwd, 'clone')).sort();
      },
    };
  },
  async 'submodule clone with files in the submodule directory'(url) {
    const child = await createChild();
    const parent = path.join(root, 'parent');
    const repo = await initRepository(parent);
    const submodule = repo.submodule(url, 'vendor/foo', true);
    const dir = addPrecious(path.join(parent, 'vendor/foo'));
    return {
      dir,
      run: () => submodule.clone(),
      retry: async () => {
        const checkout = await openRepository(dir);
        checkout.config().setString('remote.origin.url', urlOf(child));
        await submodule.clone();
        return fs.readdirSync(dir).sort();
      },
    };
  },
};

async function main() {
  fs.mkdirSync(cwd);
  process.chdir(cwd);
  const { dir, run, retry } = await cases[name](await listen());
  const error = await run().then(
    () => null,
    e => ({ message: e.message, errorClass: e.errorClass })
  );
  const files = fs.existsSync(dir) ? fs.readdirSync(dir).sort() : null;
  const retried = await retry().catch(e => e.message);
  process.stdout.write(JSON.stringify({ error, files, retried }), () => process.exit(0));
}

main();
