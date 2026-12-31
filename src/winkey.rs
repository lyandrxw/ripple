//! A tap of the Windows key alone opens our search. Every Win+something shortcut passes straight through.
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering::*};
use windows::Win32::{Foundation::*, UI::{Input::KeyboardAndMouse::*, Shell::*, WindowsAndMessaging::*}};
pub const SPARE: u16 = 0xE8; const TAG: usize = 0x5249_5050;
static DOWN: AtomicBool = AtomicBool::new(false); static ALONE: AtomicBool = AtomicBool::new(false); static LAST: AtomicU32 = AtomicU32::new(0);
fn key(v: u16, up: bool) -> INPUT { let ext = if v == VK_LWIN.0 || v == VK_RWIN.0 { KEYEVENTF_EXTENDEDKEY } else { Default::default() }; INPUT { r#type: INPUT_KEYBOARD, Anonymous: INPUT_0 { ki: KEYBDINPUT { wVk: VIRTUAL_KEY(v), dwFlags: ext | if up { KEYEVENTF_KEYUP } else { Default::default() }, dwExtraInfo: TAG, ..Default::default() } } } }
/// In a full-screen game or video the key keeps its normal job.
unsafe fn fullscreen() -> bool { matches!(SHQueryUserNotificationState(), Ok(QUNS_BUSY | QUNS_RUNNING_D3D_FULL_SCREEN | QUNS_PRESENTATION_MODE)) }
unsafe extern "system" fn hook(code: i32, w: WPARAM, l: LPARAM) -> LRESULT { if code == HC_ACTION as i32 { let k = &*(l.0 as *const KBDLLHOOKSTRUCT); if k.dwExtraInfo != TAG { let v = k.vkCode as u16; let win = v == VK_LWIN.0 || v == VK_RWIN.0; let down = matches!(w.0 as u32, WM_KEYDOWN | WM_SYSKEYDOWN); match (win, down) {
    // after a lock screen the release can go missing, so an old press never counts
    (true, true) => { if !DOWN.swap(true, Relaxed) || k.time.wrapping_sub(LAST.load(Relaxed)) > 1500 { ALONE.store(![VK_CONTROL, VK_SHIFT, VK_MENU].iter().any(|m| GetAsyncKeyState(m.0 as i32) < 0), Relaxed) } LAST.store(k.time, Relaxed) }
    (false, true) => ALONE.store(false, Relaxed),
    (true, false) => if DOWN.swap(false, Relaxed) && ALONE.load(Relaxed) && !fullscreen() { SendInput(&[key(SPARE, false), key(SPARE, true), key(v, true)], size_of::<INPUT>() as i32); return LRESULT(1) },
    _ => {} } } } CallNextHookEx(None, code, w, l) }
pub fn start() -> bool { let (t, r) = std::sync::mpsc::channel(); let _ = std::thread::Builder::new().stack_size(256 * 1024).spawn(move || unsafe { let _ = SetThreadPriority(GetCurrentThread(), THREAD_PRIORITY_HIGHEST); let h = SetWindowsHookExW(WH_KEYBOARD_LL, Some(hook), windows::Win32::System::LibraryLoader::GetModuleHandleW(None).ok().map(|m| m.into()), 0); let _ = t.send(h.is_ok()); if h.is_ok() { let mut m = MSG::default(); while GetMessageW(&mut m, None, 0, 0).0 > 0 {} } }); r.recv().unwrap_or(false) }
use windows::Win32::System::Threading::*;
