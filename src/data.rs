//! What the bar knows: pinned apps, open windows, icons, memory, music.
use std::{collections::HashMap, path::PathBuf, sync::{Arc, Mutex, LazyLock, atomic::{AtomicBool, Ordering::Relaxed}}, time::Instant};
use windows::{core::*, Win32::{Foundation::*, Graphics::{Dwm::*, Gdi::*, Imaging::*}, Storage::FileSystem::*, System::{Com::*, ProcessStatus::*, StationsAndDesktops::*, SystemInformation::*, Threading::*, WinRT::*}, UI::{Shell::{*, PropertiesSystem::*}, WindowsAndMessaging::*}}};

#[derive(Clone)] pub struct Pin { pub name: String, pub id: String, pub exes: Vec<String>, pub pic: Option<String> }
#[derive(Clone)] pub struct Win { pub h: isize, pub title: String, pub exe: String, pub path: String, pub key: String }
#[derive(Clone)] pub struct Entry { pub icon: String, pub name: String, pub id: Option<String>, pub wins: Vec<Win>, pub key: String }
#[derive(Clone, Default)] pub struct Media { pub title: String, pub artist: String, pub playing: bool, pub pos: f64, pub dur: f64, pub at: Option<Instant>, pub art: Option<Arc<Vec<u8>>> }
#[derive(Default)] pub struct Shared { pub cursor: bool, pub total: f32, pub tasks: Vec<(String, bool)>, pub flow: crate::more::Flow, pub disks: Vec<(String, u64, u64)>, pub start: bool, pub pins: Vec<Pin>, pub size: f32, pub wins: Vec<Win>, pub fg: isize, pub end: Option<Instant>, pub icons: HashMap<String, Option<Arc<Vec<u8>>>>, pub index: Vec<(String, String)>, pub media: Option<Media>, pub quick: crate::quick::Quick, pub wids: Vec<crate::widgets::Wid>, pub host: isize, pub city: Option<(String, f64, f64)>, pub places: (String, Vec<(String, String)>), pub weather: Option<crate::widgets::Weather>, pub vitals: crate::widgets::Vitals, pub bars: Vec<isize>, pub main: isize, pub test: bool }
pub static S: LazyLock<Mutex<Shared>> = LazyLock::new(Default::default);
pub fn sh() -> std::sync::MutexGuard<'static, Shared> { S.lock().unwrap_or_else(|e| e.into_inner()) }
pub const WM_REFRESH: u32 = WM_APP + 1; pub const WM_REDRAW: u32 = WM_APP + 2; pub const WM_SEARCH: u32 = WM_APP + 3; pub const WM_APPBAR: u32 = WM_APP + 4; pub const WM_CLOCKZ: u32 = WM_APP + 5; pub const WM_CARDS: u32 = WM_APP + 9; pub const WM_REHIDE: u32 = WM_APP + 10; pub const WM_VEIL: u32 = WM_APP + 16; pub const WM_TASK: u32 = WM_APP + 17; pub const WM_CARRY: u32 = WM_APP + 18; pub const WM_DESKMENU: u32 = WM_APP + 19; pub const WM_RELAY: u32 = WM_APP + 11; pub const WM_WEATHER: u32 = WM_APP + 12; pub const WM_CITY: u32 = WM_APP + 13; pub const WM_OPEN: u32 = WM_APP + 14; pub const WM_WIDGET: u32 = WM_APP + 15;
pub const ICON: i32 = 96; pub const ART: u32 = 256;
pub fn hw(h: isize) -> HWND { HWND(h as *mut _) }
/// The bar on the screen under a point.
pub unsafe fn bar_at(p: POINT) -> Option<HWND> { let b = sh().bars.clone(); let m = MonitorFromPoint(p, MONITOR_DEFAULTTONEAREST); b.iter().copied().find(|b| MonitorFromWindow(hw(*b), MONITOR_DEFAULTTONEAREST) == m).or(b.first().copied()).map(hw) }
pub fn post_all(m: u32) { let (mut b, h) = { let s = sh(); (s.bars.clone(), s.host) }; if h != 0 && matches!(m, WM_REDRAW | WM_CLOCKZ | WM_REFRESH) { b.push(h) } for h in b { unsafe { let _ = PostMessageW(Some(hw(h)), m, WPARAM(0), LPARAM(0)); } } }
pub fn dir() -> PathBuf { std::env::current_exe().unwrap().parent().unwrap().to_path_buf() }
pub fn wide(s: &str) -> Vec<u16> { s.encode_utf16().chain([0]).collect() }

