# Ripple

A light desktop for Windows 11, written in Rust: a bar, a clock that stands inside the wallpaper, and widgets.

![Ripple's bar, clock and widgets](docs/ripple.png)

*Put together from the self-test's pictures.*

## What it does

- **Bar:** takes the place of the Windows taskbar on every screen. Windows, menus and panels rise out of it.
- **Search:** tap the Windows key and type. Shortcuts such as Win+E still work.
- **Panels:** music, memory, timer, calendar, Wi-Fi, Bluetooth, volume and brightness.
- **Widgets:** weather, music, laptop and calendar, in three sizes. Drag them anywhere, on any screen.

It draws at each screen's own refresh rate and draws nothing when nothing moves.

## Build and run

You need Windows 11, [Rust](https://rustup.rs) and the Visual Studio C++ build tools.

```powershell
cargo build --release
```

Copy `target\release\ripple.exe` to a folder of its own and open it. It keeps its settings there.

**Opening it hides the Windows taskbar and changes the wallpaper.** To undo both, right-click an empty part of the bar
and choose **Quit and bring Windows back**, or run `ripple.exe --quit`. A small helper process restores them after a crash.
If the helper is stopped too, open and quit Ripple again.

## Settings

`settings.txt`, beside the app, holds the bar's size, its apps and whether it starts with Windows. The default apps are
the author's own; add or remove yours from the right-click menu.

## Tests

`ripple.exe --selftest` runs on a hidden desktop and writes `shots\result.txt`. It takes about a minute and goes online for weather.

## Good to know

- **Antivirus:** Microsoft Defender has flagged a build as `Bearfoos.A!ml`, a machine-learning detection. The app is
  unsigned, uses a keyboard hook for the Windows key and can start with Windows. Read the code and decide for yourself.
- **Privacy:** it only goes online for weather. City searches and the city's rounded position go to
  [Open-Meteo](https://open-meteo.com). Key presses are never saved or sent.
- **Brightness:** if a monitor ignores brightness commands, Ripple darkens the picture instead.

## Code

| File | Job |
|---|---|
| `main.rs` | Start, quit, crash helper, self-test |
| `bar.rs` | The bar and its panels |
| `widgets.rs` | Widgets and weather |
| `clock.rs` | The clock |
| `quick.rs` | Wi-Fi, Bluetooth, sound, brightness |
| `takeover.rs` | Hiding and restoring the taskbar and wallpaper |
| `winkey.rs` | The Windows key |
| `data.rs`, `gfx.rs`, `soft.rs` | Shared state, drawing, compositing |
| `art/` | Blender script and helper for the wallpapers |
