const { createSignature, openRepository } = require('../index.js');

const identity = { name: 'Seokju Na', email: 'seokju.me@toss.im' };

async function main() {
  const [, , repoPath, parent] = process.argv;
  const repo = await openRepository(repoPath);
  const config = repo.config();
  config.setString('user.name', identity.name);
  config.setString('user.email', identity.email);

  const commitOffset = signature => {
    const options = { author: signature, committer: signature, parents: [parent] };
    return repo.getCommit(repo.commit(repo.head().peelToTree(), 'commit', options)).committer().offset;
  };

  process.stdout.write(
    JSON.stringify({
      noAuthor: commitOffset(undefined),
      identityOnly: commitOffset(identity),
      created: createSignature(identity).offset,
      timestampOnly: commitOffset({ ...identity, timestamp: 1_700_000_000 }),
      offsetOnly: commitOffset({ ...identity, offset: 60 }),
    })
  );
}

main();