const DEFAULTS: &str = "\
# size 1.0 is the normal bar; 0.85 is smaller
size = 1.0
";
/// Common apps. A first run pins the ones this PC has.
const APPS: &[&str] = &[
    "Files | Microsoft.Windows.Explorer | explorer.exe",
    "Firefox | 308046B0AF4A39CB | firefox.exe",
    "Chrome | Chrome | chrome.exe",
    "Edge | MSEdge | msedge.exe",
    "Spotify | %APPDATA%\\Spotify\\Spotify.exe | spotify.exe",
    "Discord | com.squirrel.Discord.Discord | discord.exe",
    "Cursor | Anysphere.Cursor | cursor.exe | %LOCALAPPDATA%\\Programs\\cursor\\Cursor.exe",
    "VS Code | Microsoft.VisualStudioCode | code.exe",
    "Blender | {6D809377-6AF0-444B-8957-A3773F02200E}\\Blender Foundation\\Blender 5.3\\blender-launcher.exe | blender.exe",
    "DaVinci Resolve | {6D809377-6AF0-444B-8957-A3773F02200E}\\Blackmagic Design\\DaVinci Resolve\\Resolve.exe | resolve.exe",
    "Steam | {7C5A40EF-A0FB-4BFC-874A-C0F2E0B9FA8E}\\Steam\\Steam.exe | steam.exe,steamwebhelper.exe",
    "OBS Studio | {6D809377-6AF0-444B-8957-A3773F02200E}\\obs-studio\\bin\\64bit\\obs64.exe | obs64.exe",
    "Telegram | Telegram.TelegramDesktop | telegram.exe",
    "Terminal | Microsoft.WindowsTerminal_8wekyb3d8bbwe!App | windowsterminal.exe",
    "Settings | windows.immersivecontrolpanel_cw5n1h2txyewy!microsoft.windows.immersivecontrolpanel | systemsettings.exe",
];
unsafe fn installed(id: &str) -> bool { let w = wide(&target(id)); SHCreateItemFromParsingName::<_, _, IShellItem>(PCWSTR(w.as_ptr()), None).is_ok() }
fn first_run() -> String {
    let env = |t: &str| ["LOCALAPPDATA", "APPDATA"].iter().fold(t.to_string(), |d, k| d.replace(&format!("%{k}%"), &std::env::var(k).unwrap_or_default()));
    let pins = std::thread::spawn(move || unsafe { let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED); let v: Vec<String> = APPS.iter().map(|a| env(a)).filter(|a| a.split('|').nth(1).is_some_and(|id| installed(id.trim()))).map(|a| format!("pin = {a}\n")).collect(); CoUninitialize(); v.concat() }).join().unwrap_or_default();
    format!("{DEFAULTS}{pins}")
}
pub fn load() {
    let p = dir().join("settings.txt"); let t = std::fs::read_to_string(&p).unwrap_or_else(|_| { let d = first_run(); let _ = std::fs::write(&p, &d); d });
    let mut s = sh(); s.size = 1.0; s.cursor = true; s.pins.clear();
    for l in t.lines() { let Some((k, v)) = l.split_once('=') else { continue }; match k.trim() {
        "start" => s.start = v.trim() == "yes",
        "cursor" => s.cursor = v.trim() != "no",
        "size" => s.size = v.trim().parse::<f32>().unwrap_or(1.0).clamp(0.6, 1.6),
        "pin" => { let f: Vec<&str> = v.split('|').map(str::trim).collect(); if f.len() >= 3 { s.pins.push(Pin { name: f[0].into(), id: f[1].into(), exes: f[2].split(',').map(|e| e.trim().to_lowercase()).collect(), pic: f.get(3).map(|p| p.to_string()) }) } }
        _ => {} } }
}
/// Makes Windows' own startup list match the setting. Returns what the list now says.
pub fn startup() -> bool { use windows::Win32::System::Registry::*; unsafe { let (k, n) = (w!("Software\\Microsoft\\Windows\\CurrentVersion\\Run"), w!("Ripple")); if sh().start { let v = wide(&format!("\"{}\"", std::env::current_exe().unwrap().display())); let _ = RegSetKeyValueW(HKEY_CURRENT_USER, k, n, REG_SZ.0, Some(v.as_ptr() as _), v.len() as u32 * 2); } else { let _ = RegDeleteKeyValueW(HKEY_CURRENT_USER, k, n); } RegGetValueW(HKEY_CURRENT_USER, k, n, RRF_RT_REG_SZ, None, None, None).is_ok() } }
pub fn save() { let s = sh(); let mut t = format!("# size 1.0 is the normal bar; 0.85 is smaller\nsize = {}\n# start = yes opens Ripple when you sign in\nstart = {}\n# cursor = no keeps the Windows pointer\ncursor = {}\n", s.size, if s.start { "yes" } else { "no" }, if s.cursor { "yes" } else { "no" }); for p in &s.pins { t += &format!("pin = {} | {} | {}{}\n", p.name, p.id, p.exes.join(","), p.pic.as_ref().map_or(String::new(), |p| format!(" | {p}"))) } let _ = std::fs::write(dir().join("settings.txt"), t); }

