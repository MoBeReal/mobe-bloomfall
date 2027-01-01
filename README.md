# Bloomfall

Drop the dew and wake every coral bud. A 3D peg-shooter in 11 gardens, for Windows, Android and the browser.

![A level at the pond: aim the bellflower, and the drop bounces from bud to bud](docs/screenshot.png)

## Download

**Windows:** get the latest `Bloomfall-…-windows-x64.exe` from [Releases](https://github.com/MoBeReal/mobe-bloomfall/releases). There's nothing to install: put it anywhere and double-click it. Windows may warn about an unknown publisher the first time, because the program isn't digitally signed: choose **More info**, then **Run anyway**. You need 64-bit Windows 10 or 11 and a graphics card with Vulkan or DirectX 12.

**Android:** open the `Bloomfall-…-android.apk` from the same page. Android asks once to allow installing apps from your browser. You need Android 9 or later, a 64-bit phone and Vulkan graphics.

If the game runs slowly, tap *Graphics* at the bottom of the menu until it says *lightest*.

## The game

- 33 levels, 11 garden finales, 24 trials, and a new garden every day
- Endless mode with gifts to pick
- 11 gardeners with their own powers
- *My gardens*, where you make your own levels and share them as codes
- Two players on one screen, and challenges to send to a friend

All versions have the same levels, and the codes work in all of them. *Move progress*, at the bottom of the menu, carries your progress to another one.

![A level in the blossom court, with buds on swinging strings](docs/blossom.png)

## Controls

| Action | Computer | Phone |
|---|---|---|
| Aim | Mouse, or arrow keys (Shift for small steps, or the mouse wheel) | Drag |
| Aim very finely | Hold the button and keep still for a moment, then move | Keep still for a moment, then move |
| Drop | Click, Space or Enter | Let go |
| Speed up a falling drop | Hold the button | Hold the screen |
| Pause | Esc or P | Back |
| Full screen | F11 or Alt+Enter | |
| Undo and codes, in the editor | Ctrl+Z, Ctrl+C, Ctrl+V | |

## Updates

The game asks GitHub for a newer version when it starts and offers it. Nothing is downloaded until you choose **Update**. *Check for updates*, at the bottom of the menu, looks right away.

## Your data

On Windows, progress is in `%APPDATA%\Bloomfall`. On Android it's in the app's own storage, which uninstalling erases. Nothing about you is sent anywhere.

## Build

Install [Rust](https://rustup.rs), then:

```
cargo run --release
```

See [DEVELOPING.md](docs/DEVELOPING.md) for the browser version, Android, the code and releases.

## License

[MIT](LICENSE). The Grandstander font is under the SIL Open Font License (`assets/fonts/OFL.txt`). The browser version includes [three.js](https://threejs.org/) (MIT), whose lighting formulas the other versions follow.
