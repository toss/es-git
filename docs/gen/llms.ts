import fs from 'node:fs/promises';
import path from 'node:path';
import { isNotNil } from 'es-toolkit';
import fg from 'fast-glob';
import type { ParameterDoc, ReferenceDoc, ReturnsDoc } from './doc';
import { type CategorizedReflection, collectCategorizedReflections, getReferenceDoc, runTypedoc } from './typedoc';

const SITE_URL = 'https://es-git.dev';

interface ReferenceEntry {
  section: string;
  label: string;
  isFunction: boolean;
  url: string;
  doc: ReferenceDoc;
}

interface Guide {
  title: string;
  url: string;
  body: string;
}

interface LlmsFiles {
  index: string;
  full: string;
}

function pageUrl(pagePath: string): string {
  return `${SITE_URL}/${pagePath.replace(/\.md$/, '.html')}`;
}

function toReferenceEntry({ name, category, reflection }: CategorizedReflection): ReferenceEntry {
  const url = pageUrl(['reference', ...category, `${name}.md`].join('/'));
  const doc = getReferenceDoc(reflection);
  // Categories are `Group` for functions, `Group/Methods` for the group's class, `Group/Class` for other classes.
  if (category.length === 1) {
    return { section: category[0]!, label: name, isFunction: true, url, doc };
  }
  const owner = category.at(-1) === 'Methods' ? category.at(-2)! : category.at(-1)!;
  return { section: owner, label: `${owner}#${name}`, isFunction: false, url, doc };
}

function groupBySection(entries: ReferenceEntry[]): Array<[string, ReferenceEntry[]]> {
  const sections = new Map<string, ReferenceEntry[]>();
  for (const entry of entries) {
    sections.set(entry.section, [...(sections.get(entry.section) ?? []), entry]);
  }
  return [...sections.entries()]
    .sort(([a], [b]) => a.localeCompare(b))
    .map(([section, items]) => [
      section,
      items.sort((a, b) => Number(b.isFunction) - Number(a.isFunction) || a.label.localeCompare(b.label)),
    ]);
}

function firstParagraph(text?: string): string | undefined {
  const paragraph = text
    ?.split(/\n\s*\n/)[0]
    ?.replace(/\s+/g, ' ')
    .trim();
  return paragraph != null && paragraph.length > 0 ? paragraph : undefined;
}

function absolutizeLinks(markdown: string, pagePath: string): string {
  return markdown.replace(/\]\(([^)\s]+\.md)(#[^)\s]*)?\)/g, (match, link: string, hash = '') => {
    if (/^[a-z]+:/i.test(link)) {
      return match;
    }
    const resolved = path.posix.normalize(path.posix.join(path.posix.dirname(pagePath), link)).replace(/^\//, '');
    return `](${pageUrl(resolved)}${hash})`;
  });
}

async function readGuides(docsDir: string): Promise<Guide[]> {
  const usagePages = (await fg('usage/*.md', { cwd: docsDir })).sort();
  const pages = ['getting-started.md', ...usagePages];
  return Promise.all(
    pages.map(async pagePath => {
      const source = await fs.readFile(path.join(docsDir, pagePath), 'utf8');
      const [heading, ...lines] = source.trim().split('\n');
      if (heading == null || !heading.startsWith('# ')) {
        throw new Error(`Guide page must start with a "# " heading: ${pagePath}`);
      }
      return {
        title: heading.slice(2).trim(),
        url: pageUrl(pagePath),
        body: absolutizeLinks(lines.join('\n').trim(), pagePath),
      };
    })
  );
}

function indentContinuation(text: string, pad: string): string {
  return text.split('\n').join(`\n${pad}`);
}

function renderParameter(param: ParameterDoc, depth = 0): string[] {
  const pad = '  '.repeat(depth);
  const meta = [`\`${param.type}\``, param.required ? 'required' : null].filter(isNotNil).join(', ');
  const description = param.description != null ? `: ${param.description}` : '';
  return [`${pad}- \`${param.name}\` (${meta})${description}`, ...renderChildren(param.children, depth + 1)];
}