pub fn proc_path(pid: u32) -> Option<String> { unsafe { let h = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid).ok()?; let mut b = [0u16; 600]; let mut n = 600; let r = QueryFullProcessImageNameW(h, PROCESS_NAME_WIN32, PWSTR(b.as_mut_ptr()), &mut n); let _ = CloseHandle(h); r.ok()?; Some(String::from_utf16_lossy(&b[..n as usize])) } }
pub fn target(id: &str) -> String { if id.starts_with("shell:") || id.as_bytes().get(1) == Some(&b':') { id.into() } else { format!("shell:AppsFolder\\{id}") } }
unsafe fn app_id(pid: u32) -> Option<String> { let h = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid).ok()?; let mut b = [0u16; 300]; let mut n = 300; let r = windows::Win32::Storage::Packaging::Appx::GetApplicationUserModelId(h, &mut n, Some(PWSTR(b.as_mut_ptr()))); let _ = CloseHandle(h); (r.0 == 0 && n > 1).then(|| String::from_utf16_lossy(&b[..n as usize - 1])) }
fn stem(p: &str) -> String { p.rsplit('\\').next().unwrap_or(p).to_lowercase() }
unsafe fn aumid(h: HWND) -> Option<String> { let ps: IPropertyStore = SHGetPropertyStoreForWindow(h).ok()?; let k = PROPERTYKEY { fmtid: GUID::from_u128(0x9F4C2855_9F79_4B39_A8D0_E1D42DE1D5F3), pid: 5 }; let v = ps.GetValue(&k).ok()?; let s = v.to_string(); (!s.is_empty()).then_some(s) }
fn describe(path: &str) -> Option<String> { unsafe { let w = wide(path); let n = GetFileVersionInfoSizeW(PCWSTR(w.as_ptr()), None); if n == 0 { return None } let mut b = vec![0u8; n as usize]; GetFileVersionInfoW(PCWSTR(w.as_ptr()), None, n, b.as_mut_ptr() as _).ok()?;
    let (mut p, mut l) = (std::ptr::null_mut(), 0u32); if !VerQueryValueW(b.as_ptr() as _, w!("\\VarFileInfo\\Translation"), &mut p, &mut l).as_bool() || l < 4 { return None } let t = *(p as *const [u16; 2]);
    let q = wide(&format!("\\StringFileInfo\\{:04x}{:04x}\\FileDescription", t[0], t[1])); if !VerQueryValueW(b.as_ptr() as _, PCWSTR(q.as_ptr()), &mut p, &mut l).as_bool() || l < 2 { return None }
    let s = String::from_utf16_lossy(std::slice::from_raw_parts(p as *const u16, l as usize - 1)); let s = s.trim_matches(['\0', ' ']).to_string(); (!s.is_empty()).then_some(s) } }
