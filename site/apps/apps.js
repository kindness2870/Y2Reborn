// The apps: the same signed catalogue the player reads (its first line is the signature, which only the player
// checks). Names and words in it were written by app makers, so they only ever become text, never HTML.
const STORE = 'store/';
const MEANING = {
  sound: 'play sound', network: 'use the internet', files: 'read your files', vibration: 'vibrate',
  music: 'add music in its own folder',
};

function make(tag, options = {}, ...children) {
  const node = document.createElement(tag);
  for (const [key, value] of Object.entries(options)) {
    if (key.startsWith('on')) node.addEventListener(key.slice(2), value);
    else if (key in node) node[key] = value;
    else node.setAttribute(key, value);
  }
  node.append(...children);
  return node;
}

export function parse(text) {
  const body = JSON.parse(text.slice(text.indexOf('\n') + 1));
  if (body.schema !== 1) throw new Error('unknown catalogue');
  return body.apps.sort((a, b) => a.name.localeCompare(b.name, 'en'));
}

export function may(permissions) {
  const words = permissions.map((p) => MEANING[p] || p);
  if (!words.length) return 'Access limited to the screen and buttons.';
  const last = words.pop();
  return `Can ${words.length ? `${words.join(', ')} and ` : ''}${last}.`;
}

// Only where the forms let sources be: a catalogue can't make another kind of link.
export function sourceOf(app) {
  const known = /^https:\/\/(github\.com|gitlab\.com|codeberg\.org)\/[\w.-]+\/[\w.-]+$/;
  return known.test(app.repository) ? app.repository : '';
}

function detail(app) {
  const box = document.getElementById('detail');
  const pictures = app.pictures.map((path) => make('img', {
    className: 'large', src: STORE + path, alt: `${app.name} screenshot`, width: 480, height: 360,
  }));
  const facts = [['Made by', app.author], ['Version', app.version], ['Updated', app.updated], ['Licence', app.license],
    ['Size', `${Math.ceil(app.size / 1000)} KB`]].filter(([, value]) => value);
  const source = sourceOf(app);
  box.replaceChildren(
    make('button', { className: 'close', type: 'button', 'aria-label': 'Close', onclick: () => box.close() }, '×'),
    make('div', { className: 'detail-body' },
      make('div', {}, ...pictures),
      make('div', {},
        make('h2', { id: 'detail-name' }, app.name),
        make('p', {}, app.description),
        make('p', {}, make('strong', {}, may(app.permissions))),
        make('dl', {}, ...facts.flatMap(([name, value]) => [make('dt', {}, name), make('dd', {}, value)])),
        make('p', { className: 'note' }, `Hold Back on Home, then choose Get Apps → ${app.name}.`),
        make('a', { className: 'button', href: STORE + app.zip, download: `${app.id}.zip` }, 'Download ZIP'),
        make('p', { className: 'note' }, 'Extract the ZIP to Internal Storage or your SD card. Check for Apps/', app.id, '/manifest.json, then select the app in the drawer and choose Install.'),
        ...(source ? [make('p', {}, make('a', { href: source, rel: 'noopener' }, 'View source code'))] : []))));
  if (!box.open) box.showModal();
}

function card(app, index) {
  return make('li', {}, make('button', { className: 'skin', type: 'button', onclick: () => detail(app) },
    make('img', { src: STORE + app.pictures[0], alt: `${app.name} screenshot`, loading: index < 6 ? 'eager' : 'lazy', width: 480, height: 360 }),
    make('strong', {}, app.name), make('span', {}, may(app.permissions))));
}

async function start() {
  const count = document.getElementById('count');
  try {
    const answer = await fetch(`${STORE}catalog.signed`, { cache: 'no-cache' });
    if (!answer.ok) throw new Error(String(answer.status));
    const apps = parse(await answer.text());
    count.textContent = apps.length === 1 ? '1 app' : `${apps.length} apps`;
    count.hidden = !apps.length;
    document.getElementById('empty').hidden = apps.length > 0;
    document.getElementById('gallery').replaceChildren(...apps.map(card));
  } catch {
    count.textContent = 'The apps could not be loaded. Please try again later.';
  }
}

if (typeof document !== 'undefined') start();
