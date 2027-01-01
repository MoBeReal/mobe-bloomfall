# Bloomfall

Peg-shooter in matching versions. Public repository. The top folder is the native Windows version in Rust (wgpu, winit, cpal); `android/` is the Android app around the same library (see `android/README.md`); `web/` is the browser version in plain JavaScript (three.js, no build step). `web/NEXT.md` explains its files.

## Commands

```
cargo build --release
cargo test --release
cargo run --profile quick --example tour -- 1280 720 pictures wait:1 shot:menu open:4 start fire:0.3 wait:1 shot:game
cd web && python -m http.server 8000
```

The `quick` profile is for trying things out: much faster to build, still fast to run.

## Things to know

- The rules must match the browser version exactly: `tests/browser.rs` replays 396 recorded games. If the browser's `web/core.js` changes, port the change and record again with `node tools/replays.js web > tests/browser.json`.
- `num.rs` holds the maths functions as JavaScript computes them. Don't swap them for the standard ones in game rules.
- 3D models and gardens are exported from the browser version by `node tools/bake.js web`, not modelled here. To change a shape, change `web/models.js` or `web/gardens.js` and bake again.
- Everything is embedded in the `.exe`.
- The picture is made offscreen, then the menus go on top. Vulkan first, then DirectX 12. Set `WGPU_BACKEND=dx12` or `vulkan` to force one.
- `VEIL` in `stage.rs` is the dark plane behind the pieces that makes them stand out; `web/gl.js` has the same one. Keep the two versions matched.
- Graphics has three choices. Lightest (`Store::bare`, `Stage::bare`) paints the scenery once (`Gpu::scenery`) and then draws only the pieces with simpler GPU code (`Surface::code(true)`, `Gpu::quick`). It turns itself on where the game stays below 36 pictures a second. The browser version doesn't have it.
- `App::handheld` switches the game to its phone version (`touch`): page sizes follow the screen's density, menus follow the finger, and hints say tap instead of click. In `examples/tour.rs` the step `touch:1.83,70` does the same, so phone screens can be checked without a phone. Write new hints with "click"; `hint` in `play.rs` translates.
- When no finger is down, the mouse is at (-10000, -10000).
- On Android the drawing surface goes away whenever the app leaves the screen; everything else on the graphics chip stays.
- `assets/studio.z` is worked out by `examples/studio.rs` from `studio()`; run it after changing that function.
- Progress is in `%APPDATA%\Bloomfall`. When trying things out, set `BLOOMFALL_DIR` to another folder.
- Level order and ids must stay the same, or saved progress moves to other levels.
- `update.rs` reads the GitHub releases and looks for files ending in `-windows-x64.exe` and `-android.apk`, with the sha256 GitHub lists. Games out there depend on those names, on tags like `v1.2.3` and on the repository's address: don't change them.
- To try an update out, build with `BLOOMFALL_RELEASES=http://…` set: that game asks this address instead of GitHub. `cargo test github_answers -- --ignored` tries the real one.
- Original game: no names, art, levels or music from Peggle.

## Working rules

- No personal information in any file: no real name, employer, email address or local user path. The public name is MoBeReal.
- Commit, push or tag only when asked. Commits use the name MoBeReal and its GitHub noreply address.
- Releases: set the version in `Cargo.toml`, run `cargo build` so `Cargo.lock` follows, commit, then push a matching `v*` tag. GitHub builds and publishes both downloads, and stops if the tag and version differ.
- GitHub also builds the `.apk` and signs it with the secrets `ANDROID_KEY` and `ANDROID_KEY_PASSWORD`. Set the same version in `android/Cargo.toml`. The signing key and `signing.properties` never go into the repository.
- Share the `.exe` that GitHub builds. A local build contains the Windows user folder name.