unsafe extern "system" fn each(h: HWND, l: LPARAM) -> BOOL { let v = &mut *(l.0 as *mut Vec<Win>);
    if !IsWindowVisible(h).as_bool() || GetWindow(h, GW_OWNER).is_ok_and(|o| !o.is_invalid()) { return TRUE }
    let ex = GetWindowLongW(h, GWL_EXSTYLE) as u32; if ex & (WS_EX_TOOLWINDOW.0 | WS_EX_NOACTIVATE.0 | WS_EX_TRANSPARENT.0) != 0 { return TRUE }
    let mut c = 0u32; let _ = DwmGetWindowAttribute(h, DWMWA_CLOAKED, &mut c as *mut _ as _, 4); if c != 0 { return TRUE }
    let mut t = [0u16; 200]; let n = GetWindowTextW(h, &mut t); if n == 0 { return TRUE }
    let mut cl = [0u16; 64]; let cn = GetClassNameW(h, &mut cl); let class = String::from_utf16_lossy(&cl[..cn as usize]);
    let mut pid = 0; GetWindowThreadProcessId(h, Some(&mut pid)); let Some(path) = proc_path(pid) else { return TRUE }; let exe = stem(&path);
    if exe == "textinputhost.exe" || (exe == "explorer.exe" && class != "CabinetWClass") || (pid == GetCurrentProcessId() && class != "RippleDummy") { return TRUE }
    let key = if exe == "applicationframehost.exe" { aumid(h).map(|a| format!("shell:AppsFolder\\{a}")).unwrap_or(path.clone()) } else if path.contains("\\WindowsApps\\") { app_id(pid).map(|a| format!("shell:AppsFolder\\{a}")).unwrap_or(path.clone()) } else { path.clone() };
    v.push(Win { h: h.0 as isize, title: String::from_utf16_lossy(&t[..n as usize]), exe, path, key }); TRUE }
pub fn scan() { unsafe { let mut v: Vec<Win> = vec![]; let l = LPARAM(&mut v as *mut _ as isize); let _ = EnumWindows(Some(each), l);
    if sh().test { if let Ok(d) = OpenDesktopW(w!("default"), DESKTOP_CONTROL_FLAGS(0), false, DESKTOP_READOBJECTS.0 | DESKTOP_ENUMERATE.0) { let _ = EnumDesktopWindows(Some(d), Some(each), l); let _ = CloseDesktop(d); } }
    v.sort_by_key(|w| w.h); let f = GetForegroundWindow(); let mut p = 0; GetWindowThreadProcessId(f, Some(&mut p)); let mut s = sh(); if p != GetCurrentProcessId() { s.fg = f.0 as isize } s.wins = v; } }
pub fn entries() -> Vec<Entry> { let (pins, wins) = { let s = sh(); (s.pins.clone(), s.wins.clone()) }; let mut used = vec![false; wins.len()];
    let mut out: Vec<Entry> = pins.iter().map(|p| { let w = wins.iter().enumerate().filter(|(_, w)| p.exes.contains(&w.exe)).map(|(i, w)| { used[i] = true; w.clone() }).collect(); let id = target(&p.id); Entry { icon: p.pic.clone().unwrap_or(id.clone()), name: p.name.clone(), id: Some(id), wins: w, key: p.id.clone() } }).collect();
    for (i, w) in wins.iter().enumerate() { if used[i] { continue } if let Some(e) = out.iter_mut().skip(pins.len()).find(|e| e.key == w.key) { e.wins.push(w.clone()) } else {
        let name = if w.exe == "applicationframehost.exe" { w.title.clone() } else { describe(&w.path).unwrap_or_else(|| w.exe.trim_end_matches(".exe").into()) }; out.push(Entry { icon: w.key.clone(), name, id: None, wins: vec![w.clone()], key: w.key.clone() }) } } out }

