# melon-mod-example

Example zip-mod for Melon and Pumpkin. One command compiles the crate for a list of rustc targets and packs `assets/`, `data/`, `src/` and the binaries into a normal `.zip`.

Pumpkin is not rebuilt. The inner crate is a `cdylib` with a C ABI (`pumpkin_mod_abi`, `pumpkin_mod_init`). In-game, factory simulation stays inline in Pumpkin; this lib only runs at init (and later, events).

## One command

```bash
rustup target add wasm32-wasip2   # once
cargo run --release
```

Default targets: `host` (this OS/Arch) and `wasm` (`wasm32-wasip2`). Output: `dist/hello.zip`.

```bash
cargo run --release -- --targets linux-x64,linux-arm64,windows-x64,macos-arm64,wasm --out dist/hello.zip
```

Aliases: `host`, `linux-x64`, `linux-arm64`, `windows-x64`, `macos-arm64`, `macos-x64`, `wasm`, or a full rustc triple.

From Linux, `linux-arm64` links with rust-lld (`no_std` cdylib, no aarch64 sysroot). `windows-x64` builds with mingw and is stored as `native/x86_64-pc-windows-msvc/` so Windows Melon finds it. `macos-*` needs an Apple SDK; pack that target on a Mac. `std` crates on `linux-arm64` need `gcc-aarch64-linux-gnu`.

Copy `dist/hello.zip` into an instance `mods/` folder (Launcher → Mods → Open folder). Play extracts and, if `src/` is in the zip, compiles the missing host lib. A prebuilt zip skips rustc on the player machine.

## Zip layout

```
hello.zip
  melon-mod.toml
  assets/hello/...
  data/hello/...
  src/                 # universal compile source (omit for closed source)
    Cargo.toml
    src/lib.rs
  wasm/server.wasm     # from --targets wasm
  native/<triple>/libhello.so | hello.dll | libhello.dylib
```

`code = "source"` ships `src/` so every OS can compile. `code = "prebuilt"` ships only `native/<triple>/` (and usually `wasm/`) when the source stays unpublished.

## How Melon and Pumpkin read it

1. Scan `mods/*.zip`, parse `melon-mod.toml`.
2. Extract to `mods/.cache/<id>-<version>/` (SHA of the zip).
3. Pick code: `native/<host-triple>/` if present, else rustc of `src/` for the host (and `wasm32-wasip2` if `wasm/` is missing), else `wasm/*.wasm`.
4. Pumpkin copies `server.wasm` to `plugins/<id>.wasm` and `dlopen`s the cdylib. Wasmtime AOT compiles `.wasm` → `.cwasm` once at start.
5. Native intake is C-ABI, not `Box<dyn Plugin>`.

Launcher Play shows extract/rustc times in an overlay. Standalone Pumpkin logs the same milliseconds.

The example registers `hello:stealframe` (industrial scaffold/frame) as a real Block+Item from `data/hello/blocks/stealframe.json` (C ABI `register_block` is a no-op if that JSON already ran). Pack assets live under `assets/hello/` (`blockstates`, `models`, `items`, `lang`, `textures/block/stealframe.png`). The zip owns the Industrial creative tab (`data/hello/creative_tab.json`, title key `itemGroup.industrial` in `assets/hello/lang/*.json`, icon and item `hello:stealframe`) at the operator-tab gap (bottom column 5). Melon's vanilla tab list stays vanilla.

## Block files

`data/<ns>/blocks/<name>.json` registers one block and its item. Only `id` is needed; everything else has the default shown (an iron-like full cube):

```json
{
  "id": "hello:stealframe",
  "name": "Stealframe",
  "hardness": 5.0,
  "blast_resistance": 6.0,
  "requires_tool": false,
  "collides": true,
  "render": {
    "solid": true,
    "occludes": true,
    "luminance": 0,
    "light_opacity": 15,
    "layer": "auto",
    "ambient_occlusion": true
  }
}
```

| Field | Effect |
|---|---|
| `collides` | `false`: entities walk through it (like plants). |
| `render.solid` | A full opaque cube: neighbours' faces against it are hidden, and it darkens the corners next to it. `false` for glass-like or see-through blocks. |
| `render.occludes` | Hides what is behind it from the client's culling. Defaults to `solid`. |
| `render.luminance` | Light it gives off, 0–15. |
| `render.light_opacity` | Light it takes away passing through, 0–15. Defaults to 15 when `solid`, else 0. |
| `render.layer` | `auto`: from the textures (opaque → solid, clear pixels → cutout, partly clear → translucent). Or force `solid`, `cutout` or `translucent`. |
| `render.ambient_occlusion` | `false`: no corner shading on its faces (glowing blocks). |

The server reads the same file, so light and collision match on both sides. `layer` and `ambient_occlusion` only matter to Melon.

## Performance

Do not implement EnergyNet, recipe matching, or per-machine `tick()` in this crate. Those loops belong in Pumpkin. Init, commands, and rare events are the intended hooks.
