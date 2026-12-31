//! Swaps Windows' taskbar and wallpaper for ours, and always puts them back.
use crate::data::*;
use std::sync::atomic::{AtomicBool, Ordering::*};
use windows::{core::*, Win32::{Foundation::*, System::Com::*, UI::{Shell::*, WindowsAndMessaging::*}}};
static ON: AtomicBool = AtomicBool::new(false); static PEEK: AtomicBool = AtomicBool::new(false);
fn file() -> std::path::PathBuf { dir().join("put-back.txt") }
pub fn peeking() -> bool { PEEK.load(Relaxed) }
pub unsafe fn is_tray(h: HWND) -> bool { let mut c = [0u16; 32]; let n = GetClassNameW(h, &mut c); matches!(String::from_utf16_lossy(&c[..n as usize]).as_str(), "Shell_TrayWnd" | "Shell_SecondaryTrayWnd") }
unsafe fn trays(show: bool) { unsafe extern "system" fn f(h: HWND, l: LPARAM) -> BOOL { if is_tray(h) { let _ = ShowWindow(h, if l.0 != 0 { SW_SHOWNOACTIVATE } else { SW_HIDE }); } TRUE } let _ = EnumWindows(Some(f), LPARAM(show as isize)); }
unsafe fn state(set: Option<usize>) -> usize { let mut a = APPBARDATA { cbSize: size_of::<APPBARDATA>() as u32, ..Default::default() }; a.hWnd = FindWindowW(w!("Shell_TrayWnd"), None).unwrap_or_default(); match set { Some(s) => { a.lParam = LPARAM(s as isize); SHAppBarMessage(ABM_SETSTATE, &mut a) } None => SHAppBarMessage(ABM_GETSTATE, &mut a) } }
pub unsafe fn hide_again(h: HWND) { if ON.load(Relaxed) && !peeking() && is_tray(h) && IsWindowVisible(h).as_bool() { let _ = ShowWindow(h, SW_HIDE); } }
pub unsafe fn rehide() { if ON.load(Relaxed) && !peeking() { if state(None) & ABS_AUTOHIDE as usize == 0 { state(Some(ABS_AUTOHIDE as usize)); } trays(false) } }
pub unsafe fn peek() { let p = !peeking(); PEEK.store(p, Relaxed); let s = state(None); let a = ABS_AUTOHIDE as usize; state(Some(if p { s & !a } else { s | a })); trays(p) }
pub unsafe fn begin() -> Result<()> { let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED); let d: IDesktopWallpaper = CoCreateInstance(&DesktopWallpaper, None, CLSCTX_ALL)?;
    if !file().exists() { let mut t = format!("{}\n{}\n", state(None), d.GetPosition()?.0); for i in 0..d.GetMonitorDevicePathCount()? { let m = d.GetMonitorDevicePathAt(i)?; if let Ok(p) = d.GetWallpaper(m) { t += &format!("{}|{}\n", m.to_string().unwrap_or_default(), p.to_string().unwrap_or_default()) } } std::fs::write(file(), t).map_err(|_| Error::from(E_FAIL))? }
    let pic = dir().join("ripple-centred.png"); if !pic.exists() { let _ = std::fs::write(&pic, include_bytes!("../assets/ripple.png")); } let w = wide(&pic.to_string_lossy()); let _ = d.SetPosition(DWPOS_FILL); let _ = d.SetWallpaper(PCWSTR::null(), PCWSTR(w.as_ptr())); ON.store(true, Relaxed); state(Some(ABS_AUTOHIDE as usize)); trays(false); if sh().cursor { crate::cursor::on(); } Ok(()) }
pub unsafe fn end() { ON.store(false, Relaxed); crate::cursor::off(); let Ok(t) = std::fs::read_to_string(file()) else { return }; let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED); let mut l = t.lines(); trays(true); state(Some(l.next().and_then(|s| s.parse().ok()).unwrap_or(0)));
    if let Ok(d) = CoCreateInstance::<_, IDesktopWallpaper>(&DesktopWallpaper, None, CLSCTX_ALL) { let p = l.next().and_then(|s| s.parse().ok()).unwrap_or(4); for x in l { if let Some((m, p)) = x.split_once('|') { if !p.is_empty() { let (m, p) = (wide(m), wide(p)); let _ = d.SetWallpaper(PCWSTR(m.as_ptr()), PCWSTR(p.as_ptr())); } } } let _ = d.SetPosition(DESKTOP_WALLPAPER_POSITION(p)); } let _ = std::fs::remove_file(file()); }
