#![allow(clippy::expect_used)]
use super::*;
use catalog::{Evidence, Hole, HoleKind, Shape};
use geometry::{clearance_bounds, model_plan};
use serde_json::json;

fn params(id: &str) -> Params {
    serde_json::from_value(json!({"asset_id":id})).expect("test parameters")
}

fn approximately(actual: f64, expected: f64) {
    assert!((actual - expected).abs() < 1e-8, "{actual} != {expected}");
}

#[test]
fn catalog_is_consistent() {
    let catalog = Catalog::embedded().expect("catalog parses");
    catalog.validate().expect("all catalog records valid");
    assert!(catalog.assets.len() >= 15);
    assert_eq!(catalog.assemblies.len(), 2);
}

#[test]
fn dial_has_independent_panel_and_outer_diameters() {
    let catalog = Catalog::embedded().expect("catalog");
    for id in ["m5stack-dial", "m5stack-dial-v1-1"] {
        let asset = catalog.asset(id).expect("dial");
        let panel = asset.panel.as_ref().expect("panel");
        approximately(panel.diameter_mm, 45.0);
        approximately(panel.tolerance_mm, 0.2);
        approximately(panel.max_thickness_mm, 6.0);
        let plan =
            model_plan(&catalog, &catalog.select(id).expect("dial"), &params(id)).expect("plan");
        let [min, max] = plan.bounds().expect("bounds");
        assert_eq!(min, [-25.5, -25.5, -17.7]);
        assert_eq!(max, [25.5, 25.5, 14.6]);
        approximately(max[2] - min[2], 32.3);
    }
}

#[test]
fn u005_mounting_bores_and_knob_height_match_drawing() {
    let catalog = Catalog::embedded().expect("catalog");
    let id = "m5stack-unit-angle-u005";
    let asset = catalog.asset(id).expect("angle");
    let holes: Vec<_> = asset
        .holes
        .iter()
        .map(|hole| (hole.center_mm, hole.diameter_mm))
        .collect();
    assert_eq!(
        holes,
        vec![([4.0, 12.0], Some(5.0)), ([20.0, 12.0], Some(5.0))]
    );
    assert!(
        asset
            .holes
            .iter()
            .all(|hole| hole.kind == HoleKind::BoardThrough)
    );
    let plan =
        model_plan(&catalog, &catalog.select(id).expect("angle"), &params(id)).expect("plan");
    assert_eq!(
        plan.bounds().expect("bounds"),
        [[0.0, 0.0, 0.0], [24.0, 32.0, 22.3]]
    );
}

#[test]
fn hex_outline_led_pitch_and_rear_access_match_the_drawing() {
    let catalog = Catalog::embedded().expect("catalog");
    let id = "m5stack-unit-hex-a045";
    let asset = catalog.asset(id).expect("HEX");
    assert_eq!(asset.parts[0].shape, Shape::Polygon);
    assert_eq!(
        asset.parts[0].outline_xy_mm,
        vec![
            [-18.0, 0.0],
            [-9.0, -15.6],
            [9.0, -15.6],
            [18.0, 0.0],
            [9.0, 15.6],
            [-9.0, 15.6]
        ]
    );
    assert!(
        asset.holes.is_empty(),
        "unlabelled castellations are not a mounting pattern"
    );
    let leds: Vec<_> = asset
        .parts
        .iter()
        .filter(|p| p.name.starts_with("LED row "))
        .collect();
    assert_eq!(leds.len(), 37);
    let center = |part: &catalog::Part, axis: usize| (part.min_mm[axis] + part.max_mm[axis]) / 2.0;
    approximately(center(leds[1], 0) - center(leds[0], 0), 5.0);
    approximately(center(leds[0], 1) - center(leds[4], 1), 4.33);
    let selected = catalog.select(id).expect("selection");
    let mut p = params(id);
    let [min, max] = model_plan(&catalog, &selected, &p)
        .expect("model")
        .bounds()
        .expect("bounds");
    for (actual, expected) in min
        .into_iter()
        .chain(max)
        .zip([-18.0, -15.6, -5.3, 18.0, 15.6, 1.65])
    {
        approximately(actual, expected);
    }
    p.rotation_deg = Rotation::Quarter;
    let [min, max] = model_plan(&catalog, &selected, &p)
        .expect("rotated model")
        .bounds()
        .expect("bounds");
    for (actual, expected) in min
        .into_iter()
        .chain(max)
        .zip([-15.6, -18.0, -5.3, 15.6, 18.0, 1.65])
    {
        approximately(actual, expected);
    }
    assert_eq!(asset.ports.len(), 3);
    for (actual, expected) in clearance_bounds(&asset.ports[0], 0.0, 10.0)
        .into_iter()
        .flatten()
        .zip([13.9, -6.0, -5.3, 23.9, 6.0, 0.0])
    {
        approximately(actual, expected);
    }
}

