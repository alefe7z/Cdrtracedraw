//! TraceCut's plotter output: where a job goes (a `.plt` file, a port
//! path, or a cutter on the network on its raw port) and the sending,
//! on a thread of its own so a slow serial port never holds a frame.
//! The status line says how it went. Sending to a port or the network
//! needs a desktop: in a browser and on Android only the file is offered.
//! See docs/behavior/tracecut.md, Plotter Output.

use serde::{Deserialize, Serialize};
use std::sync::Mutex;

/// Whether this build can send to a port or over the network.
pub const CAN_SEND: bool = !(crate::files::WEB || crate::files::ANDROID);

/// Where a plotter job goes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum Destination {
    /// A `.plt` file, saved where the user says.
    #[default]
    File,
    /// A port path: a serial or USB-serial device (`/dev/ttyUSB0`,
    /// `COM3`), already set to the cutter's speed.
    Port,
    /// A cutter on the network, `host` or `host:port` (9100 at first),
    /// sent as raw bytes over TCP.
    Network,
}

impl Destination {
    pub const ALL: [Destination; 3] = [Destination::File, Destination::Port, Destination::Network];

    /// The i18n key of its name; `<key>_desc` describes it.
    pub fn key(self) -> &'static str {
        match self {
            Destination::File => "tracecut.dest_file",
            Destination::Port => "tracecut.dest_port",
            Destination::Network => "tracecut.dest_network",
        }
    }

    /// The destination this build can use: a file where sending is not
    /// possible.
    pub fn usable(self) -> Destination {
        if CAN_SEND {
            self
        } else {
            Destination::File
        }
    }
}

/// How the bytes are paced on a serial port (#4626).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum Flow {
    /// No handshake.
    #[default]
    None,
    /// RTS/CTS on the cable's wires, which most cutters use.
    Hardware,
    /// XON/XOFF characters from the cutter.
    XonXoff,
}

impl Flow {
    pub const ALL: [Flow; 3] = [Flow::None, Flow::Hardware, Flow::XonXoff];

    /// The i18n key of its name.
    pub fn key(self) -> &'static str {
        match self {
            Flow::None => "tracecut.flow_none",
            Flow::Hardware => "tracecut.flow_hardware",
            Flow::XonXoff => "tracecut.flow_xon",
        }
    }
}

/// The speeds offered for a port; 0 leaves the port as the system has
/// it set (as before #4626).
pub const BAUDS: [u32; 7] = [0, 9600, 19200, 38400, 57600, 115200, 4800];

/// How TraceDraw sets a serial port up before a job goes out (#4626): the
/// speed (0 leaves the port as it is), 8 data bits, no parity, one stop
/// bit, and the handshake.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct PortSetup {
    pub baud: u32,
    pub flow: Flow,
}

/// The system command that sets `port` up as `setup` asks: `mode` on
/// Windows, `stty` elsewhere (`-f` on macOS, `-F` on Linux). `None`
/// when the speed is left as it is.
pub fn port_setup_command(port: &str, setup: PortSetup) -> Option<(String, Vec<String>)> {
    if setup.baud == 0 {
        return None;
    }
    let port = port.trim();
    if cfg!(windows) {
        let name = port.trim_start_matches(r"\\.\").to_string();
        let (octs, rts, xon) = match setup.flow {
            Flow::None => ("off", "on", "off"),
            Flow::Hardware => ("on", "hs", "off"),
            Flow::XonXoff => ("off", "on", "on"),
        };
        let mut args = vec![
            format!("{name}:"),
            format!("baud={}", setup.baud),
            "parity=n".into(),
            "data=8".into(),
            "stop=1".into(),
        ];
        args.push(format!("octs={octs}"));
        args.push(format!("rts={rts}"));
        args.push(format!("xon={xon}"));
        Some(("mode".into(), args))
    } else {
        let flag = if cfg!(target_os = "macos") { "-f" } else { "-F" };
        let mut args: Vec<String> = vec![
            flag.into(),
            port.into(),
            setup.baud.to_string(),
            "raw".into(),
            "cs8".into(),
            "-parenb".into(),
            "-cstopb".into(),
        ];
        let flow: &[&str] = match setup.flow {
            Flow::None => &["-crtscts", "-ixon", "-ixoff"],
            Flow::Hardware => &["crtscts", "-ixon", "-ixoff"],
            Flow::XonXoff => &["-crtscts", "ixon", "ixoff"],
        };
        args.extend(flow.iter().map(|f| f.to_string()));
        Some(("stty".into(), args))
    }
}

/// Set `port` up as `setup` asks (nothing when the speed is left as it
/// is); the error says what the system answered.
#[cfg(not(any(target_arch = "wasm32", target_os = "android")))]
pub fn configure_port(port: &str, setup: PortSetup) -> std::io::Result<()> {
    let Some((program, args)) = port_setup_command(port, setup) else {
        return Ok(());
    };
    let mut cmd = std::process::Command::new(&program);
    cmd.args(&args);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt as _;
        // No console window flashing up.
        cmd.creation_flags(0x0800_0000);
    }
    let out = cmd.output()?;
    if out.status.success() {
        Ok(())
    } else {
        let said = String::from_utf8_lossy(&out.stderr).trim().to_string();
        let said = if said.is_empty() {
            String::from_utf8_lossy(&out.stdout).trim().to_string()
        } else {
            said
        };
        Err(std::io::Error::other(format!("{program}: {said}")))
    }
}

