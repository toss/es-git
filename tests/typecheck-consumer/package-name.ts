// Resolves `es-git` by package name (a self-reference, which needs `exports`), so the `types` condition is checked.
import { openRepository, type Repository } from 'es-git';
import { openRepository as openRepositoryFromIndex } from 'es-git/index.js';

export const repository: Promise<Repository> = openRepository('.');
export const repositoryFromIndex: Promise<Repository> = openRepositoryFromIndex('.');
