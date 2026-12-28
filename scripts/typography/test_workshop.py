"""Run with requirements-studio.txt and optional FontForge on PATH."""
import json
import shutil
import tempfile
import unittest
from io import BytesIO
from pathlib import Path
from unittest.mock import patch
from importlib.util import find_spec

from fontTools.ttLib import TTFont
from install_font import install_user
from build_family import source_art, studio, update_project


def decode(data):
    assert data.startswith(b"CDP1")
    return json.loads(data[4:])


class Workshop(unittest.TestCase):
    def setUp(self):
        self.project=json.loads(Path(__file__).with_name("Matriz.cdfont").read_text())

    def export(self, fmt, **options):
        return studio(dict(project=self.project, format=fmt, **options))

    def test_import(self):
        data=self.export("ttf")
        result=decode(source_art(data,dict(source="sfnt",chars="AB")))
        self.assertEqual(set(result["glyphs"]),{"A","B"})
        with self.assertRaises(ValueError):
            source_art(data,dict(source="sfnt",chars="ç"))

    def test_variable(self):
        master=decode(update_project(json.loads(json.dumps(self.project)),"condensed",""))
        vf=TTFont(BytesIO(self.export("variable",master=master)))
        self.assertEqual(vf["fvar"].axes[0].axisTag,"wght")
        widths=[]
        for weight in (400,650,900):
            font=TTFont(BytesIO(self.export("instance",master=master,weight=weight)))
            widths.append(font["hmtx"][font.getBestCmap()[65]][0])
        self.assertTrue(widths[0]>widths[1]>widths[2])
        del master["glyphs"]["B"]
        with self.assertRaises(ValueError):
            self.export("variable",master=master)

    def test_color(self):
        self.project["colors"]={"A":"123456"}
        font=TTFont(BytesIO(self.export("color")))
        self.assertIn("COLR",font)
        self.assertEqual(font["CPAL"].palettes[0][0].red,18)

    def test_optical(self):
        decode(update_project(self.project,"kern","AV WA"))
        self.assertIn("AV=-35",self.project["kern"])
        self.assertIn("WA=",self.project["kern"])
        decode(update_project(self.project,"accents","ÁÇ"))
        decode(update_project(self.project,"spacing","A"))
        self.assertLess(self.project["glyphs"]["Ç"]["baseline"],0)
        self.assertGreater(self.project["glyphs"]["Á"]["height"],700)
        self.assertNotEqual(self.project["glyphs"]["A"]["left"],50)
        self.export("otf")

    @unittest.skipUnless(find_spec("pathops"),"Install skia-pathops")
    def test_weights(self):
        for action in ("bold","light","italic","repair"):
            result=decode(update_project(json.loads(json.dumps(self.project)),action,"A"))
            self.assertEqual(result["glyphs"]["B"],self.project["glyphs"]["B"])
            self.assertNotEqual(result["glyphs"]["A"]["path"],self.project["glyphs"]["A"]["path"])
            studio(dict(project=result,format="ttf"))

    @unittest.skipUnless(shutil.which("fontforge"),"FontForge required")
    def test_sfd_and_hints(self):
        result=decode(source_art(self.export("sfd"),dict(source="sfd",chars="AV")))
        self.assertEqual(set(result["glyphs"]),{"A","V"})
        font=TTFont(BytesIO(self.export("hint")))
        self.assertIn("fpgm",font)

    @unittest.skipUnless(find_spec("PIL"),"Pillow required")
    def test_bitmap(self):
        from PIL import Image
        img=Image.new("L",(5,5),0)
        buf=BytesIO()
        img.save(buf,"PNG")
        result=decode(source_art(buf.getvalue(),dict(source="png",chars="J")))
        self.assertEqual(set(result["glyphs"]),{"J"})

    @unittest.skipUnless(find_spec("ufoLib2"),"UFO support optional")
    def test_ufo(self):
        from ufoLib2 import Font
        from fontTools.ufoLib import UFOFileStructure
        font=Font()
        font.info.unitsPerEm=1000
        a=font.newGlyph("A")
        a.unicode=65
        a.width=500
        pen=a.getPen()
        pen.moveTo((0,0))
        pen.lineTo((200,700))
        pen.lineTo((400,0))
        pen.closePath()
        with tempfile.TemporaryDirectory() as tmp:
            file=Path(tmp)/"test.ufoz"
            font.save(file,structure=UFOFileStructure.ZIP)
            data=decode(source_art(file.read_bytes(),dict(source="ufoz")))
            self.assertEqual(data["glyphs"]["A"]["height"],700)

    @unittest.skipUnless(find_spec("glyphsLib"),"Glyphs support optional")
    def test_glyphs(self):
        from glyphsLib import GSFont, GSFontMaster, GSGlyph, GSLayer, GSPath, GSNode
        font=GSFont()
        master=GSFontMaster()
        font.masters.append(master)
        glyph=GSGlyph("A")
        glyph.unicode="0041"
        font.glyphs.append(glyph)
        layer=GSLayer()
        layer.layerId=master.id
        layer.associatedMasterId=master.id
        glyph.layers.append(layer)
        path=GSPath()
        for pt in [(0,0),(250,700),(500,0)]:
            path.nodes.append(GSNode(pt,type="line"))
        path.closed=True
        layer.paths.append(path)
        with tempfile.TemporaryDirectory() as tmp:
            file=Path(tmp)/"test.glyphs"
            font.save(str(file))
            data=decode(source_art(file.read_bytes(),dict(source="glyphs")))
            self.assertIn("A",data["glyphs"])

    def test_install_isolated(self):
        with tempfile.TemporaryDirectory() as tmp, patch.object(Path,"home",return_value=Path(tmp)),patch("sys.platform","linux"):
            r=install_user(self.export("ttf"))
            self.assertTrue(r.startswith(b"CDOK"))
            dest=Path(r[4:].decode())
            self.assertTrue(dest.is_relative_to(tmp))
            self.assertEqual(len(TTFont(dest).getBestCmap()),98)

    def test_open_type_and_manual_grid(self):
        self.project.update(classes="AB/XY=-35",hints="A=x0,y1",alternates="A=BC")
        font=TTFont(BytesIO(self.export("ttf")))
        features={item.FeatureTag for item in font["GSUB"].table.FeatureList.FeatureRecord}
        self.assertIn("salt",features)
        self.assertIn("GPOS",font)
        self.assertTrue(font["glyf"][font.getBestCmap()[65]].program.getBytecode())
        self.project["hints"]="A=x9999"
        with self.assertRaises(ValueError):
            self.export("ttf")
        self.project["hints"]="A=include(bad)"
        with self.assertRaises(ValueError):
            self.export("ttf")

    def test_patch(self):
        raw=(Path(__file__).resolve().parents[2]/"apps/tracedraw/assets/fonts/Selawik-Regular.ttf").read_bytes()
        original=TTFont(BytesIO(raw))
        changed=TTFont(BytesIO(self.export("patch",original=raw,index=0,chars="A")))
        self.assertEqual(changed.getBestCmap(),original.getBestCmap())
        self.assertEqual(changed["name"].getDebugName(1),original["name"].getDebugName(1))
        for table in ("GSUB","GPOS"):
            self.assertEqual(original.getTableData(table),changed.getTableData(table))
        a=original.getBestCmap()[65]
        b=original.getBestCmap()[66]
        self.assertNotEqual(original["glyf"][a].coordinates,changed["glyf"][a].coordinates)
        self.assertEqual(original["glyf"][b].coordinates,changed["glyf"][b].coordinates)
