import fs from 'node:fs/promises';
import path from 'node:path';
import { beforeAll, describe, expect, it } from 'vitest';
import { type Branch, type Config, initRepository, openRepository, type Repository } from '../index';
import { useFixture } from './fixtures';

const COMMIT = 'a01e9888e46729ef4aa68953ba19b02a7a64eb82';
const TREE = '887efe1f5b0db9f180f98ad6958ee2e0aee198c1';
const CORRUPT = 'dddddddddddddddddddddddddddddddddddddddd';
const BROKEN_NOTES = 'refs/notes/broken';
const MISSING = 'eeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee';

let repo: Repository;
let config: Config;
let branch: (name: string) => Branch;

beforeAll(async () => {
  const p = await useFixture('commits');
  const gitDir = path.join(p, '.git');
  await fs.mkdir(path.join(gitDir, 'objects', CORRUPT.slice(0, 2)), { recursive: true });
  await fs.writeFile(path.join(gitDir, 'objects', CORRUPT.slice(0, 2), CORRUPT.slice(2)), 'not zlib');
  await fs.writeFile(path.join(gitDir, 'refs', 'heads', 'corrupt'), 'not an id\n');
  await fs.mkdir(path.join(gitDir, 'refs', 'remotes', 'origin'), { recursive: true });
  await fs.writeFile(path.join(gitDir, 'refs', 'remotes', 'origin', 'main'), `${COMMIT}\n`);

  const upstreams = {
    'no-upstream': [],
    'upstream-gone': ['remote = origin', 'merge = refs/heads/gone'],
    'upstream-remote-gone': ['remote = nowhere', 'merge = refs/heads/main'],
    'upstream-url': ['remote = https://example.com/fork.git', 'merge = refs/heads/main'],
    'upstream-invalid': ['remote = .', 'merge = a b..c'],
  };
  const sections = [
    ['remote "origin"', 'url = https://example.com/repo.git', 'fetch = +refs/heads/*:refs/remotes/origin/*'],
    ['remote "bad-refspec"', 'url = https://example.com/repo.git', 'fetch = a:b:c'],
    ['test', 'text = hello', 'big = 3000000000'],
  ];
  for (const [name, lines] of Object.entries(upstreams)) {
    await fs.writeFile(path.join(gitDir, 'refs', 'heads', name), `${COMMIT}\n`);
    sections.push([`branch "${name}"`, ...lines]);
  }
  const text = sections.map(([header, ...lines]) => `[${header}]\n${lines.map(x => `\t${x}\n`).join('')}`).join('');
  const notUtf8 = Buffer.concat([Buffer.from('[test]\n\tbytes = '), Buffer.from([0xff]), Buffer.from('\n')]);
  await fs.appendFile(path.join(gitDir, 'config'), Buffer.concat([Buffer.from(`\n${text}`), notUtf8]));

  await fs.mkdir(path.join(p, 'dir'));
  await fs.writeFile(path.join(p, 'dir', 'file'), '');
  await initRepository(path.join(p, 'plain-repo'));

  await breakObjects(p);

  repo = await openRepository(p);
  config = repo.config();
  branch = name => repo.getBranch(name, 'Local');
});

/** Removes the blob of a note, and the tree of a directory in HEAD. */
async function breakObjects(p: string) {
  const setup = await openRepository(p);
  const signature = { name: 'Seokju Na', email: 'seokju.me@toss.im' };
  const noteId = setup.note(COMMIT, 'note', { author: signature, committer: signature, notesRef: BROKEN_NOTES });

  await fs.mkdir(path.join(p, 'broken'));
  await fs.writeFile(path.join(p, 'broken', 'file'), 'tracked');
  const index = setup.index();
  index.addPath('broken/file');
  index.write();
  const tree = setup.getTree(index.writeTree());
  setup.commit(tree, 'broken', { updateRef: 'HEAD', author: signature, committer: signature, parents: [COMMIT] });

  for (const id of [noteId, tree.getName('broken')!.id()]) {
    await fs.rm(path.join(p, '.git', 'objects', id.slice(0, 2), id.slice(2)));
  }
}

