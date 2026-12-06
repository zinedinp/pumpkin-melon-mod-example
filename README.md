> **Under development: early alpha.** The mod format and API change without notice; see the [pumpkin-mod README](https://github.com/zinedinp/pumpkin-mod) for the philosophy, the tiers and the full `melon-mod.toml` schema.

# melon-mod-example

Example zip-mod for Melon and Pumpkin: a block, a two-handed longsword, their creative tab and a native hello. One command checks the folder against its `melon-mod.toml` and packs it into a normal `.zip`.

Pumpkin is not rebuilt. The native part is a `cdylib` with a C ABI (`pumpkin_mod_abi`, `pumpkin_mod_init`), shipped as source and built by the player's launcher. In-game, factory simulation stays in Pumpkin; this lib only runs at init (and later, events).

## The manifest

```toml
[mod]
id = "hello"
version = "0.1.0"
name = "Hello Melon"
icon = "icon.png"
side = "both"
api = 1

[provides]
assets = true        # assets/hello/
datapack = true      # data/hello/

[provides.native]    # source in src/, built with rustc

[origin]
ai = "assisted"
kind = "original"
```

The zip must hold exactly what `[provides]` says; the packer and the game both refuse a mismatch.

## One command

The [`pumpkin-mod` tool](https://github.com/zinedinp/pumpkin-mod/blob/main/docs/tool.md) checks and packs it:

```bash
cargo install --git https://github.com/zinedinp/pumpkin-mod --no-default-features pumpkin-mod
pumpkin-mod pack
```

`cargo test` checks the folder as Melon and Pumpkin load it, items included.

Output: `dist/hello.zip` with content and source. It builds the targets the manifest lists in `[provides.native] prebuilt` (none here) and `wasm` when there are `[provides.wasm]` modules. To ship prebuilt libraries as well, list them first, then pack:

```toml
[provides.native]
prebuilt = ["linux-x64", "windows-x64"]
```

```bash
pumpkin-mod pack --targets linux-x64,windows-x64 --out dist/hello.zip
```

Aliases: `host`, `linux-x64`, `linux-arm64`, `windows-x64`, `macos-arm64`, `macos-x64`, `wasm`, or a full rustc triple.

From Linux, `linux-arm64` links with rust-lld (`no_std` cdylib, no aarch64 sysroot). `windows-x64` builds with mingw and is stored as `native/x86_64-pc-windows-msvc/` so Windows Melon finds it. `macos-*` needs an Apple SDK; pack that target on a Mac. `std` crates on `linux-arm64` need `gcc-aarch64-linux-gnu`.

Copy `dist/hello.zip` into an instance `mods/` folder (Launcher → Mods → Open folder). Play extracts it and builds the host lib from `src/` with rustc (1.100.1 or newer for API 1) unless a listed prebuilt one fits.

## Zip layout

```
hello.zip
  melon-mod.toml
  icon.png
  assets/hello/...
  data/hello/...
  src/                       # native source (Cargo.toml, src/lib.rs)
  native/<triple>/libhello.so | hello.dll | libhello.dylib   # only listed prebuilt targets
  wasm/server/<name>.wasm    # only declared modules
```

## How Melon and Pumpkin read it

1. Scan `mods/*.zip`, parse and check every `melon-mod.toml`.
2. Check the enabled mods against each other (dependencies, versions, sides, incompatibilities). Any problem stops the start.
3. Extract to `mods/.cache/<id>-<version>/` (SHA of the zip) and check the contents against `[provides]`.
4. Native code: a listed prebuilt lib for the host if present, else rustc of `src/` (cached by source hash).
5. Pumpkin `dlopen`s the cdylib (C ABI, not `Box<dyn Plugin>`). Server WASM modules go to `plugins/<id>.<name>.wasm` for now.

Launcher Play shows extract/rustc times in an overlay. Standalone Pumpkin logs the same milliseconds.

The example registers `hello:stealframe` (industrial scaffold/frame) as a real Block+Item from `data/hello/blocks/stealframe.json` (C ABI `register_block` is a no-op if that JSON already ran). Pack assets live under `assets/hello/` (`blockstates`, `models`, `items`, `lang`, `textures/block/stealframe.png`). The zip owns the Industrial creative tab (`data/hello/creative_tab.json`, title key `itemGroup.industrial` in `assets/hello/lang/*.json`, icon and item `hello:stealframe`) at the operator-tab gap (bottom column 5). Melon's vanilla tab list stays vanilla.

`hello:longsword` (`data/hello/items/longsword.json`) is an item without a block: a weapon with 9 attack damage and 1.2 attacks per second, 1200 durability, enchantable and repaired with iron. It is `two_handed`: held in the main hand, it leaves the off hand unusable (no shield, no eating). Its texture is `textures/item/longsword.png` on vanilla's `item/handheld` model. The [docs](https://github.com/zinedinp/pumpkin-mod/tree/main/docs) explain each field.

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