/// The default port path of this system.
pub fn default_port() -> String {
    if cfg!(windows) {
        "COM1".into()
    } else if cfg!(target_os = "macos") {
        "/dev/cu.usbserial".into()
    } else {
        "/dev/ttyUSB0".into()
    }
}

/// Send `bytes` to a cutter at `host[:port]` as raw TCP.
#[cfg(not(any(target_arch = "wasm32", target_os = "android")))]
pub fn send_network(target: &str, bytes: &[u8]) -> std::io::Result<()> {
    // CD Draw opens no network connection (AGENTS.md, "Offline only"):
    // a cutter or laser is reached through its port or a file.
    let _ = (target, bytes);
    Err(std::io::Error::new(
        std::io::ErrorKind::Unsupported,
        "CD Draw makes no network connections",
    ))
}

/// Messages of finished sends, for the status line.
static FINISHED: Mutex<Vec<String>> = Mutex::new(Vec::new());

/// Send `bytes` to `dest` (`target` the port path or the host) on a
/// thread of its own; the status line tells the result on a later frame
/// (see [`poll`]). `ctx` is asked to draw again when it is done.
#[cfg(not(any(target_arch = "wasm32", target_os = "android")))]
pub fn start(dest: Destination, target: String, bytes: Vec<u8>, ctx: Option<egui::Context>) {
    start_with(dest, target, bytes, PortSetup::default(), ctx);
}

/// [`start`], a port set up first as `setup` asks (#4626).
#[cfg(not(any(target_arch = "wasm32", target_os = "android")))]
pub fn start_with(
    dest: Destination,
    target: String,
    bytes: Vec<u8>,
    setup: PortSetup,
    ctx: Option<egui::Context>,
) {
    std::thread::spawn(move || {
        let msg = send_with(dest, &target, &bytes, setup);
        if let Ok(mut f) = FINISHED.lock() {
            f.push(msg);
        }
        if let Some(ctx) = ctx {
            ctx.request_repaint();
        }
    });
}

/// Send `bytes` to `dest` now and say how it went.
#[cfg(not(any(target_arch = "wasm32", target_os = "android")))]
pub fn send(dest: Destination, target: &str, bytes: &[u8]) -> String {
    send_with(dest, target, bytes, PortSetup::default())
}

/// [`send`], a port set up first as `setup` asks (#4626).
#[cfg(not(any(target_arch = "wasm32", target_os = "android")))]
pub fn send_with(dest: Destination, target: &str, bytes: &[u8], setup: PortSetup) -> String {
    let result = match dest {
        Destination::Port => configure_port(target, setup)
            .and_then(|()| crate::files::write_device(target, bytes)),
        Destination::Network => send_network(target, bytes),
        Destination::File => Ok(()),
    };
    match result {
        Ok(()) => crate::i18n::trf(
            "tracecut.sent",
            &[("n", &bytes.len().to_string()), ("to", target)],
        ),
        Err(e) => crate::i18n::trf(
            "tracecut.send_failed",
            &[("to", target), ("e", &e.to_string())],
        ),
    }
}

