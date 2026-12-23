#[cfg(any(test, target_arch = "wasm32"))]
use crate::invalid;
use crate::{Catalog, Result};
use serde::Deserialize;
use serde_json::{Map, Value, json};

#[derive(Deserialize)]
struct Row {
    id: String,
    name: String,
    #[cfg(any(test, target_arch = "wasm32"))]
    aliases: Vec<String>,
    title_size: String,
    #[cfg(any(test, target_arch = "wasm32"))]
    hint: String,
    mounts: bool,
    pins: bool,
    ports: Vec<String>,
    panel: bool,
    #[serde(default)]
    stack: Option<[f64; 3]>,
}

fn rows() -> Result<Vec<Row>> {
    Ok(serde_json::from_str(include_str!(concat!(
        env!("OUT_DIR"),
        "/picker.json"
    )))?)
}

impl Row {
    fn offered(&self, entry: &str) -> bool {
        match entry {
            "mounting" => self.mounts,
            "pins" => self.pins,
            "port-access" => !self.ports.is_empty(),
            _ => true,
        }
    }

    #[cfg(any(test, target_arch = "wasm32"))]
    fn matches(&self, filter: &str) -> bool {
        let searchable =
            format!("{} {} {}", self.id, self.name, self.aliases.join(" ")).to_lowercase();
        filter
            .split_whitespace()
            .all(|word| searchable.contains(word))
    }

    fn option(&self) -> Value {
        json!({"const":self.id,"title":format!("{} — {}",self.name,self.title_size)})
    }
}

fn length(title: &str, min: f64, max: f64, default: Option<f64>, description: &str) -> Value {
    let mut field = json!({"type":"number","title":title,"minimum":min,"maximum":max,"unit":"mm"});
    if let Some(default) = default {
        field["default"] = json!(default);
    }
    if !description.is_empty() {
        field["description"] = json!(description);
    }
    field
}

fn position(properties: &mut Map<String, Value>) {
    for (key, label) in [
        ("x_mm", "Offset X"),
        ("y_mm", "Offset Y"),
        ("z_mm", "Offset Z"),
    ] {
        properties.insert(
            key.into(),
            length(
                label,
                -100_000.0,
                100_000.0,
                Some(0.0),
                if key == "x_mm" {
                    "Location of the catalog datum in the active component's coordinates."
                } else {
                    ""
                },
            ),
        );
    }
}

fn matches_any(ids: &[&str]) -> Value {
    json!({"field":"asset_id","in":ids})
}

