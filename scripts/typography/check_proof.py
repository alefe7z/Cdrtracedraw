"""Independent developer check for the Hub sample. No network or font installation."""
import argparse
import ctypes as c
from ctypes.util import find_library
from pathlib import Path

from fontTools.ttLib import TTFont


def bind(lib, name, result, *args):
    fn = getattr(lib, name)
    fn.argtypes = args
    fn.restype = result
    return fn


def reference(font_file, sample, size):
    ptr = c.c_void_p
    uint = c.c_uint
    num = c.c_int
    ft = c.CDLL(find_library("freetype") or "libfreetype.so.6")
    hb = c.CDLL(find_library("harfbuzz") or "libharfbuzz.so.0")
    library, face = ptr(), ptr()
    if bind(ft, "FT_Init_FreeType", num, c.POINTER(ptr))(c.byref(library)):
        raise RuntimeError("FreeType initialization failed")
    try:
        if bind(ft, "FT_New_Face", num, ptr, c.c_char_p, c.c_long, c.POINTER(ptr))(
            library, bytes(font_file), 0, c.byref(face)
        ):
            raise ValueError("Font unavailable")
        index = bind(ft, "FT_Get_Char_Index", uint, ptr, c.c_ulong)
        with TTFont(font_file, fontNumber=0) as font:
            cmap = font.getBestCmap()
            upm = font["head"].unitsPerEm
            count = font["maxp"].numGlyphs
            for ch in sorted(set(sample)):
                glyph = cmap.get(ord(ch))
                if not glyph or index(face, ord(ch)) != font.getGlyphID(glyph):
                    raise ValueError(f"Missing glyph or cmap disagreement at U+{ord(ch):04X}")
        hf = bind(hb, "hb_ft_face_create_referenced", ptr, ptr)(face)
        native = bind(hb, "hb_font_create", ptr, ptr)(hf)
        buf = bind(hb, "hb_buffer_create", ptr)()
        try:
            bind(hb, "hb_ot_font_set_funcs", None, ptr)(native)
            bind(hb, "hb_font_set_scale", None, ptr, num, num)(native, upm, upm)
            data = sample.encode()
            bind(hb, "hb_buffer_add_utf8", None, ptr, c.c_char_p, num, uint, num)(
                buf, data, len(data), 0, len(data)
            )
            bind(hb, "hb_buffer_guess_segment_properties", None, ptr)(buf)
            bind(hb, "hb_shape", None, ptr, ptr, ptr, uint)(native, buf, None, 0)
            n = uint()
            # hb_glyph_position_t: four signed positions and one 32-bit reserved field.
            positions = bind(hb, "hb_buffer_get_glyph_positions", c.POINTER(c.c_int32 * 5),
                             ptr, c.POINTER(uint))(buf, c.byref(n))
            advance = sum(positions[i][0] for i in range(n.value)) * size * 25.4 / (72 * upm)
            print(f"UPM {upm} | font glyphs {count} | sample glyphs {n.value} | {advance:.3f} mm")
        finally:
            bind(hb, "hb_buffer_destroy", None, ptr)(buf)
            bind(hb, "hb_font_destroy", None, ptr)(native)
            bind(hb, "hb_face_destroy", None, ptr)(hf)
    finally:
        if face:
            bind(ft, "FT_Done_Face", num, ptr)(face)
        bind(ft, "FT_Done_FreeType", num, ptr)(library)


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("--font", type=Path, default=Path(__file__).resolve().parents[2]
                        / "apps/tracedraw/assets/fonts/Selawik-Regular.ttf")
    parser.add_argument("--text", default="Design • Árvore 2026")
    parser.add_argument("--pt", type=float, default=48)
    args = parser.parse_args()
    reference(args.font, args.text, args.pt)
