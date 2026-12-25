// Runs in a child process with --expose-gc: it counts the descriptors of the whole process, and may crash.
// Usage: node --expose-gc close-probe.cjs <case> <source repository> <empty directory>
const fs = require('node:fs');
const path = require('node:path');
const { initRepository, openRepository } = require('../index.js');

const REPOSITORIES = 5;

let collected = 0;
const registry = new FinalizationRegistry(() => collected++);

/** Fetching from a path stores a pack, which libgit2 keeps open. The fixtures only have loose objects. */
async function createPackedRepositories(source, dir) {
  const paths = [];
  for (let i = 0; i < REPOSITORIES; i++) {
    const repo = await initRepository(path.join(dir, String(i)));
    await repo.createRemote('origin', source).fetch(['+refs/heads/*:refs/remotes/origin/*']);
    repo.close();
    paths.push(path.join(dir, String(i)));
  }
  return paths;
}

function openDescriptors() {
  return process.platform === 'win32' ? 0 : fs.readdirSync('/dev/fd').length;
}

async function readCommit(dir) {
  const repo = await openRepository(dir);
  const commit = repo.getCommit(repo.revparseSingle('refs/remotes/origin/main'));
  return { repo, commit };
}

const WAYS_TO_CLOSE = {
  directly: ({ repo }) => repo.close(),
  duringFetch: ({ repo }) => {
    const fetched = repo.getRemote('origin').fetch(['+refs/heads/*:refs/remotes/origin/*']);
    repo.close();
    return fetched;
  },
  inCallback: ({ repo, commit }) => {
    commit.tree().walk('PreOrder', () => {
      repo.close();
      return 0;
    });
  },
};

const CASES = {
  /**
   * For each way to close repositories, the descriptors that reading from them opened, and those left while all
   * objects are kept. Then removes the directories, which fails on Windows if a file in them is still open or mapped.
   */
  async release(source, dir) {
    const counts = {};
    const kept = [];
    for (const [way, close] of Object.entries(WAYS_TO_CLOSE)) {
      const paths = await createPackedRepositories(source, path.join(dir, way));
      const before = openDescriptors();
      const opened = await Promise.all(paths.map(readCommit));
      kept.push(opened);
      const during = openDescriptors();
      await Promise.all(opened.map(close));
      counts[way] = { opened: during - before, left: openDescriptors() - before };
      for (const x of paths) {
        fs.rmSync(x, { recursive: true, maxRetries: 3 });
      }
    }
    return { counts, kept: kept.length };
  },
  /** Many objects of one repository, and how many of them the garbage collector finalized. */
  async objects(source) {
    const repo = await openRepository(source);
    const oid = repo.revparseSingle('HEAD');
    const created = 100_000;
    for (let i = 0; i < created; i++) {
      registry.register(repo.getCommit(oid));
    }
    await collectGarbage();
    return { created, collected, repo: repo.path() };
  },
};

async function collectGarbage() {
  for (let i = 0; i < 5; i++) {
    global.gc();
    await new Promise(resolve => setImmediate(resolve));
  }
}

async function main() {
  const [name, source, dir] = process.argv.slice(2);
  const result = await CASES[name](source, dir);
  await collectGarbage();
  process.stdout.write(JSON.stringify(result));
}

main();