describe('find', () => {
  it.each<[string, () => unknown]>([
    ['findCommit: ID of a tree', () => repo.findCommit(TREE)],
    ['findTree: ID of a commit', () => repo.findTree(COMMIT)],
    ['findTree: short ID that matches nothing', () => repo.findTree(MISSING.slice(0, 8))],
    ['findTag: ID of a commit', () => repo.findTag(COMMIT)],
    ['findNote: no notes reference', () => repo.findNote(COMMIT)],
    ['findReference: prefix of other names', () => repo.findReference('refs/heads')],
    ['findRemote: not configured', () => repo.findRemote('upstream')],
    ['findStatusFile: no such file', () => repo.findStatusFile('dir/none')],
    ['findSubmodule: not configured', () => repo.findSubmodule('none')],
    ['findSubmodule: repository that is not a submodule', () => repo.findSubmodule('plain-repo')],
    ['findUpstream: not configured', () => branch('no-upstream').findUpstream()],
    ['findUpstream: reference is gone', () => branch('upstream-gone').findUpstream()],
    ['findUpstream: remote is not configured', () => branch('upstream-remote-gone').findUpstream()],
    ['findUpstream: remote is a URL', () => branch('upstream-url').findUpstream()],
    ['findUpstream: remote tracking branch', () => repo.getBranch('origin/main', 'Remote').findUpstream()],
    ['Tree.getPath: no such path', () => headTree().getPath('none/file')],
    ['Tree.getPath: path through a file', () => headTree().getPath('first/file')],
    ['Tree.getPath: NUL in the path', () => headTree().getPath('first\0')],
    ['Tree.getPath: absolute path', () => headTree().getPath('/first')],
    ['Config.findBool: not set', () => config.findBool('test.none')],
    ['Config.findI32: not set', () => config.findI32('test.none')],
    ['Config.findI64: not set', () => config.findI64('test.none')],
    ['Config.findBytes: not set', () => config.findBytes('test.none')],
    ['Config.findString: not set', () => config.findString('test.none')],
    ['Config.findEntry: not set', () => config.findEntry('test.none')],
  ])('returns null, %s', (_, find) => {
    expect(find()).toBeNull();
  });

  it.each<[string, () => unknown, () => unknown, { code: string; errorClass?: string; message?: string }]>([
    ...(['Commit', 'Object', 'Tag', 'Tree'] as const).flatMap(
      (x): Array<[string, () => unknown, () => unknown, { code: string; errorClass?: string; message?: string }]> => [
        [
          `find${x}: malformed ID`,
          () => repo[`find${x}`]('zz'),
          () => repo[`get${x}`]('zz'),
          { code: 'GenericError', message: 'unable to parse OID - contains invalid characters' },
        ],
        [`find${x}: ambiguous ID`, () => repo[`find${x}`]('a01'), () => repo[`get${x}`]('a01'), { code: 'Ambiguous' }],
        [
          `find${x}: corrupt object`,
          () => repo[`find${x}`](CORRUPT),
          () => repo[`get${x}`](CORRUPT),
          { code: 'GenericError', message: 'failed to inflate loose object' },
        ],
      ]
    ),
    ['findNote: malformed ID', () => repo.findNote(''), () => repo.getNote(''), { code: 'GenericError' }],
    [
      'findNote: invalid notesRef',
      () => repo.findNote(COMMIT, { notesRef: 'a b..c' }),
      () => repo.getNote(COMMIT, { notesRef: 'a b..c' }),
      { code: 'InvalidSpec' },
    ],
    [
      'findNote: missing blob',
      () => repo.findNote(COMMIT, { notesRef: BROKEN_NOTES }),
      () => repo.getNote(COMMIT, { notesRef: BROKEN_NOTES }),
      { code: 'NotFound', errorClass: 'Odb' },
    ],
    [
      'findReference: invalid name',
      () => repo.findReference('refs/heads/*'),
      () => repo.getReference('refs/heads/*'),
      { code: 'InvalidSpec' },
    ],
    [
      'findReference: NUL in the name',
      () => repo.findReference('refs/heads/a\0'),
      () => repo.getReference('refs/heads/a\0'),
      { code: 'InvalidArg' },
    ],
    [
      'findBranch: corrupt reference',
      () => repo.findBranch('corrupt', 'Local'),
      () => repo.getBranch('corrupt', 'Local'),
      { code: 'GenericError' },
    ],
    [
      'findRemote: invalid refspec',
      () => repo.findRemote('bad-refspec'),
      () => repo.getRemote('bad-refspec'),
      { code: 'GenericError' },
    ],
    [
      'findStatusFile: directory',
      () => repo.findStatusFile('dir'),
      () => repo.getStatusFile('dir'),
      { code: 'Ambiguous' },
    ],
    [
      'findStatusFile: missing tree',
      () => repo.findStatusFile('broken/file'),
      () => repo.getStatusFile('broken/file'),
      { code: 'NotFound', errorClass: 'Odb' },
    ],
    [
      'findSubmodule: empty name',
      () => repo.findSubmodule(''),
      () => repo.getSubmodule(''),
      { code: 'GenericError', message: 'invalid submodule name' },
    ],
    [
      'findUpstream: invalid upstream name',
      () => branch('upstream-invalid').findUpstream(),
      () => branch('upstream-invalid').getUpstream(),
      { code: 'InvalidSpec' },
    ],
    [
      'Config.findBool: not a boolean',
      () => config.findBool('test.text'),
      () => config.getBool('test.text'),
      { code: 'GenericError' },
    ],
    [
      'Config.findI32: out of range',
      () => config.findI32('test.big'),
      () => config.getI32('test.big'),
      { code: 'GenericError' },
    ],
    [
      'Config.findI64: not a number',
      () => config.findI64('test.text'),
      () => config.getI64('test.text'),
      { code: 'GenericError' },
    ],
    [
      'Config.findBytes: invalid name',
      () => config.findBytes('nosection'),
      () => config.getBytes('nosection'),
      { code: 'InvalidSpec' },
    ],
    [
      'Config.findString: not UTF-8',
      () => config.findString('test.bytes'),
      () => config.getString('test.bytes'),
      { code: 'GenericError' },
    ],
    [
      'Config.findEntry: not UTF-8',
      () => config.findEntry('test.bytes'),
      () => config.getEntry('test.bytes'),
      { code: 'InvalidUtf8' },
    ],
  ])('throws the error of the get method, %s', (_, find, get, expected) => {
    const error = catchError(find);
    expect(error).toMatchObject(expected);
    const { code, message } = catchError(get);
    expect(error).toMatchObject({ code, message });
  });

  it('Tree.getPath throws if it cannot read a subtree on the way', () => {
    expect(headTree().getPath('broken')?.type()).toBe('Tree');
    expect(catchError(() => headTree().getPath('broken/file'))).toMatchObject({
      code: 'GenericError',
      errorClass: 'Odb',
    });
  });

  it('finds a tree by a short ID', () => {
    expect(repo.findTree(TREE.slice(0, 7))?.id()).toEqual(TREE);
  });
});

function headTree() {
  return repo.head().peelToTree();
}

function catchError(fn: () => unknown): Error & { code: string } {
  try {
    fn();
  } catch (e) {
    return e as Error & { code: string };
  }
  throw new Error('expected an error');
}