/// Send a G-code program a line at a time over `to`, waiting after each
/// for the controller's `ok` read from `answers` (GRBL and Marlin buffer
/// only a few lines). Comments and blank lines are left out. An `error`,
/// `ALARM` or `!!` answer, a closed connection or no answer (a read that
/// times out) stops the send: `M5` goes out so the beam is off, and the
/// error names the line. Returns the lines sent.
#[cfg(not(any(target_arch = "wasm32", target_os = "android")))]
pub fn stream_lines(
    to: &mut dyn std::io::Write,
    answers: &mut dyn std::io::BufRead,
    gcode: &str,
) -> std::io::Result<usize> {
    let mut sent = 0;
    let mut answer = String::new();
    for (n, raw) in gcode.lines().enumerate() {
        let line = raw.split(';').next().unwrap_or("").trim();
        if line.is_empty() {
            continue;
        }
        to.write_all(line.as_bytes())?;
        to.write_all(b"\n")?;
        to.flush()?;
        let fail = |what: &str| std::io::Error::other(format!("line {}: {what}", n + 1));
        loop {
            answer.clear();
            match answers.read_line(&mut answer) {
                Ok(0) => return Err(fail("the connection closed")),
                Ok(_) => {
                    let a = answer.trim().to_ascii_lowercase();
                    if a.starts_with("ok") {
                        break;
                    }
                    if a.starts_with("error") || a.starts_with("alarm") || a.starts_with("!!") {
                        let _ = to.write_all(b"M5\n");
                        let _ = to.flush();
                        return Err(fail(&a));
                    }
                    // Status reports, echoes and messages: keep waiting.
                }
                Err(e)
                    if matches!(
                        e.kind(),
                        std::io::ErrorKind::WouldBlock | std::io::ErrorKind::TimedOut
                    ) =>
                {
                    let _ = to.write_all(b"M5\n");
                    let _ = to.flush();
                    return Err(fail("no answer"));
                }
                Err(e) if e.kind() == std::io::ErrorKind::Interrupted => {}
                Err(e) => return Err(e),
            }
        }
        sent += 1;
    }
    Ok(sent)
}

/// Send a G-code program to a port or the network a line at a time
/// (see [`stream_lines`]) on a thread of its own; the status line tells
/// the result on a later frame.
#[cfg(not(any(target_arch = "wasm32", target_os = "android")))]
pub fn start_gcode(dest: Destination, target: String, gcode: String, ctx: Option<egui::Context>) {
    std::thread::spawn(move || {
        let msg = send_gcode(dest, &target, &gcode);
        if let Ok(mut f) = FINISHED.lock() {
            f.push(msg);
        }
        if let Some(ctx) = ctx {
            ctx.request_repaint();
        }
    });
}

/// Send a G-code program line by line now and say how it went.
#[cfg(not(any(target_arch = "wasm32", target_os = "android")))]
pub fn send_gcode(dest: Destination, target: &str, gcode: &str) -> String {
    let result = match dest {
        // A port has no read timeout: the send waits for each answer.
        Destination::Port => crate::files::open_device(target).and_then(|f| {
            let mut answers = std::io::BufReader::new(f.try_clone()?);
            let mut f = f;
            stream_lines(&mut f, &mut answers, gcode)
        }),
        Destination::Network => connect(target).and_then(|s| {
            let mut answers = std::io::BufReader::new(s.try_clone()?);
            let mut s = s;
            stream_lines(&mut s, &mut answers, gcode)
        }),
        Destination::File => Ok(0),
    };
    match result {
        Ok(n) => crate::i18n::trf(
            "tracecut.laser_sent",
            &[("n", &n.to_string()), ("to", target)],
        ),
        Err(e) => crate::i18n::trf(
            "tracecut.send_failed",
            &[("to", target), ("e", &e.to_string())],
        ),
    }
}

/// Open a connection to `host[:port]`.
#[cfg(not(any(target_arch = "wasm32", target_os = "android")))]
fn connect(target: &str) -> std::io::Result<std::fs::File> {
    // CD Draw opens no network connection (AGENTS.md, "Offline only").
    let _ = target;
    Err(std::io::Error::new(
        std::io::ErrorKind::Unsupported,
        "CD Draw makes no network connections",
    ))
}

/// Where sending is not possible: say so.
#[cfg(any(target_arch = "wasm32", target_os = "android"))]
pub fn start_gcode(_dest: Destination, _target: String, _gcode: String, _ctx: Option<egui::Context>) {
    if let Ok(mut f) = FINISHED.lock() {
        f.push(crate::i18n::tr("tracecut.send_unavailable"));
    }
}

