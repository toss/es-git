import { isNotNil } from 'es-toolkit';
import { escapeHtml, paramLIHtml, paramULHtml } from './html';
import type { Language } from './lang';
import { t } from './texts';

export interface ParameterDoc {
  name: string;
  type: string;
  required?: boolean;
  description?: string;
  children?: string | ParameterDoc[];
}

export interface ReturnsDoc {
  type: string;
  description?: string;
  children?: string | ParameterDoc[];
}

export interface ReferenceDoc {
  name: string;
  summary?: string;
  signature?: string;
  parameters?: ParameterDoc[];
  returns?: ReturnsDoc;
  errors?: string[];
  examples?: string;
}

function renderParameterDoc(doc: ParameterDoc, lang: Language, root = true): string {
  const { name, type, required, description, children } = doc;
  return paramLIHtml({
    name,
    type,
    required,
    description,
    children:
      typeof children === 'string'
        ? `<p class="param-description">${escapeHtml(children)}</p>`
        : Array.isArray(children) && children.length > 0
          ? paramULHtml(children.map(x => renderParameterDoc(x, lang, false)))
          : undefined,
    root,
    lang,
  });
}

/** Drops the `class Name { ... }` wrapper around the declaration of a method, since the page is about that class. */
function shortenSignature(signature: string): string {
  const [, body] = signature.trim().match(/^```ts\nclass \w+ \{\n([\s\S]*)\n\}\n```$/) ?? [];
  return body != null ? ['```ts', body.replace(/^ {2}/gm, ''), '```'].join('\n') : signature;
}

function renderReferenceSection(doc: ReferenceDoc, lang: Language): string {
  const { name, summary, signature, parameters, returns, errors, examples } = doc;

  const parametersDocs =
    parameters != null && parameters.length > 0
      ? [
          `### ${t('parameters', lang)}`,
          '',
          paramULHtml(parameters.map(parameter => renderParameterDoc(parameter, lang))),
        ].join('\n')
      : null;

  const returnsDoc =
    returns != null
      ? [
          `### ${t('returns', lang)}`,
          '',
          paramULHtml(
            paramLIHtml({
              required: false,
              type: returns.type,
              description: returns.description,
              children:
                typeof returns.children === 'string'
                  ? `<p class="param-description">${escapeHtml(returns.children)}</p>`
                  : Array.isArray(returns.children) && returns.children.length > 0
                    ? paramULHtml(returns.children.map(x => renderParameterDoc(x, lang, false)))
                    : undefined,
              root: true,
              lang,
            })
          ),
        ].join('\n')
      : null;
  const errorsDoc =
    errors != null && errors.length > 0
      ? [
          `### ${t('errors', lang)}`,
          '',
          paramULHtml(
            errors.map(error =>
              paramLIHtml({
                required: false,
                type: 'Error',
                description: error,
                root: true,
                lang,
              })
            )
          ),
        ].join('\n')
      : null;
  const examplesDoc = examples != null ? [`### ${t('examples', lang)}`, '', examples].join('\n') : null;
  return [
    `## ${name} {#${name}}`,
    summary,
    signature != null ? shortenSignature(signature) : null,
    parametersDocs,
    returnsDoc,
    errorsDoc,
    examplesDoc,
  ]
    .filter(isNotNil)
    .join('\n\n');
}

export interface ReferenceSection {
  name: string;
  markdown: string;
}

export function toReferenceSection(doc: ReferenceDoc, lang: Language): ReferenceSection {
  return { name: doc.name, markdown: renderReferenceSection(doc, lang) };
}

const UNTRANSLATED = '<!-- Not translated yet: generated from the source again until this line is removed. -->';

/** Marks an English section on a page of another language, so that the next run refreshes it instead of keeping it. */
export function markUntranslated({ name, markdown }: ReferenceSection): ReferenceSection {
  return { name, markdown: markdown.replace('\n', () => `\n\n${UNTRANSLATED}\n`) };
}

export function isUntranslated(section: ReferenceSection): boolean {
  return section.markdown.split('\n', 3).includes(UNTRANSLATED);
}

export function renderReferencePage(title: string, sections: ReferenceSection[]): string {
  return `${[`# ${title}`, ...sections.map(x => x.markdown)].join('\n\n')}\n`;
}

/** Splits a page written by `renderReferencePage` back into its sections. */
export function parseReferencePage(markdown: string): ReferenceSection[] {
  const headings = [...markdown.matchAll(/^## \w+ \{#(\w+)\}$/gm)];
  return headings.map((heading, i) => ({
    name: heading[1]!,
    markdown: markdown.slice(heading.index, headings[i + 1]?.index).trim(),
  }));
}
