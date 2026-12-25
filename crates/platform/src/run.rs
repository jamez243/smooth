//! Running a program without a window, for what it prints.
use std::io::Read;
use std::os::windows::process::CommandExt;
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

pub const NO_WINDOW: u32 = 0x0800_0000;
/// Nobody prints more than this for us.
const LIMIT: u64 = 1 << 20;

#[derive(Clone, Debug, PartialEq)]
pub enum Said {
    /// There is no such program.
    Missing,
    /// It ended badly, or not in time.
    Failed,
    Text(String),
}

/// Whether it ended well within the time; otherwise it is ended.
pub fn finish(c: &mut Child, seconds: u64) -> bool {
    let end = Instant::now() + Duration::from_secs(seconds);
    loop {
        match c.try_wait() {
            Ok(Some(s)) => return s.success(),
            Ok(None) if Instant::now() < end => std::thread::sleep(Duration::from_millis(50)),
            _ => break,
        }
    }
    // A script has a child of its own, which would go on alone.
    let _ = Command::new("taskkill").args(["/T", "/F", "/PID", &c.id().to_string()]).creation_flags(NO_WINDOW).stdout(Stdio::null()).stderr(Stdio::null()).status();
    let _ = c.wait();
    false
}
pub fn output(c: &mut Command, seconds: u64) -> Said {
    let Ok(mut p) = c.creation_flags(NO_WINDOW).stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::null()).spawn() else { return Said::Missing };
    // Read next to the waiting, or a full pipe would stop the program for good.
    let out = p.stdout.take();
    let reader = std::thread::spawn(move || {
        let mut v = vec![];
        if let Some(o) = out {
            let _ = o.take(LIMIT).read_to_end(&mut v);
        }
        String::from_utf8_lossy(&v).into_owned()
    });
    let well = finish(&mut p, seconds);
    match (well, reader.join()) {
        (true, Ok(t)) => Said::Text(t),
        _ => Said::Failed,
    }
}
/// The first of these programs that is there.
pub fn first(names: &[&str], args: &[&str], seconds: u64) -> Said {
    names.iter().map(|n| output(Command::new(n).args(args), seconds)).find(|s| *s != Said::Missing).unwrap_or(Said::Missing)
}

/// A program or script of the user's own, by its path.
pub fn script(path: &str, seconds: u64) -> Said {
    let p = std::path::Path::new(path);
    if !p.is_absolute() || !p.is_file() {
        return Said::Missing;
    }
    let kind = p.extension().map(|e| e.to_string_lossy().to_lowercase()).unwrap_or_default();
    let mut c = match kind.as_str() {
        "ps1" => {
            let mut c = Command::new("powershell.exe");
            c.args(["-NoProfile", "-NonInteractive", "-ExecutionPolicy", "RemoteSigned", "-File"]).arg(p);
            c
        }
        "py" => {
            let mut c = Command::new("py.exe");
            c.arg(p);
            c
        }
        "exe" | "cmd" | "bat" => Command::new(p),
        _ => return Said::Missing,
    };
    if let Some(d) = p.parent() {
        c.current_dir(d);
    }
    output(&mut c, seconds)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn programs_say_something_or_nothing() {
        assert_eq!(first(&["no-such-program.exe"], &[], 5), Said::Missing);
        assert!(matches!(first(&["no-such-program.exe", "cmd.exe"], &["/c", "echo hi"], 20), Said::Text(t) if t.trim() == "hi"));
        assert_eq!(first(&["cmd.exe"], &["/c", "exit 3"], 20), Said::Failed);
        assert_eq!(script("relative.cmd", 5), Said::Missing);
    }
}
