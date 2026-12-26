// Runs in a child process with --expose-gc so a use-after-free crash fails the spec instead of the runner.
// Usage: node --expose-gc lifetime-probe.cjs <case> <empty directory>
const fs = require('node:fs');
const path = require('node:path');
const { createSignature, initRepository, openRepository } = require('../index.js');

const COUNT = 200;
const NAMES = Array.from({ length: COUNT }, (_, i) => `file-${String(i).padStart(3, '0')}.txt`);
const SIGNATURE = { name: 'es-git', email: 'es-git@example.com' };
const keepAlive = [];

async function createRepository(dir) {
  const repo = await initRepository(dir);
  for (const name of NAMES) {
    fs.writeFileSync(path.join(dir, name), `${name}\n`);
  }
  const index = repo.index();
  index.addAll(['*']);
  index.write();
  const treeId = index.writeTree();
  const commitId = repo.commit(repo.getTree(treeId), 'initial', {
    updateRef: 'HEAD',
    author: SIGNATURE,
    committer: SIGNATURE,
  });
  return { repo, treeId, commitId };
}

function modifyAll(dir) {
  for (const name of NAMES) {
    fs.writeFileSync(path.join(dir, name), `${name} modified\n`);
  }
}

function commitMany(repo, treeId, parentId) {
  const ids = [parentId];
  for (let i = 1; i < COUNT; i++) {
    ids.push(
      repo.commit(repo.getTree(treeId), `commit ${i}`, {
        updateRef: 'HEAD',
        author: SIGNATURE,
        committer: SIGNATURE,
        parents: [ids[i - 1]],
      })
    );
  }
  return ids.reverse();
}

