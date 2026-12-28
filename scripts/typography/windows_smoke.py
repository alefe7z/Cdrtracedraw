"""Exercise real per-user registration on a disposable hosted Windows runner."""
import ctypes
import json
import os
from pathlib import Path
import sys
import subprocess
import uuid

from test_isolation import worker

if __name__=="__main__":
    if (sys.platform != "win32" or os.getenv("GITHUB_ACTIONS")!="true"
            or os.getenv("RUNNER_ENVIRONMENT")!="github-hosted"):
        raise SystemExit("Only for a GitHub-hosted Windows test runner")
    import winreg
    p=json.loads(Path(__file__).with_name("Matriz.cdfont").read_text())
    p["family"]="CD Test "+uuid.uuid4().hex
    raw=worker(json.dumps(dict(project=p,format="ttf")).encode())
    result=worker(raw,install=True)
    path=Path(result[4:].decode())
    assert path.parent==Path(os.environ["LOCALAPPDATA"])/"Microsoft/Windows/Fonts"
    gdi=ctypes.WinDLL("gdi32",use_last_error=True)
    for func in (gdi.AddFontResourceExW,gdi.RemoveFontResourceExW):
        func.argtypes=[ctypes.c_wchar_p,ctypes.c_uint,ctypes.c_void_p]
        func.restype=ctypes.c_int
    loaded=False
    with winreg.OpenKey(winreg.HKEY_CURRENT_USER,r"Software\Microsoft\Windows NT\CurrentVersion\Fonts",
                        0,winreg.KEY_QUERY_VALUE|winreg.KEY_SET_VALUE) as key:
        name=path.name+" (TrueType)"
        try:
            assert winreg.QueryValueEx(key,name)==(str(path),winreg.REG_SZ)
            try:
                worker(raw,install=True)
            except subprocess.CalledProcessError as exc:
                assert b"FileExistsError" in exc.stderr
            else:
                raise AssertionError("Duplicate installation succeeded")
            assert path.read_bytes()==raw
            assert winreg.QueryValueEx(key,name)==(str(path),winreg.REG_SZ)
            print("Duplicate rejected, original bytes and registry value preserved")
            loaded=gdi.AddFontResourceExW(str(path),0x10,None)>0
            if not loaded:
                raise RuntimeError("GDI could not load test font")
        finally:
            if loaded:
                gdi.RemoveFontResourceExW(str(path),0x10,None)
            winreg.DeleteValue(key,name)
            path.unlink()
    print("User registry and private GDI font load verified, temporary font removed")
