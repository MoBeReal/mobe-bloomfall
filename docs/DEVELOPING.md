# Developing Bloomfall

The Windows version is written in Rust with [wgpu](https://wgpu.rs/), in the top folder.

- `cargo build --release` makes `target\release\bloomfall.exe`.
- `cargo test --release` also replays 396 games recorded in the browser version, step by step.
- On Linux, install the ALSA development package first (`libasound2-dev` on Ubuntu).
- If something goes wrong in the game, `%APPDATA%\Bloomfall\problem.txt` says what.
- For Android, see [android/README.md](../android/README.md).

## Browser version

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
| `src/carry.rs` | Moving progress to another version as a code |
| `src/pack.rs` | Loads the 3D models made by `tools/bake.js` |

## Signing

Android only installs an update signed with the same key as the installed app. Releases are signed with the repository secrets `ANDROID_KEY` and `ANDROID_KEY_PASSWORD`. Never commit the key, and keep a backup.

## Releases

1. Set the version in `Cargo.toml` and `android/Cargo.toml`, run `cargo build` so that `Cargo.lock` follows, and commit.
2. Push, then push a matching tag, such as `v0.1.3`.

GitHub builds the `.exe` and the `.apk` and publishes them. It stops if the tag doesn't match the version. Keep the endings of the file names, because the updater looks for them.