/// Makes the next few icon loads fail, so the self-test can prove they are tried again.
pub static MISS: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
/// Windows can refuse an icon while it is busy, or hand back an empty one. Neither counts as an answer.
unsafe fn load_icon(k: &str) -> Option<Vec<u8>> {
    use std::sync::atomic::Ordering::SeqCst;
    if MISS.try_update(SeqCst, SeqCst, |n| n.checked_sub(1)).is_ok() { return None }
    let seen = |v: &Vec<u8>| v.chunks_exact(4).any(|p| p[3] > 0);
    icon_px(k).ok().filter(seen).or_else(|| if k.ends_with("Microsoft.Windows.Explorer") { exe_icon("C:\\Windows\\explorer.exe") } else { None })
}
/// Icon pixels for a shell path, loaded off the bar's thread and tried again for about a minute if that fails.
pub fn icon(key: &str) -> Option<Arc<Vec<u8>>> { let mut s = sh(); if let Some(i) = s.icons.get(key) { return i.clone() } s.icons.insert(key.into(), None); drop(s); let k = key.to_string();
    std::thread::spawn(move || unsafe { let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED); for wait in [200, 500, 1000, 2000, 5000, 10000, 20000, 30000, 0] { if let Some(p) = load_icon(&k) { sh().icons.insert(k, Some(Arc::new(p))); post_all(WM_REDRAW); break } std::thread::sleep(std::time::Duration::from_millis(wait)) } CoUninitialize(); }); None }
/// The shell frames icons it only knows in small sizes, so a program's own icon is read directly.
unsafe fn exe_icon(k: &str) -> Option<Vec<u8>> { let w = wide(k); let mut name = [0u16; 260]; if w.len() > 260 { return None } name[..w.len()].copy_from_slice(&w); let mut ic = [HICON::default()]; if PrivateExtractIconsW(&name, 0, ICON, ICON, Some(&mut ic), None, 0) != 1 || ic[0].is_invalid() { return None } let bi = BITMAPINFO { bmiHeader: BITMAPINFOHEADER { biSize: 40, biWidth: ICON, biHeight: -ICON, biPlanes: 1, biBitCount: 32, ..Default::default() }, ..Default::default() }; let dc = CreateCompatibleDC(None); let mut b = std::ptr::null_mut(); let m = CreateDIBSection(Some(dc), &bi, DIB_RGB_COLORS, &mut b, None, 0).ok()?; let old = SelectObject(dc, m.into()); let ok = DrawIconEx(dc, 0, 0, ic[0], ICON, ICON, 0, None, DI_NORMAL).is_ok(); let _ = GdiFlush(); let v = std::slice::from_raw_parts(b as *const u8, (ICON * ICON * 4) as usize).to_vec(); SelectObject(dc, old); let _ = DeleteObject(m.into()); let _ = DeleteDC(dc); let _ = DestroyIcon(ic[0]); (ok && v.chunks_exact(4).any(|p| p[3] > 0)).then_some(v) }
unsafe fn icon_px(k: &str) -> Result<Vec<u8>> { if k.as_bytes().get(1) == Some(&b':') && k.to_lowercase().ends_with(".exe") { if let Some(v) = exe_icon(k) { return Ok(v) } } let w = wide(k); let f: IShellItemImageFactory = SHCreateItemFromParsingName(PCWSTR(w.as_ptr()), None)?; let b = f.GetImage(SIZE { cx: ICON, cy: ICON }, SIIGBF_ICONONLY | SIIGBF_BIGGERSIZEOK)?;
    let mut o = BITMAP::default(); GetObjectW(b.into(), size_of::<BITMAP>() as i32, Some(&mut o as *mut _ as _)); let (iw, ih) = (o.bmWidth, o.bmHeight.abs()); let mut px = vec![0u8; (iw * ih * 4) as usize];
    let mut bi = BITMAPINFO { bmiHeader: BITMAPINFOHEADER { biSize: 40, biWidth: iw, biHeight: -ih, biPlanes: 1, biBitCount: 32, ..Default::default() }, ..Default::default() }; let dc = GetDC(None); GetDIBits(dc, b, 0, ih as u32, Some(px.as_mut_ptr() as _), &mut bi, DIB_RGB_COLORS); ReleaseDC(None, dc); let _ = DeleteObject(b.into());
    if iw == ICON && ih == ICON { return Ok(px) }
    let wic: IWICImagingFactory = CoCreateInstance(&CLSID_WICImagingFactory, None, CLSCTX_INPROC_SERVER)?; let s = wic.CreateBitmapFromMemory(iw as u32, ih as u32, &GUID_WICPixelFormat32bppPBGRA, iw as u32 * 4, &px)?; let c = wic.CreateBitmapScaler()?; c.Initialize(&s, ICON as u32, ICON as u32, WICBitmapInterpolationModeFant)?; let mut r = vec![0u8; (ICON * ICON * 4) as usize]; c.CopyPixels(std::ptr::null(), ICON as u32 * 4, &mut r)?; Ok(r) }

