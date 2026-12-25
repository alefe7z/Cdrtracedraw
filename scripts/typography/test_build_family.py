"""Run with python3 -m unittest discover -s scripts/typography."""
import tempfile
import unittest
from pathlib import Path

from fontTools.ttLib import TTFont, woff2
from build_family import build


class FamilyTest(unittest.TestCase):
    def setUp(self):
        temp = tempfile.TemporaryDirectory()
        self.addCleanup(temp.cleanup)
        self.src = Path(temp.name)
        self.dest = self.src / "fonts"
        for code, path in (("0041", "M0 10L4 0H6L10 10H8L5 3L2 10Z"),
                           ("0042", "M0 0H4Q10 0 8 5C11 8 8 10 4 10H0Z")):
            (self.src / f"U+{code}.svg").write_text(
                f'<svg viewBox="0 0 10 10"><path d="{path}"/></svg>', encoding="utf-8")

    def test_roundtrip(self):
        formats = ["ttf", "otf", "woff"] + (["woff2"] if woff2.haveBrotli else [])
        build(self.src, "CD Test", self.dest, formats)
        for ext in formats:
            with TTFont(self.dest / f"CDTest-Regular.{ext}") as face:
                self.assertEqual(set(face.getBestCmap()), {32, 65, 66})
                self.assertEqual(face["head"].unitsPerEm, 1000)
                self.assertIn("CFF " if ext == "otf" else "glyf", face)
                self.assertEqual(face["maxp"].numGlyphs, 4)
        with self.assertRaises(FileExistsError):
            build(self.src, "CD Test", self.dest, ["ttf"])

    def test_no_silent_transform_loss(self):
        (self.src / "U+0043.svg").write_text(
            '<svg viewBox="0 0 1 1"><g transform="translate(1 1)"/></svg>', encoding="utf-8")
        with self.assertRaises(ValueError):
            build(self.src, "Test", self.dest, ["ttf"])
        self.assertFalse(self.dest.exists())

    def test_duplicate(self):
        (self.src / "U+000041.svg").write_bytes((self.src / "U+0041.svg").read_bytes())
        with self.assertRaises(ValueError):
            build(self.src, "Test", self.dest, ["ttf"])


if __name__ == "__main__":
    unittest.main()
