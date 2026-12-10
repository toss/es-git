// Resolves `es-git` by package name (a self-reference, which needs `exports`), so the `types` condition is checked.
import { openRepository, type Repository } from 'es-git';

export const repository: Promise<Repository> = openRepository('.');