pub struct Mem { pub icon: String, pub mb: f64, pub wins: Vec<isize> }
pub fn memory() -> (f64, Vec<Mem>) { unsafe { let mut st = MEMORYSTATUSEX { dwLength: size_of::<MEMORYSTATUSEX>() as u32, ..Default::default() }; let _ = GlobalMemoryStatusEx(&mut st); let mut ids = vec![0u32; 4096]; let mut n = 0; let _ = EnumProcesses(ids.as_mut_ptr(), 16384, &mut n); let mut m: HashMap<String, (f64, String)> = HashMap::new();
    for &p in &ids[..n as usize / 4] { if p == GetCurrentProcessId() { continue } let Some(path) = proc_path(p) else { continue }; if path.to_lowercase().starts_with("c:\\windows\\") { continue } let Ok(h) = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, p) else { continue }; let mut c = PROCESS_MEMORY_COUNTERS_EX2 { cb: size_of::<PROCESS_MEMORY_COUNTERS_EX2>() as u32, ..Default::default() }; if K32GetProcessMemoryInfo(h, &mut c as *mut _ as _, c.cb).as_bool() { let e = m.entry(stem(&path)).or_insert((0., path)); e.0 += c.PrivateWorkingSetSize as f64 / 1048576. } let _ = CloseHandle(h); }
    let es = entries(); let mut v: Vec<Mem> = m.into_iter().map(|(exe, (mb, path))| { let pin = { sh().pins.iter().find(|p| p.exes.contains(&exe)).cloned() }; let wins = es.iter().flat_map(|e| &e.wins).filter(|w| w.exe == exe).map(|w| w.h).collect(); match pin { Some(p) => Mem { icon: p.pic.unwrap_or(target(&p.id)), mb, wins }, None => Mem { icon: path, mb, wins } } }).collect();
    v.sort_by(|a, b| b.mb.total_cmp(&a.mb)); v.truncate(5); (st.ullAvailPhys as f64 / 1073741824., v) } }

pub fn build_index() { std::thread::spawn(|| unsafe { let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED); let mut v = vec![]; let r: Result<()> = (|| { let f: IShellItem = SHGetKnownFolderItem(&FOLDERID_AppsFolder, KF_FLAG_DEFAULT, None)?; let e: IEnumShellItems = f.BindToHandler(None, &BHID_EnumItems)?; loop { let mut a = [None]; let mut n = 0; e.Next(&mut a, Some(&mut n))?; let Some(i) = a[0].take() else { break }; if n == 0 { break } let g = |k| -> Result<String> { let p = i.GetDisplayName(k)?; let s = p.to_string().unwrap_or_default(); CoTaskMemFree(Some(p.0 as _)); Ok(s) }; if let (Ok(n), Ok(p)) = (g(SIGDN_NORMALDISPLAY), g(SIGDN_PARENTRELATIVEPARSING)) { if !p.starts_with("http") { v.push((n, format!("shell:AppsFolder\\{p}"))) } } } Ok(()) })(); let _ = r; if !v.is_empty() { sh().index = v } post_all(WM_REDRAW); CoUninitialize(); }); }
pub fn find(q: &str) -> Vec<(String, String)> { let q = q.to_lowercase(); if q.is_empty() { return vec![] } let s = sh(); let mut v: Vec<(usize, &(String, String))> = s.index.iter().filter_map(|a| { let n = a.0.to_lowercase(); let r = if n.starts_with(&q) { 0 } else if n.split([' ', '-']).any(|w| w.starts_with(&q)) { 1 } else if n.contains(&q) { 2 } else { return None }; let pin = s.pins.iter().any(|p| a.1.ends_with(&p.id)); Some((r * 1000 + if pin { 0 } else { 300 } + n.len(), a)) }).collect(); v.sort_by_key(|a| a.0); let mut seen = std::collections::HashSet::new(); v.retain(|a| seen.insert(&a.1.0)); v.into_iter().take(5).map(|a| a.1.clone()).collect() }

