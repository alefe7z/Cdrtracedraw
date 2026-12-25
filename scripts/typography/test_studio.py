from io import BytesIO
import shutil
import unittest
from unittest.mock import patch

from fontTools.ttLib import TTFont, woff2
from build_family import studio
from font_io import convert


class StudioTest(unittest.TestCase):
    def setUp(self):
        glyph = dict(height=650, baseline=-30, left=20, right=40,
                     bounds=[0, 0, 10, 10], path="M0 0H10V10H0Z")
        self.p = dict(family="Studio Test", author="CD", license="Test",
                      kern="AV=-80", liga="fi=ﬁ", glyphs=dict.fromkeys("AVfiﬁ", glyph))

    def test_export(self):
        for fmt in ["ttf", "otf", "woff"] + (["woff2"] if woff2.haveBrotli else []):
            with TTFont(BytesIO(studio(dict(project=self.p, format=fmt)))) as font:
                self.assertEqual(font["hmtx"][font.getBestCmap()[65]], (710, 20))
                self.assertEqual(font["name"].getDebugName(9), "CD")
                self.assertIn("GPOS", font)
                self.assertIn("GSUB", font)

    @unittest.skipUnless(shutil.which("fontforge"), "FontForge required")
    def test_sfd(self):
        data = studio(dict(project=self.p, format="sfd"))
        self.assertIn(b"EndSplineFont", data)
        self.assertIn(b"Encoding: 65 ", data)

    def test_bad_rules(self):
        self.p["kern"] = "AV=include(foo)"
        with self.assertRaises(ValueError):
            studio(dict(project=self.p, format="ttf"))

    @unittest.skipUnless(woff2.haveBrotli, "Brotli required")
    def test_legacy_decoder(self):
        with patch("brotli.__version__", "1.2.0"), self.assertRaisesRegex(ValueError, "Brotli"):
            convert(b"wOF2", {})

    def test_matriz_project(self):
        import json
        from pathlib import Path
        project = json.loads(Path(__file__).with_name("Matriz.cdfont").read_text())
        with TTFont(BytesIO(studio(dict(project=project, format="ttf")))) as font:
            self.assertEqual(len(font.getBestCmap()), 37)
            self.assertTrue(all(ord(c) in font.getBestCmap() for c in "CD DRAW 2026"))
