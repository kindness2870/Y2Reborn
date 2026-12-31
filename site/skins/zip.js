// Reading and writing zips with what browsers bring along (DecompressionStream, CompressionStream).
const CRC = Uint32Array.from({ length: 256 }, (_, n) => {
  let c = n;
  for (let k = 0; k < 8; k++) c = c & 1 ? 0xedb88320 ^ (c >>> 1) : c >>> 1;
  return c;
});
export function crc32(bytes) {
  let c = 0xffffffff;
  for (const b of bytes) c = CRC[(c ^ b) & 255] ^ (c >>> 8);
  return (c ^ 0xffffffff) >>> 0;
}

async function through(bytes, stream, limit = Infinity) {
  const reader = new Blob([bytes]).stream().pipeThrough(stream).getReader();
  const chunks = [];
  let size = 0;
  for (;;) {
    const { done, value } = await reader.read();
    if (done) break;
    size += value.length;
    if (size > limit) { await reader.cancel(); throw new Error('too large'); }
    chunks.push(value);
  }
  const out = new Uint8Array(size);
  let at = 0;
  for (const chunk of chunks) { out.set(chunk, at); at += chunk.length; }
  return out;
}

/** The files of a zip as a Map from name to bytes, at most `limit` bytes in all. */
export async function readZip(bytes, limit) {
  const view = new DataView(bytes.buffer, bytes.byteOffset, bytes.byteLength);
  let end = bytes.length - 22;
  while (end >= 0 && view.getUint32(end, true) !== 0x06054b50) end--;
  if (end < 0) throw new Error('no zip');
  const files = new Map();
  let at = view.getUint32(end + 16, true);
  let left = limit;
  for (let i = view.getUint16(end + 10, true); i > 0; i--) {
    if (view.getUint32(at, true) !== 0x02014b50) throw new Error('damaged');
    const flags = view.getUint16(at + 8, true);
    const method = view.getUint16(at + 10, true);
    const packed = view.getUint32(at + 20, true);
    const [nameSize, extraSize, noteSize] = [28, 30, 32].map((o) => view.getUint16(at + o, true));
    const local = view.getUint32(at + 42, true);
    const name = new TextDecoder().decode(bytes.subarray(at + 46, at + 46 + nameSize)).replaceAll('\\', '/');
    at += 46 + nameSize + extraSize + noteSize;
    if (name.endsWith('/')) continue;
    if (flags & 1 || (method !== 0 && method !== 8)) throw new Error('not readable');
    const start = local + 30 + view.getUint16(local + 26, true) + view.getUint16(local + 28, true);
    const data = bytes.subarray(start, start + packed);
    const content = method ? await through(data, new DecompressionStream('deflate-raw'), left) : data.slice();
    left -= content.length;
    if (left < 0) throw new Error('too large');
    files.set(name, content);
  }
  return files;
}

/** A zip with `files` (Map from name to bytes). */
export async function writeZip(files) {
  const parts = [];
  const directory = [];
  let offset = 0;
  for (const [name, content] of files) {
    const path = new TextEncoder().encode(name);
    const packed = await through(content, new CompressionStream('deflate-raw'));
    const common = new DataView(new ArrayBuffer(26));
    [[0, 20], [2, 0x800], [4, 8], [6, 0], [8, 0x5c21]].forEach(([o, v]) => common.setUint16(o, v, true));
    [[10, crc32(content)], [14, packed.length], [18, content.length]].forEach(([o, v]) => common.setUint32(o, v, true));
    common.setUint16(22, path.length, true);
    const head = new Uint8Array(30);
    head.set([0x50, 0x4b, 3, 4]);
    head.set(new Uint8Array(common.buffer), 4);
    const entry = new Uint8Array(46);
    entry.set([0x50, 0x4b, 1, 2, 20, 0]);
    entry.set(new Uint8Array(common.buffer), 6);
    new DataView(entry.buffer).setUint32(42, offset, true);
    parts.push(head, path, packed);
    directory.push(entry, path);
    offset += head.length + path.length + packed.length;
  }
  const size = directory.reduce((sum, part) => sum + part.length, 0);
  const end = new DataView(new ArrayBuffer(22));
  end.setUint32(0, 0x06054b50, true);
  end.setUint16(8, files.size, true);
  end.setUint16(10, files.size, true);
  end.setUint32(12, size, true);
  end.setUint32(16, offset, true);
  return new Blob([...parts, ...directory, end.buffer], { type: 'application/zip' });
}
