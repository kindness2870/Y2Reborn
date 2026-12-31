// Submit a skin: read the folder or zip here, say what is wrong, pack it fresh and hand over to GitHub's form.
// Nothing leaves the computer from this page.
import { LIMITS, checkSkin, findSkin, formAddress, skinId } from './checks.js';
import { readZip, writeZip } from './zip.js';

const $ = (id) => document.getElementById(id);
const FIELDS = ['name', 'author', 'description'];
let current = null;

function say(kind, title, lines = []) {
  const list = document.createElement('ul');
  list.append(...lines.map((line) => Object.assign(document.createElement('li'), { textContent: line })));
  const box = $('result');
  box.className = `result ${kind}`;
  box.replaceChildren(Object.assign(document.createElement('strong'), { textContent: title }), ...(lines.length ? [list] : []));
  box.hidden = false;
}

async function pictureSize(data) {
  const picture = await createImageBitmap(new Blob([data]));
  const { width, height } = picture;
  picture.close();
  return { width, height };
}

async function take(load) {
  $('form').hidden = $('finish').hidden = true;
  current = null;
  say('', 'Checking your skin…');
  try {
    const files = findSkin(await load());
    const { skin, problems } = await checkSkin(files, pictureSize);
    if (problems.length) {
      say('bad', 'Almost there. Please fix this and drop it again:', problems);
      return;
    }
    current = { files, skin };
    FIELDS.forEach((field) => { $(field).value = String(skin[field] ?? '').trim(); });
    say('good', `${skin.name} looks good.`);
    $('form').hidden = false;
  } catch (error) {
    say('bad', "This can't be used yet:", [error.message === 'too large' ? 'The skin is too large (at most 24 MB).'
      : /^There is/.test(error.message) ? error.message : 'It can\'t be read. Choose the skin\'s folder or a normal zip of it.']);
  }
}

async function fromFiles(list, pathOf) {
  const files = new Map();
  let size = 0;
  for (const file of list) {
    size += file.size;
    if (size > LIMITS.unpacked) throw new Error('too large');
    files.set(pathOf(file), new Uint8Array(await file.arrayBuffer()));
  }
  return files;
}
const fromZip = async (file) => {
  if (file.size > LIMITS.unpacked) throw new Error('too large');
  return readZip(new Uint8Array(await file.arrayBuffer()), LIMITS.unpacked);
};

/** Every file below a dropped folder. */
async function walk(entry, prefix = '') {
  if (entry.isFile) {
    const file = await new Promise((done, fail) => { entry.file(done, fail); });
    return [[prefix + entry.name, file]];
  }
  const reader = entry.createReader();
  const found = [];
  for (;;) {
    const some = await new Promise((done, fail) => { reader.readEntries(done, fail); });
    if (!some.length) return found;
    for (const child of some) found.push(...await walk(child, `${prefix}${entry.name}/`));
    if (found.length > 4 * LIMITS.files) throw new Error('There is more in there than one skin. Choose the skin\'s own folder.');
  }
}

const drop = $('drop');
for (const name of ['dragenter', 'dragover']) {
  document.addEventListener(name, (e) => { e.preventDefault(); drop.classList.add('over'); });
}
document.addEventListener('dragleave', (e) => { if (!e.relatedTarget) drop.classList.remove('over'); });
document.addEventListener('drop', (e) => {
  e.preventDefault();
  drop.classList.remove('over');
  // The entries are only readable during the event itself.
  const entries = [...e.dataTransfer.items].map((item) => item.webkitGetAsEntry?.()).filter(Boolean);
  const [file] = e.dataTransfer.files;
  if (!entries.length && !file) return;
  take(async () => {
    if (entries.length <= 1 && /\.zip$/i.test(file?.name ?? '')) return fromZip(file);
    const found = new Map((await Promise.all(entries.map((entry) => walk(entry)))).flat());
    const names = new Map([...found].map(([name, f]) => [f, name]));
    return fromFiles(found.values(), (f) => names.get(f));
  });
});
$('folder').addEventListener('change', (e) => {
  const list = [...e.target.files];
  if (list.length) take(() => fromFiles(list, (f) => f.webkitRelativePath || f.name));
  e.target.value = '';
});
$('zip').addEventListener('change', (e) => {
  const [file] = e.target.files;
  if (file) take(() => fromZip(file));
  e.target.value = '';
});

$('form').addEventListener('submit', async (e) => {
  e.preventDefault();
  const id = skinId($('name').value);
  if (id.length < 2) {
    say('bad', 'The name needs at least two letters or digits from A to Z.');
    return;
  }
  const skin = { ...current.skin };
  FIELDS.forEach((field) => { skin[field] = $(field).value.trim(); });
  const changed = FIELDS.some((field) => skin[field] !== current.skin[field]);
  const files = new Map([...current.files].map(([name, data]) => [`${id}/${name}`, data]));
  // Unchanged, the maker's own text stays as it is.
  if (changed) files.set(`${id}/skin.json`, new TextEncoder().encode(`${JSON.stringify(skin, null, 2)}\n`));
  const zip = await writeZip(files);
  if (zip.size > LIMITS.zip) {
    say('bad', 'The packed skin is larger than 8 MB.', ['Smaller fonts help most: keep only the letters you need.']);
    return;
  }
  const save = () => {
    const link = Object.assign(document.createElement('a'), { href: URL.createObjectURL(zip), download: `${id}.zip` });
    link.click();
    setTimeout(() => URL.revokeObjectURL(link.href), 60000);
  };
  $('save').onclick = save;
  $('github').href = formAddress({ name: skin.name, license: $('license').value, origin: $('origin').value.trim() });
  $('finish').hidden = false;
  $('finish').scrollIntoView({ behavior: 'smooth' });
});
