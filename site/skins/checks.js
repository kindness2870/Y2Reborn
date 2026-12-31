// The checks a skin's maker sees at once, in the browser. A help, not a guard: tools/skins checks everything
// again, with Reborn's own skin engine. The rules follow tools/skins/files.py.
export const LIMITS = { zip: 8 * 1024 * 1024, unpacked: 24 * 1024 * 1024, files: 100, manifest: 256 * 1024 };
const KIND = /\.(png|jpe?g|webp|ttf|otf|txt)$/i;
const PICTURE = /\.(png|jpe?g|webp)$/i;
const PART = /^(?![. ])[A-Za-z0-9 ._-]+(?<![. ])$/;
const LITTER = /(^|\/)(__MACOSX(\/|$)|\.DS_Store$|\._|Thumbs\.db$|desktop\.ini$)/i;

export function validName(name) {
  if (name === 'skin.json') return true;
  const parts = name.split('/');
  return name.length <= 120 && parts.length <= 3 && parts.every((p) => PART.test(p)) && KIND.test(name);
}

export function skinId(name) {
  return name.toLowerCase().replace(/[^a-z0-9]+/g, '-').replace(/^-+|-+$/g, '').slice(0, 40).replace(/-+$/, '');
}

/** The folder that holds skin.json, as a Map of names inside it; throws words for the maker. */
export function findSkin(files) {
  const all = [...files].filter(([name]) => !LITTER.test(name));
  const roots = all.filter(([name]) => name.split('/').pop() === 'skin.json').map(([name]) => name.slice(0, -9));
  if (!roots.length) throw new Error('There is no skin.json in there. Choose the folder that holds it.');
  if (roots.length > 1) throw new Error('There is more than one skin in there. Please submit each skin by itself.');
  return new Map(all.filter(([name]) => name.startsWith(roots[0])).map(([name, data]) => [name.slice(roots[0].length), data])
    .filter(([name]) => name !== 'listing.json' && name !== 'store.json'));
}

function light(hex) {
  const part = (at) => {
    const v = parseInt(hex.slice(at, at + 2), 16) / 255;
    return v <= 0.04045 ? v / 12.92 : ((v + 0.055) / 1.055) ** 2.4;
  };
  return 0.2126 * part(1) + 0.7152 * part(3) + 0.0722 * part(5);
}
export function contrast(a, b) {
  const [x, y] = [light(a), light(b)].sort((p, q) => q - p);
  return (x + 0.05) / (y + 0.05);
}

/** `size(bytes, name)` gives a picture's {width, height} or throws. Returns {skin, problems}. */
export async function checkSkin(files, size) {
  const problems = [];
  const wrong = [...files.keys()].filter((name) => !validName(name));
  if (wrong.length) {
    problems.push(`These files can't be part of a skin: ${wrong.slice(0, 8).join(', ')}. Allowed are skin.json, PNG, JPEG and WebP `
      + 'pictures, TTF and OTF fonts and TXT files, named with plain letters.');
  }
  if (files.size > LIMITS.files) problems.push(`The skin has ${files.size} files; at most ${LIMITS.files} are allowed.`);
  if ([...files.values()].reduce((sum, data) => sum + data.length, 0) > LIMITS.unpacked) problems.push('The skin is too large (at most 24 MB).');
  let skin = {};
  try {
    skin = JSON.parse(new TextDecoder().decode(files.get('skin.json')));
    if (!skin || typeof skin !== 'object' || Array.isArray(skin)) throw new Error('it must start with {');
  } catch (error) {
    problems.push(`skin.json can't be read: ${error.message}`);
    return { skin: {}, problems };
  }
  if (skin.format !== 1) problems.push('skin.json needs "format": 1.');
  if (typeof skin.name !== 'string' || !skin.name.trim()) problems.push('skin.json needs a "name".');
  const named = [...Object.values(skin.images ?? {}), ...Object.values(skin.fonts ?? {})]
    .map((v) => (typeof v === 'string' ? v : v?.file)).filter((v) => typeof v === 'string');
  for (const name of new Set(named)) if (!files.has(name)) problems.push(`skin.json uses ${name}, but that file is missing.`);
  const { bg, text } = skin.palette ?? {};
  if ([bg, text].every((c) => /^#[0-9a-f]{6}/i.test(c ?? '')) && contrast(bg, text) < 3) {
    problems.push(`The text can hardly be read on the background (contrast ${contrast(bg, text).toFixed(1)}:1, at least 3:1 is needed).`);
  }
  for (const [name, data] of files) {
    if (!PICTURE.test(name) || !validName(name)) continue;
    try {
      const { width, height } = await size(data, name);
      if (width > 480 || height > 360) problems.push(`${name} is ${width} × ${height}; at most 480 × 360 is allowed.`);
    } catch {
      problems.push(`${name} can't be read as a picture.`);
    }
  }
  return { skin, problems };
}

/** GitHub's form, filled in. */
export function formAddress({ name, license, origin }) {
  const query = new URLSearchParams({ template: '10-skin.yml', title: `Skin: ${name}`, license, origin });
  return `https://github.com/SchulzCode/Y2Reborn/issues/new?${query}`;
}
