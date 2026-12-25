"""Single offline font operation. JSON line followed by sfnt/WOFF bytes on stdin."""
import json
import re
import sys
from io import BytesIO

from fontTools.ttLib import TTFont


def convert(data, settings):
    if data[:4] == b"wOF2":
        import brotli
        if tuple(map(int, brotli.__version__.split("."))) < (1, 2, 1):
            raise ValueError("WOFF2 requires Brotli >= 1.2.1")
    if not 0 < len(data) <= 64 * 1024**2:
        raise ValueError("Input size outside 1 byte to 64 MiB")
    if data[:4] in (b"wOFF", b"wOF2") and int.from_bytes(data[16:20], "big") > 64 * 1024**2:
        raise ValueError("Decompressed font exceeds 64 MiB")
    font = TTFont(BytesIO(data), fontNumber=settings.get("index", 0), recalcTimestamp=False)
    if settings.get("freeze") and "fvar" in font:
        from fontTools.varLib.instancer import instantiateVariableFont
        values = settings.get("axes", {})
        axes = {a.axisTag: values.get(a.axisTag, a.defaultValue) for a in font["fvar"].axes}
        instantiateVariableFont(font, axes, inplace=True)
    text = settings.get("subset")
    if text is not None:
        from fontTools import subset
        if not text.strip():
            raise ValueError("Empty subset")
        missing = set(map(ord, text)) - set(font.getBestCmap() or {})
        if missing:
            raise ValueError("Missing Unicode " + ", ".join(f"U+{cp:04X}" for cp in sorted(missing)))
        options = subset.Options()
        options.name_IDs = ["*"]
        options.name_languages = ["*"]
        options.layout_features = ["*"]
        cut = subset.Subsetter(options=options)
        cut.populate(text=text)
        cut.subset(font)
    family = settings.get("family", "").strip()
    if family:
        if not re.fullmatch("[A-Za-z][A-Za-z0-9 ]{0,39}", family):
            raise ValueError("Family: 1-40 ASCII letters, spaces or digits")
        names = font["name"]
        style = names.getDebugName(17) or names.getDebugName(2) or "Regular"
        ps = family.replace(" ", "") + "-" + (re.sub("[^A-Za-z0-9]", "", style)[:20] or "Regular")
        full = family + " " + style
        updates = {1: family, 3: ps + "-" + (names.getDebugName(5) or "1.0"),
                   4: full, 6: ps, 16: family}
        for nid, value in updates.items():
            names.removeNames(nameID=nid)
            names.setName(value, nid, 3, 1, 0x409)
        if "CFF " in font:
            cff = font["CFF "].cff
            cff.fontNames[0] = ps
            cff.topDictIndex[0].FamilyName = family
            cff.topDictIndex[0].FullName = full
    if settings.get("unhint"):
        from fontTools.subset import Options, Subsetter
        opts = Options()
        opts.hinting = False
        opts.name_IDs = ["*"]
        opts.name_languages = ["*"]
        opts.layout_features = ["*"]
        subsetter = Subsetter(options=opts)
        subsetter.populate(glyphs=font.getGlyphOrder())
        subsetter.subset(font)
    flavor = settings.get("format", "sfnt")
    if flavor not in ("sfnt", "woff", "woff2"):
        raise ValueError("Unknown container")
    font.flavor = None if flavor == "sfnt" else flavor
    output = BytesIO()
    font.save(output)
    result = output.getvalue()
    if len(result) > 64 * 1024**2:
        raise ValueError("Output exceeds 64 MiB")
    with TTFont(BytesIO(result), recalcTimestamp=False) as test:
        if not test.getGlyphOrder() or "head" not in test:
            raise ValueError("Invalid output")
    return result


if __name__ == "__main__":
    try:
        args = json.loads(sys.stdin.buffer.readline())
        sys.stdout.buffer.write(convert(sys.stdin.buffer.read(64 * 1024**2 + 1), args))
    except Exception as exc:
        print(str(exc)[:320], file=sys.stderr)
        sys.exit(1)
