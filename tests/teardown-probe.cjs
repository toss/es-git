// Runs in a child process because a deadlock here cannot be interrupted from JavaScript.
// Usage: node teardown-probe.cjs <case> <source repository> <empty directory>
const http = require('node:http');
const { Worker, isMainThread, parentPort, workerData } = require('node:worker_threads');
const { cloneRepository } = require('../index.js');

function cloneWithPending(name, url, dest, onCalled) {
  const pending = () => {
    onCalled();
    return new Promise(() => {});
  };
  const fetch = name === 'credential' ? { credential: pending } : { callbacks: { [name]: pending } };
  cloneRepository(url, dest, { fetch }).catch(() => {});
}

function terminateWorkerWhilePending(name, url, dest) {
  process.exitCode = 1;
  const worker = new Worker(__filename, { workerData: { name, url, dest } });
  worker.once('message', async () => {
    await worker.terminate();
    process.exit(0);
  });
}

async function rejectingServer() {
  const server = http.createServer((_, res) => {
    res.writeHead(401, { 'WWW-Authenticate': 'Basic realm="es-git"' });
    res.end();
  });
  await new Promise(resolve => server.listen(0, '127.0.0.1', resolve));
  return `http://127.0.0.1:${server.address().port}/repo.git`;
}

const cases = {
  async exitWhileCredentialIsPending(_, dest) {
    // Exiting again from a listener skips the listeners after it.
    process.once('exit', () => process.exit(0));
    cloneWithPending('credential', await rejectingServer(), dest, () => setImmediate(() => process.exit(0)));
  },
  async terminateWorkerWhileCredentialIsPending(_, dest) {
    terminateWorkerWhilePending('credential', await rejectingServer(), dest);
  },
  async terminateWorkerWhileProgressPromiseIsPending(source, dest) {
    terminateWorkerWhilePending('updateTips', source, dest);
  },
  async exitInsideProgressCallback(source, dest) {
    await cloneRepository(source, dest, { fetch: { callbacks: { updateTips: () => process.exit(0) } } });
    process.exitCode = 1;
  },
};

if (isMainThread) {
  const [name, source, dest] = process.argv.slice(2);
  cases[name](source, dest);
} else {
  const { name, url, dest } = workerData;
  cloneWithPending(name, url, dest, () => parentPort.postMessage('called'));
}
