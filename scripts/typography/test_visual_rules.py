"""GSUB and GPOS checks for the Studio's structured rules."""
import copy
import importlib.util
import json
from io import BytesIO
from pathlib import Path
import unittest

from fontTools.ttLib import TTFont
from build_family import studio


def rule(tag, src, dest, left="", right="", rtl=False):
    return dict(tag=tag, left=left, src=src, right=right, dest=dest, rtl=rtl)


class VisualRules(unittest.TestCase):
    def setUp(self):
        self.project = json.loads(Path(__file__).with_name("Matriz.cdfont").read_text())
        self.project.update(kern="", liga="", auto_layout=True, substitutions=[
            rule("liga", "AAA", "\ue001"),
            rule("ss20", "A", "C"),
            rule("calt", "A", "D", "B", "B")
        ])
        glyphs = self.project["glyphs"]
        for c in "\ue001\u0301":
            glyphs[c] = copy.deepcopy(glyphs["A"])
        glyphs["\ue001"]["anchors"] = {"above3": [529,799]}

    def export(self, fmt="ttf"):
        return TTFont(BytesIO(studio(dict(project=self.project, format=fmt))))

    @unittest.skipUnless(importlib.util.find_spec("uharfbuzz"), "HarfBuzz required")
    def test_visual_rules(self):
        import uharfbuzz as hb
        for fmt in ("ttf","otf","woff","woff2"):
            with self.subTest(fmt=fmt):
                face = self.export(fmt)
                face.flavor = None
                buf = BytesIO()
                face.save(buf)
                font = hb.Font(hb.Face(buf.getvalue()))
                cmap = {face.getGlyphID(name):chr(cp) for cp,name in face.getBestCmap().items()}

                def shape(text, **flags):
                    run = hb.Buffer()
                    run.add_str(text)
                    run.guess_segment_properties()
                    hb.shape(font,run,flags)
                    return "".join(cmap[i.codepoint] for i in run.glyph_infos)

                self.assertEqual(shape("AAA"), "\ue001")
                self.assertEqual(shape("AAA",liga=False), "AAA")
                self.assertEqual(shape("A",ss20=True), "C")
                self.assertEqual(shape("A"), "A")
                self.assertEqual(shape("BAB"), "BDB")
                self.assertEqual(shape("BA"), "BA")
                self.assertEqual(shape("AB"), "AB")
                self.assertEqual(shape("BAB",calt=False), "BAB")
                lookup = next(x for x in face["GPOS"].table.LookupList.Lookup if x.LookupType == 5)
                components = lookup.SubTable[0].LigatureArray.LigatureAttach[0].ComponentRecord
                self.assertEqual(len(components), 3)
                point = components[2].LigatureAnchor[0]
                self.assertEqual((point.XCoordinate, point.YCoordinate), (529,799))

    def test_twelve_components(self):
        self.project["substitutions"] = [rule("liga","ABCDEFGHIJKL","\ue001",rtl=True)]
        f = self.export()
        lookup = next(x for x in f["GPOS"].table.LookupList.Lookup if x.LookupType == 5)
        rows = lookup.SubTable[0].LigatureArray.LigatureAttach[0].ComponentRecord
        self.assertEqual(len(rows),12)
        self.assertGreater(rows[0].LigatureAnchor[0].XCoordinate,rows[-1].LigatureAnchor[0].XCoordinate)

    def test_invalid_rules(self):
        for r in [rule("ss21","A","D"),rule("ss01","A","A"),rule("liga","A"*13,"D"),
                  rule("calt","A","C"),rule("ss02","A","\ue002"),rule("salt;","B","D"),
                  rule("liga","AAA","B"),rule("liga","AA","\ue001")]:
            with self.subTest(rule=r):
                self.project["substitutions"].append(r)
                with self.assertRaises(ValueError):
                    self.export()
                self.project["substitutions"].pop()

    @unittest.skipUnless(importlib.util.find_spec("uharfbuzz"), "HarfBuzz required")
    def test_sample_project(self):
        import uharfbuzz as hb
        self.project = json.loads(Path(__file__).with_name("Matriz-Rules.cdfont").read_text())
        raw = studio(dict(project=self.project,format="ttf"))
        face = TTFont(BytesIO(raw))
        cmap = {face.getGlyphID(name):chr(cp) for cp,name in face.getBestCmap().items()}
        for style, expected in [(0, "2×4 → 0 3x4"), (1, "2×4 → \ue001 3x4")]:
            run = hb.Buffer()
            run.add_str("2x4 -> 0 3x4")
            run.guess_segment_properties()
            hb.shape(hb.Font(hb.Face(raw)),run,{"ss01":style})
            self.assertEqual("".join(cmap[i.codepoint] for i in run.glyph_infos),expected)
