"""Create a private, relocatable-by-reinstall font environment for CD Draw.

Build the wheel directory on the target OS and Python version. No global installs.
"""
import argparse
import hashlib
import json
import os
from pathlib import Path
import subprocess
import sys
import venv

ROOT = Path(__file__).resolve().parent
LOCK = ROOT / "studio.lock"


def hashes(wheels):
    return {f.name: hashlib.sha256(f.read_bytes()).hexdigest()
            for f in sorted(wheels.glob("*.whl"))}


def package(wheels):
    wheels.mkdir(parents=True, exist_ok=False)
    subprocess.run([sys.executable, "-I", "-m", "pip", "download", "--no-cache-dir",
                    "--require-hashes", "--only-binary=:all:", "--dest", str(wheels), "-r", str(LOCK)],check=True)
    (wheels/"checksums.json").write_text(json.dumps(hashes(wheels),indent=2),encoding="utf-8")


def setup(folder, wheels):
    if folder.exists():
        raise FileExistsError("Choose a new runtime directory")
    if wheels:
        expected=json.loads((wheels/"checksums.json").read_text(encoding="utf-8"))
        if not expected or expected != hashes(wheels):
            raise ValueError("Wheel checksum mismatch")
    venv.EnvBuilder(with_pip=True).create(folder)
    exe = folder / ("Scripts/python.exe" if os.name=="nt" else "bin/python3")
    args = [str(exe), "-I", "-m", "pip", "install", "--require-hashes", "--only-binary=:all:", "--no-cache-dir"]
    if wheels:
        args.extend(["--no-index", "--find-links",str(wheels)])
    subprocess.run([*args, "-r", str(LOCK)],check=True)
    subprocess.run([str(exe),"-I","-m","pip","check"],check=True)
    subprocess.run([str(exe),"-I","-c",
                    "import fontTools, brotli, pathops, glyphsLib, ufoLib2, PIL, vtracer, fontbakery"],check=True)
    return exe


if __name__=="__main__":
    parser=argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--package",type=Path)
    parser.add_argument("--wheels",type=Path)
    parser.add_argument("--setup",type=Path)
    parser.add_argument("--launch",type=Path)
    opt=parser.parse_args()
    if opt.package:
        package(opt.package)
    if opt.setup:
        python=setup(opt.setup.absolute(),opt.wheels or opt.package)
        print("CD_DRAW_PYTHON="+str(python))
        if opt.launch:
            subprocess.run([str(opt.launch.resolve(strict=True))],
                           env={**os.environ,"CD_DRAW_PYTHON":str(python)},check=True)
    elif not opt.package or opt.launch:
        parser.error("--setup required")