use windows::Media::Control::*;
/// cmd: 0 read, 1 previous, 2 play or pause, 3 next
/// Players report in many times a second, so plain rereads (0) are grouped to one a second at most.
pub fn media(cmd: u8) { static WAITING: AtomicBool = AtomicBool::new(false); static LAST: std::sync::Mutex<Option<Instant>> = std::sync::Mutex::new(None); if cmd == 0 && WAITING.swap(true, Relaxed) { return }
    std::thread::spawn(move || unsafe { if cmd == 0 { let ago = LAST.lock().unwrap().map_or(9999, |t| t.elapsed().as_millis() as u64); std::thread::sleep(std::time::Duration::from_millis(1000u64.saturating_sub(ago).max(40))); WAITING.store(false, Relaxed); } *LAST.lock().unwrap() = Some(Instant::now());
        let _ = RoInitialize(RO_INIT_MULTITHREADED); let r = media_get(cmd).ok(); let mut s = sh(); let at = |m: &Media| m.pos + if m.playing { m.at.map_or(0., |t| t.elapsed().as_secs_f64()) } else { 0. }; let ch = match (&s.media, &r) { (None, None) => false, (Some(a), Some(b)) => a.title != b.title || a.artist != b.artist || a.playing != b.playing || a.dur != b.dur || a.art.is_some() != b.art.is_some() || (at(a) - at(b)).abs() > 1.5, _ => true }; s.media = r; drop(s); if ch { post_all(WM_REDRAW) } }); }
unsafe fn media_get(cmd: u8) -> Result<Media> { let m = GlobalSystemMediaTransportControlsSessionManager::RequestAsync()?.join()?; let s = m.GetCurrentSession()?;
    if cmd > 0 { let _ = match cmd { 1 => s.TrySkipPreviousAsync()?, 2 => s.TryTogglePlayPauseAsync()?, _ => s.TrySkipNextAsync()? }.join()?; std::thread::sleep(std::time::Duration::from_millis(250)); }
    let p = s.TryGetMediaPropertiesAsync()?.join()?; let t = s.GetTimelineProperties()?; let playing = s.GetPlaybackInfo()?.PlaybackStatus()? == GlobalSystemMediaTransportControlsSessionPlaybackStatus::Playing; let mut pos = t.Position()?.Duration as f64 / 1e7; let dur = t.EndTime()?.Duration as f64 / 1e7;
    if playing { let f = GetSystemTimeAsFileTime(); let now = ((f.dwHighDateTime as i64) << 32) | f.dwLowDateTime as i64; let d = (now - t.LastUpdatedTime()?.UniversalTime) as f64 / 1e7; if d > 0. && d < 36000. { pos = (pos + d).min(dur) } }
    let title = p.Title()?.to_string(); let old = sh().media.as_ref().filter(|m| m.title == title).and_then(|m| m.art.clone()); let art = old.or_else(|| art(&p).ok().map(Arc::new)); Ok(Media { title, artist: p.Artist()?.to_string(), playing, pos, dur, at: Some(Instant::now()), art }) }
unsafe fn art(p: &GlobalSystemMediaTransportControlsSessionMediaProperties) -> Result<Vec<u8>> { let r = p.Thumbnail()?.OpenReadAsync()?.join()?; let st: IStream = CreateStreamOverRandomAccessStream(&r)?; let w: IWICImagingFactory = CoCreateInstance(&CLSID_WICImagingFactory, None, CLSCTX_INPROC_SERVER)?; let d = w.CreateDecoderFromStream(&st, std::ptr::null(), WICDecodeMetadataCacheOnDemand)?; let f = d.GetFrame(0)?; let (mut iw, mut ih) = (0, 0); f.GetSize(&mut iw, &mut ih)?; let q = iw.min(ih); let c = w.CreateBitmapClipper()?; c.Initialize(&f, &WICRect { X: ((iw - q) / 2) as i32, Y: ((ih - q) / 2) as i32, Width: q as i32, Height: q as i32 })?; let s = w.CreateBitmapScaler()?; s.Initialize(&c, ART, ART, WICBitmapInterpolationModeFant)?; let v = w.CreateFormatConverter()?; v.Initialize(&s, &GUID_WICPixelFormat32bppPBGRA, WICBitmapDitherTypeNone, None, 0., WICBitmapPaletteTypeCustom)?; let mut b = vec![0u8; (ART * ART * 4) as usize]; v.CopyPixels(std::ptr::null(), ART * 4, &mut b)?; Ok(b) }