/// Where sending is not possible: say so.
#[cfg(any(target_arch = "wasm32", target_os = "android"))]
pub fn start(_dest: Destination, _target: String, _bytes: Vec<u8>, _ctx: Option<egui::Context>) {
    if let Ok(mut f) = FINISHED.lock() {
        f.push(crate::i18n::tr("tracecut.send_unavailable"));
    }
}

/// Where sending is not possible: say so.
#[cfg(any(target_arch = "wasm32", target_os = "android"))]
pub fn start_with(
    dest: Destination,
    target: String,
    bytes: Vec<u8>,
    _setup: PortSetup,
    ctx: Option<egui::Context>,
) {
    start(dest, target, bytes, ctx);
}

/// Put the message of a finished send on the status line.
pub fn poll(app: &mut crate::app::App) {
    let Ok(mut f) = FINISHED.try_lock() else {
        return;
    };
    let last = f.pop();
    f.clear();
    if let Some(last) = last {
        app.status = last;
    }
}

#[cfg(test)]
mod tests {
    use super::*;


    /// #4626: a port's speed and handshake become the system's command;
    /// "As set" (0) runs nothing, as before.
    #[test]
    fn a_port_is_set_to_the_cutter_s_speed() {
        assert_eq!(port_setup_command("COM3", PortSetup::default()), None);
        let setup = PortSetup {
            baud: 9600,
            flow: Flow::Hardware,
        };
        let (program, args) = port_setup_command("/dev/ttyUSB0", setup).unwrap();
        if cfg!(windows) {
            assert_eq!(program, "mode");
        } else {
            assert_eq!(program, "stty");
            assert!(args.contains(&"/dev/ttyUSB0".to_string()), "{args:?}");
            assert!(args.contains(&"9600".to_string()), "{args:?}");
            assert!(args.contains(&"crtscts".to_string()), "{args:?}");
            assert!(args.contains(&"cs8".to_string()), "{args:?}");
            let (_, xon) = port_setup_command(
                "/dev/ttyUSB0",
                PortSetup {
                    baud: 38400,
                    flow: Flow::XonXoff,
                },
            )
            .unwrap();
            assert!(xon.contains(&"ixon".to_string()) && xon.contains(&"-crtscts".to_string()));
        }
        // A port that cannot be set up says so, and nothing is written.
        let msg = send_with(
            Destination::Port,
            "/nonexistent/tty-for-test",
            b"IN;",
            setup,
        );
        assert!(msg.contains("/nonexistent/tty-for-test"), "{msg}");
    }

    #[test]
    fn gcode_goes_a_line_at_a_time_without_comments() {
        // A controller that answers each line with `ok`.
        let mut sent: Vec<u8> = Vec::new();
        let mut answers = std::io::Cursor::new(b"ok\nok\nok\n".to_vec());
        let n = stream_lines(
            &mut sent,
            &mut answers,
            "; job\nG21\n\nG1 X1 Y2 S10 F600 ; burn\nM5\n",
        )
        .expect("sent");
        assert_eq!(n, 3);
        assert_eq!(
            String::from_utf8(sent).expect("text"),
            "G21\nG1 X1 Y2 S10 F600\nM5\n"
        );
    }



    #[test]
    fn a_job_reaches_a_port_path_and_a_missing_one_fails() {
        let dir = std::env::temp_dir().join(format!(
            "tracedraw-tracecut-port-{}",
            crate::recovery::new_id()
        ));
        std::fs::create_dir_all(&dir).expect("dir");
        let dev = dir.join("tty");
        // The device must exist: nothing is created.
        let missing = dev.to_string_lossy().to_string();
        assert!(crate::files::write_device(&missing, b"x").is_err());
        assert!(!dev.exists());
        std::fs::write(&dev, b"").expect("device");
        crate::files::write_device(&missing, b"IN;").expect("write");
        assert_eq!(std::fs::read(&dev).expect("read"), b"IN;");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_network_send_never_connects() {
        // CD Draw opens no connection: a send to the network says so.
        let failed = send(Destination::Network, "127.0.0.1:1", b"IN;");
        assert!(failed.contains("127.0.0.1:1"), "{failed}");
        assert!(send_network("127.0.0.1:1", b"IN;").is_err());
    }
}
