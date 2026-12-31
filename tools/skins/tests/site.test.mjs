// node --test tools/skins/tests/: the website's own checks and zips (no packages).
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { mkdtempSync, readFileSync, readdirSync, statSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { checkSkin, contrast, findSkin, formAddress, skinId, validName } from '../../../site/skins/checks.js';
import { choose, parse } from '../../../site/skins/gallery.js';
import { crc32, readZip, writeZip } from '../../../site/skins/zip.js';

const bytes = (text) => new TextEncoder().encode(text);
const root = new URL('../../../', import.meta.url).pathname;
const size = (data) => { // a PNG's header
  if (data[1] !== 0x50) throw new Error('no picture');
  const view = new DataView(data.buffer, data.byteOffset);
  return { width: view.getUint32(16), height: view.getUint32(20) };
};
function folder(path, prefix = '') {
  return readdirSync(path).flatMap((name) => (statSync(join(path, name)).isDirectory()
    ? folder(join(path, name), `${prefix}${name}/`) : [[prefix + name, new Uint8Array(readFileSync(join(path, name)))]]));
}

test('a zip written here is read here and by Python', async () => {
  const files = new Map([['neon/skin.json', bytes('{"name": "Näon"}')], ['neon/images/a b.png', new Uint8Array(70000).fill(7)]]);
  const zip = new Uint8Array(await (await writeZip(files)).arrayBuffer());
  assert.deepEqual(await readZip(zip, 1e6), files);
  await assert.rejects(readZip(zip, 1000), /too large/);
  await assert.rejects(readZip(bytes('no zip at all, just some text'), 1000));
  const path = join(mkdtempSync(join(tmpdir(), 'zip-')), 'a.zip');
  writeFileSync(path, zip);
  const listed = execFileSync('python3', ['-c', 'import sys,zipfile;z=zipfile.ZipFile(sys.argv[1]);print(z.testzip(),z.namelist())', path], { encoding: 'utf8' });
  assert.equal(listed.trim(), "None ['neon/skin.json', 'neon/images/a b.png']");
  assert.equal(crc32(bytes('123456789')), 0xcbf43926);
});

test('the example skin passes, broken ones say why', async () => {
  const ember = new Map(folder(join(root, 'docs/skin-example/Ember'), 'x/Ember/'));
  const found = findSkin(new Map([...ember, ['__MACOSX/x/._skin.json', bytes('')], ['x/readme.md', bytes('')]]));
  assert.deepEqual((await checkSkin(found, size)).problems, []);
  const problems = async (change) => (await checkSkin(new Map([...found, ...change]), size)).problems.join('\n');
  assert.match(await problems([['run.sh', bytes('')]]), /run\.sh/);
  assert.match(await problems([['images/x.png', bytes('junk')]]), /can't be read as a picture/);
  assert.match(await problems([['skin.json', bytes('{"format": 1,}')]]), /skin\.json can't be read/);
  assert.match(await problems([['skin.json', bytes(JSON.stringify({ format: 1, name: 'A', palette: { bg: '#777777', text: '#888888' }, fonts: { a: { file: 'fonts/no.ttf' } } }))]]), /hardly be read[^]*|fonts\/no\.ttf/);
  assert.throws(() => findSkin(new Map([['a.png', bytes('')]])), /no skin\.json/);
});

test('names and ids follow tools/skins/files.py', () => {
  const names = ['skin.json', 'images/a b.png', 'fonts/A.TTF', '../a.png', '/a.png', 'a//b.png', '.a.png', 'a/.b/c.png', 'a/b/c/d.png', 'other.json', 'a.svg', 'ü.png', 'a .png', 'a.png '];
  const ids = ['Neon Night!', '--', 'Ü', 'A'.repeat(60), 'x y  z', 'Mini-Blue 2'];
  const script = 'import sys,json;sys.path.insert(0,sys.argv[1]);import files;n,i=json.loads(sys.argv[2]);print(json.dumps([[files.valid_name(x) for x in n],[files.make_id(x) for x in i]]))';
  const [valid, made] = JSON.parse(execFileSync('python3', ['-c', script, join(root, 'tools/skins'), JSON.stringify([names, ids])], { encoding: 'utf8' }));
  assert.deepEqual(names.map(validName), valid);
  assert.deepEqual(ids.map((i) => (skinId(i).length < 2 ? '' : skinId(i))), made);
});

test('the gallery reads the published catalogue', () => {
  const skins = parse(readFileSync(join(root, 'site/skins/store/catalog.signed'), 'utf8'));
  assert.ok(skins.length > 0);
  for (const skin of skins) assert.ok(skin.pictures.length && statSync(join(root, 'site/skins/store', skin.zip)).size > 0, skin.id);
  assert.deepEqual(choose(skins, { tag: '', search: 'neon', order: 'name' }).map((s) => s.id), ['neon']);
  assert.ok(choose(skins, { tag: 'dark', search: '', order: 'new' }).every((s) => s.tags.includes('dark')));
});

test('the GitHub form is filled in', () => {
  const url = new URL(formAddress({ name: 'A&B', license: 'CC BY 4.0', origin: 'me\nand #1' }));
  assert.equal(url.searchParams.get('title'), 'Skin: A&B');
  assert.equal(url.searchParams.get('origin'), 'me\nand #1');
  assert.equal(Math.round(contrast('#000000', '#ffffff')), 21);
});
