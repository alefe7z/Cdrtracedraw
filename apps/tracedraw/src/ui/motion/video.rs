//! Stream fixed-size frames to a separately installed FFmpeg, without a shell.
use super::{tr, Clip, Document, PageId};
use std::io::Write;
use std::process::{Command, Stdio};

pub(super) fn encode(
    doc: &Document,
    page: PageId,
    c: &Clip,
    file: std::fs::File,
    format: &str,
) -> Result<(), String> {
    let region = tracedraw_render::whole_page_area(doc, page).ok_or_else(|| tr("anim.invalid"))?;
    let dpi = 1080. * 25.4 / region.width().max(region.height());
    let render = |f| {
        c.frame(doc, page, f)
            .and_then(|d| tracedraw_render::render_area_image(&d, page, region, dpi))
            .ok_or_else(|| tr("anim.invalid"))
    };
    let first = render(0)?;
    let size = (first.width(), first.height());
    let exe = std::env::var_os("CD_DRAW_FFMPEG").unwrap_or_else(|| "ffmpeg".into());
    let mut cmd = Command::new(exe);
    cmd.args([
        "-nostdin",
        "-hide_banner",
        "-loglevel",
        "error",
        "-f",
        "rawvideo",
        "-pixel_format",
        "rgba",
        "-video_size",
        &format!("{}x{}", size.0, size.1),
        "-framerate",
        &c.fps.to_string(),
        "-i",
        "pipe:0",
        "-an",
        "-vf",
        "pad=ceil(iw/2)*2:ceil(ih/2)*2:color=white",
        "-pix_fmt",
        "yuv420p",
    ]);
    match format {
        "mp4" => {
            cmd.args([
                "-c:v",
                "libx264",
                "-preset",
                "veryfast",
                "-crf",
                "18",
                "-movflags",
                "+frag_keyframe+empty_moov",
                "-f",
                "mp4",
            ]);
        }
        "webm" => {
            cmd.args([
                "-c:v",
                "libvpx-vp9",
                "-deadline",
                "realtime",
                "-cpu-used",
                "5",
                "-b:v",
                "0",
                "-crf",
                "26",
                "-f",
                "webm",
            ]);
        }
        _ => return Err(tr("anim.invalid")),
    }
    let mut child = cmd
        .arg("pipe:1")
        .stdin(Stdio::piped())
        .stdout(Stdio::from(file))
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| format!("{} ({e})", tr("anim.ffmpeg")))?;
    let mut stdin = child.stdin.take().unwrap();
    let stderr = child.stderr.take().unwrap();
    let reader = std::thread::spawn(move || {
        use std::io::Read;
        let mut bytes = Vec::new();
        let mut stream = stderr;
        let _ = stream.by_ref().take(4096).read_to_end(&mut bytes);
        let _ = std::io::copy(&mut stream, &mut std::io::sink());
        String::from_utf8_lossy(&bytes).into_owned()
    });
    let sent = (|| {
        let mut initial = Some(first);
        for f in c.sequence() {
            let pm = match initial.take() {
                Some(p) => p,
                None => render(f)?,
            };
            if (pm.width(), pm.height()) != size {
                return Err(tr("anim.invalid"));
            }
            let mut data = pm.take();
            for px in data.chunks_exact_mut(4) {
                let bg = 255 - px[3];
                for v in &mut px[..3] {
                    *v = v.saturating_add(bg)
                }
                px[3] = 255;
            }
            stdin.write_all(&data).map_err(|e| e.to_string())?;
        }
        Ok(())
    })();
    drop(stdin);
    let status = child.wait().map_err(|e| e.to_string())?;
    let log = reader.join().unwrap_or_default();
    if !status.success() {
        return Err(format!("FFmpeg {status} {log}"));
    }
    sent
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    #[ignore = "requires ffmpeg and ffprobe"]
    fn export_and_probe() {
        let app = crate::app::App::headless();
        let clip = Clip {
            fps: 24,
            end: 2,
            ..Default::default()
        };
        for ext in ["mp4", "webm"] {
            let path =
                std::env::temp_dir().join(format!("cd-draw-test-{}.{ext}", std::process::id()));
            let file = std::fs::File::create_new(&path).unwrap();
            encode(app.doc(), app.page, &clip, file, ext).unwrap();
            let result = Command::new("ffprobe")
                .args([
                    "-v",
                    "error",
                    "-count_frames",
                    "-show_entries",
                    "stream=codec_name,nb_read_frames,r_frame_rate",
                ])
                .arg(&path)
                .output()
                .unwrap();
            std::fs::remove_file(path).unwrap();
            let info = String::from_utf8_lossy(&result.stdout);
            assert!(
                result.status.success()
                    && info.contains("nb_read_frames=3")
                    && info.contains("r_frame_rate=24/1")
                    && info.contains(if ext == "mp4" { "h264" } else { "vp9" }),
                "{info}"
            );
        }
    }
}
