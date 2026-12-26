import path from 'node:path';
import glob from 'fast-glob';
import type { DefaultTheme } from 'vitepress';

export function getReferenceSidebarItems(docsRoot: string, lang?: string): DefaultTheme.SidebarItem[] {
  const base = lang != null ? `${lang}/reference` : 'reference';
  return glob
    .sync('*.md', { cwd: path.join(docsRoot, base) })
    .map(file => path.basename(file, '.md'))
    .sort((a, b) => a.localeCompare(b, 'en'))
    .map(name => ({ text: name, link: `/${base}/${name}` }));
}
