//! Where the mouse was pressed last, while somebody wants to know. The menu of a tray icon belongs to
//! another program, and only this tells choosing from it apart from clicking somewhere else.
use std::sync::atomic::{AtomicU32, AtomicU64, Ordering::SeqCst};
use windows::Win32::Foundation::*;
use windows::Win32::System::Threading::GetCurrentThreadId;
use windows::Win32::UI::WindowsAndMessaging::*;

/// The program under the press, with a bit that says there was one.
static LAST: AtomicU64 = AtomicU64::new(0);
static THREAD: AtomicU32 = AtomicU32::new(0);
const PRESSED: u64 = 1 << 32;

unsafe extern "system" fn hook(code: i32, w: WPARAM, l: LPARAM) -> LRESULT {
    unsafe {
        if code == HC_ACTION as i32 && matches!(w.0 as u32, WM_LBUTTONDOWN | WM_RBUTTONDOWN | WM_MBUTTONDOWN) {
            let at = (*(l.0 as *const MSLLHOOKSTRUCT)).pt;
            LAST.store(PRESSED | crate::wins::pid(WindowFromPoint(at)) as u64, SeqCst);
        }
        CallNextHookEx(None, code, w, l)
    }
}
/// Begin to watch, forgetting what was before.
pub fn watch() {
    LAST.store(0, SeqCst);
    if THREAD.load(SeqCst) != 0 {
        return;
    }
    let (tx, rx) = std::sync::mpsc::channel();
    crate::util::thread("clicks", move || unsafe {
        let mut m = MSG::default();
        // The thread needs a queue before anyone can tell it to stop.
        let _ = PeekMessageW(&mut m, None, 0, 0, PM_NOREMOVE);
        THREAD.store(GetCurrentThreadId(), SeqCst);
        let _ = tx.send(());
        let Ok(h) = SetWindowsHookExW(WH_MOUSE_LL, Some(hook), None, 0) else { return THREAD.store(0, SeqCst) };
        while GetMessageW(&mut m, None, 0, 0).as_bool() {}
        let _ = UnhookWindowsHookEx(h);
    });
    let _ = rx.recv_timeout(std::time::Duration::from_secs(1));
}
pub fn stop() {
    let t = THREAD.swap(0, SeqCst);
    if t != 0 {
        let _ = unsafe { PostThreadMessageW(t, WM_QUIT, WPARAM(0), LPARAM(0)) };
    }
}
/// The program whose window was pressed last.
pub fn last() -> Option<u32> {
    let l = LAST.load(SeqCst);
    (l & PRESSED != 0).then_some(l as u32)
}
