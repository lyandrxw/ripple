//! The newer widgets: beat, focus, tasks, network, storage and year. Also what every animated widget shares.
use crate::{bar::hms, data::*, gfx::*, widgets::{mix, Wa, SIZES}};
use std::time::Instant;
use windows::{core::*, Win32::{Graphics::Direct2D::Common::*, NetworkManagement::IpHelper::*, Storage::FileSystem::*, System::SystemInformation::*}};
const BG: C = rgb(0x0C171D); const INK: C = rgb(0xEDF5F4); const SOFT: C = rgb(0x93ABB0); const HOT: C = rgb(0xFF6B42); const ON: C = rgb(0x1C0701); const WELL: C = rgb(0x1B2B33); const TEAL: C = rgb(0x2FB3B5); const SUN: C = rgb(0xFFB45A);
/// Where a widget is in its animations. `default()` is the finished, still picture.
#[derive(Clone)] pub struct An { /** only the rings changed */ pub part: bool, /** seconds of weather movement */ pub t: f32, /** how strongly it moves, 0 at rest */ pub on: f32, /** 0 to 1 as it first fills in */ pub intro: f32, /** 0 to 1 from the last reading to this one */ pub e: f32, pub old: [f32; 3], pub waves: Vec<(f32, f32)>, pub level: f32, pub tick: Option<(usize, f32)> }
impl Default for An { fn default() -> Self { An { part: false, t: 0., on: 0., intro: 1., e: 1., old: [0.; 3], waves: vec![(0.42, 0.9), (0.98, 0.7)], level: 0.35, tick: None } } }
pub fn ease(x: f32) -> f32 { 1. - (1. - x.clamp(0., 1.)).powi(3) }
impl An { /** From the old reading to the new one, growing from nothing the first time. */ pub fn val(&self, i: usize, now: f32) -> f32 { (self.old[i] + (now - self.old[i]) * ease(self.e)) * ease(self.intro) } }
#[derive(Clone, Default)] pub struct Flow { pub down: f32, pub up: f32, pub hist: Vec<(f32, f32)>, last: Option<(u64, u64, Instant)> }
// ---- readings ----
/// Bytes a second through the real network adapters.
pub fn flow() { unsafe { let mut t: *mut MIB_IF_TABLE2 = std::ptr::null_mut(); if GetIfTable2(&mut t).is_err() || t.is_null() { return } let rows = std::slice::from_raw_parts((*t).Table.as_ptr(), (*t).NumEntries as usize); let (mut a, mut b) = (0u64, 0u64); for r in rows { if r.InterfaceAndOperStatusFlags._bitfield & 1 == 1 && r.OperStatus.0 == 1 { a += r.InOctets; b += r.OutOctets } } FreeMibTable(t as _);
    let mut s = sh(); let f = &mut s.flow; if let Some((x, y, at)) = f.last { let d = at.elapsed().as_secs_f32().max(0.05); f.down = a.saturating_sub(x) as f32 / d; f.up = b.saturating_sub(y) as f32 / d; let v = (f.down, f.up); f.hist.push(v); if f.hist.len() > 45 { f.hist.remove(0); } } f.last = Some((a, b, Instant::now())) } }
