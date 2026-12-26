import { describe, expect, it } from 'vitest';
import { createMailmapFromBuffer, openRepository } from '../index';
import { useFixture } from './fixtures';

describe('mailmap', () => {
  const original = { name: 'Seokju Na', email: 'seokju.me@gmail.com' };
  const mapped = { name: 'Seokju Me', email: 'seokju.me@toss.im' };
  const content = `# Comment line (ignored)\n${mapped.name} <${mapped.email}> ${original.name} <${original.email}>`;

  it('resolves only the signatures that a buffer maps', () => {
    const mailmap = createMailmapFromBuffer(content)!;
    const other = { name: 'Another Seokju', email: 'another.seokju.me@gmail.com' };

    expect(mailmap.resolveSignature(original)).toMatchObject(mapped);
    expect(mailmap.resolveSignature(other)).toMatchObject(other);
  });

  it('resolves a signature that an added entry maps', () => {
    const mailmap = createMailmapFromBuffer('')!;
    expect(mailmap.resolveSignature(original)).toMatchObject(original);

    mailmap.addEntry({
      realName: mapped.name,
      realEmail: mapped.email,
      replaceName: original.name,
      replaceEmail: original.email,
    });

    expect(mailmap.resolveSignature(original)).toMatchObject(mapped);
  });

  it('reads the mailmap file of a repository', async () => {
    const repo = await openRepository(await useFixture('mailmap'));
    expect(repo.mailmap()!.resolveSignature(original)).toMatchObject(mapped);
  });

  it('gives a mailmap that maps nothing for a repository without a mailmap file', async () => {
    const repo = await openRepository(await useFixture('commits'));
    expect(repo.mailmap()!.resolveSignature(original)).toMatchObject(original);
  });

  it.each([
    ['author', 'authorWithMailmap'],
    ['committer', 'committerWithMailmap'],
  ] as const)('maps the %s of a commit and keeps its time', async (role, withMailmap) => {
    const repo = await openRepository(await useFixture('commits'));
    const commit = repo.getCommit('a01e9888e46729ef4aa68953ba19b02a7a64eb82');
    const time = { timestamp: 1732957216, offset: 540 };

    expect(commit[role]()).toEqual({ ...original, ...time });
    expect(commit[withMailmap](createMailmapFromBuffer(content)!)).toEqual({ ...mapped, ...time });
  });
});