// Each case returns [expected, read] pairs. A read closure captures only the yielded item,
// so the owner becomes unreachable once the case returns.
const CASES = {
  /** Overlapping async methods of one submodule, whose name differs from its path, and reads meanwhile. */
  async submoduleOverlap(dir) {
    const parent = await initRepository(dir);
    fs.writeFileSync(path.join(dir, '.gitmodules'), '[submodule "name"]\n\tpath = some/path\n\turl = ./lib\n');
    const submodule = parent.getSubmodule('name');
    const reads = [];
    for (let i = 0; i < 1000; i++) {
      const reloads = Array.from({ length: 4 }, () => submodule.reload({ force: true }));
      const read = submodule.path();
      reads.push(['some/path', () => read]);
      await Promise.all(reloads);
    }
    return reads;
  },

  async diffDeltas(dir) {
    const { repo } = await createRepository(dir);
    modifyAll(dir);
    const deltas = [...repo.diffIndexToWorkdir().deltas()];
    return deltas.map((delta, i) => [`Modified:${NAMES[i]}`, () => `${delta.status()}:${delta.newFile().path()}`]);
  },
  async statusEntries(dir) {
    const { repo } = await createRepository(dir);
    modifyAll(dir);
    const entries = [...repo.statuses().iter()];
    return entries.map((entry, i) => [
      `${NAMES[i]}:${NAMES[i]}`,
      () => `${entry.path()}:${entry.indexToWorkdir()?.newFile().path()}`,
    ]);
  },
  async statusEntryDeltas(dir) {
    const { repo } = await createRepository(dir);
    modifyAll(dir);
    const statuses = repo.statuses();
    const deltas = [];
    for (let i = 0; i < statuses.len(); i++) {
      deltas.push(statuses.get(i).indexToWorkdir());
    }
    return deltas.map((delta, i) => [NAMES[i], () => delta.oldFile().path()]);
  },
  async treeEntries(dir) {
    const { repo, treeId } = await createRepository(dir);
    const entries = [...repo.getTree(treeId).iter()];
    return entries.map((entry, i) => [NAMES[i], () => entry.name()]);
  },
  async reflogEntries(dir) {
    const { repo, treeId, commitId } = await createRepository(dir);
    const ids = commitMany(repo, treeId, commitId);
    const entries = [...repo.reflog('HEAD').iter()];
    return entries.map((entry, i) => [ids[i], () => entry.newId()]);
  },
  async reflogEntriesAfterRemove(dir) {
    const { repo, treeId, commitId } = await createRepository(dir);
    const ids = commitMany(repo, treeId, commitId);
    const reflog = repo.reflog('HEAD');
    const entries = ids.map((_, i) => reflog.get(i));
    while (reflog.len() > 1) {
      reflog.remove(0);
    }
    keepAlive.push(reflog);
    return entries.map((entry, i) => [ids[i], () => entry.newId()]);
  },
  async diffDeltasAfterMerge(dir) {
    const { repo, treeId } = await createRepository(dir);
    modifyAll(dir);
    const diff = repo.diffIndexToWorkdir();
    const deltas = [...diff.deltas()];
    diff.merge(repo.diffTreeToWorkdir(repo.getTree(treeId)));
    keepAlive.push(diff);
    return deltas.map((delta, i) => [`Modified:${NAMES[i]}`, () => `${delta.status()}:${delta.newFile().path()}`]);
  },
  async diffDeltasAfterFindSimilar(dir) {
    const { repo, treeId } = await createRepository(dir);
    for (const name of NAMES) {
      fs.renameSync(path.join(dir, name), path.join(dir, `renamed-${name}`));
    }
    const diff = repo.diffTreeToWorkdir(repo.getTree(treeId), { includeUntracked: true });
    const deltas = [...diff.deltas()];
    diff.findSimilar({ renames: true, forUntracked: true });
    keepAlive.push(diff);
    const expected = [...NAMES.map(name => `Deleted:${name}`), ...NAMES.map(name => `Untracked:renamed-${name}`)];
    return deltas.map((delta, i) => [expected[i], () => `${delta.status()}:${delta.newFile().path()}`]);
  },
  async objectPeel(dir) {
    const { repo, treeId, commitId } = await createRepository(dir);
    const peeled = repo.getObject(commitId).peel('Commit');
    return [[treeId, () => peeled.peel('Tree').id()]];
  },
  async objectPeelToCommit(dir) {
    const { repo, treeId, commitId } = await createRepository(dir);
    const commit = repo.getObject(commitId).peelToCommit();
    return [[treeId, () => commit.tree().id()]];
  },
  async objectAsCommit(dir) {
    const { repo, treeId, commitId } = await createRepository(dir);
    const commit = repo.getObject(commitId).asCommit();
    return [[treeId, () => commit.tree().id()]];
  },
  async commitAsObject(dir) {
    const { repo, treeId, commitId } = await createRepository(dir);
    const object = repo.getCommit(commitId).asObject();
    return [[treeId, () => object.peel('Tree').id()]];
  },
  async tagTarget(dir) {
    const { repo, treeId, commitId } = await createRepository(dir);
    const tagId = repo.createTag('v1', repo.getObject(commitId), 'tag', { tagger: SIGNATURE });
    const target = repo.getTag(tagId).target();
    return [[treeId, () => target.peel('Tree').id()]];
  },
  async tagPeel(dir) {
    const { repo, treeId, commitId } = await createRepository(dir);
    const tagId = repo.createTag('v1', repo.getObject(commitId), 'tag', { tagger: SIGNATURE });
    const peeled = repo.getTag(tagId).peel();
    return [[treeId, () => peeled.peel('Tree').id()]];
  },
  async branchRename(dir) {
    const { repo, commitId } = await createRepository(dir);
    const renamed = repo.createBranch('feature', repo.getCommit(commitId)).rename('renamed');
    return [['false', () => String(renamed.isHead())]];
  },
  async branchUpstream(dir) {
    const { repo, commitId } = await createRepository(dir);
    const head = repo.head().shorthand();
    const branch = repo.createBranch('feature', repo.getCommit(commitId));
    branch.setUpstream(head);
    const upstream = branch.getUpstream();
    return [['true', () => String(upstream.isHead())]];
  },
  async repositoryIndex(dir) {
    const { repo, treeId } = await createRepository(dir);
    const index = repo.index();
    return [
      [
        treeId,
        () => {
          index.addPath(NAMES[0]);
          index.addAll(['*']);
          index.updateAll(['*']);
          return index.writeTree();
        },
      ],
    ];
  },
  async repositoryConfig(dir) {
    await initRepository(dir);
    fs.writeFileSync(path.join(dir, '.git', 'included'), '[probe]\n\tvalue = included\n');
    fs.appendFileSync(path.join(dir, '.git', 'config'), '[includeIf "gitdir:.git"]\n\tpath = included\n');
    const config = (await openRepository(dir)).config();
    return [
      [
        'included',
        () => {
          // Writing makes libgit2 read the file again and evaluate the condition against the repository.
          config.setString('probe.other', 'value');
          return config.getString('probe.value');
        },
      ],
    ];
  },
  async reflogWrite(dir) {
    const { repo, commitId } = await createRepository(dir);
    const reflog = repo.reflog('HEAD');
    return [
      [
        String(2),
        () => {
          reflog.append(commitId, createSignature(SIGNATURE), 'appended');
          reflog.write();
          return String(reflog.len());
        },
      ],
    ];
  },
};

async function collectGarbage() {
  for (let round = 0; round < 20; round++) {
    global.gc();
    await new Promise(resolve => setImmediate(resolve));
    // Typed arrays above 64 bytes get malloc'ed backing stores, which reuse freed native chunks.
    const junk = [];
    for (let i = 0; i < 5000; i++) {
      junk.push(new Uint8Array(65 + (i % 512)).fill(0x41));
    }
  }
}

async function main() {
  const [name, dir] = process.argv.slice(2);
  if (typeof global.gc !== 'function') {
    throw new Error('run with --expose-gc');
  }
  const items = await CASES[name](dir);
  await collectGarbage();
  const mismatches = [];
  for (const [expected, read] of items) {
    let actual;
    try {
      actual = read();
    } catch (e) {
      actual = `threw ${e.message}`;
    }
    if (actual !== expected) {
      mismatches.push({ expected, actual });
    }
  }
  process.stdout.write(
    JSON.stringify({ total: items.length, mismatches: mismatches.slice(0, 3), bad: mismatches.length })
  );
}

main();
