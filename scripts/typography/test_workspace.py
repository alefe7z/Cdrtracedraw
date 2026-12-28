"""Production file checks across independent font readers and isolated workers."""
import copy
from io import BytesIO
import importlib.util
import json
from pathlib import Path
import subprocess
import sys
import unittest

from fontTools.ttLib import TTFont
from build_family import source_art, studio

ROOT=Path(__file__).parent


class Workspace(unittest.TestCase):
    def setUp(self):
        self.base=json.loads((ROOT/"Matriz.cdfont").read_text())
        self.heavy=json.loads((ROOT/"Matriz-900.cdfont").read_text())

    def test_repertoire_unicode_export(self):
        # Reuse a known outline to check cmap encoding independently of host fonts.
        sample = "Ç½ﬁ✿عپあ漢𠀀한क𓀀\ue001"
        for char in sample:
            self.base["glyphs"][char] = copy.deepcopy(self.base["glyphs"]["A"])
        for fmt in ("ttf", "otf", "woff", "woff2"):
            with self.subTest(fmt=fmt):
                data = studio(dict(project=self.base, format=fmt))
                font = TTFont(BytesIO(data))
                reopened = json.loads(source_art(data, dict(source="sfnt", chars=sample))[4:])
                self.assertEqual(set(reopened["glyphs"]), set(sample))
                names = [font.getBestCmap()[ord(c)] for c in sample]
                self.assertEqual(len(set(names)), len(sample))
                self.assertNotIn(".notdef", names)

    def test_custom_features(self):
        self.base["features"]="feature calt { sub u00041 by u00042; } calt;"
        font=TTFont(BytesIO(studio(dict(project=self.base,format="ttf"))))
        self.assertIn("calt",[r.FeatureTag for r in font["GSUB"].table.FeatureList.FeatureRecord])
        for rules in ["include(external.fea);", "include  (bad);","x"*65537]:
            self.base["features"]=rules
            with self.assertRaisesRegex(ValueError,"External"):
                studio(dict(project=self.base,format="ttf"))

    def test_scripts_and_marks(self):
        self.base["auto_layout"]=True
        for c in "कԱ́̀":
            self.base["glyphs"][c]=self.base["glyphs"]["A"]
        face=TTFont(BytesIO(studio(dict(project=self.base,format="ttf"))))
        table=face["GPOS"].table
        self.assertTrue({"mark","mkmk"} <= {r.FeatureTag for r in table.FeatureList.FeatureRecord})
        self.assertTrue({"armn","dev2","deva"} <= {r.ScriptTag for r in table.ScriptList.ScriptRecord})

    @unittest.skipUnless(importlib.util.find_spec("freetype") and importlib.util.find_spec("uharfbuzz"),"reader bindings")
    def test_two_readers(self):
        import freetype as ft
        import uharfbuzz as hb
        vf=studio(dict(project=self.base,master=self.heavy,format="variable",width=100))
        narrow=copy.deepcopy(self.base)
        bold=copy.deepcopy(self.heavy)
        narrow["glyphs"]["A"]["height"]=620
        bold["glyphs"]["A"]["height"]=680
        data=studio(dict(project=self.base,original=vf,format="patch",index=0,chars="A",
                         keep_axes=True,patch_masters=[self.heavy,narrow,bold]))
        face=ft.Face(BytesIO(data))
        h=hb.Font(hb.Face(data))
        for w,d,expected in [(400,100,700),(900,100,712),(400,75,620),(900,75,680),(650,87.5,678)]:
            face.set_var_design_coords([w,d])
            face.load_char("A",ft.FT_LOAD_NO_SCALE|ft.FT_LOAD_NO_HINTING)
            h.set_variations({"wght":w,"wdth":d})
            gid=h.get_nominal_glyph(65)
            self.assertAlmostEqual(face.glyph.metrics.height,expected,delta=1)
            self.assertAlmostEqual(-h.get_glyph_extents(gid).height,expected,delta=1)
            self.assertAlmostEqual(face.glyph.metrics.horiAdvance,h.get_glyph_h_advance(gid),delta=1)

    @unittest.skipUnless(sys.platform.startswith("linux"),"Linux seccomp")
    def test_native_filter(self):
        import ctypes.util
        if not ctypes.util.find_library("seccomp"):
            self.skipTest("libseccomp unavailable")
        code=(ROOT/"worker_guard.py").read_text()+"""
import socket
try:
    socket.socket()
except PermissionError:
    sys.exit(0)
sys.exit(1)
"""
        subprocess.run([sys.executable,"-I","-c",code],check=True,timeout=15)

    @unittest.skipUnless(sys.platform=="win32","Windows resource limits")
    def test_native_job(self):
        code=(ROOT/"worker_guard.py").read_text()+"""
import ctypes as ct
flag=ct.c_int()
assert ct.windll.kernel32.IsProcessInJob(ct.c_void_p(-1),None,ct.byref(flag))
assert flag.value
"""
        subprocess.run([sys.executable,"-I","-c",code],check=True,timeout=15)
