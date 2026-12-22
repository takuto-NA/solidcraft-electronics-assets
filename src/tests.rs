#![allow(clippy::expect_used)]
use super::*;
use catalog::HoleKind;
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
