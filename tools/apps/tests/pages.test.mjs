// node --test tools/apps/tests/*.mjs: the website's pages lead somewhere, and all have the same menu.
import assert from 'node:assert/strict';
import { existsSync, readFileSync, statSync } from 'node:fs';
import { dirname, join, normalize } from 'node:path';
import test from 'node:test';
import { fileURLToPath } from 'node:url';

const root = fileURLToPath(new URL('../../../', import.meta.url));
const site = join(root, 'site');
const pages = ['index.html', 'features/index.html', 'make/index.html', 'skins/index.html', 'skins/submit.html', 'apps/index.html', 'apps/submit.html'];
const read = (page) => readFileSync(join(site, page), 'utf8');
const ids = (html) => new Set([...html.matchAll(/\sid="([^"]+)"/g)].map((m) => m[1]));

// The file and anchor a link on a page means.
function target(page, link) {
  const [path, anchor = ''] = link.split('#');
  let file = path ? normalize(join(dirname(page), path)) : page;
  if (existsSync(join(site, file)) && statSync(join(site, file)).isDirectory()) file = join(file, 'index.html');
  return [file, anchor];
}

test('links, anchors and pictures inside the website exist', () => {
  for (const page of pages) {
    const links = [...read(page).matchAll(/\s(?:href|src)="([^"]*)"/g)].map((m) => m[1]);
    for (const link of links.filter((l) => !/^(https:|data:)/.test(l))) {
      const [file, anchor] = target(page, link);
      assert.ok(existsSync(join(site, file)), `${page}: ${link}`);
      if (anchor) assert.ok(ids(read(file)).has(anchor), `${page}: ${link}`);
    }
  }
});

test('links to this repository\'s guides meet a heading', () => {
  const slug = (heading) => heading.toLowerCase().replace(/[^\p{L}\p{N} _-]/gu, '').replace(/ /g, '-');
  for (const page of pages) {
    for (const [, path, anchor] of read(page).matchAll(/"https:\/\/github\.com\/SchulzCode\/Y2Reborn\/blob\/main\/([^"#]+)#?([^"]*)"/g)) {
      assert.ok(existsSync(join(root, path)), `${page}: ${path}`);
      const headings = [...readFileSync(join(root, path), 'utf8').matchAll(/^#+ (.+)$/gm)].map((m) => slug(m[1]));
      if (anchor) assert.ok(headings.includes(anchor), `${page}: ${path}#${anchor}`);
    }
  }
});

test('every page has the same menu', () => {
  const menu = (page) => [...read(page).match(/<nav aria-label="Site">[^]*?<\/nav>/)[0].matchAll(/href="([^"]+)"[^>]*>([^<]+)</g)]
    .map(([, link, name]) => `${name} ${target(page, link).join('#')}`);
  for (const page of pages) assert.deepEqual(menu(page), menu('index.html'), page);
});
