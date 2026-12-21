use serde_json::{Value, json};
use std::{env, error::Error, fs, path::PathBuf};

fn main() -> Result<(), Box<dyn Error>> {
    println!("cargo:rerun-if-changed=catalog");
    let mut paths = fs::read_dir("catalog")?
        .map(|entry| entry.map(|entry| entry.path()))
        .collect::<Result<Vec<_>, _>>()?;
    paths.retain(|path| path.extension().is_some_and(|ext| ext == "json"));
    paths.sort();
    let mut assets = Vec::new();
    let mut assemblies = Vec::new();
    for path in paths {
        let pack: Value = serde_json::from_slice(&fs::read(&path)?)?;
        if pack["schema_version"] != json!(1) {
            return Err(format!("unsupported catalog schema in {}", path.display()).into());
        }
        assets.extend_from_slice(pack["assets"].as_array().ok_or("missing assets")?);
        assemblies.extend_from_slice(pack["assemblies"].as_array().ok_or("missing assemblies")?);
    }

    let mut rows = Vec::new();
    for asset in &assets {
        let holes = asset["holes"].as_array().ok_or("missing holes")?;
        let ports = asset["ports"].as_array().ok_or("missing ports")?;
        rows.push(json!({
            "id": asset["id"],
            "name": asset["name"],
            "aliases": asset["aliases"],
            "title_size": asset["title_size"],
            "hint": asset["hint"],
            "mounts": holes.iter().any(|hole| hole["kind"] != "component-through"),
            "pins": !asset["pins"].as_array().ok_or("missing pins")?.is_empty(),
            "ports": ports.iter().map(|port| &port["name"]).collect::<Vec<_>>(),
            "panel": !asset["panel"].is_null(),
        }));
    }
    for assembly in &assemblies {
        let board = assets
            .iter()
            .find(|asset| asset["id"] == assembly["board_id"])
            .ok_or("assembly board does not exist")?;
        let ports = board["ports"]
            .as_array()
            .ok_or("missing assembly board ports")?;
        rows.push(json!({
            "id": assembly["id"],
            "name": assembly["name"],
            "aliases": assembly["aliases"],
            "title_size": assembly["title_size"],
            "hint": assembly["hint"],
            "mounts": true,
            "pins": !board["pins"].as_array().ok_or("missing assembly board pins")?.is_empty(),
            "ports": ports.iter().map(|port| &port["name"]).collect::<Vec<_>>(),
            "panel": false,
            "stack": [
                assembly["default_gap_mm"].clone(),
                assembly["default_fan_height_mm"].clone(),
                assembly["default_transformer_height_mm"].clone()
            ]
        }));
    }
    rows.sort_by(|a, b| a["name"].as_str().cmp(&b["name"].as_str()));
    let output = PathBuf::from(env::var_os("OUT_DIR").ok_or("Cargo did not set OUT_DIR")?);
    fs::write(
        output.join("catalog.json"),
        serde_json::to_vec(&json!({
            "assets": assets, "assemblies": assemblies
        }))?,
    )?;
    fs::write(output.join("picker.json"), serde_json::to_vec(&rows)?)?;
    Ok(())
}
