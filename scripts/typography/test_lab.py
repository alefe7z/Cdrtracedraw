import json
import unittest
from importlib.util import find_spec
from io import BytesIO
from pathlib import Path

from fontTools.ttLib import TTFont
from install_font import install_user
from build_family import studio,source_art,update_project


class Lab(unittest.TestCase):
    def setUp(self):
        self.p=json.loads(Path(__file__).with_name("Matriz.cdfont").read_text())
        self.p.update(description="Studio test",layers="A=A:0000ff,B:22ff00")

    def export(self,fmt,**options):
        return studio(dict(project=self.p,format=fmt,**options))

    def test_axes(self):
        master=json.loads(Path(__file__).with_name("Matriz-900.cdfont").read_text())
        vf=TTFont(BytesIO(self.export("variable",master=master,width=85)))
        self.assertEqual({a.axisTag for a in vf["fvar"].axes},{"wdth","wght"})
        for w in (75,85,100):
            instance=TTFont(BytesIO(self.export("instance",master=master,width=w,weight=650)))
            a=instance["glyf"][instance.getBestCmap()[65]]
            self.assertAlmostEqual(a.xMax,552*w/100,delta=2)
            self.assertEqual(a.yMax,706)

    def test_color(self):
        font=TTFont(BytesIO(self.export("layers")))
        self.assertEqual(len(font["COLR"].ColorLayers[font.getBestCmap()[65]]),2)
        font=TTFont(BytesIO(self.export("svg")))
        doc=font["SVG "].docList[0]
        self.assertEqual(doc.data.count("<path "),2)
        self.assertIn('id="glyph%d"'%doc.startGlyphID,doc.data)
        self.assertEqual(font["name"].getDebugName(10),"Studio test")

    def test_cff(self):
        raw=self.export("otf")
        self.p["glyphs"]["A"]["height"]=500
        data=self.export("patch",original=raw,index=0,chars="A")
        font=TTFont(BytesIO(data))
        self.assertIn("CFF ",font)
        from fontTools.pens.boundsPen import BoundsPen
        gs=font.getGlyphSet()
        pen=BoundsPen(gs)
        gs[font.getBestCmap()[65]].draw(pen)
        self.assertAlmostEqual(pen.bounds[-1],500,delta=1)

    def test_all_pairs_and_marks(self):
        update_project(self.p,"pairs","ABCD")
        self.assertIn("DC=",self.p["kern"])
        self.p["glyphs"]["\u0301"]=dict(self.p["glyphs"]["I"],height=120)
        update_project(self.p,"marks","Á")
        self.assertEqual(self.p["glyphs"]["Á"]["height"],850)

    @unittest.skipUnless(find_spec("vtracer"),"Optional tracing")
    def test_photo(self):
        from PIL import Image,ImageDraw
        image=Image.new("RGB",(250,200),"white")
        ImageDraw.Draw(image).ellipse((20,10,180,190),fill="black")
        buf=BytesIO()
        image.save(buf,"JPEG")
        p=json.loads(source_art(buf.getvalue(),dict(source="photo",chars="O"))[4:])
        self.assertIn("C",p["glyphs"]["O"]["path"])
        studio(dict(project=p,format="ttf"))

    @unittest.skipUnless(find_spec("fontbakery"),"Optional QA")
    def test_audit(self):
        self.assertGreater(json.loads(self.export("audit"))["result"]["PASS"],0)

    def test_windows_registration_simulated(self):
        import os
        import sys
        import tempfile
        from unittest.mock import MagicMock,patch
        registry=MagicMock()
        registry.QueryValueEx.side_effect=FileNotFoundError()
        with tempfile.TemporaryDirectory() as folder, patch.dict(os.environ,LOCALAPPDATA=folder), patch.object(sys,"platform","win32"), patch.dict(sys.modules,winreg=registry):
            file=Path(install_user(self.export("ttf"))[4:].decode())
            self.assertTrue(file.is_file())
            self.assertEqual(registry.SetValueEx.call_args.args[-1],str(file))
            self.p["family"]="Existing"
            registry.QueryValueEx.side_effect=None
            registry.QueryValueEx.return_value=("previous.ttf",registry.REG_SZ)
            with self.assertRaises(FileExistsError):
                install_user(self.export("ttf"))
            self.assertEqual(registry.SetValueEx.call_count,1)
            self.assertEqual(list(file.parent.glob("*.ttf")),[file])
            registry.QueryValueEx.side_effect=FileNotFoundError()
            self.p["family"]="Rollback"
            registry.SetValueEx.side_effect=OSError("registry")
            with self.assertRaises(OSError):
                install_user(self.export("ttf"))
            self.assertEqual(list(file.parent.glob("*.ttf")),[file])

    def test_runtime_rejects_changed_wheel(self):
        import tempfile
        import runtime
        with tempfile.TemporaryDirectory() as folder:
            directory=Path(folder)
            (directory/"checksums.json").write_text('{"package.whl":"invalid"}')
            (directory/"package.whl").write_bytes(b"changed")
            with self.assertRaisesRegex(ValueError,"checksum"):
                runtime.setup(directory/"runtime",directory)
