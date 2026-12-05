//! The `hello` mod's data fits together: what `data/hello/creative_tab.json`
//! orders (Melon makes the tab from it as written), the blocks and items it
//! shows, and the assets and translations those need.

use std::path::{Path, PathBuf};

use serde_json::Value;

fn mod_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("hello")
}

fn json(path: &Path) -> Value {
    let text = std::fs::read_to_string(path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    serde_json::from_str(&text).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

/// The ids of `data/hello/<kind>/*.json`.
fn ids(kind: &str) -> Vec<String> {
    let dir = mod_dir().join("data/hello").join(kind);
    let mut ids: Vec<String> = std::fs::read_dir(&dir)
        .unwrap()
        .map(|entry| json(&entry.unwrap().path())["id"].as_str().unwrap().to_owned())
        .collect();
    ids.sort();
    ids
}

fn block_ids() -> Vec<String> {
    ids("blocks")
}

fn item_ids() -> Vec<String> {
    ids("items")
}

fn tab() -> Value {
    json(&mod_dir().join("data/hello/creative_tab.json"))
}

/// The language files under `assets/hello/lang/`.
fn languages() -> Vec<(String, Value)> {
    let dir = mod_dir().join("assets/hello/lang");
    std::fs::read_dir(&dir)
        .unwrap()
        .map(|entry| {
            let path = entry.unwrap().path();
            (path.file_name().unwrap().to_string_lossy().into_owned(), json(&path))
        })
        .collect()
}

#[test]
fn the_mod_registers_stealframe() {
    assert_eq!(block_ids(), ["hello:stealframe"]);
    let block = json(&mod_dir().join("data/hello/blocks/stealframe.json"));
    assert_eq!(block["requires_tool"], true);
    assert!(block["hardness"].as_f64().unwrap() > 0.0);
}

#[test]
fn the_mod_registers_a_two_handed_longsword() {
    assert_eq!(item_ids(), ["hello:longsword"]);
    let text = std::fs::read_to_string(mod_dir().join("data/hello/items/longsword.json")).unwrap();
    // The host reads the file as Melon and Pumpkin do.
    let item = pumpkin_data::mod_item::register_json(&text).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(item.registry_key, "hello:longsword");
    assert!(pumpkin_data::mod_item::traits(item).two_handed);
}

#[test]
fn the_tab_shows_the_mods_own_blocks_and_items() {
    let tab = tab();
    let own: Vec<String> = block_ids().into_iter().chain(item_ids()).collect();
    let icon = tab["icon"].as_str().unwrap();
    assert!(own.iter().any(|b| b == icon), "icon {icon} is not the mod's");
    let items: Vec<&str> = tab["items"].as_array().unwrap().iter().map(|i| i.as_str().unwrap()).collect();
    for item in &items {
        assert!(own.iter().any(|b| b == item), "item {item} is not the mod's");
    }
    for id in &own {
        assert!(items.contains(&id.as_str()), "the tab lacks {id}");
    }
}

#[test]
fn the_tab_takes_the_free_operator_slot() {
    let tab = tab();
    assert_eq!(tab["id"], "industrial");
    assert_eq!(tab["row"], "bottom");
    // Vanilla's bottom row: columns 0-4 are categories, 5 the operator tab
    // (shown only to operators, so free for a mod), 6 the inventory.
    assert_eq!(tab["column"], 5);
    assert_eq!(tab["aligned_right"], true);
}

#[test]
fn every_language_names_the_tab_and_the_blocks() {
    let title = tab()["title"].as_str().unwrap().to_owned();
    let languages = languages();
    assert!(languages.len() >= 2);
    for (file, lang) in &languages {
        assert!(lang[&title].is_string(), "{file} lacks {title}");
        for id in block_ids() {
            let name = id.replace(':', ".");
            for key in [format!("block.{name}"), format!("item.{name}")] {
                assert!(lang[&key].is_string(), "{file} lacks {key}");
            }
        }
        for id in item_ids() {
            let key = format!("item.{}", id.replace(':', "."));
            assert!(lang[&key].is_string(), "{file} lacks {key}");
        }
    }
}

#[test]
fn every_block_has_its_blockstate_item_model_and_texture() {
    let assets = mod_dir().join("assets/hello");
    for id in block_ids() {
        let name = id.trim_start_matches("hello:");
        let blockstate = json(&assets.join(format!("blockstates/{name}.json")));
        let model = blockstate["variants"][""]["model"].as_str().unwrap();
        assert_eq!(model, format!("hello:block/{name}"));
        let item = json(&assets.join(format!("items/{name}.json")));
        assert_eq!(item["model"]["model"], model);
        let model = json(&assets.join(format!("models/block/{name}.json")));
        let texture = model["textures"]["all"].as_str().unwrap();
        let texture = texture.trim_start_matches("hello:");
        assert!(assets.join(format!("textures/{texture}.png")).is_file());
    }
}

#[test]
fn every_item_has_its_model_and_texture() {
    let assets = mod_dir().join("assets/hello");
    for id in item_ids() {
        let name = id.trim_start_matches("hello:");
        let item = json(&assets.join(format!("items/{name}.json")));
        let model = item["model"]["model"].as_str().unwrap();
        assert_eq!(model, format!("hello:item/{name}"));
        let model = json(&assets.join(format!("models/item/{name}.json")));
        assert_eq!(model["parent"], "minecraft:item/handheld", "held like a sword");
        let texture = model["textures"]["layer0"].as_str().unwrap();
        let texture = texture.trim_start_matches("hello:");
        assert!(assets.join(format!("textures/{texture}.png")).is_file());
    }
}
