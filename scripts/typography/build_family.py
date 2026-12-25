"""Build an original single-style alphabet from one outline SVG per code point."""
import argparse
from io import BytesIO
from pathlib import Path
import re
from xml.etree import ElementTree as ET

from fontTools.fontBuilder import FontBuilder
from fontTools.pens.cu2quPen import Cu2QuPen
from fontTools.pens.qu2cuPen import Qu2CuPen
from fontTools.pens.t2CharStringPen import T2CharStringPen
from fontTools.pens.transformPen import TransformPen
from fontTools.pens.ttGlyphPen import TTGlyphPen
from fontTools.svgLib.path import parse_path
from fontTools.ttLib import TTFont


def read_art(path):
    if path.stat().st_size > 2_000_000:
        raise ValueError(f"SVG exceeds 2 MB: {path}")
    raw = path.read_text(encoding="utf-8")
    if "<!" in raw:
        raise ValueError("Use a plain outline SVG without DTD or declarations")
    root = ET.fromstring(raw)
    tags = lambda e: e.tag.rsplit("}", 1)[-1]
    if tags(root) != "svg" or "transform" in root.attrib:
        raise ValueError("Use a plain SVG with viewBox")
    x, y, w, h = map(float, root.attrib["viewBox"].replace(",", " ").split())
    if not (0 < w <= 1e6 and 0 < h <= 1e6):
        raise ValueError("Invalid viewBox")
    paths = []
    for child in root:
        if tags(child) != "path" or len(child) or set(child.attrib) - {"d", "fill"}:
            raise ValueError("Flatten artwork to simple path elements first")
        if child.get("fill") == "none":
            raise ValueError("Convert strokes to closed outlines first")
        paths.append(child.attrib["d"])
    if not paths:
        raise ValueError(f"Missing outline in {path}")
    return x, y, w, h, paths


def compile_face(family, art, cff):
    fb = FontBuilder(1000, isTTF=not cff)
    cmap = {32: "space", **{cp: f"u{cp:05X}" for cp in sorted(art)}}
    order = [".notdef", *cmap.values()]
    fb.setupGlyphOrder(order)
    fb.setupCharacterMap(cmap)
    glyphs, widths = {}, {}
    for cp, name in [(None, ".notdef"), *cmap.items()]:
        if cp is None:
            width, transform = 600, (1, 0, 0, 1, 0, 0)
            paths = ["M50 0V700H550V0ZM100 50H500V650H100Z"]
        elif cp == 32:
            width, transform, paths = 300, (1, 0, 0, 1, 0, 0), []
        else:
            x, y, w, h, paths = art[cp]
            scale = 700 / h
            width = round(w * scale) + 100
            if width > 16000:
                raise ValueError("ViewBox too wide")
            transform = (scale, 0, 0, -scale, 50 - scale*x, scale*(y+h))
        widths[name] = (width, 0 if cp == 32 else 50)
        if cff:
            target = T2CharStringPen(width, None)
            pen = Qu2CuPen(target, max_err=0.5, all_cubic=True)
        else:
            target = TTGlyphPen(None)
            pen = Cu2QuPen(target, max_err=0.5, reverse_direction=True)
        for d in paths:
            parse_path(d, TransformPen(pen, transform))
        glyphs[name] = target.getCharString() if cff else target.glyph()
    ps = family.replace(" ", "") + "-Regular"
    if cff:
        fb.setupCFF(ps, {"FullName": family + " Regular", "FamilyName": family,
                         "Weight": "Regular"}, glyphs, {})
    else:
        fb.setupGlyf(glyphs)
    fb.setupHorizontalMetrics(widths)
    fb.setupHorizontalHeader(ascent=800, descent=-200)
    fb.setupNameTable({"familyName": family, "styleName": "Regular",
                       "fullName": family + " Regular", "psName": ps,
                       "uniqueFontIdentifier": ps + "-1.000", "version": "Version 1.000"})
    fb.setupOS2(sTypoAscender=800, sTypoDescender=-200, usWinAscent=800,
                usWinDescent=200, sCapHeight=700)
    fb.setupPost()
    return fb.font


def build(source, family, out, formats):
    if not re.fullmatch(r"[a-zA-Z][a-zA-Z0-9 ]{0,42}", family):
        raise ValueError("Choose an ASCII family name (letters, spaces, digits)")
    art = {}
    for file in sorted(source.glob("*.svg")):
        if not re.fullmatch(r"U\+[0-9A-Fa-f]{4,6}", file.stem):
            raise ValueError(f"Name each file by Unicode, e.g. U+0041.svg: {file}")
        cp = int(file.stem[2:], 16)
        if cp <= 32 or cp > 0x10FFFF or 0xD800 <= cp <= 0xDFFF or cp in art:
            raise ValueError(f"Duplicate or invalid code point: {file}")
        art[cp] = read_art(file)
    if not art:
        raise ValueError("No SVG files")
    outputs = {}
    for ext in formats:
        path = out / (family.replace(" ", "") + "-Regular." + ext)
        if path.exists():
            raise FileExistsError(path)
        font = compile_face(family, art, ext == "otf")
        font.flavor = ext if ext.startswith("woff") else None
        buf = BytesIO()
        font.save(buf)
        with TTFont(BytesIO(buf.getvalue())) as check:
            if set(check.getBestCmap()) != set(art) | {32}:
                raise ValueError("Unicode round trip failed")
        outputs[path] = buf.getvalue()
    out.mkdir(parents=True, exist_ok=True)
    for path, data in outputs.items():
        with path.open("xb") as dest:
            dest.write(data)
        print(path)


if __name__ == "__main__":
    cli = argparse.ArgumentParser(description=__doc__)
    cli.add_argument("source", type=Path)
    cli.add_argument("family")
    cli.add_argument("out", type=Path)
    cli.add_argument("--formats", nargs="+", choices=["ttf", "otf", "woff", "woff2"],
                     default=["ttf", "otf", "woff"])
    opts = cli.parse_args()
    build(opts.source, opts.family, opts.out, opts.formats)