#[test]
fn invalid_polygon_outline_and_bore_are_rejected() {
    let mut catalog = Catalog::embedded().expect("catalog");
    let asset = catalog
        .assets
        .iter_mut()
        .find(|a| a.id == "m5stack-unit-hex-a045")
        .expect("HEX");
    let outline = asset.parts[0].outline_xy_mm.clone();
    asset.parts[0].outline_xy_mm.swap(1, 2);
    assert!(catalog.validate().is_err());
    let asset = catalog
        .assets
        .iter_mut()
        .find(|a| a.id == "m5stack-unit-hex-a045")
        .expect("HEX");
    asset.parts[0].outline_xy_mm = outline;
    asset.holes.push(Hole {
        name: "Outside polygon".into(),
        center_mm: [16.0, 12.0],
        diameter_mm: Some(0.5),
        kind: HoleKind::BoardThrough,
        group: "Test".into(),
        plane_mm: 0.0,
        evidence: Evidence::assumption("Test bore within the bounding box but outside the outline"),
        land_diameter_mm: None,
    });
    assert!(catalog.validate().is_err());
}

#[test]
fn motion_base_mounts_pins_and_installed_cell_envelope() {
    let catalog = Catalog::embedded().expect("catalog");
    let id = "m5stack-atomic-motion-base-a090";
    let asset = catalog.asset(id).expect("Motion Base");
    let through: Vec<_> = asset
        .holes
        .iter()
        .filter(|h| h.kind.is_through())
        .map(|h| (h.center_mm, h.diameter_mm))
        .collect();
    assert_eq!(
        through,
        vec![([4.0, 20.0], Some(4.85)), ([20.0, 20.0], Some(4.85))]
    );
    let atom_fixing = &asset.holes[2];
    assert_eq!(atom_fixing.center_mm, [12.0, 12.0]);
    assert_eq!(atom_fixing.diameter_mm, None);
    assert_eq!(atom_fixing.plane_mm, 10.4);
    assert_eq!(asset.pins.iter().map(|row| row.count).sum::<u32>(), 9);
    for row in &asset.pins {
        assert_eq!(row.step_mm, [0.0, 2.54]);
        approximately(row.plane_mm, 10.4);
    }
    let [min, max] = model_plan(
        &catalog,
        &catalog.select(id).expect("selection"),
        &params(id),
    )
    .expect("model")
    .bounds()
    .expect("bounds");
    for (actual, expected) in min
        .into_iter()
        .chain(max)
        .zip([0.0, -3.4, 0.0, 24.0, 72.0, 25.6])
    {
        approximately(actual, expected);
    }
    let grove_c = asset
        .ports
        .iter()
        .find(|p| p.name == "Port C (blue Grove)")
        .expect("Port C");
    assert_eq!(grove_c.axis.index(), 0);
    assert!(!grove_c.axis.positive());
    let clearance = clearance_bounds(grove_c, 1.0, 12.0);
    for (actual, expected) in clearance
        .into_iter()
        .flatten()
        .zip([-12.0, 24.2, -1.0, 0.0, 36.9, 6.5])
    {
        approximately(actual, expected);
    }
}

