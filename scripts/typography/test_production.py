import json
from io import BytesIO
from pathlib import Path
import unittest
from fontTools.ttLib import TTFont
from build_family import source_art, studio, update_project


class Production(unittest.TestCase):
    def setUp(self):
        self.p=json.loads(Path(__file__).with_name("Matriz.cdfont").read_text())
        self.other=json.loads(Path(__file__).with_name("Matriz-900.cdfont").read_text())

    def export(self,fmt,**args):
        return studio(dict(project=self.p,format=fmt,**args))

    def test_spaces_case_and_dropout(self):
        for p in (self.p,self.other):
            face=TTFont(BytesIO(studio(dict(project=p,format="ttf"))))
            self.assertTrue(set(range(32,127))|{160} <= face.getBestCmap().keys())
            self.assertTrue(face['prep'].program.getBytecode())
            self.assertTrue(face['OS/2'].ulCodePageRange1)
            self.assertFalse(any(n.platformID==1 for n in face['name'].names))

    def test_points(self):
        data=self.export('points',chars='A')
        self.assertTrue(data.startswith(b'CDPT'))
        face=TTFont(BytesIO(self.export('ttf')))
        pts=face['glyf'][face.getBestCmap()[65]].coordinates
        self.assertEqual(json.loads(data[4:]),[list(pt) for pt in pts])

    def test_cff2(self):
        from fontTools.cffLib.CFFToCFF2 import convertCFFToCFF2
        f=TTFont(BytesIO(self.export("otf")))
        convertCFFToCFF2(f)
        buf=BytesIO()
        f.save(buf)
        self.p["glyphs"]["A"]["height"]=520
        result=TTFont(BytesIO(self.export("patch",original=buf.getvalue(),index=0,chars="A")))
        from fontTools.pens.boundsPen import BoundsPen
        glyphs=result.getGlyphSet()
        pen=BoundsPen(glyphs)
        glyphs[result.getBestCmap()[65]].draw(pen)
        self.assertEqual(pen.bounds[3],520)

    def test_custom_width(self):
        p=json.loads(update_project(json.loads(json.dumps(self.p)),"condensed","")[4:])
        q=json.loads(update_project(json.loads(json.dumps(self.other)),"condensed","")[4:])
        f=TTFont(BytesIO(self.export('instance',master=self.other,narrow=[p,q],width=75,weight=400)))
        a=f["glyf"][f.getBestCmap()[65]]
        self.assertAlmostEqual(a.xMax,437,delta=2)

    def test_tables_and_xml(self):
        self.p["tables"]="OS/2.usWeightClass=620 hhea.lineGap=63"
        data=self.export("ttf")
        f=TTFont(BytesIO(data))
        self.assertEqual(f["OS/2"].usWeightClass,620)
        self.assertEqual(f["hhea"].lineGap,63)
        self.assertIn(b'<ttFont',source_art(data,dict(source="ttx")))
        self.p["tables"]="OS/2.usWidthClass=10"
        with self.assertRaises(ValueError):
            self.export("ttf")

    def test_zwj(self):
        self.p["liga"]="A\u200dB=C"
        f=TTFont(BytesIO(self.export("ttf")))
        self.assertEqual(f["hmtx"][f.getBestCmap()[8205]][0],0)
        self.assertIn("GSUB",f)

    def test_sfd_components(self):
        data=b"""SplineFontDB: 3.0
Ascent: 800
Descent: 200
StartChar: A
Encoding: 65 65 0
Width: 700
Fore
SplineSet
0 0 m 1
500 0 l 1
200 500 l 1
EndSplineSet
EndChar
StartChar: B
Encoding: 66 66 1
Width: 800
Fore
Refer: 0 65 N 1 0 0 1 100 0 2
EndChar"""
        p=json.loads(source_art(data,dict(source="sfd"))[4:])
        self.assertEqual(p["glyphs"]["B"]["left"],100)
        with self.assertRaises(ValueError):
            source_art(data.replace(b'Refer: 0',b'Refer: 1'),dict(source="sfd"))

    def test_reject_stale_component(self):
        from fontTools.pens.ttGlyphPen import TTGlyphPen
        font=TTFont(BytesIO(self.export("variable",master=self.other)))
        a,b=[font.getBestCmap()[n] for n in (65,66)]
        pen=TTGlyphPen(font.getGlyphSet())
        pen.addComponent(a,(1,0,0,1,0,0))
        font["glyf"][b]=pen.glyph()
        font["gvar"].variations[b]=[]
        safe=BytesIO()
        font.save(safe)
        data=self.export("patch",original=safe.getvalue(),index=0,chars="A",keep_axes=True)
        self.assertTrue(TTFont(BytesIO(data))["glyf"][b].isComposite())
        from fontTools.ttLib.tables.ttProgram import Program
        font["glyf"][b].program=Program()
        font["glyf"][b].program.fromBytecode([0x00])
        font["gvar"].variations[b]=[]
        buf=BytesIO()
        font.save(buf)
        with self.assertRaisesRegex(ValueError,"dependent composite"):
            self.export("patch",original=buf.getvalue(),index=0,chars="A",keep_axes=True)

    def test_preserve_ttf_axes(self):
        self.check_preserved(self.export("variable",master=self.other,width=100))

    def test_preserve_cff2_axes(self):
        from fontTools.designspaceLib import DesignSpaceDocument
        from fontTools.varLib import build
        d=DesignSpaceDocument()
        d.addAxisDescriptor(name="Weight",tag="wght",minimum=400,default=400,maximum=900)
        for w,p in [(400,self.p),(900,self.other)]:
            f=TTFont(BytesIO(studio(dict(project=p,format="otf"))))
            d.addSourceDescriptor(name=str(w),location={"Weight":w},font=f)
        data=BytesIO()
        build(d)[0].save(data)
        self.check_preserved(data.getvalue())

    def check_preserved(self,raw):
        from fontTools.pens.recordingPen import RecordingPen
        from fontTools.pens.boundsPen import BoundsPen
        self.p["glyphs"]["B"]["height"]=508
        src=TTFont(BytesIO(raw))
        data=self.export("patch",original=raw,index=0,chars="B",keep_axes=True)
        out=TTFont(BytesIO(data))
        self.assertEqual(out.getTableData("fvar"),src.getTableData("fvar"))
        for w in (400,650,900):
            loc={"wght":w}
            if "glyf" in src:
                loc["wdth"]=100-(w-400)/20
            before=src.getGlyphSet(location=loc)
            after=out.getGlyphSet(location=loc)
            a,b=[src.getBestCmap()[n] for n in (65,66)]
            old,new=RecordingPen(),RecordingPen()
            before[a].draw(old)
            after[a].draw(new)
            self.assertEqual(old.value,new.value)
            bounds=BoundsPen(after)
            after[b].draw(bounds)
            self.assertEqual(bounds.bounds[3],508)
            self.assertAlmostEqual(after[b].width,before[b].width)

    def test_variable_patch(self):
        vf=self.export("variable",master=self.other)
        raw=self.export("patch",original=vf,index=0,chars="B",axes={"wght":900})
        font=TTFont(BytesIO(raw))
        self.assertNotIn("fvar",font)
        self.assertEqual(font["glyf"][font.getBestCmap()[65]].yMax,712)
        self.assertEqual(font["glyf"][font.getBestCmap()[66]].yMax,700)

    def test_reject_unsafe_ufo_paths(self):
        import zipfile
        data=BytesIO()
        with zipfile.ZipFile(data,"w") as z:
            z.writestr("../file","invalid")
        with self.assertRaisesRegex(ValueError,"Unsafe archive"):
            source_art(data.getvalue(),dict(source="ufoz"))
