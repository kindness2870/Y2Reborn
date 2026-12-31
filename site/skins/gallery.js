// The gallery: the same signed catalogue the player reads (its first line is the signature, which only the
// player checks). Everything in it was written by skin makers, so it only ever becomes text, never HTML.
const STORE = 'store/';
const $ = (id) => document.getElementById(id);
const state = { skins: [], tag: '', search: '', order: 'name' };

export function make(tag, options = {}, ...children) {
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
  return body.skins;
}

export function choose(skins, { tag, search, order }) {
  const words = search.toLowerCase().split(/\s+/).filter(Boolean);
  const found = skins.filter((skin) => (!tag || skin.tags.includes(tag))
    && words.every((w) => `${skin.name} ${skin.author} ${skin.description} ${skin.tags.join(' ')}`.toLowerCase().includes(w)));
  const byName = (a, b) => a.name.localeCompare(b.name, 'en');
  return found.sort(order === 'new' ? (a, b) => b.updated.localeCompare(a.updated) || byName(a, b) : byName);
}

const size = (bytes) => (bytes < 1e6 ? `${Math.round(bytes / 1000)} KB` : `${(bytes / 1e6).toFixed(1)} MB`);

function detail(skin) {
  const large = make('img', { className: 'large', width: 480, height: 360 });
  const thumbs = make('div', { className: 'thumbs' });
  const show = (index) => {
    const picture = skin.pictures[index];
    large.src = STORE + picture.path;
    large.alt = `${picture.label} in ${skin.name}`;
    [...thumbs.children].forEach((b, i) => b.setAttribute('aria-pressed', String(i === index)));
  };
  skin.pictures.forEach((picture, index) => thumbs.append(make('button', {
    type: 'button', 'aria-label': picture.label, title: picture.label, onclick: () => show(index),
  }, make('img', { src: STORE + picture.path, alt: '', width: 480, height: 360 }))));
  show(0);
  const facts = [['Made by', skin.author], ['Version', skin.version], ['Updated', skin.updated], ['Licence', skin.license],
    ['Needs', skin.needs], ['Size', size(skin.size)]].filter(([, value]) => value);
  const box = $('detail');
  box.replaceChildren(
    make('button', { className: 'close', type: 'button', 'aria-label': 'Close', onclick: () => box.close() }, '×'),
    make('div', { className: 'detail-body' },
      make('div', {}, large, thumbs),
      make('div', {},
        make('h2', { id: 'detail-name' }, skin.name),
        make('p', {}, skin.description),
        make('dl', {}, ...facts.flatMap(([name, value]) => [make('dt', {}, name), make('dd', {}, value)])),
        make('p', { className: 'note' }, `Settings → Skins → Get Skins → ${skin.name}`),
        make('a', { className: 'button', href: STORE + skin.zip, download: `${skin.id}.zip` }, 'Download ZIP'),
        make('p', { className: 'note' }, 'Extract the ZIP and copy the folder into Skins on your Y2.'))));
  if (!box.open) box.showModal();
}

function card(skin, index) {
  const [first] = skin.pictures;
  return make('li', {}, make('button', { className: 'skin', type: 'button', onclick: () => { location.hash = skin.id; } },
    make('img', { src: STORE + first.path, alt: `${first.label} in ${skin.name}`, loading: index < 6 ? 'eager' : 'lazy', width: 480, height: 360 }),
    make('strong', {}, skin.name), make('span', {}, `by ${skin.author || 'unknown'}`)));
}

function draw() {
  const shown = choose(state.skins, state);
  $('gallery').replaceChildren(...shown.map((skin, index) => card(skin, index)));
  $('count').textContent = shown.length ? `${shown.length} ${shown.length === 1 ? 'skin' : 'skins'}` : 'No matching skins. Try another name or filter.';
}

function filters() {
  const tags = [...new Set(state.skins.flatMap((skin) => skin.tags))].sort();
  const button = (tag, label) => make('button', {
    className: 'filter', type: 'button', 'aria-pressed': String(state.tag === tag),
    onclick: () => { state.tag = tag; filters(); draw(); },
  }, label);
  $('filters').replaceChildren(button('', 'All'), ...tags.map((tag) => button(tag, tag[0].toUpperCase() + tag.slice(1))));
}

function open() {
  const skin = state.skins.find((s) => s.id === location.hash.slice(1));
  if (skin) detail(skin);
  else if ($('detail').open) $('detail').close();
}

async function start() {
  $('search').addEventListener('input', (e) => { state.search = e.target.value; draw(); });
  $('order').addEventListener('change', (e) => { state.order = e.target.value; draw(); });
  $('detail').addEventListener('close', () => history.replaceState(null, '', location.pathname));
  $('detail').addEventListener('click', (e) => { if (e.target === $('detail')) $('detail').close(); });
  window.addEventListener('hashchange', open);
  try {
    const answer = await fetch(`${STORE}catalog.signed`, { cache: 'no-cache' });
    if (!answer.ok) throw new Error(String(answer.status));
    state.skins = parse(await answer.text());
  } catch {
    $('count').textContent = "The skins couldn't be loaded. Please try again later.";
    return;
  }
  filters();
  draw();
  open();
}

if (typeof document !== 'undefined') start();