fn picker_entry(rows: &[Row], entry: &str, title: &str, description: &str) -> Value {
    let options = rows
        .iter()
        .filter(|row| row.offered(entry))
        .map(Row::option)
        .collect::<Vec<_>>();
    let mut properties = Map::new();
    properties.insert(
        "asset_id".into(),
        json!({
            "type":"string","title":"Product","oneOf":options,
            "x-solidcraft-help":"https://github.com/takuto-NA/solidcraft-electronics-assets/blob/main/docs/catalog.md"
        }),
    );
    properties.insert(
        "model_filter".into(),
        json!({
            "type":"string","title":"Filter by model or SKU","default":"","maxLength":128
        }),
    );
    if entry == "insert" {
        let panels = rows
            .iter()
            .filter(|row| row.panel)
            .map(|row| row.id.as_str())
            .collect::<Vec<_>>();
        let mut panel = length(
            "Panel thickness",
            0.0,
            6.0,
            Some(3.0),
            "Front panel thickness. Dial ring bears against the back face.",
        );
        panel["x-solidcraft-visible-when"] = matches_any(&panels);
        properties.insert("panel_thickness_mm".into(), panel);
        let stacks = rows
            .iter()
            .filter(|row| row.stack.is_some())
            .map(|row| row.id.as_str())
            .collect::<Vec<_>>();
        for (index, key, label, about) in [
            (
                0,
                "stack_gap_mm",
                "PCB-to-PCB gap",
                "Distance from the Pi PCB upper surface to HAT PCB underside. Enter your measured standoff length.",
            ),
            (
                1,
                "fan_height_mm",
                "Fan & screws above HAT",
                "Height from top of HAT PCB to highest fan or screw-head surface.",
            ),
            (
                2,
                "transformer_height_mm",
                "Transformer above HAT",
                "Height from top of HAT PCB to the transformer top.",
            ),
        ] {
            let mut field = length(label, 0.5, 50.0, None, about);
            field["x-solidcraft-visible-when"] = matches_any(&stacks);
            field["x-solidcraft-defaults"] = json!(
                rows.iter()
                    .filter_map(|row| { row.stack.map(|stack| json!({"when":{"field":"asset_id","eq":row.id},"value":stack[index]})) })
                    .collect::<Vec<_>>()
            );
            properties.insert(key.into(), field);
        }
    }
    if entry == "mounting" {
        properties.insert(
            "hole_diameter_mm".into(),
            length(
                "Hole diameter override",
                0.0,
                100.0,
                Some(0.0),
                "Zero uses the catalog diameter. Enter a screw clearance or pilot diameter to size every generated circle.",
            ),
        );
        properties.insert(
            "margin_mm".into(),
            length(
                "Extra radius",
                0.0,
                20.0,
                Some(0.0),
                "Adds this amount to each selected circle radius.",
            ),
        );
    }
    if entry == "port-access" {
        properties.insert(
            "port".into(),
            json!({
                "type":"string","title":"Ports","x-solidcraft-choices":"hook","default":"all"
            }),
        );
        properties.insert(
            "access_mode".into(),
            json!({
                "type":"string","title":"Create","default":"volume","oneOf":[
                    {"const":"volume","title":"Access volume (straight clearance)"},
                    {"const":"sketch","title":"Opening sketch (at the port face)"}
                ]
            }),
        );
        let mut travel = length(
            "Outward travel",
            0.1,
            100.0,
            Some(12.0),
            "Straight distance out of the connector. Size it to the intended plug and cable.",
        );
        travel["x-solidcraft-visible-when"] = json!({"field":"access_mode","eq":"volume"});
        properties.insert("travel_mm".into(), travel);
        properties.insert(
            "margin_mm".into(),
            length(
                "Extra clearance each side",
                0.0,
                20.0,
                Some(1.0),
                "Margin around the outer opening rectangle. Zero uses the catalog rectangle.",
            ),
        );
    }
    if matches!(entry, "mounting" | "port-access" | "pins") {
        properties.insert(
            "reference_target".into(),
            json!({
                "type":"string","title":"Create in","default":"component",
                "description":"Create in the active component to use the reference geometry directly for enclosure cuts.",
                "oneOf":[
                    {"const":"component","title":"Separate reference component"},
                    {"const":"active","title":"Active component"}
                ]
            }),
        );
    }
    // Most users can insert a model or reference at its catalog datum.
    // Keep placement available as one folded section; its values are still
    // part of the ordinary command schema and are saved with the inserted asset.
    properties.insert(
        "rotation_deg".into(),
        json!({
            "type":"string","title":"Rotation about Z","default":"0",
            "description":"Rotate around the catalog datum, viewed from above.",
            "oneOf":[
                {"const":"0","title":"0° (catalog orientation)"},
                {"const":"90","title":"+90°"},
                {"const":"180","title":"180°"},
                {"const":"-90","title":"−90°"}
            ],
            "x-solidcraft-section":if entry == "dimensions" {"Orientation"} else {"Placement"},
            "x-solidcraft-section-open":false
        }),
    );
    if entry != "dimensions" {
        position(&mut properties);
    }
    let submit = match entry {
        "dimensions" => "View dimensions",
        "mounting" | "pins" => "Create sketch",
        "port-access" => "Create",
        _ => "Insert",
    };
    let mut declaration = json!({
        "name":entry,"effect":if entry == "dimensions" {"read"} else {"edit"},
        "dialog_hook":true,
        "input_schema":{
            "type":"object","title":title,"description":description,
            "additionalProperties":false,"required":["asset_id"],"properties":properties,
            "x-solidcraft-field-order":"declared",
            "x-solidcraft-sections":"collapsible",
            "x-solidcraft-submit-label":submit
        }
    });
    if entry == "insert" {
        declaration["slots"] = json!([{"kind":"ribbon","name":"Model","label":"Electronics"}]);
        declaration["input_schema"]["x-solidcraft-icon"] = json!("icons/electronics-model.svg");
    }
    declaration
}

