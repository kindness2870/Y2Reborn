#!/usr/bin/env python3
"""Rasterize deterministic Reborn Quad previews for host-side visual review.

Mirrors the native renderer: flat quads, coverage-mask quads (glyph pages and
the shape/icon atlas, tinted), artwork and library thumbnails. Thumbnails and
artwork use procedural covers keyed by their id, since previews carry no art.
"""

from __future__ import annotations

import argparse
import json
import random
from pathlib import Path

from PIL import Image, ImageChops, ImageDraw, ImageFilter

WIDTH, HEIGHT = 480, 360
BG = (6, 7, 10, 255)


def cropped(picture: Image.Image, quad: dict) -> Image.Image:
    """A cover quad's crop (a skin's panning cover): src in 4096ths of the edge, zero for the whole."""
    src = quad.get("src") or [0, 0, 0, 0]
    if not any(src):
        return picture
    w, h = picture.size
    x, y, cw, ch = (v / 4096 for v in src)
    return picture.crop((round(x * w), round(y * h), round((x + cw) * w), round((y + ch) * h)))


def rgba(value: int) -> tuple[int, int, int, int]:
    return ((value >> 24) & 255, (value >> 16) & 255, (value >> 8) & 255, value & 255)


def mask_page(path: Path, width: int) -> Image.Image:
    data = path.read_bytes()
    return Image.frombytes("L", (width, len(data) // width), data)


PALETTE = [
    ((20, 24, 60), (214, 96, 58), (255, 196, 96)),
    ((10, 50, 60), (30, 120, 130), (160, 230, 220)),
    ((60, 20, 50), (160, 60, 110), (255, 150, 170)),
    ((30, 30, 34), (90, 100, 110), (230, 235, 240)),
    ((14, 52, 30), (88, 160, 70), (230, 250, 150)),
    ((70, 40, 14), (210, 150, 60), (255, 230, 150)),
    ((30, 16, 70), (110, 80, 200), (200, 190, 255)),
    ((10, 30, 70), (40, 100, 190), (150, 210, 255)),
]


def cover(seed: int, size: int = 160, rounded: float = 0.085) -> Image.Image:
    """A procedural cover; rounded corners are baked into alpha, like the app does."""
    rng = random.Random(seed)
    a, b, c = PALETTE[seed % len(PALETTE)]
    im = Image.new("RGB", (size, size))
    d = ImageDraw.Draw(im)
    for y in range(size):
        t = y / (size - 1)
        d.line([(0, y), (size, y)], fill=tuple(int(a[i] * (1 - t) + b[i] * t) for i in range(3)))
    for _ in range(5):
        x, y, s = rng.randint(0, size), rng.randint(0, size), rng.randint(size // 6, size // 2)
        layer = Image.new("RGBA", (size, size), (0, 0, 0, 0))
        ImageDraw.Draw(layer).ellipse([x - s, y - s, x + s, y + s], fill=c + (rng.randint(50, 100),))
        im.paste(layer, (0, 0), layer)
    im = im.filter(ImageFilter.GaussianBlur(size / 80)).convert("RGBA")
    scale = 4
    mask = Image.new("L", (size * scale, size * scale), 0)
    ImageDraw.Draw(mask).rounded_rectangle([0, 0, size * scale - 1, size * scale - 1], size * scale * rounded, fill=255)
    im.putalpha(mask.resize((size, size), Image.Resampling.LANCZOS))
    return im


def solve(rows: list[list[float]], rhs: list[float]) -> list[float] | None:
    """Gaussian elimination for the 8x8 perspective system."""
    n = len(rhs)
    m = [row[:] + [b] for row, b in zip(rows, rhs)]
    for c in range(n):
        pivot = max(range(c, n), key=lambda r: abs(m[r][c]))
        if abs(m[pivot][c]) < 1e-9:
            return None
        m[c], m[pivot] = m[pivot], m[c]
        for r in range(n):
            if r != c:
                f = m[r][c] / m[c][c]
                m[r] = [a - f * b for a, b in zip(m[r], m[c])]
    return [m[r][n] / m[r][r] for r in range(n)]


class Rasterizer:
    def __init__(self, root: Path):
        self.regular = mask_page(root / "assets/fonts/reborn-regular.a8", 1024)
        self.semibold = mask_page(root / "assets/fonts/reborn-semibold.a8", 1024)
        self.fallback = mask_page(root / "assets/fonts/reborn-fallback.a8", 1024)
        self.masks = mask_page(root / "assets/icons/reborn-masks.a8", 512)
        self.covers: dict[int, Image.Image] = {}
        self.skin: Image.Image | None = None
        # A skin's "cover_shape": "square" (Y2Reborn #100): thumbnails and Cover Flow unrounded.
        self.square_covers = False
        self.glyphs: Image.Image | None = None
        # The film texture, which also holds the skin store's pictures: Neon Night's, as published.
        self.pictures: dict[int, str] = {}
        self.film = self.neon = next(iter(sorted((root / "site/skins/store/neon").glob("*now-playing*.webp"))), None)

    def load_pictures(self, preview_dir: Path) -> None:
        """The small skin pictures reborn-preview knows, by their thumbnail."""
        path = preview_dir / "pictures.json"
        if path.exists():
            self.pictures = {int(key): file for key, file in json.loads(path.read_text()).items()}

    def load_glyphs(self, preview_dir: Path) -> None:
        """The runtime (CJK) glyph page reborn-preview wrote, if any."""
        path = preview_dir / "glyph-page.a8"
        if path.exists():
            self.glyphs = mask_page(path, 1024)

    def load_skin(self, preview_dir: Path) -> None:
        """The skin atlas reborn-preview wrote for `--skin`, if any."""
        meta = preview_dir / "skin-atlas.json"
        if meta.exists():
            size = json.loads(meta.read_text())
            data = (preview_dir / "skin-atlas.rgba").read_bytes()
            self.skin = Image.frombytes("RGBA", (size["width"], size["height"]), data)
            self.square_covers = bool(size.get("square_covers"))

    def skin_region(self, quad: dict, w: int, h: int) -> Image.Image:
        """A skin atlas region stretched to (w, h) and multiplied by the tint."""
        sx, sy, sw, sh = quad["src"]
        region = self.skin.crop((sx, sy, sx + sw, sy + sh))
        if (sw, sh) != (w, h):
            region = region.resize((w, h), Image.Resampling.BILINEAR)
        return ImageChops.multiply(region, Image.new("RGBA", (w, h), rgba(quad["color"])))

    def cover_for(self, key: int, size: int, rounded: bool = True) -> Image.Image:
        if key in self.pictures:
            picture = Image.open(self.pictures[key]).convert("RGBA")
            if picture.width != picture.height:
                # As the player fits a picture into a thumbnail's square.
                side = max(picture.size)
                square = Image.new("RGBA", (side, side), (0x20, 0x24, 0x2E, 255))
                square.paste(picture, ((side - picture.width) // 2, (side - picture.height) // 2))
                picture = square
            return picture.resize((size, size), Image.Resampling.BILINEAR)
        if (key, rounded) not in self.covers:
            self.covers[key, rounded] = cover(key >> 8 if key else 0, rounded=0.085 if rounded else 0.0)
        return self.covers[key, rounded].resize((size, size), Image.Resampling.BILINEAR)

    def art_for(self, tex: str, size: int) -> Image.Image:
        """Now Playing's picture is square under a skin (the skin rounds it), Cover Flow's is not."""
        rounded = self.skin is None or (tex == "CollectionArt" and not self.square_covers)
        return self.cover_for(0, size, rounded=rounded)

    def source(self, quad: dict, size: int) -> Image.Image:
        """The untinted texture region a quad samples, as RGBA."""
        tex = quad.get("tex", "Solid")
        if tex == "Solid":
            return Image.new("RGBA", (size, size), (255, 255, 255, 255))
        if tex in ("Art", "CollectionArt"):
            return self.art_for(tex, 180)
        if isinstance(tex, dict) and "Thumb" in tex:
            return self.cover_for(tex["Thumb"], 128, rounded=not self.square_covers)
        if tex == "Skin":
            sx, sy, sw, sh = quad["src"]
            return self.skin.crop((sx, sy, sx + sw, sy + sh))
        if tex == "Glyphs":
            page = self.glyphs
        else:
            page = (self.regular, self.semibold, self.fallback)[tex["Font"]] if isinstance(tex, dict) else self.masks
        sx, sy, sw, sh = quad["src"]
        layer = Image.new("RGBA", (sw, sh), (255, 255, 255, 255))
        layer.putalpha(page.crop((sx, sy, sx + sw, sy + sh)))
        return layer

    def draw_warp(self, canvas: Image.Image, quad: dict) -> None:
        """A textured quadrilateral with per-corner tints (Cover Flow)."""
        src = self.source(quad, 64)
        sw, sh = src.size
        # Per-corner tints as a bilinear gradient in texture space.
        tl, tr, br, bl = (rgba(c) for c in quad["warp"]["colors"])
        grad = Image.new("RGBA", (sw, sh))
        px = grad.load()
        for j in range(sh):
            fy = j / max(1, sh - 1)
            left = [a + (b - a) * fy for a, b in zip(tl, bl)]
            right = [a + (b - a) * fy for a, b in zip(tr, br)]
            for i in range(sw):
                fx = i / max(1, sw - 1)
                px[i, j] = tuple(round(a + (b - a) * fx) for a, b in zip(left, right))
        tinted = ImageChops.multiply(src, grad)
        # Output pixel -> source pixel projective map from the four corners.
        dst = quad["warp"]["corners"]
        srcpts = [(0, 0), (sw, 0), (sw, sh), (0, sh)]
        rows, rhs = [], []
        for (X, Y), (u, v) in zip(dst, srcpts):
            rows.append([X, Y, 1, 0, 0, 0, -u * X, -u * Y]); rhs.append(u)
            rows.append([0, 0, 0, X, Y, 1, -v * X, -v * Y]); rhs.append(v)
        coeffs = solve(rows, rhs)
        if coeffs is None:
            return
        layer = tinted.transform((WIDTH, HEIGHT), Image.Transform.PERSPECTIVE, coeffs,
                                 Image.Resampling.BILINEAR, fillcolor=(0, 0, 0, 0))
        canvas.alpha_composite(layer)

    def draw(self, canvas: Image.Image, quad: dict) -> None:
        if quad.get("warp"):
            self.draw_warp(canvas, quad)
            return
        x, y = round(quad["x"]), round(quad["y"])
        w, h = max(1, round(quad["w"])), max(1, round(quad["h"]))
        tint = rgba(quad["color"])
        tex = quad.get("tex", "Solid")
        if tex == "Solid":
            layer = Image.new("RGBA", (w, h), tint)
        elif tex in ("Art", "CollectionArt"):
            layer = cropped(self.art_for(tex, w), quad).resize((w, h))
            layer.putalpha(ImageChops.multiply(layer.getchannel("A"), Image.new("L", (w, h), tint[3])))
        elif isinstance(tex, dict) and "Thumb" in tex:
            cover = self.cover_for(tex["Thumb"], w, rounded=not self.square_covers)
            layer = cropped(cover, quad).resize((w, h))
            layer.putalpha(ImageChops.multiply(layer.getchannel("A"), Image.new("L", (w, h), tint[3])))
        elif tex == "Video":
            picture = Image.open(self.film) if self.film else Image.new("RGB", (4, 3), (60, 60, 60))
            layer = picture.convert("RGBA").resize((w, h), Image.Resampling.BILINEAR)
        elif tex == "Skin":
            if quad["src"][2] == 0 or quad["src"][3] == 0:
                return
            layer = self.skin_region(quad, w, h)
        else:
            if isinstance(tex, dict) and "Font" in tex:
                page = (self.regular, self.semibold, self.fallback)[tex["Font"]]
            elif tex == "Glyphs":
                page = self.glyphs
            else:
                page = self.masks
            sx, sy, sw, sh = quad["src"]
            if sw == 0 or sh == 0:
                return
            source = page.crop((sx, sy, sx + sw, sy + sh))
            if (sw, sh) != (w, h):
                source = source.resize((w, h), Image.Resampling.BILINEAR)
            layer = Image.new("RGBA", (w, h), tint)
            layer.putalpha(ImageChops.multiply(source, Image.new("L", (w, h), tint[3])))
        # Clip to the canvas.
        if x < 0 or y < 0 or x + w > WIDTH or y + h > HEIGHT:
            clipped = Image.new("RGBA", (WIDTH, HEIGHT), (0, 0, 0, 0))
            clipped.paste(layer, (x, y))
            canvas.alpha_composite(clipped)
        else:
            canvas.alpha_composite(layer, (x, y))

    def render(self, quads: list[dict], background=BG) -> Image.Image:
        canvas = Image.new("RGBA", (WIDTH, HEIGHT), background if len(background) == 4 else background + (255,))
        for quad in quads:
            self.draw(canvas, quad)
        return canvas.convert("RGB")


def main() -> int:
    parser = argparse.ArgumentParser()
    parser.add_argument("preview_dir", type=Path)
    parser.add_argument("--output", type=Path, default=None)
    parser.add_argument("--scale", type=int, default=1, help="integer upscale of the PNGs for review")
    args = parser.parse_args()
    root = Path(__file__).resolve().parents[2]
    output = args.output or args.preview_dir / "png"
    output.mkdir(parents=True, exist_ok=True)
    raster = Rasterizer(root)
    raster.load_skin(args.preview_dir)
    raster.load_glyphs(args.preview_dir)
    raster.load_pictures(args.preview_dir)
    for spec in sorted(args.preview_dir.glob("*.json")):
        if spec.name == "manifest.json":
            continue
        document = json.loads(spec.read_text())
        if "quads" not in document:
            continue  # data for other tools, e.g. boot-layout.json
        raster.film = document.get("film") or raster.neon
        image = raster.render(document["quads"])
        if args.scale > 1:
            image = image.resize((WIDTH * args.scale, HEIGHT * args.scale), Image.Resampling.NEAREST)
        image.save(output / f"{spec.stem}.png")
    images = sorted(p for p in output.glob("*.png") if p.stem != "contact-sheet")
    cell_w, cell_h = WIDTH * args.scale, HEIGHT * args.scale
    sheet = Image.new("RGB", (cell_w * 3, (cell_h + 26) * ((len(images) + 2) // 3)), (15, 18, 21))
    labels = ImageDraw.Draw(sheet)
    for i, path in enumerate(images):
        x, y = i % 3 * cell_w, i // 3 * (cell_h + 26)
        labels.text((x + 16, y + 7), path.stem, fill=(242, 240, 235))
        sheet.paste(Image.open(path), (x, y + 26))
    sheet.save(output / "contact-sheet.png")
    print(f"wrote {len(images)} {cell_w}x{cell_h} preview PNGs and contact sheet to {output}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
