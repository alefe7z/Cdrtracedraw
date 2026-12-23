# Godot 4 adapter. Run headless with -- <CD-Draw-30fps> <new.res>.
extends SceneTree

func _init() -> void:
    var args := OS.get_cmdline_user_args()
    if args.size() != 2:
        quit(1)
        return
    var folder := args[0].trim_suffix("/")
    var target := args[1]
    var pattern := RegEx.create_from_string("^CD-Draw-([1-9][0-9]?)fps$")
    var rate := pattern.search(folder.get_file())
    if not rate or rate.get_string(1).to_int() > 60 or target.get_extension() != "res" or FileAccess.file_exists(target):
        push_error("Expected CD-Draw-<fps>fps and a new .res output")
        quit(1)
        return
    var frames := SpriteFrames.new()
    frames.set_animation_speed(&"default", rate.get_string(1).to_float())
    var count := 0
    var bytes := 0
    for file in DirAccess.get_files_at(folder):
        if not file.begins_with("frame_") or not file.ends_with(".png"):
            continue
        if file != "frame_%05d.png" % count:
            push_error("Missing or out-of-order frame")
            quit(1)
            return
        var image := Image.load_from_file(folder.path_join(file))
        if image == null or image.is_empty():
            quit(1)
            return
        bytes += image.get_data_size()
        if bytes > 256 * 1024 * 1024:
            push_error("Clip exceeds 256 MiB of decoded sprites. Export a shorter clip.")
            quit(1)
            return
        frames.add_frame(&"default", ImageTexture.create_from_image(image))
        count += 1
    if count == 0 or ResourceSaver.save(frames, target, ResourceSaver.FLAG_COMPRESS) != OK:
        push_error("Could not save SpriteFrames")
        quit(1)
        return
    print("CD Draw: ", count, " frames, ", frames.get_animation_speed(&"default"), " FPS")
    quit(0)