/// Every built-in drive: letter, free and total bytes.
pub fn disks() { unsafe { let mut b = [0u16; 256]; let n = GetLogicalDriveStringsW(Some(&mut b)) as usize; let mut v = vec![]; for d in b[..n.min(256)].split(|c| *c == 0).filter(|d| !d.is_empty()) { let p: Vec<u16> = d.iter().copied().chain([0]).collect(); if GetDriveTypeW(PCWSTR(p.as_ptr())) != 3 { continue } let (mut f, mut t) = (0u64, 0u64); if GetDiskFreeSpaceExW(PCWSTR(p.as_ptr()), None, Some(&mut t), Some(&mut f)).is_ok() && t > 0 { v.push((String::from_utf16_lossy(d), f, t)) } } sh().disks = v } }
pub fn load_tasks() { let t = std::fs::read_to_string(dir().join("tasks.txt")).unwrap_or_default(); sh().tasks = t.lines().filter_map(|l| l.split_once(' ')).filter(|l| !l.1.trim().is_empty()).map(|(a, b)| (b.trim().to_string(), a == "x")).collect() }
pub fn save_tasks() { let s = sh(); if s.test { return } let t: String = s.tasks.iter().map(|(t, d)| format!("{} {t}\n", if *d { "x" } else { "-" })).collect(); let _ = std::fs::write(dir().join("tasks.txt"), t); }
pub fn add_task(t: &str) { let t = t.trim(); if t.is_empty() { return } { let mut s = sh(); let at = s.tasks.iter().position(|t| t.1).unwrap_or(s.tasks.len()); s.tasks.insert(at, (t.into(), false)) } save_tasks(); post_all(WM_REDRAW) }
pub fn focus(min: Option<u32>) { { let mut s = sh(); s.end = min.map(|m| Instant::now() + std::time::Duration::from_secs(m as u64 * 60)); if let Some(m) = min { s.total = m as f32 * 60. } } crate::tick(); post_all(WM_REFRESH) }
fn size_of_bytes(b: f64) -> String { if b >= 1e12 { format!("{:.1} TB", b / 1e12) } else { format!("{:.0} GB", b / 1e9) } }
fn speed(b: f32) -> (String, &'static str) { if b >= 1e6 { (format!("{:.1}", b / 1e6), "MB/s") } else { (format!("{:.0}", b / 1e3), "KB/s") } }
/// Today's number in the year, and how many days the year has.
pub fn yday() -> (u32, u32, u32) { let t = unsafe { GetLocalTime() }; let y = t.wYear as u32; let leap = y % 4 == 0 && (y % 100 != 0 || y % 400 == 0); let m = [0, 31, 59, 90, 120, 151, 181, 212, 243, 273, 304, 334][t.wMonth as usize - 1]; (m + t.wDay as u32 + (leap && t.wMonth > 2) as u32, 365 + leap as u32, y) }
// ---- drawing ----
pub unsafe fn paint(g: &Gfx, kind: u8, size: u8, over: Option<&Wa>, hits: &mut Vec<(D2D_RECT_F, Wa)>, an: &An, inn: D2D_RECT_F, q: f32) { let (w, h) = SIZES[size as usize]; let x = 18.; let all = rc(0., 0., w, h);
    let mut key = |r: D2D_RECT_F, s: &str, f: f32, fam: u8, a: Wa, strong: bool| { let hot = strong != (over == Some(&a)); g.round(r, 10., if hot { HOT } else { WELL }); g.text(s, r, f, 600, fam, Al::C, if hot { ON } else { INK }); hits.push((r, a)) };
    match kind {
    // Beat: the wallpaper's rings, lifted by whatever the laptop is playing
    4 => { g.round(inn, q, POND); for (cx, cy, rx, ry, t, c) in rings(size, an) { if t == 0. { g.ring(cx, cy, rx / 2., ry / 2., rx.min(ry), c); g.ring(cx, cy, rx - ry * 0.4, ry * 0.6, ry * 0.8, c) } else { g.ring(cx, cy, rx, ry, t, c) } } }
    // Focus: a timer you start with one tap, shared with the bar
    5 => { g.round(inn, q, BG); let (end, total) = { let s = sh(); (s.end, s.total.max(1.)) }; let left = end.map(|e| e.saturating_duration_since(Instant::now())); let f = left.map_or(1., |l| (l.as_secs_f32() / total).min(1.)) * ease(an.intro); let (cx, cy, r) = [(80., 80., 56.), (82., 80., 56.), (171., 134., 98.)][size as usize]; g.arc(cx, cy, r, r * 0.15, 1., WELL); if left.is_some() || an.intro < 1. { g.arc(cx, cy, r, r * 0.15, f.max(0.004), HOT) }
        let s = left.map_or("25".to_string(), hms); let fz = r * if s.len() > 5 { 0.4 } else if s.len() > 4 { 0.54 } else { 0.62 }; g.text(&s, rc(cx - r, cy - r * 0.55, 2. * r, r * 0.8), fz, 600, 0, Al::C, INK); g.text(if left.is_some() { "left" } else { "minutes" }, rc(cx - r, cy + r * 0.2, 2. * r, r * 0.4), (r * 0.25).max(14.), 400, 0, Al::C, SOFT);
        match size { 0 => hits.push((all, if left.is_some() { Wa::Halt } else { Wa::Go(25) })), 1 => if left.is_some() { g.text("Stay on it", rc(164., 34., 160., 30.), 21., 600, 0, Al::L, INK); key(rc(164., 82., 160., 42.), "Stop", 17., 0, Wa::Halt, false) } else { g.text("Focus for", rc(164., 22., 160., 28.), 19., 600, 0, Al::L, INK); for (i, m) in [5u32, 15, 25, 50].iter().enumerate() { key(rc(164. + 82. * (i % 2) as f32, 58. + 42. * (i / 2) as f32, 76., 36.), &m.to_string(), 18., 0, Wa::Go(*m), *m == 25) } },
            _ => if left.is_some() { key(rc(96., 270., 150., 48.), "Stop", 19., 0, Wa::Halt, false) } else { for (i, m) in [5u32, 15, 25, 50].iter().enumerate() { key(rc(24. + 75. * i as f32, 270., 69., 48.), &m.to_string(), 21., 0, Wa::Go(*m), *m == 25) } } } }
    // Tasks: click to tick, plus to add
    6 => { g.round(inn, q, BG); let v = { sh().tasks.clone() }; let left = v.iter().filter(|t| !t.1).count();
        if size == 0 { g.text(&left.to_string(), rc(x - 2., 8., 90., 74.), 66., 600, 0, Al::L, if left == 0 { TEAL } else { HOT }); g.text(if left == 1 { "task left" } else { "tasks left" }, rc(x, 80., 124., 22.), 16., 600, 0, Al::L, INK); let next = v.iter().find(|t| !t.1).map_or(if v.is_empty() { "Add your first" } else { "All done" }, |t| &t.0); g.text(next, rc(x, 112., 124., 24.), 14.5, 400, 0, Al::L, SOFT); key(rc(108., 18., 34., 34.), "\u{E710}", 14., 1, Wa::Add, false); return }
        g.text("Tasks", rc(x, 13., 90., 32.), 22., 700, 0, Al::L, INK); g.text(&if v.is_empty() { String::new() } else if left == 0 { "All done".into() } else { format!("{left} left") }, rc(w - 164., 13., 100., 32.), 15., 400, 0, Al::R, SOFT); key(rc(w - 52., 12., 34., 34.), "\u{E710}", 14., 1, Wa::Add, false);
        if v.is_empty() { g.text("Press plus to add your first task", rc(x, 52., w - 2. * x, h - 72.), 16., 400, 0, Al::L, SOFT); return } let (n, rh) = if size == 1 { (3, 33.) } else { (7, 40.) };
        for (i, (t, d)) in v.iter().take(n).enumerate() { let y = 52. + rh * i as f32; let a = Wa::Tick(i); if over == Some(&a) { g.round(rc(x - 8., y, w - 2. * x + 16., rh - 2.), 9., WELL) } let e = match an.tick { Some((j, e)) if j == i => ease(e), _ => 1. }; let f = if *d { e } else { 1. - e }; let b = rc(x, y + (rh - 24.) / 2., 22., 22.); g.round(b, 7., if over == Some(&a) { SOFT } else { rgb(0x506064) }); g.round(rc(b.left + 1.8, b.top + 1.8, 18.4, 18.4), 5.4, BG); if f > 0.01 { let z = 11. * f; g.round(rc(b.left + 11. - z, b.top + 11. - z, 2. * z, 2. * z), 7. * f, TEAL); g.text("\u{E73E}", b, 13. * f.max(0.1), 700, 1, Al::C, BG) }
            let tw = w - 2. * x - 34.; let r = rc(x + 34., y, tw, rh - 2.); g.text(t, r, if size == 1 { 16. } else { 17. }, 600, 0, Al::L, mix(INK, SOFT, f)); if f > 0.01 { let l = g.width(t, if size == 1 { 16. } else { 17. }, 600).min(tw); g.round(rc(r.left, y + rh / 2. - 1.5, l * f, 1.8), 0.9, SOFT) } hits.push((rc(x - 8., y, w - 2. * x + 16., rh), a)) } }
    // Network: what is coming in and going out right now
    7 => { g.round(inn, q, BG); let f = { sh().flow.clone() }; let (d, u) = (speed(an.val(0, f.down)), speed(an.val(1, f.up))); let line = |y: f32, z: f32, gl: &str, c: C, v: &(String, &str), n: &str| { g.text(gl, rc(x - 2., y, z, z), z * 0.62, 400, 1, Al::L, c); let l = x + z * 0.86; let vw = g.width(&v.0, z, 600); g.text(&v.0, rc(l, y, vw + 6., z), z * 0.98, 600, 0, Al::L, INK); g.text(v.1, rc(l + vw + 7., y + z * 0.14, 60., z), z * 0.44, 400, 0, Al::L, SOFT); if !n.is_empty() { g.text(n, rc(x, y + z + 1., 130., 20.), 14.5, 400, 0, Al::L, SOFT) } };
        if size == 0 { line(18., 33., "\u{E74B}", TEAL, &d, "Download"); line(88., 33., "\u{E74A}", HOT, &u, "Upload"); return } let (gx, gy, gw, gh) = if size == 1 { (166., 18., 158., 124.) } else { (x, 154., w - 2. * x, 170.) }; if size == 1 { line(18., 31., "\u{E74B}", TEAL, &d, "Download"); line(88., 31., "\u{E74A}", HOT, &u, "Upload") } else { line(20., 46., "\u{E74B}", TEAL, &d, ""); line(84., 46., "\u{E74A}", HOT, &u, ""); g.text("Download", rc(w - 128., 20., 110., 46.), 17., 600, 0, Al::R, SOFT); g.text("Upload", rc(w - 128., 84., 110., 46.), 17., 600, 0, Al::R, SOFT) }
        g.round(rc(gx, gy, gw, gh), 10., WELL); let n = f.hist.len(); if n < 2 { return } let mx = f.hist.iter().map(|p| p.0.max(p.1)).fold(2e4, f32::max); let st = gw / 44.; let sh = (1. - ease(an.e)) * st; g.clip(rc(gx, gy, gw, gh)); for (up, c) in [(false, TEAL), (true, HOT)] { let p: Vec<_> = f.hist.iter().enumerate().map(|(i, v)| pt(gx + gw - st * (n - 1 - i) as f32 + sh, gy + gh - 8. - ((if up { v.1 } else { v.0 }) / mx).sqrt() * (gh - 20.) * ease(an.intro))).collect(); g.line(&p, 2.6, c) } g.unclip() }
    // Storage: click a drive to open it
    8 => { g.round(inn, q, BG); let v = { sh().disks.clone() }; let Some((d, f, t)) = v.first() else { return }; let fill = |f: u64, t: u64| (1. - f as f32 / t as f32) * ease(an.intro); let tone = |f: u64, t: u64| if (f as f64) < t as f64 * 0.1 { HOT } else { TEAL };
        if size == 0 { g.arc(80., 66., 44., 10., 1., WELL); g.arc(80., 66., 44., 10., fill(*f, *t).max(0.01), tone(*f, *t)); g.text(&d[..2], rc(36., 22., 88., 88.), 29., 600, 0, Al::C, INK); g.text(&format!("{} free", size_of_bytes(*f as f64)), rc(8., 121., 144., 24.), 16., 600, 0, Al::C, INK); hits.push((all, Wa::Open(d.clone()))); return }
        g.text("Storage", rc(x, 13., 160., 32.), 22., 700, 0, Al::L, INK); let (n, rh) = if size == 1 { (2, 48.) } else { (4, 68.) }; for (i, (d, f, t)) in v.iter().take(n).enumerate() { let y = 50. + rh * i as f32; let a = Wa::Open(d.clone()); let on = over == Some(&a); g.text(&d[..2], rc(x, y, 50., 26.), 17., 600, 0, Al::L, if on { HOT } else { INK }); g.text(&format!("{} free of {}", size_of_bytes(*f as f64), size_of_bytes(*t as f64)), rc(x + 50., y, w - 2. * x - 50., 26.), 15., 400, 0, Al::R, SOFT); let b = if size == 1 { 10. } else { 16. }; g.round(rc(x, y + 28., w - 2. * x, b), b / 2., WELL); g.round(rc(x, y + 28., ((w - 2. * x) * fill(*f, *t)).max(b), b), b / 2., tone(*f, *t)); hits.push((rc(x, y, w - 2. * x, rh), a)) } }
    // Year: one dot a day
    _ => { g.round(inn, q, BG); let (d, n, y) = yday(); let left = n - d; let left = match left { 0 => "Last day".to_string(), 1 => "1 day left".into(), l => format!("{l} days left") };
        if size == 0 { g.text(&y.to_string(), rc(x, 14., 124., 26.), 18., 600, 0, Al::L, HOT); g.text(&format!("{:.0}%", d as f32 * 100. / n as f32 * ease(an.intro)), rc(x - 1., 42., 134., 58.), 49., 600, 0, Al::L, INK); g.round(rc(x, 108., 124., 8.), 4., WELL); g.round(rc(x, 108., 124. * d as f32 / n as f32 * ease(an.intro), 8.), 4., SUN); g.text(&left, rc(x, 121., 124., 24.), 14.5, 400, 0, Al::L, SOFT); return }
        g.text(&y.to_string(), rc(x, 12., 120., 32.), if size == 1 { 22. } else { 28. }, 700, 0, Al::L, INK); g.text(&left, rc(w - 178., 12., 160., 32.), 16., 400, 0, Al::R, SOFT); let (cols, st, r, top) = if size == 1 { (38, 8.15, 2.7, 53.) } else { (21, 14.8, 5.1, 58.) }; let shown = (n as f32 * ease(an.intro)) as u32; for i in 0..n { let (cx, cy) = (x + st * ((i % cols) as f32 + 0.5) - (st - 2. * r) / 2., top + st * ((i / cols) as f32 + 0.5)); let now = i + 1 == d; let r = if now { r * 1.45 } else { r }; g.round(rc(cx - r, cy - r, 2. * r, 2. * r), r, if i >= shown || i + 1 > d { WELL } else if now { HOT } else { mix(rgb(0x2A6E78), SUN, i as f32 / n as f32) }) } }
    } }

// ---- beat ----
const POND: C = rgb(0x0D1B23);
/// The part of the card the rings can reach.
pub const REACH: [(f32, f32, f32, f32); 3] = [(13., 13., 147., 147.), (17., 6., 325., 146.), (17., 40., 325., 284.)];
type Ring = (f32, f32, f32, f32, f32, C);
/// Every ring as centre, radii, thickness and colour. The last is the dot, with thickness 0.
fn rings(size: u8, an: &An) -> Vec<Ring> {
    let (w, h) = SIZES[size as usize]; let (rx, ry, n, amp) = [(62., 38., 8, 17.), (150., 52., 9, 20.), (150., 92., 10, 34.)][size as usize]; let (cx, cy) = (w / 2., h / 2. + amp * 0.3);
    let mut v: Vec<Ring> = (0..n).rev().map(|i| {
        let u = (i + 1) as f32 / n as f32;
        let l = an.waves.iter().map(|(a, s)| { let d = (u - a * 0.8) / 0.15; s * (-d * d).exp() * (1. - a / 2.2).max(0.) }).sum::<f32>().min(1.2) * an.intro;
        let c = if l < 0.4 { mix(rgb(0x1D4F5B), TEAL, l / 0.4) } else { mix(TEAL, HOT, ((l - 0.4) / 0.35).min(1.)) };
        (cx, cy - l * amp, rx * u, ry * u, 1.5 + 3.4 * l, c)
    }).collect();
    let r = (4. + 9. * an.level) * if size == 2 { 1.6 } else { 1. }; v.push((cx, cy - an.level * amp * 0.5, r * 0.83, r * 0.66, 0., HOT)); v
}
/// Draws the rings straight into the picture. Direct2D wakes a dozen threads per frame, far too much for this.
pub fn pond(px: &mut [u8], w: i32, k: f32, size: u8, an: &An) {
    let r = REACH[size as usize]; let (x0, y0, x1, y1) = ((r.0 * k) as i32, (r.1 * k) as i32, (r.2 * k) as i32, (r.3 * k) as i32); let b = |v: f32| (v * 255. + 0.5) as u8;
    let bg = [b(POND.b), b(POND.g), b(POND.r), 255]; for y in y0..y1 { for p in px[((y * w + x0) * 4) as usize..((y * w + x1) * 4) as usize].chunks_exact_mut(4) { p.copy_from_slice(&bg) } }
    for (cx, cy, rx, ry, t, c) in rings(size, an) {
        let (cx, cy, rx, ry, half) = (cx * k, cy * k, rx * k, ry * k, t * k / 2.); let col = [c.b * 255., c.g * 255., c.r * 255.]; let (ox, oy) = (rx + half + 1., ry + half + 1.); let (ix, iy) = (rx - half - 1.5, ry - half - 1.5);
        for y in ((cy - oy) as i32).max(y0)..((cy + oy) as i32 + 1).min(y1) {
            let dy = y as f32 + 0.5 - cy; let o = 1. - (dy / oy) * (dy / oy); if o <= 0. { continue } let o = o.sqrt() * ox;
            let i = if t == 0. || ix <= 0. || iy <= 0. || dy.abs() >= iy { 0. } else { (1. - (dy / iy) * (dy / iy)).sqrt() * ix };
            let mut dot = |x: i32| { let dx = x as f32 + 0.5 - cx; let (u, v) = (dx / rx, dy / ry); let q = (u * u + v * v).sqrt(); let g = ((u / rx) * (u / rx) + (v / ry) * (v / ry)).sqrt().max(1e-6); let d = q * (q - 1.) / g;
                let a = if t == 0. { if q < 0.5 { 1. } else { (0.5 - d).clamp(0., 1.) } } else { (half + 0.5 - d.abs()).clamp(0., 1.) }; if a > 0. { let p = ((y * w + x) * 4) as usize; for n in 0..3 { let e = &mut px[p + n]; *e = (*e as f32 + (col[n] - *e as f32) * a + 0.5) as u8 } } };
            let (l, r) = (((cx - o) as i32).max(x0), ((cx + o) as i32 + 1).min(x1)); let m = (cx - i) as i32 + 1; let n = (cx + i) as i32; if n > m { for x in l..m.min(r) { dot(x) } for x in n.max(l)..r { dot(x) } } else { for x in l..r { dot(x) } }
        }
    }
}
