# Bloomfall

Drop the dew and wake every coral bud. A 3D peg-shooter in 11 gardens, for Windows, Android and the browser.

![A level at the pond: aim the bellflower, and the drop bounces from bud to bud](docs/screenshot.png)

## Download

Get the latest `Bloomfall-…-windows-x64.exe` from [Releases](https://github.com/MoBeReal/mobe-bloomfall/releases). There's
nothing to install and it plays without internet: put it anywhere and double-click it. Windows may warn about an unknown publisher
the first time, because the program isn't digitally signed: choose **More info**, then **Run anyway**.

You need Windows 10 or 11 (64-bit) and a graphics card with Vulkan or DirectX 12. *Light graphics*, at the bottom of the menu,
helps on slower machines.

**Android:** get the latest `Bloomfall-…-android.apk` from the same page and open it on the phone. Android asks you to allow
installs from the app you opened it with, and may warn that it doesn't come from the Play Store. You need Android 9 or later, a
64-bit phone and Vulkan graphics. The game plays without internet. It is new and has so far been tested only on an emulated phone.

**Updates:** the version number is in the corner of the title page. From 0.1.2 on, the game asks GitHub for a newer version when it
starts and offers it on a card; *Check for updates* at the bottom of the menu asks right away. Nothing is downloaded until you
choose **Update**. On Windows the game then replaces its own `.exe`, which keeps its file name, and starts again. On Android the
phone asks you to confirm, and the first time also to allow Bloomfall to install apps. Progress stays. The game sends nothing
about you, but GitHub sees the request, as with any web page.

## The game

There are 33 levels, 11 garden finales, 24 trials, a new garden every day, endless mode with gifts to pick, 11 gardeners
with their own powers, field notes, and *My gardens*, where you make your own levels and share them as codes. Two players can
take turns on one screen, and a short code challenges a friend to beat your score in the daily garden.

The Windows, Android and browser versions have the same levels and rules, and the codes work in all of them. Each keeps
its own progress; *Move progress*, at the bottom of the menu, carries it to another one as a code.

![A level in the blossom court, with buds on swinging strings](docs/blossom.png)

## Controls

| | |
|---|---|
| Aim | Move the mouse, or arrow keys (Shift for small steps, or the mouse wheel) |
| Aim very finely | Hold the button and keep still for a moment, then move |
| Drop | Click, Space or Enter |
| Speed up a falling drop | Hold the button |
| Pause | Esc or P |
| Full screen | F11 or Alt+Enter, or the button at the bottom of the menu |
| Editor | Ctrl+Z to undo, Ctrl+C and Ctrl+V for codes |

On a phone or tablet, drag to aim and let go to drop. Keep still for a moment to aim very finely, and hold the screen to speed up
a falling drop.

On Windows, progress is in `%APPDATA%\Bloomfall\save.json`. If something goes wrong, `problem.txt` in the same folder says what.

## Build the Windows version

It's written in Rust with [wgpu](https://wgpu.rs/), in the top folder.

```
cargo build --release      # target\release\bloomfall.exe
cargo test --release       # includes 289 games recorded in the browser version, replayed step by step
```

On Linux, install the ALSA development package first (`libasound2-dev` on Ubuntu).

## Run the browser version

It's in `web/`, in plain JavaScript with [three.js](https://threejs.org/), and needs no build. Browsers only load the 3D part
from a web server, so start one:

```
cd web
python -m http.server 8000      # then open http://localhost:8000
```

Any host for static files can serve the `web` folder as it is.

## Files

| | |
|---|---|
| `src/game.rs`, `levels.rs`, `mine.rs`, `num.rs` | Rules, physics, levels and garden codes; no graphics |
| `src/play.rs`, `screens.rs`, `editor.rs`, `effects.rs` | The running game, menus and dialogs, My gardens, particles and words |
| `src/gpu.rs`, `stage.rs`, `garden.rs`, `surface.rs`, `studio.rs`, `art.rs`, `shaders/` | 3D drawing |
| `src/ui.rs` | Buttons, text and shapes |
| `src/sound.rs` | Music and sound effects, all made while playing |
| `src/save.rs`, `notes.rs` | Progress and field notes |
| `src/update.rs` | The version number, asking GitHub for a newer one and fetching it |
| `src/main.rs` | The window, keyboard and mouse |
| `android/` | The Android app around the same game |
| `assets/` | Gardens and characters as 3D data, icons, lettering |
| `tools/` | Scripts that made `assets/` and the recorded games from the browser version |
| `examples/` | Playing without a window and saving pictures |
| `web/` | The browser version; `NEXT.md` there says what each file does |
| `web/test/` | Its tests, most of which need [Playwright](https://playwright.dev/) |

## Licence

MIT, see [LICENSE](LICENSE). The font is Grandstander, under the SIL Open Font License (`assets/fonts/OFL.txt`). The lighting
follows the formulas of [three.js](https://threejs.org/) (MIT), which draws the browser version and is included in `web/vendor/`.