pub fn manifest() -> Result<Value> {
    Catalog::embedded()?.validate()?;
    let rows = rows()?;
    let entries = vec![
        picker_entry(
            &rows,
            "insert",
            "Insert electronics model",
            "Choose the product to preview its mechanical reference geometry.",
        ),
        picker_entry(
            &rows,
            "dimensions",
            "View dimensions",
            "Read the sources, nominal dimensions, uncertain dimensions, connector positions and reference extents.",
        ),
        picker_entry(
            &rows,
            "mounting",
            "Sketch mounting holes",
            "Sketch mounting holes or panel cutouts. Nominal threads and unknown depths remain reference geometry.",
        ),
        picker_entry(
            &rows,
            "port-access",
            "Create port access",
            "Insert plane rectangles or straight clearance volumes for an enclosure's port openings.",
        ),
        picker_entry(
            &rows,
            "pins",
            "Sketch pin positions",
            "Sketch documented header row centers and drill circles where diameter is known.",
        ),
    ];
    Ok(json!({
        "id":"electronics-assets","name":"Electronics Assets",
        "version":env!("CARGO_PKG_VERSION"),
        "description":"Offline mechanical references for electronics enclosure design, with mounting patterns, port access and Raspberry Pi PoE stacks.",
        "min_host_version":"0.68.0",
        "updates":{"github":"takuto-NA/solidcraft-electronics-assets"},
        "capabilities":["commands@0.2","dialog@0.1","storage@0.1"],
        "runtime":{
            "module":"electronics-assets.wasm",
            "commands":[
                "component.activate","component.create","component.list",
                "sketch.circle.center","sketch.constraint.fix","sketch.create","sketch.finish",
                "sketch.line","sketch.point","sketch.rectangle.rounded","sketch.rectangle.two_point",
                "solid.box","solid.cylinder","solid.extrude"
            ],
            "entries":entries,
            "ribbon_groups":[{
                "label":"Electronics tools",
                "icon":"icons/electronics-tools.svg",
                "entries":["mounting","port-access","pins","-","dimensions"]
            }],
            "data_format":1,
            "limits":{"fuel":500000000,"memory_mib":32,"deadline_ms":5000,"host_calls":256}
        }
    }))
}

#[cfg(any(test, target_arch = "wasm32"))]
pub(crate) fn dialog_patch(entry: &str, values: &Value) -> Result<Value> {
    if !["insert", "dimensions", "mounting", "pins", "port-access"].contains(&entry) {
        return Err(invalid("entry", "unknown catalog form"));
    }
    let query = values["model_filter"]
        .as_str()
        .unwrap_or_default()
        .trim()
        .to_lowercase();
    if query.chars().count() > 128 {
        return Err(invalid("model_filter", "use up to 128 characters"));
    }
    let catalog_rows = rows()?;
    let filtered = catalog_rows
        .iter()
        .filter(|row| row.offered(entry) && row.matches(&query))
        .collect::<Vec<_>>();
    let selected = values["asset_id"]
        .as_str()
        .and_then(|id| filtered.iter().find(|row| row.id == id))
        .copied();

    let mut patch = json!({
        "asset_id":{
            "choices":filtered.iter().map(|row| &row.id).collect::<Vec<_>>()
        }
    });
    if filtered.is_empty() {
        patch["model_filter"] = json!({"hint":"No matching product. Clear or change the search."});
    }
    if let Some(row) = selected {
        patch["asset_id"]["hint"] = json!(row.hint);
        if entry == "insert"
            && let Some(stack) = row.stack
        {
            for (key, value) in [
                ("stack_gap_mm", stack[0]),
                ("fan_height_mm", stack[1]),
                ("transformer_height_mm", stack[2]),
            ] {
                patch[key] = json!({"default":value});
            }
        }
    }
    if entry == "port-access" {
        let mut choices = vec![json!({"const":"all","title":"All modeled ports"})];
        if let Some(row) = selected {
            choices.extend(
                row.ports
                    .iter()
                    .map(|name| json!({"const":name,"title":name})),
            );
        }
        patch["port"] = json!({"choices":choices,"default":"all"});
    }
    Ok(patch)
}
