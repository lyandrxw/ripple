//! Ripple's own pointers. Nothing is written to Windows' settings, so asking it to reload brings the usual ones back.
use crate::data::*;
use windows::{core::*, Win32::UI::WindowsAndMessaging::*};
macro_rules! cur { ($n:literal) => { ($n, include_bytes!(concat!("../assets/cursors/", $n, ".cur")) as &[u8]) } }
/// Windows keeps its own animated busy pointers.
const ALL: [((&str, &[u8]), SYSTEM_CURSOR_ID); 9] = [(cur!("arrow"), OCR_NORMAL), (cur!("link"), OCR_HAND), (cur!("text"), OCR_IBEAM), (cur!("no"), OCR_NO), (cur!("move"), OCR_SIZEALL), (cur!("ns"), OCR_SIZENS), (cur!("ew"), OCR_SIZEWE), (cur!("nesw"), OCR_SIZENESW), (cur!("nwse"), OCR_SIZENWSE)];
/// How many were set.
pub unsafe fn on() -> usize { let d = dir().join("cursors"); let _ = std::fs::create_dir_all(&d); ALL.iter().filter(|((n, b), id)| { let p = d.join(format!("{n}.cur")); if std::fs::read(&p).ok().as_deref() != Some(*b) { let _ = std::fs::write(&p, b); } let w = wide(&p.to_string_lossy()); LoadImageW(None, PCWSTR(w.as_ptr()), IMAGE_CURSOR, 0, 0, LR_LOADFROMFILE | LR_DEFAULTSIZE).is_ok_and(|h| SetSystemCursor(HCURSOR(h.0), *id).is_ok()) }).count() }
pub unsafe fn off() { let _ = SystemParametersInfoW(SPI_SETCURSORS, 0, None, SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0)); }
