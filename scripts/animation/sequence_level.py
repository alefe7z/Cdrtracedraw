"""Build a self-contained OpenToonz PNG level and Synfig LST from CD Draw frames."""
import argparse
from pathlib import Path
import re
import shutil


def convert(folder: Path, output: Path) -> None:
    match = re.fullmatch(r"CD-Draw-([1-9][0-9]?)fps", folder.name)
    if not match or int(match[1]) > 60:
        raise ValueError("Expected CD-Draw-<fps>fps")
    frames = sorted(folder.glob("frame_*.png"))
    if not frames or any(f.name != f"frame_{i:05}.png" for i, f in enumerate(frames)):
        raise ValueError("Expected contiguous frames starting at frame_00000.png")
    output.mkdir()
    lines = [f"FPS {match[1]}"]
    for index, frame in enumerate(frames, 1):
        name = f"CDDraw.{index:04}.png"
        with frame.open("rb") as source, (output / name).open("xb") as dest:
            shutil.copyfileobj(source, dest)
        lines.append(name)
    with (output / "CDDraw.lst").open("x", encoding="utf-8", newline="\n") as manifest:
        manifest.write("\n".join(lines) + "\n")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("folder", type=Path)
    parser.add_argument("output", type=Path)
    args = parser.parse_args()
    convert(args.folder, args.output)
