# Remotes

## Viewing the Remotes

To check the names of remotes configured in the current repository, use [`remoteNames()`](../reference/Repository/Methods/remoteNames.md).

```ts
import { openRepository } from 'es-git';

const repo = await openRepository('/path/to/repo');
console.log(repo.remoteNames()); // ["origin"]
```

To get a remote, use [`getRemote()`](../reference/Repository/Methods/getRemote.md). If the remote for given name does not exist, it will throw an error. To safely get a remote, you can
use [`findRemote()`](../reference/Repository/Methods/findRemote.md) instead.

```ts
import { openRepository } from 'es-git';

const repo = await openRepository('/path/to/repo');
const remote = repo.getRemote('origin');
console.log(remote.name()); // "origin"
console.log(remote.url()); // "https://github.com/toss/es-git"

// Retrieving the Refspecs configured for this remote
const refspecs = remote.refspecs();
console.log(refspecs[0]);
// For the "+refs/heads/*:refs/remotes/origin/*" Refspec
// {
//   "direction": "Fetch",
//   "src": "refs/heads/*",
//   "dst": "refs/remotes/origin/*",
//   "force": true
// }
```

## Fetching from a Remote

To fetch data from a remote repository, use [`fetch()`](../reference/Remote/Methods/fetch.md).

```ts
import { openRepository } from 'es-git';

const repo = await openRepository('/path/to/repo');
const remote = repo.getRemote('origin');

// Fetching data from the "main" branch
await remote.fetch(['main']);

// Providing an empty array fetches data using the default Refspec configured for the remote
await remote.fetch([]);

// Fetching the default branch from the remote repository also performs a fetch operation
const branch = await remote.defaultBranch();
console.log(branch); // "refs/heads/main"
```

## Pushing to a Remote

To push local changes to a remote repository, use [`push()`](../reference/Remote/Methods/push.md).

```ts
import { openRepository } from 'es-git';

const repo = await openRepository('/path/to/repo');
const remote = repo.getRemote('origin');

// Push the local "main" branch to the remote "other" branch
await remote.push(['refs/heads/main:refs/heads/other']);
```

If authentication is required to write to the remote repository, you can add authentication options. The following example uses
a GitHub [Personal Access Token](https://docs.github.com/en/authentication/keeping-your-account-and-data-secure/managing-your-personal-access-tokens) as the password to push to a GitHub repository.

```ts
await remote.push(['refs/heads/main:refs/heads/other'], {
  credential: {
    type: 'Plain',
    password: '<personal access token>',
  },
});
```

`credential` can also be a function that returns the credential when the remote asks for one. See
[Choosing a credential when asked](./repository.md#choosing-a-credential-when-asked).

```ts
await remote.push(['refs/heads/main:refs/heads/other'], {
  credential: ({ url }) => ({ type: 'Plain', password: tokenFor(new URL(url).host) }),
});
```

If the remote rejects a reference, for example in a hook, `push()` rejects and names it. Other references in the same
push may still have been updated. To handle this yourself, pass `allowRejected: true` and read the `status` of each
reference: `null` if the remote updated it, otherwise the reason it gave.

```ts
const { references } = await remote.push(['refs/heads/main', 'refs/heads/topic'], { allowRejected: true });
for (const { refname, status } of references) {
  console.log(refname, status ?? 'updated');
}
```

## Credential Helper

A `CredentialHelper` credential reads the username and password from the
[git credential helper](https://git-scm.com/docs/gitcredentials) set in `credential.helper`, the same way the `git`
command line does. `fetch()` and `push()` read the repository's config (which includes the global config);
`cloneRepository()` and submodules read the global config. The helper is only asked for credentials; es-git does
not tell it to store or erase them. `username` is optional and is passed to the helper when given.

```ts
await remote.push(['refs/heads/main:refs/heads/other'], {
  credential: { type: 'CredentialHelper' },
});
```

SSH remotes whose URL has no username first ask for the username alone. A credential callback then receives
`allowedTypes` of `['Username']` and can answer with `{ type: 'Username', username: 'git' }`.

## Verifying Certificates

By default libgit2 verifies the TLS certificate of an HTTPS remote against the system's trust store, and the host key
of an SSH remote against `known_hosts`. To decide yourself, pass `certificateCheck` in `callbacks`. It receives the
`host` and the `certificate`: `{ type: 'x509', data }` with the DER encoded certificate for HTTPS, or
`{ type: 'hostkey', hostkeyType, sha256, ... }` for SSH. Return `true` to accept, `false` to reject, or `undefined` to
leave the decision to libgit2. Throwing or rejecting also fails the operation.

```ts
import { createHash } from 'node:crypto';

const pinned = '<sha-256 fingerprint of the server certificate, in hex>';

await remote.fetch([], {
  fetch: {
    callbacks: {
      certificateCheck: ({ certificate }) => {
        if (certificate.type !== 'x509') {
          return undefined;
        }
        // Accept the pinned certificate even if it is self-signed; keep the default check for anything else.
        return createHash('sha256').update(certificate.data).digest('hex') === pinned ? true : undefined;
      },
    },
  },
});
```

Returning `true` disables verification for that connection, including for an invalid or self-signed certificate,
so return it only for a certificate you checked yourself.
