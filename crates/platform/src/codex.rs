//! Asking through the Codex program, which is signed in with a ChatGPT account.
use std::io::Write;
use std::os::windows::process::CommandExt;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

const NO_WINDOW: u32 = 0x0800_0000;

/// Installed on its own it is a program, through npm a script.
fn start(set: impl Fn(&mut Command)) -> std::io::Result<std::process::Child> {
    let one = |name: &str| {
        let mut c = Command::new(name);
        c.creation_flags(NO_WINDOW).stdout(Stdio::null()).stderr(Stdio::null());
        set(&mut c);
        c.spawn()
    };
    one("codex.exe").or_else(|_| one("codex.cmd"))
}

/// `None` if there is no such program, or else whether somebody is signed in.
pub fn signed_in() -> Option<bool> {
    let mut c = start(|c| {
        c.args(["login", "status"]).stdin(Stdio::null());
    })
    .ok()?;
    Some(finish(&mut c, 20))
}
fn finish(c: &mut std::process::Child, seconds: u64) -> bool {
    let end = Instant::now() + Duration::from_secs(seconds);
    loop {
        match c.try_wait() {
            Ok(Some(s)) => return s.success(),
            Ok(None) if Instant::now() < end => std::thread::sleep(Duration::from_millis(100)),
            _ => break,
        }
    }
    // The script has a child of its own, which would go on alone.
    let _ = Command::new("taskkill").args(["/T", "/F", "/PID", &c.id().to_string()]).creation_flags(NO_WINDOW).stdout(Stdio::null()).stderr(Stdio::null()).status();
    let _ = c.wait();
    false
}

/// One question, one answer. It works in an empty folder and may not change anything.
pub fn ask(model: &str, text: &str) -> Option<String> {
    let dir = std::env::temp_dir().join(format!("smooth-codex-{}-{}", std::process::id(), crate::util::now()));
    std::fs::create_dir(&dir).ok()?;
    let run = || {
        let out = dir.join("answer.txt");
        let mut c = start(|c| {
            c.args(["exec", "--sandbox", "read-only", "--ephemeral", "--skip-git-repo-check", "--color", "never", "-o"]).arg(&out);
            if !model.is_empty() {
                c.args(["-m", model]);
            }
            c.arg("-").current_dir(&dir).stdin(Stdio::piped());
        })
        .ok()?;
        c.stdin.take()?.write_all(text.as_bytes()).ok()?;
        finish(&mut c, 180).then(|| std::fs::read_to_string(&out).ok()).flatten()
    };
    let answer = run();
    let _ = std::fs::remove_dir_all(&dir);
    answer
}
