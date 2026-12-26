//! Running a program without a window, for what it prints.
use std::io::{BufRead, BufReader, Read, Write};
use std::os::windows::process::CommandExt;
use std::path::PathBuf;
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
/// Say something to a program that goes on running, and wait for the line that is the answer.
pub fn talk(c: &mut Command, text: &str, seconds: u64, answer: impl Fn(&str) -> bool + Send + 'static) -> Said {
    let Ok(mut p) = c.creation_flags(NO_WINDOW).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::null()).spawn() else { return Said::Missing };
    let (Some(mut to), Some(from)) = (p.stdin.take(), p.stdout.take()) else { return Said::Failed };
    let (tell, told) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let found = BufReader::new(from.take(LIMIT)).lines().map_while(Result::ok).find(|l| answer(l));
        let _ = tell.send(found);
    });
    let sent = to.write_all(text.as_bytes()).and_then(|_| to.flush()).is_ok();
    let said = if sent { told.recv_timeout(Duration::from_secs(seconds)).ok().flatten() } else { None };
    // Nobody speaks any more, which most take as the end.
    drop(to);
    finish(&mut p, 2);
    said.map_or(Said::Failed, Said::Text)
}
/// Where a program is. Smooth has been running since Windows started, so it also looks where
/// programs were put after that.
pub fn find(names: &[&str]) -> Option<PathBuf> {
    use windows::Win32::System::Registry::{HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE};
    let var = |v: &str, rest: &str| std::env::var_os(v).map(|d| PathBuf::from(d).join(rest));
    let own = [
        var("USERPROFILE", r".local\bin"),
        var("USERPROFILE", r".grok\bin"),
        var("LOCALAPPDATA", r"agy\bin"),
        var("LOCALAPPDATA", r"Microsoft\WinGet\Links"),
        var("LOCALAPPDATA", r"Microsoft\WindowsApps"),
        var("APPDATA", "npm"),
    ];
    let kept = [(HKEY_CURRENT_USER, "Environment"), (HKEY_LOCAL_MACHINE, r"SYSTEM\CurrentControlSet\Control\Session Manager\Environment")];
    let kept = kept.iter().filter_map(|(root, key)| crate::util::reg_text(*root, key, "Path")).map(|p| filled(&p));
    let path = std::env::var("PATH").ok().into_iter().chain(kept);
    let dirs: Vec<PathBuf> = path.flat_map(|p| std::env::split_paths(&p).collect::<Vec<_>>()).chain(own.into_iter().flatten()).filter(|d| d.is_absolute()).collect();
    // An entry of the Store is a link that `is_file` cannot follow.
    names.iter().find_map(|n| dirs.iter().map(|d| d.join(n)).find(|p| p.symlink_metadata().is_ok_and(|m| !m.is_dir())))
}
/// `%NAME%` as Windows means it.
fn filled(s: &str) -> String {
    let mut out = String::new();
    for (i, part) in s.split('%').enumerate() {
        out += &if i % 2 == 1 { std::env::var(part).unwrap_or_default() } else { part.into() };
    }
    out
}
/// A program in a window of its own, for things the user has to answer. Waits for its end.
pub fn console(c: &mut Command) -> std::io::Result<i32> {
    const NEW_CONSOLE: u32 = 0x10;
    Ok(c.creation_flags(NEW_CONSOLE).status()?.code().unwrap_or(-1))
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
    /// The other side of the next test: a program that answers every line until nobody speaks any more.
    #[test]
    #[ignore]
    fn repeats() {
        for l in std::io::stdin().lines().map_while(Result::ok) {
            println!("heard {l}");
        }
    }
    #[test]
    fn a_talk_ends_with_the_answer() {
        let mut c = Command::new(std::env::current_exe().unwrap());
        c.args(["--exact", "run::tests::repeats", "--ignored", "--nocapture"]);
        assert_eq!(talk(&mut c, "one\ntwo\nthree\n", 20, |l| l.ends_with("two")), Said::Text("heard two".into()));
        assert_eq!(talk(&mut Command::new("no-such-program.exe"), "", 5, |_| true), Said::Missing);
    }
    #[test]
    fn programs_are_found_by_name() {
        assert!(find(&["no-such-program.exe", "cmd.exe"]).is_some_and(|p| p.is_absolute()));
        assert_eq!(find(&["no-such-program.exe"]), None);
        assert!(!filled(r"%SystemRoot%\x;C:\y").contains('%'));
    }
    #[test]
    fn programs_say_something_or_nothing() {
        let cmd = |a: &str| output(Command::new("cmd.exe").args(["/c", a]), 20);
        assert_eq!(output(&mut Command::new("no-such-program.exe"), 5), Said::Missing);
        assert!(matches!(cmd("echo hi"), Said::Text(t) if t.trim() == "hi"));
        assert_eq!(cmd("exit 3"), Said::Failed);
        assert_eq!(script("relative.cmd", 5), Said::Missing);
    }
}
