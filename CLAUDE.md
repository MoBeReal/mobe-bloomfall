# Bloomfall

Peg-shooter in two matching versions. Public repository. The top folder is the native Windows version in Rust (wgpu, winit, cpal); `web/` is the browser version in plain JavaScript (three.js, no build step). `web/NEXT.md` explains its files.

## Commands

```
cargo build --release
cargo test --release
cargo run --profile quick --example tour -- 1280 720 pictures wait:1 shot:menu open:4 start fire:0.3 wait:1 shot:game
cd web && python -m http.server 8000
```

The `quick` profile is for trying things out: much faster to build, still fast to run.

## Things to know

- The rules must match the browser version exactly: `tests/browser.rs` replays 289 recorded games. If the browser's `web/core.js` changes, port the change and record again with `node tools/replays.js web > tests/browser.json`.
- `num.rs` holds the maths functions as JavaScript computes them. Don't swap them for the standard ones in game rules.
- 3D models and gardens are exported from the browser version by `node tools/bake.js web`, not modelled here. To change a shape, change `web/models.js` or `web/gardens.js` and bake again.
- Everything is embedded in the `.exe`.
- The picture is made offscreen, then the menus go on top. Vulkan first, then DirectX 12. Set `WGPU_BACKEND=dx12` or `vulkan` to force one.
- `VEIL` in `stage.rs` is the dark plane behind the pieces that makes them stand out; `web/gl.js` has the same one. Keep the two versions matched.
- Progress is in `%APPDATA%\Bloomfall`. When trying things out, set `BLOOMFALL_DIR` to another folder.
- Level order and ids must stay the same, or saved progress moves to other levels.
- Original game: no names, art, levels or music from Peggle.

## Working rules

- No personal information in any file: no real name, employer, email address or local user path. The public name is MoBeReal.
- Commit, push or tag only when asked. Commits use the name MoBeReal and its GitHub noreply address.
- Releases: set the version in `Cargo.toml`, run `cargo build` so `Cargo.lock` follows, commit, then push a matching `v*` tag. GitHub builds and publishes it, and stops if the tag and version differ.
- Share the `.exe` that GitHub builds. A local build contains the Windows user folder name.
