// node --test tools/apps/tests/*.mjs: the website's apps page.
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import test from 'node:test';
import { may, parse, sourceOf } from '../../../site/apps/apps.js';

test('the published catalogue reads, and each app has a picture, a zip and its permissions', () => {
  const apps = parse(readFileSync(new URL('../../../site/apps/store/catalog.signed', import.meta.url), 'utf8'));
  for (const app of apps) {
    assert.ok(app.pictures.length > 0 && app.zip.endsWith('.zip') && Array.isArray(app.permissions), app.id);
  }
});

test('permissions are said as on the player', () => {
  assert.equal(may([]), 'Access limited to the screen and buttons.');
  assert.equal(may(['sound']), 'Can play sound.');
  assert.equal(may(['files', 'network', 'sound']), 'Can read your files, use the internet and play sound.');
});

test('only a repository becomes a link', () => {
  assert.equal(sourceOf({ repository: 'https://github.com/ann/chess' }), 'https://github.com/ann/chess');
  for (const repository of ['javascript:alert(1)', 'https://evil.example/a/b', '', undefined]) assert.equal(sourceOf({ repository }), '');
});
