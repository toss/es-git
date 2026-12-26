import { mkdirSync } from 'node:fs';
import os from 'node:os';
import path from 'node:path';

// Keeps the global git config of the user out of a test file. libgit2 looks up the home directory once, when it is
// loaded, so import this before `../index`. The directory is empty and the same for every run, because nothing would
// remove a new one when a name filter leaves out every test of the file.
const home = path.join(os.tmpdir(), 'es-git', 'empty-home');
mkdirSync(home, { recursive: true });
process.env.HOME = home;
process.env.USERPROFILE = home;
process.env.XDG_CONFIG_HOME = home;
