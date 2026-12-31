//! Right-clicks on the desktop while its icons are showing. An icon keeps Windows' own menu; empty space opens ours.
//! The mouse is only watched while icons are showing, and only right-clicks on the desktop are looked at.
use crate::data::*;
use std::sync::{atomic::{AtomicBool, AtomicIsize, AtomicU32, Ordering::*}, mpsc::*, Mutex};
use windows::Win32::{Foundation::*, System::{Com::*, LibraryLoader::GetModuleHandleW, Threading::GetCurrentThreadId}, UI::{Accessibility::*, Input::KeyboardAndMouse::*, WindowsAndMessaging::*}};
const TAG: usize = 0x5249_5051;
static LIST: AtomicIsize = AtomicIsize::new(0); static THREAD: AtomicU32 = AtomicU32::new(0); static HELD: AtomicBool = AtomicBool::new(false);
static ASK: Mutex<Option<Sender<(bool, POINT)>>> = Mutex::new(None);
/// True on an icon, false on empty desktop, nothing when Windows won't say.
pub unsafe fn on_icon(p: POINT) -> Option<bool> {
    let (mut a, mut v): (Option<IAccessible>, _) = (None, Default::default()); AccessibleObjectFromPoint(p, &mut a, &mut v).ok()?;
    let role = i32::try_from(&a?.get_accRole(&v).ok()?).ok()?;
    match role as u32 { ROLE_SYSTEM_LISTITEM => Some(true), ROLE_SYSTEM_LIST => Some(false), _ => None }
}
/// Gives Windows back a click we held on to.
unsafe fn replay(down: bool) {
    let swap = GetSystemMetrics(SM_SWAPBUTTON) != 0;
    let f = match (down, swap) { (true, false) => MOUSEEVENTF_RIGHTDOWN, (false, false) => MOUSEEVENTF_RIGHTUP, (true, true) => MOUSEEVENTF_LEFTDOWN, (false, true) => MOUSEEVENTF_LEFTUP };
    SendInput(&[INPUT { r#type: INPUT_MOUSE, Anonymous: INPUT_0 { mi: MOUSEINPUT { dwFlags: f, dwExtraInfo: TAG, ..Default::default() } } }], size_of::<INPUT>() as i32);
}
/// Lets the menu take the keyboard, so a click elsewhere closes it.
pub unsafe fn nudge() { SendInput(&[INPUT { r#type: INPUT_MOUSE, Anonymous: INPUT_0 { mi: MOUSEINPUT { dwExtraInfo: TAG, ..Default::default() } } }], size_of::<INPUT>() as i32); }
fn answer(r: Receiver<(bool, POINT)>) { unsafe {
    let _ = CoInitializeEx(None, COINIT_MULTITHREADED); let mut ours = false;
    while let Ok((down, p)) = r.recv() { if down { ours = on_icon(p) == Some(false); if !ours { replay(true) } } else if ours { let _ = PostMessageW(Some(hw(sh().host)), WM_DESKMENU, WPARAM(p.x as isize as usize), LPARAM(p.y as isize)); } else { replay(false) } }
    CoUninitialize() } }
unsafe extern "system" fn hook(code: i32, w: WPARAM, l: LPARAM) -> LRESULT {
    let m = w.0 as u32;
    if code == HC_ACTION as i32 && (m == WM_RBUTTONDOWN || m == WM_RBUTTONUP) { let k = &*(l.0 as *const MSLLHOOKSTRUCT); if k.dwExtraInfo != TAG {
        let ours = if m == WM_RBUTTONDOWN { let o = WindowFromPoint(k.pt).0 as isize == LIST.load(Relaxed); HELD.store(o, Relaxed); o } else { HELD.swap(false, Relaxed) };
        if ours && ASK.lock().is_ok_and(|a| a.as_ref().is_some_and(|a| a.send((m == WM_RBUTTONDOWN, k.pt)).is_ok())) { return LRESULT(1) } } }
    CallNextHookEx(None, code, w, l)
}
/// Starts watching right-clicks on the desktop's icon list, or stops when there is none.
pub fn watch(list: isize) {
    let was = LIST.swap(list, Relaxed); if (was != 0) == (list != 0) { return }
    if list == 0 { unsafe { let _ = PostThreadMessageW(THREAD.load(Relaxed), WM_QUIT, WPARAM(0), LPARAM(0)); } return }
    let (t, r) = channel(); *ASK.lock().unwrap() = Some(t); std::thread::spawn(move || answer(r)); let (up, ready) = channel();
    let _ = std::thread::Builder::new().stack_size(256 * 1024).spawn(move || unsafe { let mut m = MSG::default(); let _ = PeekMessageW(&mut m, None, 0, 0, PM_NOREMOVE); THREAD.store(GetCurrentThreadId(), Relaxed); let _ = up.send(()); let h = SetWindowsHookExW(WH_MOUSE_LL, Some(hook), GetModuleHandleW(None).ok().map(|m| m.into()), 0); while GetMessageW(&mut m, None, 0, 0).0 > 0 {} if let Ok(h) = h { let _ = UnhookWindowsHookEx(h); } });
    let _ = ready.recv();
}
