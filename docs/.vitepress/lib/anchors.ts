import type { MarkdownRenderer } from 'vitepress';

/**
 * VitePress decomposes Korean syllables in heading ids (NFKD), but links are typed composed (NFC), and browsers compare
 * the two literally. Composes the id and the permalink of every heading.
 */
export function composeHeadingAnchors(md: MarkdownRenderer): void {
  md.core.ruler.push('compose_heading_anchors', state => {
    for (const [i, token] of state.tokens.entries()) {
      if (token.type !== 'heading_open') {
        continue;
      }
      token.attrSet('id', token.attrGet('id')?.normalize('NFC') ?? '');
      for (const child of state.tokens[i + 1]?.children ?? []) {
        const href = child.attrGet('href');
        if (child.type === 'link_open' && href?.startsWith('#')) {
          child.attrSet('href', href.normalize('NFC'));
        }
      }
    }
  });
}
