//! The `hello` mod as the host takes it: its `melon-mod.toml` passes the
//! rules, its icon is a PNG, and the packed zip prepares, the native source
//! built with rustc.

use std::path::{Path, PathBuf};

fn mod_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("hello")
}

fn manifest() -> pumpkin_mod::Manifest {
    let text = std::fs::read_to_string(mod_dir().join("melon-mod.toml")).unwrap();
    pumpkin_mod::Manifest::parse(&text).unwrap_or_else(|e| panic!("{e}"))
}

#[test]
fn the_manifest_passes_the_hosts_rules() {
    let m = manifest();
    assert_eq!(m.id(), "hello");
    assert!(m.provides.assets && m.provides.datapack);
    let native = m.provides.native.as_ref().expect("native source");
    assert!(native.source);
    assert!(m.provides.wasm.is_empty());
    assert!(m.dependencies.is_empty());
}

#[test]
fn the_icon_is_a_square_png() {
    let icon = manifest().info.icon.expect("an icon");
    let bytes = std::fs::read(mod_dir().join(icon)).unwrap();
    assert_eq!(&bytes[..8], b"\x89PNG\r\n\x1a\n");
    let width = u32::from_be_bytes(bytes[16..20].try_into().unwrap());
    let height = u32::from_be_bytes(bytes[20..24].try_into().unwrap());
    assert_eq!((width, height), (64, 64));
}

#[test]
fn the_packed_zip_prepares_with_its_native_lib() {
    let game = tempfile::tempdir().unwrap();
    let zip = game.path().join("mods").join("hello.zip");
    pumpkin_mod::pack_dir(&mod_dir(), &zip, &[]).unwrap();
    let opts = pumpkin_mod::PrepareOpts {
        side: pumpkin_mod::Side::Server,
        plugins_dir: None,
        ..pumpkin_mod::PrepareOpts::for_game_dir(game.path())
    };
    let report = pumpkin_mod::prepare(&opts, |_| {}).unwrap();
    let [hello] = &report.mods[..] else {
        panic!("one mod, got {}", report.mods.len());
    };
    assert!(hello.extracted.join("icon.png").is_file());
    assert!(hello.native_lib.as_ref().is_some_and(|lib| lib.is_file()));
}
