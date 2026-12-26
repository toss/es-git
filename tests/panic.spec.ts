import { execFile } from 'node:child_process';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { promisify } from 'node:util';
import { describe, expect, it } from 'vitest';
import { openRepository, type Repository } from '../index';
import { useFixture } from './fixtures';
import { makeTmpDir } from './tmp';

const __dirname = path.dirname(fileURLToPath(import.meta.url));
const PROBE = path.join(__dirname, 'panic-probe.cjs');
const NUL = 'a\0b';
const SIGNATURE = { name: 'es-git', email: 'es-git@example.com' };
const IDENTITIES = { author: SIGNATURE, committer: SIGNATURE };

const headCommit = (repo: Repository) => repo.getCommit(repo.head().target()!);

async function runProbe(name: string) {
  const dir = await makeTmpDir('panic');
  try {
    const { stdout } = await promisify(execFile)(process.execPath, [PROBE, name, dir]);
    return JSON.parse(stdout) as unknown;
  } catch (e: any) {
    throw new Error(`probe "${name}" exited with code ${e.code}, signal ${e.signal}\n${e.stderr}`);
  }
}

describe('calls that git2 panics on', () => {
  it.each([
    ['isValidTagName', false],
    ['isValidReferenceName', false],
    ['isValidBranchName', false],
    ['treeGetName', null],
    ['indexGetByPath', null],
    ['indexGetByPathEmpty', null],
    ['indexGetByPathCurrentDir', null],
    ['indexGetByPathParentDir', null],
    ['indexGetByPathAbsolute', null],
  ])('%s returns %s', async (name, value) => {
    expect(await runProbe(name)).toEqual({ value, head: true });
  });

  it.each([
    ['checkoutPath', 'path'],
    ['checkoutTargetDir', 'targetDir'],
    ['checkoutAncestorLabel', 'ancestorLabel'],
    ['checkoutOurLabel', 'ourLabel'],
    ['checkoutTheirLabel', 'theirLabel'],
    ['cherrypickCheckoutPath', 'path'],
    ['revertCheckoutPath', 'path'],
    ['rebaseNotesRef', 'rewriteNotesRef'],
    ['rebaseCheckoutPath', 'path'],
    ['describePattern', 'pattern'],
    ['describeDirtySuffix', 'dirtySuffix'],
    ['diffOldPrefix', 'oldPrefix'],
    ['diffNewPrefix', 'newPrefix'],
    ['diffPathspecs', 'pathspecs'],
    ['statusesPathspecs', 'pathspecs'],
    ['initTemplatePath', 'templatePath'],
    ['initWorkdirPath', 'workdirPath'],
    ['initDescription', 'description'],
    ['initInitialHead', 'initialHead'],
    ['initOriginUrl', 'originUrl'],
    ['cloneBranch', 'branch'],
    ['cloneCustomHeaders', 'customHeaders'],
    ['fetchProxyUrl', 'proxy.url'],
    ['fetchCustomHeaders', 'customHeaders'],
    ['pushProxyUrl', 'proxy.url'],
    ['pushCustomHeaders', 'customHeaders'],
    ['pushRemoteOptions', 'remoteOptions'],
  ])('%s fails with InvalidArg naming %s', async (name, option) => {
    expect(await runProbe(name)).toEqual({
      code: 'InvalidArg',
      message: `\`${option}\` must not contain a NUL character`,
      head: true,
    });
  });

  it.each([
    ['pushCallback', 'a callback of an async operation', 'GenericError', 'Utf8Error'],
  ])('%s turns a panic in %s into an error', async (name, _, code, message) => {
    expect(await runProbe(name)).toEqual({
      code,
      message: expect.stringContaining(message),
      head: true,
    });
  });

  it('only reading the mode fails for a file mode that git does not know', async () => {
    const error = ['GenericFailure', 'unknown mode: 33152'];
    expect(await runProbe('statusesUnknownFileMode')).toEqual({
      value: [['file.txt', 'file.txt'], error],
      head: true,
    });
    expect(await runProbe('deltasUnknownFileMode')).toEqual({ value: [['file.txt'], 'Blob', error], head: true });
  });

  it('an index iterator ends for good when its entries were removed', async () => {
    expect(await runProbe('indexIteratorAfterRemove')).toEqual({ value: [{ done: true }, { done: true }], head: true });
  });

  it('a remote can still prune after a panic in a push', async () => {
    expect(await runProbe('pruneAfterPushCallback')).toEqual({
      value: expect.stringContaining('Utf8Error'),
      head: true,
    });
  });

  it('a push rejects with what a callback threw before the panic', async () => {
    expect(await runProbe('pushCallbackAfterThrow')).toEqual({ value: true, head: true });
  });

  it('removeAll asks once per entry when its callback changes the index', async () => {
    expect(await runProbe('removeAllCallbackReadsIndex')).toEqual({ value: ['file.txt', 'other.txt'], head: true });
  });
});