function renderChildren(children: ParameterDoc['children'], depth: number): string[] {
  if (typeof children === 'string') {
    const pad = '  '.repeat(depth);
    return [`${pad}${indentContinuation(children, pad)}`];
  }
  return (children ?? []).flatMap(child => renderParameter(child, depth));
}

function renderReturns(returns: ReturnsDoc): string[] {
  const description = returns.description != null ? `: ${indentContinuation(returns.description, '  ')}` : '';
  return [`- \`${returns.type}\`${description}`, ...renderChildren(returns.children, 1)];
}

function renderReferenceEntry({ label, url, doc }: ReferenceEntry): string {
  const { summary, signature, parameters, returns, errors, examples } = doc;
  return [
    `## ${label}`,
    `Source: ${url}`,
    summary,
    signature,
    parameters != null && parameters.length > 0
      ? ['### Parameters', '', ...parameters.flatMap(x => renderParameter(x))].join('\n')
      : null,
    returns != null ? ['### Returns', '', ...renderReturns(returns)].join('\n') : null,
    errors != null && errors.length > 0
      ? ['### Errors', '', ...errors.map(x => `- ${indentContinuation(x, '  ')}`)].join('\n')
      : null,
    examples != null ? ['### Examples', '', examples].join('\n') : null,
  ]
    .filter(isNotNil)
    .join('\n\n');
}

const HEADER = [
  '# es-git',
  '',
  '> es-git is a Git library for Node.js. It binds libgit2 through N-API and ships prebuilt native binaries with TypeScript types. Every function and class is exported from the `es-git` package.',
].join('\n');

function renderIndex(guides: Guide[], sections: Array<[string, ReferenceEntry[]]>): string {
  const guideList = guides.map(guide => `- [${guide.title}](${guide.url})`);
  const sectionLists = sections.map(([section, entries]) =>
    [
      `## ${section}`,
      '',
      ...entries.map(entry => {
        const summary = firstParagraph(entry.doc.summary ?? entry.doc.returns?.description);
        return `- [${entry.label}](${entry.url})${summary != null ? `: ${summary}` : ''}`;
      }),
    ].join('\n')
  );
  return [
    HEADER,
    `Functions are listed by name, methods as \`Class#method\`. The full reference with signatures, parameters, return types and examples is in [llms-full.txt](${SITE_URL}/llms-full.txt).`,
    ['## Guides', '', ...guideList].join('\n'),
    ...sectionLists,
  ].join('\n\n');
}

function renderFull(guides: Guide[], sections: Array<[string, ReferenceEntry[]]>): string {
  return [
    HEADER,
    ...guides.map(guide => [`# ${guide.title}`, `Source: ${guide.url}`, guide.body].join('\n\n')),
    ...sections.map(([section, entries]) => [`# ${section}`, ...entries.map(renderReferenceEntry)].join('\n\n')),
  ].join('\n\n');
}

/** Renders `llms.txt` (index) and `llms-full.txt` from the root `index.d.ts` and the English guide pages. */
async function generateLlmsFiles(rootDir: string): Promise<LlmsFiles> {
  const { project } = await runTypedoc({
    entryPoints: [path.join(rootDir, 'index.d.ts')],
    tsconfig: path.join(rootDir, 'tsconfig.json'),
  });
  const entries = collectCategorizedReflections(project.children ?? []).map(toReferenceEntry);
  const sections = groupBySection(entries);
  const guides = await readGuides(path.join(rootDir, 'docs'));
  return {
    index: `${renderIndex(guides, sections)}\n`,
    full: `${renderFull(guides, sections)}\n`,
  };
}

/** Writes `llms.txt` and `llms-full.txt` into `outDir` and returns their paths. */
export async function writeLlmsFiles(rootDir: string, outDir: string): Promise<string[]> {
  const { index, full } = await generateLlmsFiles(rootDir);
  await fs.mkdir(outDir, { recursive: true });
  const indexPath = path.join(outDir, 'llms.txt');
  const fullPath = path.join(outDir, 'llms-full.txt');
  await fs.writeFile(indexPath, index, 'utf8');
  await fs.writeFile(fullPath, full, 'utf8');
  return [indexPath, fullPath];
}
