import { mkdirSync, writeFileSync } from 'node:fs';
import os from 'node:os';
import path from 'node:path';

// Keeps the global git config of the user out of a test file. libgit2 looks up the home directory once, when it is
// loaded, so import this before `../index`. The directory is the same for every run, because nothing would
// remove a new one when a name filter leaves out every test of the file.
const home = path.join(os.tmpdir(), 'es-git', 'empty-home');
mkdirSync(home, { recursive: true });
// Without a file here, libgit2 looks in other directories on Windows.
writeFileSync(path.join(home, '.gitconfig'), '');
process.env.HOME = home;
process.env.USERPROFILE = home;
process.env.XDG_CONFIG_HOME = home;
process.env.APPDATA = home;
process.env.LOCALAPPDATA = home;
process.env.HOMEDRIVE = home.slice(0, 2);
process.env.HOMEPATH = home.slice(2);
