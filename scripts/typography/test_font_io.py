"""Offline conversion checks using the bundled Selawik face."""
from io import BytesIO
from pathlib import Path
import unittest

from fontTools.ttLib import TTCollection, TTFont, woff2
from font_io import convert

SOURCE = Path(__file__).resolve().parents[2] / "apps/tracedraw/assets/fonts"


class FontIOTest(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.data = (SOURCE / "Selawik-Regular.ttf").read_bytes()

    def test_collection_index(self):
        collection = TTCollection()
        collection.fonts = [TTFont(SOURCE / f"Selawik-{v}.ttf") for v in ("Regular", "Bold")]
        data = BytesIO()
        collection.save(data)
        collection.close()
        for index in range(2):
            out = convert(data.getvalue(), {"index": index})
            with TTFont(BytesIO(out)) as test:
                self.assertEqual(test["OS/2"].usWeightClass, [400, 700][index])

    def test_web_roundtrip(self):
        for flavor in ["woff"] + (["woff2"] if woff2.haveBrotli else []):
            data = convert(self.data, {"format": flavor, "family": "Test Family",
                                       "subset": "AéB", "unhint": True})
            with TTFont(BytesIO(data)) as web:
                self.assertEqual(web.flavor, flavor)
            with TTFont(BytesIO(convert(data, {}))) as face:
                self.assertEqual(set(face.getBestCmap()), {65, 66, 233})
                self.assertEqual(face["name"].getDebugName(1), "Test Family")
                self.assertIsNone(face.flavor)
                self.assertNotIn("fpgm", face)

    def test_reject_invalid_input(self):
        for settings in ({"subset": ""}, {"subset": "\U0010ffff"}, {"format": "fake"},
                         {"family": "../invalid"}):
            with self.assertRaises(ValueError):
                convert(self.data, settings)
        with self.assertRaises(ValueError):
            convert(b"wOFF" + bytes(12) + b"\xff" * 4, {})


if __name__ == "__main__":
    unittest.main()
