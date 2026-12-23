"""Run inside Blender 4.3 with --background --factory-startup --python-exit-code 1.
Usage after -- : /path/to/CD-Draw-30fps /path/to/new.blend
"""
import re
import sys
from pathlib import Path

import bpy


def main(folder, output):
    match = re.fullmatch(r"CD-Draw-([1-9][0-9]?)fps", folder.name)
    if not match or int(match[1]) > 60:
        raise ValueError("Expected a CD-Draw-<fps>fps folder")
    frames = sorted(folder.glob("frame_*.png"))
    if not frames or any(f.name != f"frame_{i:05}.png" for i, f in enumerate(frames)):
        raise ValueError("Expected contiguous PNGs starting at frame_00000.png")
    if output.suffix != ".blend" or output.exists() or output.is_symlink():
        raise ValueError("Choose a new .blend file")
    if not bpy.app.background or bpy.data.filepath:
        raise RuntimeError("Use a new background session with --factory-startup")
    scene = bpy.context.scene
    editor = scene.sequence_editor_create()
    strips = editor.strips if hasattr(editor, "strips") else editor.sequences
    strip = strips.new_image("CD Draw", str(frames[0]), channel=1, frame_start=1)
    for frame in frames[1:]:
        strip.elements.append(frame.name)
    strip.frame_final_duration = len(frames)
    strip.blend_type = "ALPHA_OVER"
    scene.render.fps = int(match[1])
    scene.render.fps_base = 1.0
    scene.frame_start = 1
    scene.frame_end = len(frames)
    scene.render.resolution_percentage = 100
    scene.render.resolution_x = strip.elements[0].orig_width
    scene.render.resolution_y = strip.elements[0].orig_height
    scene.render.film_transparent = True
    scene.view_settings.view_transform = "Standard"
    scene.frame_set(1)
    bpy.ops.wm.save_as_mainfile(filepath=str(output), relative_remap=True)
    print("CD Draw:", len(strip.elements), scene.render.fps, scene.render.resolution_x, scene.render.resolution_y)


main(*(Path(arg).absolute() for arg in sys.argv[sys.argv.index("--") + 1:]))