#[test]
fn quarter_turn_keeps_the_model_and_access_at_the_same_datum() {
    let catalog = Catalog::embedded().expect("catalog");
    let asset = catalog.asset("m5stack-unit-angle-u005").expect("angle");
    let mut p = params(&asset.id);
    p.rotation_deg = Rotation::NegativeQuarter;
    p.x_mm = 13.5;
    p.y_mm = 12.0;
    p.z_mm = 21.8;
    let plan = model_plan(&catalog, &catalog.select(&asset.id).expect("angle"), &p).expect("plan");
    let [min, max] = plan.bounds().expect("bounds");
    for (actual, expected) in min
        .into_iter()
        .chain(max)
        .zip([13.5, -12.0, 21.8, 45.5, 12.0, 44.1])
    {
        approximately(actual, expected);
    }
    let [min, max] = clearance_bounds(&asset.ports[0], 0.8, 12.0);
    let [min, max] = p.rotation_deg.bounds(min, max);
    for (actual, expected) in min
        .into_iter()
        .chain(max)
        .zip([-12.0, -17.9, 1.8, 0.0, -6.1, 8.8])
    {
        // The connector travels toward −X from the rotated datum.
        approximately(actual, expected);
    }
}

#[test]
fn pi4_mount_locations_and_stack_clearance() {
    let catalog = Catalog::embedded().expect("catalog");
    let pi = catalog.asset("raspberry-pi-4b").expect("pi");
    assert_eq!(
        pi.holes.iter().map(|h| h.center_mm).collect::<Vec<_>>(),
        vec![[3.5, 3.5], [61.5, 3.5], [3.5, 52.5], [61.5, 52.5]]
    );
    for hole in &pi.holes {
        assert_eq!(hole.diameter_mm, Some(2.7));
    }
    let id = "raspberry-pi-4b-poe-plus";
    let selected = catalog.select(id).expect("stack");
    let mut p = params(id);
    let plan = model_plan(&catalog, &selected, &p).expect("stack plan");
    let [min, max] = plan.bounds().expect("bounds");
    approximately(min[2], -1.8);
    approximately(max[2], 20.7);
    p.stack_gap_mm = Some(12.0);
    p.fan_height_mm = Some(9.0);
    p.z_mm = 5.0;
    let custom = model_plan(&catalog, &selected, &p).expect("custom stack");
    let [min, max] = custom.bounds().expect("bounds");
    approximately(min[2], 3.2);
    approximately(max[2], 29.2);
}

#[test]
fn port_sweep_uses_outward_direction_and_only_transverse_margin() {
    let catalog = Catalog::embedded().expect("catalog");
    let pi = catalog.asset("raspberry-pi-4b").expect("pi");
    let ethernet = pi
        .ports
        .iter()
        .find(|p| p.name.starts_with("Ethernet"))
        .expect("ethernet");
    let actual = clearance_bounds(ethernet, 1.0, 12.0);
    for (a, e) in actual
        .into_iter()
        .flatten()
        .zip([88.0, 37.0, 0.6, 100.0, 54.5, 16.1])
    {
        approximately(a, e);
    }
    let dial = catalog.asset("m5stack-dial").expect("dial");
    let rear = dial
        .ports
        .iter()
        .find(|p| p.name.starts_with("Grove A"))
        .expect("rear port");
    assert_eq!(
        clearance_bounds(rear, 0.0, 10.0),
        [[-19.5, -5.0, -24.2], [-14.5, 5.0, -14.2]]
    );
}

