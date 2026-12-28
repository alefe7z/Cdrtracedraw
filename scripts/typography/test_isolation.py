"""Test the actual worker framing and the independent, non-overwriting installer."""
import io
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile
import unittest
from unittest.mock import patch

from fontTools.ttLib import TTFont
from build_family import studio,check_program,edit_binary
from install_font import validate_generated, install_user

ROOT=Path(__file__).parent
LAUNCH="import sys; b=sys.stdin.buffer; n=int(b.readline()); exec(compile(b.read(n),'<CD Draw>', 'exec'))"


def worker(payload,install=False,temp=False):
    if install:
        code=(ROOT/"install_font.py").read_bytes()
    else:
        code=(b"ALLOW_TEMP=True\n" if temp else b"")+(ROOT/"worker_guard.py").read_bytes()+(ROOT/"build_family.py").read_bytes()
    request=str(len(code)).encode()+b"\n"+code+b"{}\n"+payload
    flags=["-S"] if install else []
    return subprocess.run([sys.executable,*flags,"-I","-c",LAUNCH],input=request,
                          capture_output=True,timeout=65,check=True).stdout


class Isolation(unittest.TestCase):
    def setUp(self):
        self.project=json.loads((ROOT/"Matriz.cdfont").read_text())
        self.project["hints"]="A=x0,y1"
        self.data=studio(dict(project=self.project,format="ttf"))

    def test_separate_installer(self):
        with tempfile.TemporaryDirectory() as tmp,patch.dict(os.environ,HOME=tmp,LOCALAPPDATA=tmp):
            raw=worker(json.dumps(dict(project=self.project,format="ttf")).encode())
            validate_generated(raw)
            if sys.platform=="win32":
                return  # Real HKCU installation is limited to windows_smoke.py.
            path=Path(worker(raw,install=True)[4:].decode())
            self.assertTrue(path.is_relative_to(tmp))
            self.assertEqual(path.read_bytes(),raw)
            with self.assertRaises(subprocess.CalledProcessError):
                worker(raw,install=True)
            self.assertEqual(path.read_bytes(),raw)

    def test_no_implicit_install(self):
        with self.assertRaisesRegex(ValueError,"separate confirmed"):
            studio(dict(project=self.project,format="install"))

    def test_damaged_input(self):
        with tempfile.TemporaryDirectory() as tmp,patch.object(Path,"home",return_value=Path(tmp)):
            for bad in (b"",self.data[:32],self.data[:len(self.data)//2],b"wOF2"+self.data):
                with self.assertRaises(ValueError):
                    install_user(bad)
            self.assertFalse(list(Path(tmp).rglob("*.ttf")))

    def test_altered_program(self):
        out=edit_binary(self.data,dict(assembly=True,tag="glyph",chars="A",content="SVTCA[1]"))
        with self.assertRaisesRegex(ValueError,"instructions"):
            validate_generated(out)
        with self.assertRaisesRegex(ValueError,"underflow"):
            edit_binary(self.data,dict(assembly=True,tag="prep",content="POP[ ]"))

    def test_program_validation(self):
        for bad in ("b8","40","b00021 21","b10100 62","b00158","59","b0102f"):
            with self.subTest(hex=bad),self.assertRaises(ValueError):
                check_program(bytes.fromhex(bad),3)
        self.assertEqual(check_program(bytes.fromhex("b101026021")),2)
        self.assertEqual(check_program(bytes.fromhex("01b800012f"),3),1)

    def test_readonly(self):
        guard=(ROOT/"worker_guard.py").read_text()
        with tempfile.TemporaryDirectory() as tmp:
            dest=Path(tmp)/"outside"
            code=guard+"\nopen("+repr(str(dest))+",'wb').close()"
            for prefix in ("","ALLOW_TEMP=True\n"):
                result=subprocess.run([sys.executable,"-I","-c",prefix+code],capture_output=True,timeout=15)
                self.assertIn(b"PermissionError",result.stderr)
                self.assertFalse(dest.exists())

    @unittest.skipUnless(shutil.which("fontforge"),"FontForge required")
    def test_guarded_fontforge(self):
        raw=worker(json.dumps(dict(project=self.project,format="sfd")).encode(),temp=True)
        self.assertTrue(raw.startswith(b"SplineFontDB:"))

    def test_stack_declared(self):
        out=edit_binary(self.data,dict(assembly=True,tag="glyph",chars="A",
                                      content="PUSHB[ ] 2 3 ADD[ ] POP[ ]"))
        self.assertGreaterEqual(TTFont(io.BytesIO(out))["maxp"].maxStackElements,2)
