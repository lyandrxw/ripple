# Ripple

Ripple replaces the Windows 11 taskbar with its own bar. It also adds desktop widgets and a clock that stands inside the wallpaper. It's written in Rust.

![Ripple's bar, clock and widgets](docs/ripple.png)

*Put together from the self-test's pictures.*

## What it does

The bar sits at the bottom of every screen, and windows, menus and panels rise out of it. Its panels cover music, memory, a timer, a calendar, Wi-Fi, Bluetooth, volume and brightness.

Tap the Windows key and start typing to search. Shortcuts like Win+E still work.

There are ten widgets: weather, music, laptop, calendar, beat, focus timer, tasks, network, storage and year. Each comes in three sizes, and you can drag them anywhere, on any screen. Beat moves with whatever is playing.

Right-clicking the empty desktop or a widget opens Ripple's menu at the pointer. "More from Windows" opens the usual one.

It has a set of white cursors too. You can switch back to the Windows ones from the bar's menu, and they also come back when you quit.

Ripple draws at each screen's own refresh rate. When nothing moves, it draws nothing.

## Build and run

You need Windows 11, [Rust](https://rustup.rs) and the Visual Studio C++ build tools.

```powershell
cargo build --release
```

Copy `target\release\ripple.exe` to a folder of its own and open it. It keeps its settings there.

**Opening it hides the Windows taskbar and changes the wallpaper.** To undo both, right-click an empty part of the bar and choose "Quit and bring Windows back", or run `ripple.exe --quit`. If Ripple crashes, a small helper process puts everything back. If the helper gets stopped too, open Ripple again and quit it.

## Settings

`settings.txt`, next to the app, holds the bar's size, its apps, the cursor choice and whether Ripple starts with Windows. The default apps are the ones I use, so add or remove yours from the right-click menu.

## Tests

`ripple.exe --selftest` checks the bar and its panels, and `ripple.exe --widgets` checks the widgets, menus and animations. Both run on a hidden desktop and save their results in `shots`. They measure speed, so run them one at a time. The widget test goes online for weather.

## Good to know

Microsoft Defender has flagged a build as `Bearfoos.A!ml`, which is a machine-learning detection. Ripple is unsigned, listens for the Windows key with a keyboard hook and can start with Windows. Read the code and decide for yourself.

It only goes online for weather, and sends your city searches and the city's rounded position to [Open-Meteo](https://open-meteo.com). It never saves or sends key presses. Beat reads how loud the sound is and never records it.

Some monitors ignore brightness commands. On those, Ripple darkens the picture instead.

## Code

| File | What's in it |
|---|---|
| `main.rs` | Start, quit, crash helper, self-test |
| `bar.rs` | The bar and its panels |
| `widgets.rs` | Widget windows, dragging, animation, weather |
| `more.rs` | Beat, focus, tasks, network, storage, year |
| `pop.rs` | Right-click menus |
| `cursor.rs` | Cursors |
| `clock.rs` | The clock |
| `quick.rs` | Wi-Fi, Bluetooth, sound, brightness |
| `takeover.rs` | Hiding and restoring the taskbar and wallpaper |
| `winkey.rs` | The Windows key |
| `data.rs`, `gfx.rs`, `soft.rs` | Shared state, drawing, compositing |
| `art/` | Scripts that make the wallpaper and cursors |

## Licence

[MIT](LICENSE)