#[test]
fn picker_filters_by_sku_and_by_entry_availability() {
    let reply = manifest::dialog_patch(
        "insert",
        &json!({"model_filter":"u005","asset_id":"m5stack-unit-angle-u005"}),
    )
    .expect("hook");
    assert_eq!(
        reply["asset_id"]["choices"],
        json!(["m5stack-unit-angle-u005"])
    );
    assert!(
        reply["asset_id"]["hint"]
            .as_str()
            .expect("hint")
            .contains("Ø5")
    );
    let pins = manifest::dialog_patch("pins", &json!({"model_filter":"esp32"})).expect("hook");
    assert_eq!(
        pins["asset_id"]["choices"]
            .as_array()
            .expect("choices")
            .len(),
        2
    );
    for (sku, id) in [
        ("6058", "m5stack-unit-hex-a045"),
        ("9511", "m5stack-atomic-motion-base-a090"),
    ] {
        let reply =
            manifest::dialog_patch("insert", &json!({"model_filter":sku})).expect("retailer SKU");
        assert_eq!(reply["asset_id"]["choices"], json!([id]));
    }
    let hex_mounting =
        manifest::dialog_patch("mounting", &json!({"model_filter":"a045"})).expect("mounting hook");
    assert_eq!(hex_mounting["asset_id"]["choices"], json!([]));
    let motion_pins =
        manifest::dialog_patch("pins", &json!({"model_filter":"a090"})).expect("pin hook");
    assert_eq!(
        motion_pins["asset_id"]["choices"],
        json!(["m5stack-atomic-motion-base-a090"])
    );
}

#[test]
fn ribbon_exposes_model_insertion_and_one_reference_menu() {
    let manifest = manifest().expect("manifest");
    let runtime = &manifest["runtime"];
    let entries = runtime["entries"].as_array().expect("entries");
    assert_eq!(entries.len(), 5);
    let groups = runtime["ribbon_groups"].as_array().expect("groups");
    assert_eq!(groups.len(), 1);
    assert_eq!(groups[0]["label"], "Electronics tools");
    assert_eq!(
        groups[0]["entries"],
        json!(["mounting", "port-access", "pins", "-", "dimensions"])
    );
    let grouped = groups[0]["entries"].as_array().expect("group members");
    let standalone: Vec<_> = entries
        .iter()
        .filter(|entry| !grouped.contains(&entry["name"]))
        .collect();
    assert_eq!(standalone.len(), 1);
    assert_eq!(standalone[0]["name"], "insert");
    assert_eq!(
        standalone[0]["slots"],
        json!([{"kind":"ribbon","name":"Model","label":"Electronics"}])
    );
    assert!(entries.iter().all(|entry| entry["host_ui"] != false));
}

#[test]
fn pickers_keep_placement_folded_and_product_options_before_it() {
    let manifest = manifest().expect("manifest");
    for entry in manifest["runtime"]["entries"].as_array().expect("entries") {
        let schema = &entry["input_schema"];
        let fields = schema["properties"].as_object().expect("properties");
        let keys: Vec<_> = fields.keys().map(String::as_str).collect();
        assert_eq!(&keys[..2], ["asset_id", "model_filter"]);
        assert_eq!(schema["x-solidcraft-field-order"], "declared");
        assert_eq!(schema["x-solidcraft-sections"], "collapsible");
        assert_eq!(schema["required"], json!(["asset_id"]));
        let rotation = &fields["rotation_deg"];
        assert_eq!(rotation["default"], "0");
        assert_eq!(rotation["x-solidcraft-section-open"], false);
        if entry["name"] == "dimensions" {
            assert_eq!(rotation["x-solidcraft-section"], "Orientation");
            assert_eq!(keys.last(), Some(&"rotation_deg"));
        } else {
            assert_eq!(rotation["x-solidcraft-section"], "Placement");
            assert_eq!(
                &keys[keys.len() - 4..],
                ["rotation_deg", "x_mm", "y_mm", "z_mm"]
            );
            for axis in ["x_mm", "y_mm", "z_mm"] {
                assert_eq!(fields[axis]["default"], 0.0);
            }
        }
        if entry["name"] == "insert" {
            for field in [
                "panel_thickness_mm",
                "stack_gap_mm",
                "fan_height_mm",
                "transformer_height_mm",
            ] {
                assert_eq!(
                    fields[field]["x-solidcraft-visible-when"]["field"],
                    "asset_id"
                );
                assert!(keys[2..keys.len() - 4].contains(&field));
            }
        }
    }
}

#[test]
fn inputs_have_bounded_offsets_and_dimensions() {
    let mut p = params("m5stack-dial");
    p.panel_thickness_mm = Some(7.0);
    assert!(p.validate().is_err());
    p.panel_thickness_mm = Some(2.0);
    p.x_mm = f64::NAN;
    assert!(p.validate().is_err());
}
