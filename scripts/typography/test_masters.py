"""Variable outline, instruction, layout and worker regression checks."""
import json
import importlib.util
from io import BytesIO
from pathlib import Path
import subprocess
import sys
import unittest

from fontTools.pens.boundsPen import BoundsPen
from fontTools.ttLib import TTFont
from build_family import studio, source_art


class Masters(unittest.TestCase):
    def setUp(self):
        root=Path(__file__).parent
        self.base=json.loads((root/"Matriz.cdfont").read_text())
        self.heavy=json.loads((root/"Matriz-900.cdfont").read_text())

    def export(self,fmt,**opts):
        return studio(dict(project=self.base,format=fmt,**opts))

    def patch(self,raw,masters):
        return self.export("patch",original=raw,index=0,chars="AB",
                           keep_axes=True,patch_masters=masters)

    def height(self,face,**loc):
        gs=face.getGlyphSet(location=loc)
        pen=BoundsPen(gs)
        gs[face.getBestCmap()[65]].draw(pen)
        return pen.bounds[3]

    def test_four_corners(self):
        import copy
        raw=self.export("variable",master=self.heavy,width=100)
        narrow=copy.deepcopy(self.base)
        heavy=copy.deepcopy(self.heavy)
        narrow["glyphs"]["A"]["height"]=620
        heavy["glyphs"]["A"]["height"]=680
        f=TTFont(BytesIO(self.patch(raw,[self.heavy,narrow,heavy])))
        for w,d,h in [(400,100,700),(900,100,712),(400,75,620),(900,75,680),(650,87.5,678)]:
            self.assertAlmostEqual(self.height(f,wght=w,wdth=d),h,delta=1)
        with self.assertRaises(ValueError):
            self.patch(raw,[self.heavy,None,heavy])

    def test_cff2_interpolation(self):
        from fontTools.designspaceLib import DesignSpaceDocument
        from fontTools.varLib import build
        doc=DesignSpaceDocument()
        doc.addAxisDescriptor(name="Weight",tag="wght",minimum=400,default=400,maximum=900)
        for w,p in [(400,self.base),(900,self.heavy)]:
            font=TTFont(BytesIO(studio(dict(project=p,format="otf"))))
            doc.addSourceDescriptor(name=str(w),location={"Weight":w},font=font)
        buf=BytesIO()
        build(doc)[0].save(buf)
        f=TTFont(BytesIO(self.patch(buf.getvalue(),[self.heavy])))
        for w,h in [(400,700),(650,706),(900,712)]:
            self.assertEqual(self.height(f,wght=w),h)
        self.heavy["glyphs"]["A"]=self.heavy["glyphs"]["I"]
        with self.assertRaises(ValueError):
            self.patch(buf.getvalue(),[self.heavy])

    def test_incompatible(self):
        raw=self.export("variable",master=self.heavy)
        self.heavy["glyphs"]["A"]=self.heavy["glyphs"]["I"]
        with self.assertRaisesRegex(ValueError,"Incompatible"):
            self.patch(raw,[self.heavy])

    def test_binary_copy(self):
        raw=self.export("ttf")
        settings=dict(source="expert",tag="OS/2")
        data=bytearray.fromhex(source_art(raw,settings)[4:].decode())
        data[4:6]=(570).to_bytes(2,"big")
        out=source_art(raw,dict(settings,content=data.hex()))
        self.assertEqual(TTFont(BytesIO(out))["OS/2"].usWeightClass,570)
        self.assertNotEqual(TTFont(BytesIO(raw))["OS/2"].usWeightClass,570)
        for bad in ["gg","a",""]:
            with self.assertRaises(ValueError):
                source_art(raw,dict(settings,content=bad))

    def test_programs(self):
        raw=self.export("ttf")
        for tag in ("fpgm","prep","glyph"):
            settings=dict(source="expert",tag=tag,chars="A",assembly=True)
            out=source_art(raw,dict(settings,content="SVTCA[1]"))
            self.assertIn(b"SVTCA[1]",source_art(out,settings))
        with self.assertRaises(Exception):
            source_art(raw,dict(settings,content="UNKNOWN[ ]"))

    def test_layout(self):
        self.base.update(auto_layout=True,kern="",liga="")
        for c in "́بﺑﺒﺐﺏ":
            self.base["glyphs"][c]=self.base["glyphs"]["A"]
        face=TTFont(BytesIO(self.export("ttf")))
        for tag,expected in [("GPOS",{"mark"}),("GSUB",{"isol","fina","medi","init"})]:
            got={r.FeatureTag for r in face[tag].table.FeatureList.FeatureRecord}
            self.assertTrue(expected<=got)

    @unittest.skipUnless(importlib.util.find_spec("uharfbuzz"),"HarfBuzz required")
    def test_shaping(self):
        import uharfbuzz as hb
        self.base.update(auto_layout=True,kern="",liga="")
        for c in "́بﺑﺒﺐﺏ":
            self.base["glyphs"][c]=self.base["glyphs"]["A"]
        raw=self.export("ttf")
        face=TTFont(BytesIO(raw))
        font=hb.Font(hb.Face(raw))
        def shape(text):
            buf=hb.Buffer()
            buf.add_str(text)
            buf.guess_segment_properties()
            hb.shape(font,buf)
            return buf
        buf=shape("ببب")
        self.assertEqual([i.codepoint for i in buf.glyph_infos],
                         [face.getGlyphID(face.getBestCmap()[cp]) for cp in (0xfe90,0xfe92,0xfe91)])
        mark=shape("A\u0301").glyph_positions[-1]
        self.assertEqual(mark.x_advance,0)
        self.assertEqual(mark.y_offset,730)

    @unittest.skipUnless(importlib.util.find_spec("uharfbuzz"), "HarfBuzz required")
    def test_arabic_context(self):
        import uharfbuzz as hb
        self.base.update(auto_layout=True, kern="", liga="")
        glyphs = self.base["glyphs"]
        variants = [("آ", "ﻵ", "ﻶ"), ("أ", "ﻷ", "ﻸ"), ("إ", "ﻹ", "ﻺ"), ("ا", "ﻻ", "ﻼ")]
        for c in "بﺏﺐﺑﺒلﻝﻞﻟﻠآأإاﺂﺄﺈﺎﻵﻶﻷﻸﻹﻺﻻﻼ":
            glyphs[c] = glyphs["A"].copy()
        for c in "َِّ":
            glyphs[c] = dict(glyphs["A"], height=80, baseline=0, left=10, right=20)

        for fmt in ("ttf", "otf", "woff", "woff2"):
            with self.subTest(fmt=fmt):
                face = TTFont(BytesIO(self.export(fmt)))
                face.flavor = None
                sfnt = BytesIO()
                face.save(sfnt)
                font = hb.Font(hb.Face(sfnt.getvalue()))
                cmap = face.getBestCmap()
                chars = {face.getGlyphID(n):chr(cp) for cp,n in cmap.items()}

                def shape(text):
                    buf = hb.Buffer()
                    buf.add_str(text)
                    buf.guess_segment_properties()
                    hb.shape(font, buf)
                    return "".join(chars[i.codepoint] for i in buf.glyph_infos), buf.glyph_positions

                self.assertEqual(shape("ب")[0], "ﺏ")
                self.assertEqual(shape("ببب")[0], "ﺐﺒﺑ")
                for alef, isolated, final in variants:
                    self.assertEqual(shape("ل"+alef)[0], isolated)
                    self.assertEqual(shape("بل"+alef)[0], final+"ﺑ")
                self.assertEqual(shape("لَا")[0], "َﻻ")
                self.assertNotIn("ﻻ",shape("ل\u200cا")[0])
                above = shape("بَ")[1][0]
                below = shape("بِ")[1][0]
                self.assertEqual((above.x_advance, below.x_advance), (0, 0))
                self.assertEqual((above.y_offset, below.y_offset), (730, -110))
                stacked = shape("بَّ")[1]
                self.assertGreater(stacked[0].y_offset, stacked[1].y_offset)
                self.assertEqual(face["hmtx"][cmap[0x64e]][0], 0)

    def test_arabic_layout_opt_in(self):
        self.base.update(auto_layout=False, kern="", liga="")
        glyphs = self.base["glyphs"]
        for c in "لاﻟﻠﺎﻻَ":
            glyphs[c] = glyphs["A"].copy()
        face = TTFont(BytesIO(self.export("ttf")))
        self.assertNotIn("GSUB",face)
        self.assertGreater(face["hmtx"][face.getBestCmap()[0x64e]][0],0)
        self.base["auto_layout"] = True
        del glyphs["ﻻ"]
        face = TTFont(BytesIO(self.export("ttf")))
        self.assertNotIn("rlig", [r.FeatureTag for r in face["GSUB"].table.FeatureList.FeatureRecord])

    def test_arabic_mark_width_limit(self):
        self.base["auto_layout"] = True
        mark = self.base["glyphs"]["A"].copy()
        mark["bounds"] = [0, 0, 1000, 1]
        self.base["glyphs"]["َ"] = mark
        with self.assertRaisesRegex(ValueError, "ViewBox too wide"):
            self.export("ttf")

    def test_custom_anchors(self):
        self.base.update(auto_layout=True, kern="", liga="")
        glyphs = self.base["glyphs"]
        for c in "ﻻَ":
            glyphs[c] = glyphs["A"].copy()
        glyphs["ﻻ"]["anchors"] = {"above":[489, 811], "above2":[152, 705]}
        glyphs["َ"]["anchors"] = {"attach":[-19, 41], "above":[85, 176]}
        for fmt in ("ttf", "otf", "woff", "woff2"):
            with self.subTest(fmt=fmt):
                font = TTFont(BytesIO(self.export(fmt)))
                lookups = font["GPOS"].table.LookupList.Lookup
                def sub(kind):
                    return next(x.SubTable[0] for x in lookups if x.LookupType == kind)
                def point(a):
                    return a.XCoordinate, a.YCoordinate
                lig = sub(5).LigatureArray.LigatureAttach[0]
                self.assertEqual([point(row.LigatureAnchor[0]) for row in lig.ComponentRecord],
                                 [(489, 811), (152, 705)])
                self.assertEqual(point(sub(4).MarkArray.MarkRecord[0].MarkAnchor), (-19,41))
                self.assertEqual(point(sub(6).Mark2Array.Mark2Record[0].Mark2Anchor[0]), (85,176))

    @unittest.skipUnless(importlib.util.find_spec("uharfbuzz"), "HarfBuzz required")
    def test_ligature_component_offsets(self):
        import uharfbuzz as hb
        self.base.update(auto_layout=True, kern="", liga="")
        glyphs = self.base["glyphs"]
        for c in "لﻟﻠاﺎﻻﻼَ":
            glyphs[c] = glyphs["A"].copy()

        def offsets(first, second):
            glyphs["ﻻ"]["anchors"] = {"above":first, "above2":second}
            font = hb.Font(hb.Face(self.export("ttf")))
            values = []
            for text in ("لَا", "لاَ"):
                buf = hb.Buffer()
                buf.add_str(text)
                buf.guess_segment_properties()
                hb.shape(font, buf)
                self.assertEqual(len(buf.glyph_positions), 2)
                mark = buf.glyph_positions[0]
                values.append((mark.x_offset, mark.y_offset))
            return values

        before = offsets([400,700], [200,700])
        after = offsets([450,800], [180,670])
        self.assertEqual([(x-a,y-b) for (x,y),(a,b) in zip(after,before)],
                         [(50,100), (-20,-30)])

    def test_invalid_anchor(self):
        self.base.update(auto_layout=True, kern="", liga="")
        glyphs = self.base["glyphs"]
        glyphs["َ"] = glyphs["A"].copy()
        for xy in ([0,32768], [1.5,0], [False,1], [1], "x", None):
            glyphs["A"]["anchors"] = {"above":xy}
            with self.assertRaisesRegex(ValueError, "anchor"):
                self.export("ttf")

    def test_guard(self):
        guard=Path(__file__).with_name("worker_guard.py").read_text()
        result=subprocess.run([sys.executable,"-I","-c",guard+"\nsys.audit('socket.connect',None,None)"],
                              capture_output=True,timeout=15)
        self.assertNotEqual(result.returncode,0)
        self.assertIn(b"Offline font worker",result.stderr)