describe('calls that end the process inside libgit2 or napi-rs', () => {
  it('a rebase uses its checkout paths after the call that started it', async () => {
    expect(await runProbe('rebaseKeepsCheckoutPath')).toEqual({
      value: ['Pick', ['branch.txt'], 'Clean'],
      head: true,
    });
  });

  it('describe rejects an object that does not lead to a commit', async () => {
    const message = expect.stringContaining('can not be successfully peeled into a commit');
    expect(await runProbe('describeNotACommit')).toEqual({ value: [message, message], head: true });
  });

  it('submodules leaves out a section that is not a submodule', async () => {
    const value = [
      ['named', 'lib'],
      ['unlisted', 'unlisted'],
    ];
    expect(await runProbe('submodulesWithStraySection')).toEqual({ value, head: true });
  });

  it.each([
    ['a path', 'submodulesWithStraySectionAndSharedPath', "'lib'"],
    ['a path that is not UTF-8', 'submodulesWithStraySectionAndSharedNonUtf8Path', "'l\uFFFD'"],
  ])('submodules rejects %s that two sections share, next to a section that is not a submodule', async (_, name, path) => {
    expect(await runProbe(name)).toEqual({
      code: 'GenericError',
      message: expect.stringContaining(`duplicated submodule path ${path}`),
      head: true,
    });
  });

  it.each([
    ['form a cycle', 'updateTipsThrowsCyclicCause'],
    ['change when read again', 'updateTipsThrowsChangingCause'],
  ])('a remote callback can throw an error whose causes %s', async (_, name) => {
    expect(await runProbe(name)).toEqual({ message: 'stop', head: true });
  });

  it.each([
    ['an inherited cause', 'updateTipsThrowsInheritedCause'],
    ['a cause that is NaN', 'updateTipsThrowsNaNCause'],
    ['a getter for its cause', 'updateTipsThrowsCauseGetter'],
  ])('an operation rejects with the thrown error itself when it has %s', async (_, name) => {
    expect(await runProbe(name)).toEqual({ value: true, head: true });
  });
});

describe('strings with a NUL that git2 refuses', () => {
  const calls: [string, (repo: Repository) => unknown][] = [
    ['fetch reflogMsg', repo => repo.createRemote('origin', repo.path()).fetch([], { reflogMsg: NUL })],
    ['push refspec', repo => repo.createRemote('origin', repo.path()).push([NUL])],
    [
      'Rebase.commit message',
      repo => {
        const head = repo.getAnnotatedCommit(headCommit(repo));
        const rebase = repo.rebase(head, head, null, { inMemory: true });
        return rebase.commit({ committer: SIGNATURE, message: NUL });
      },
    ],
    ['amend message', repo => headCommit(repo).amend({ message: NUL })],
    ['amend messageEncoding', repo => headCommit(repo).amend({ messageEncoding: NUL })],
    ['amend updateRef', repo => headCommit(repo).amend({ updateRef: NUL })],
    ['note notesRef', repo => repo.note(headCommit(repo).id(), 'note', { ...IDENTITIES, notesRef: NUL })],
    ['getNote notesRef', repo => repo.getNote(headCommit(repo).id(), { notesRef: NUL })],
    ['deleteNote notesRef', repo => repo.deleteNote(headCommit(repo).id(), { ...IDENTITIES, notesRef: NUL })],
    ['stashSave message', repo => repo.stashSave({ stasher: SIGNATURE, message: NUL })],
    ['getReference name', repo => repo.getReference(NUL)],
  ];

  it.each(calls)('%s fails with InvalidArg', async (_, call) => {
    const repo = await openRepository(await useFixture('commits'));
    await expect((async () => call(repo))()).rejects.toMatchObject({
      code: 'InvalidArg',
      message: expect.stringContaining('NUL'),
    });
  });
});
