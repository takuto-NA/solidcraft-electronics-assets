use crate::catalog::{Asset, Catalog, Evidence, Hole, Part, Port, Role, Selection, Shape};
use crate::{AccessMode, Error, Params, ReferenceTarget, Result, Rotation, Runner, invalid};
use serde::Serialize;
use serde_json::{Value, json};

#[derive(Debug, Serialize)]
pub(crate) struct Group {
    label: String,
    offset_mm: [f64; 3],
    parts: Vec<Part>,
    holes: Vec<Hole>,
}

#[derive(Debug, Serialize)]
pub(crate) struct ModelPlan {
    groups: Vec<Group>,
    pub settings: Value,
}

fn plus(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    std::array::from_fn(|i| a[i] + b[i])
}

impl ModelPlan {
    pub fn bounds(&self) -> Result<[[f64; 3]; 2]> {
        let mut min = [f64::INFINITY; 3];
        let mut max = [f64::NEG_INFINITY; 3];
        for group in &self.groups {
            for part in &group.parts {
                for i in 0..3 {
                    min[i] = min[i].min(part.min_mm[i] + group.offset_mm[i]);
                    max[i] = max[i].max(part.max_mm[i] + group.offset_mm[i]);
                }
            }
        }
        if min.iter().chain(&max).any(|v| !v.is_finite()) {
            return Err(invalid("geometry", "empty or nonfinite model"));
        }
        Ok([min, max])
    }
}

fn group(asset: &Asset, offset: [f64; 3]) -> Group {
    Group {
        label: asset.name.clone(),
        offset_mm: offset,
        parts: asset.parts.clone(),
        holes: asset.holes.clone(),
    }
}

pub(crate) fn model_plan(
    catalog: &Catalog,
    selected: &Selection<'_>,
    params: &Params,
) -> Result<ModelPlan> {
    let mut plan = match selected {
        Selection::Asset(asset) => {
            let mut group = group(asset, params.offset());
            let mut settings = json!({});
            if let Some(panel) = &asset.panel {
                let thickness = params
                    .panel_thickness_mm
                    .unwrap_or(panel.default_thickness_mm);
                if thickness > panel.max_thickness_mm {
                    return Err(invalid(
                        "panel_thickness_mm",
                        "exceeds panel thickness range",
                    ));
                }
                for part in &mut group.parts {
                    if part.role == Role::PanelNut {
                        part.min_mm[2] -= thickness;
                        part.max_mm[2] -= thickness;
                    }
                }
                settings = json!({"panel_thickness_mm": thickness});
            }
            ModelPlan {
                groups: vec![group],
                settings,
            }
        }
        Selection::Assembly(assembly) => {
            let board = catalog.asset(&assembly.board_id)?;
            let hat = catalog.asset(&assembly.hat_id)?;
            let gap = params.stack_gap_mm.unwrap_or(assembly.default_gap_mm);
            let fan = params
                .fan_height_mm
                .unwrap_or(assembly.default_fan_height_mm);
            let transformer = params
                .transformer_height_mm
                .unwrap_or(assembly.default_transformer_height_mm);
            let board_top = board
                .parts
                .first()
                .ok_or_else(|| invalid("board", "missing substrate"))?
                .max_mm[2];
            let hat_thickness = hat
                .parts
                .first()
                .ok_or_else(|| invalid("hat", "missing substrate"))?
                .max_mm[2];

            // The socket and its mating pins occupy the same reference
            // envelope. In a stack we represent them together once.
            let mut base = group(board, params.offset());
            base.parts.retain(|part| part.role != Role::Mating);
            let mut top = group(hat, plus(params.offset(), [0.0, 0.0, board_top + gap]));
            for part in &mut top.parts {
                match part.role {
                    Role::Mating => part.min_mm[2] = -gap,
                    Role::Fan => part.max_mm[2] = part.min_mm[2] + fan,
                    Role::Transformer => part.max_mm[2] = part.min_mm[2] + transformer,
                    _ => {}
                }
            }

            let mut spacers = Group {
                label: "Stack hardware (reference)".into(),
                offset_mm: params.offset(),
                parts: vec![],
                holes: vec![],
            };
            let radius = assembly.spacer_diameter_mm / 2.0;
            for hole in board.holes.iter().filter(|hole| hole.kind.is_through()) {
                let [x, y] = hole.center_mm;
                let xy = Evidence::assumption(&assembly.spacer_evidence);
                let shapes = [
                    ("Spacer", board_top, board_top + gap),
                    (
                        "HAT screw head",
                        board_top + gap + hat_thickness,
                        board_top + gap + hat_thickness + 1.5,
                    ),
                    ("Pi screw head", -1.5, 0.0),
                ];
                for (label, bottom, top) in shapes {
                    spacers.parts.push(Part {
                        name: format!("{label} {}", hole.name),
                        shape: Shape::Cylinder,
                        min_mm: [x-radius, y-radius, bottom],
                        max_mm: [x+radius, y+radius, top],
                        xy: xy.clone(),
                        z: Evidence::assumption("Gap is a user-selected or default value; head heights are 1.5 mm planning envelopes."),
                        radius_mm: None,
                        inner_diameter_mm: None,
                        outline_xy_mm: vec![],
                        role: Role::Ordinary,
                        reliefs: vec![],
                    });
                }
            }
            ModelPlan {
                groups: vec![base, top, spacers],
                settings: json!({
                    "stack_gap_mm": gap,
                    "fan_height_mm": fan,
                    "transformer_height_mm": transformer,
                    "hat_pcb_bottom_mm": board_top + gap,
                    "hat_pcb_top_mm": board_top + gap + hat_thickness,
                    "height_basis": "Reference estimates and entered values; verify actual fasteners and component heights."
                }),
            }
        }
    };
    let rotation = params.rotation_deg;
    for group in &mut plan.groups {
        for part in &mut group.parts {
            [part.min_mm, part.max_mm] = rotation.bounds(part.min_mm, part.max_mm);
            for point in &mut part.outline_xy_mm {
                *point = rotation.xy(*point);
            }
            for relief in &mut part.reliefs {
                let [min, max] = rotation.bounds(
                    [relief.min_xy_mm[0], relief.min_xy_mm[1], 0.0],
                    [relief.max_xy_mm[0], relief.max_xy_mm[1], 0.0],
                );
                relief.min_xy_mm = [min[0], min[1]];
                relief.max_xy_mm = [max[0], max[1]];
            }
        }
        for hole in &mut group.holes {
            hole.center_mm = rotation.xy(hole.center_mm);
        }
    }
    plan.settings["rotation_deg"] = json!(rotation);
    Ok(plan)
}

struct ActiveComponent {
    previous: u64,
    previous_path: Value,
    component: u64,
}

enum ReferenceOutput {
    Component(ActiveComponent),
    Active(u64),
}

fn number(reply: &Value, key: &str) -> Result<u64> {
    reply[key]
        .as_u64()
        .ok_or_else(|| Error::Host(format!("SolidCraft omitted {key}")))
}

fn strings(value: &Value) -> Result<Vec<String>> {
    value
        .as_array()
        .ok_or_else(|| Error::Host("SolidCraft omitted entity list".into()))?
        .iter()
        .map(|v| {
            v.as_str()
                .map(str::to_owned)
                .ok_or_else(|| Error::Host("invalid entity in SolidCraft reply".into()))
        })
        .collect()
}

impl ActiveComponent {
    fn create(runner: &mut impl Runner, name: &str) -> Result<Self> {
        let previous = runner.run("component.list", json!({"compact":true}))?;
        let previous_id = number(&previous, "active")?;
        let previous_path = previous["active_path"].clone();
        let reply = runner.run("component.create", json!({"name":name,"activate":true}))?;
        Ok(Self {
            previous: previous_id,
            previous_path,
            component: number(&reply, "component")?,
        })
    }

    fn restore(self, runner: &mut impl Runner, snapshot: &Value) -> Result<u64> {
        let path = format!("instances/component-{}.json", self.component);
        runner.save_snapshot(&path, &serde_json::to_vec_pretty(snapshot)?)?;
        let mut args = json!({"component":self.previous});
        if let Some(path) = self
            .previous_path
            .as_array()
            .filter(|path| !path.is_empty())
        {
            args["path"] = self.previous_path.clone();
            if let Some(occurrence) = path.last() {
                args["occurrence"] = occurrence.clone();
            }
        }
        runner.run("component.activate", args)?;
        Ok(self.component)
    }
}

impl ReferenceOutput {
    fn create(runner: &mut impl Runner, target: ReferenceTarget, name: &str) -> Result<Self> {
        match target {
            ReferenceTarget::Component => {
                Ok(Self::Component(ActiveComponent::create(runner, name)?))
            }
            ReferenceTarget::Active => {
                let reply = runner.run("component.list", json!({"compact":true}))?;
                Ok(Self::Active(number(&reply, "active")?))
            }
        }
    }

    fn complete(
        self,
        runner: &mut impl Runner,
        entry: &str,
        first_reference: &str,
        snapshot: &Value,
    ) -> Result<u64> {
        match self {
            Self::Component(component) => component.restore(runner, snapshot),
            Self::Active(component) => {
                runner.save_snapshot(
                    &format!("references/{entry}-{first_reference}.json"),
                    &serde_json::to_vec_pretty(snapshot)?,
                )?;
                Ok(component)
            }
        }
    }
}

fn sketch(
    runner: &mut impl Runner,
    name: &str,
    origin: [f64; 3],
    x_dir: [f64; 3],
    y_dir: [f64; 3],
) -> Result<String> {
    let reply = runner.run(
        "sketch.create",
        json!({
            "plane":{"origin":origin,"x_dir":x_dir,"y_dir":y_dir},
            "frame":"component", "name":name,
        }),
    )?;
    Ok(number(&reply, "sketch")?.to_string())
}

fn xy_sketch(runner: &mut impl Runner, name: &str, origin: [f64; 3]) -> Result<String> {
    sketch(runner, name, origin, [1.0, 0.0, 0.0], [0.0, 1.0, 0.0])
}

fn circle(
    runner: &mut impl Runner,
    sketch: &str,
    center: [f64; 2],
    diameter: f64,
    construction: bool,
) -> Result<Vec<String>> {
    let reply = runner.run(
        "sketch.circle.center",
        json!({
            "center":center,"diameter":diameter,"construction":construction,
            "connect":false,"sketch":sketch,
        }),
    )?;
    strings(&reply["created"]["curves"])
}

fn point(runner: &mut impl Runner, sketch: &str, center: [f64; 2]) -> Result<Vec<String>> {
    let reply = runner.run(
        "sketch.point",
        json!({"point":center,"connect":false,"sketch":sketch}),
    )?;
    strings(&reply["created"]["points"])
}

fn fix(runner: &mut impl Runner, sketch: &str, entities: &[String]) -> Result<()> {
    if !entities.is_empty() {
        runner.run(
            "sketch.constraint.fix",
            json!({"sketch":sketch,"entities":entities,"fixed":true}),
        )?;
    }
    Ok(())
}

fn finish(runner: &mut impl Runner) -> Result<()> {
    runner.run("sketch.finish", json!({}))?;
    Ok(())
}

fn body_name(reply: &Value) -> Result<String> {
    let names = strings(&reply["created_bodies"])?;
    if let [body] = names.as_slice() {
        Ok(body.clone())
    } else {
        Err(Error::Host(format!(
            "expected one newly created body, got {}",
            names.len()
        )))
    }
}

fn draw_part(
    runner: &mut impl Runner,
    part: &Part,
    holes: &[&Hole],
    offset: [f64; 3],
    label: &str,
) -> Result<String> {
    let min = plus(part.min_mm, offset);
    let [x, y, z] = part.size();

    let name = if part.approximate() {
        format!("{label} (ref)")
    } else {
        label.to_owned()
    };
    let body = match part.shape {
        Shape::Box if holes.is_empty() => body_name(&runner.run("solid.box", json!({
            "length":x,"width":y,"height":z,"corner":min,"operation":"new","name":name,"body_name":name
        }))?)?,
        Shape::Cylinder if holes.is_empty() => body_name(&runner.run("solid.cylinder", json!({
            "diameter":x,"height":z,"base":[min[0]+x/2.0,min[1]+y/2.0,min[2]],
            "operation":"new","name":name,"body_name":name
        }))?)?,
        _ => {
            // The sketch's local X/Y use the asset frame. Translating only
            // its plane keeps the hole center data and extent in one datum.
            let sk = xy_sketch(runner, &format!("{name} profile"), [offset[0],offset[1],min[2]])?;
            let p0 = [part.min_mm[0],part.min_mm[1]];
            let p1 = [part.max_mm[0],part.max_mm[1]];
            let mut fixed = Vec::new();
            match part.shape {
                Shape::Box => {
                    runner.run("sketch.rectangle.two_point", json!({"p0":p0,"p1":p1,"sketch":sk,"connect":false}))?;
                }
                Shape::RoundedRectangle => {
                    let radius = part.radius_mm.ok_or_else(|| invalid("geometry", "missing rounded corner radius"))?;
                    runner.run("sketch.rectangle.rounded", json!({
                        "p0":p0,"p1":p1,"radius":radius,"sketch":sk,"connect":false
                    }))?;
                }
                Shape::Polygon => {
                    let reply = runner.run("sketch.line", json!({
                        "points":part.outline_xy_mm,"closed":true,"infer":false,"sketch":sk,"connect":false
                    }))?;
                    fixed.extend(strings(&reply["created"]["points"])?);
                }
                Shape::Cylinder | Shape::Ring => {
                    let center = [p0[0]+x/2.0,p0[1]+y/2.0];
                    fixed.extend(circle(runner,&sk,center,x,false)?);
                    if part.shape == Shape::Ring {
                        let inner = part.inner_diameter_mm.ok_or_else(|| invalid("geometry", "missing ring bore"))?;
                        fixed.extend(circle(runner,&sk,center,inner,false)?);
                    }
                }
            }
            for hole in holes {
                let diameter = hole.diameter_mm.ok_or_else(|| invalid("geometry", "missing through-hole diameter"))?;
                fixed.extend(circle(runner,&sk,hole.center_mm,diameter,false)?);
            }
            fix(runner,&sk,&fixed)?;
            finish(runner)?;
            body_name(&runner.run("solid.extrude",json!({
                "sketch":sk,"distance":z,"operation":"new","direction":"positive","name":name,"body_name":name
            }))?)?
        }
    };
    for relief in &part.reliefs {
        let reply = runner.run(
            "solid.box",
            json!({
                "operation":"cut","targets":[body],
                "corner":[offset[0]+relief.min_xy_mm[0],offset[1]+relief.min_xy_mm[1],min[2]-0.1],
                "length":relief.max_xy_mm[0]-relief.min_xy_mm[0],
                "width":relief.max_xy_mm[1]-relief.min_xy_mm[1],
                "height":z+0.2,
                "name":format!("{name} edge relief")
            }),
        )?;
        if strings(&reply["changed_bodies"])?.is_empty() {
            return Err(Error::Host(format!("edge relief did not cut {body}")));
        }
    }
    Ok(body)
}

// A reference hole may be a through bore, a nominal thread or an opening with
// unknown depth. Only documented through bores cut the physical envelope.
fn draw_mount_sketches(
    runner: &mut impl Runner,
    holes: &[&Hole],
    offset: [f64; 3],
    label: &str,
    margin: f64,
    include_lands: bool,
) -> Result<Vec<String>> {
    let mut sets: Vec<(&str, f64, Vec<&Hole>)> = vec![];
    for hole in holes {
        if let Some(set) = sets
            .iter_mut()
            .find(|set| set.0 == hole.group && set.1 == hole.plane_mm)
        {
            set.2.push(hole);
        } else {
            sets.push((&hole.group, hole.plane_mm, vec![hole]));
        }
    }
    let mut sketches = Vec::new();
    for (group, plane, holes) in sets {
        let sk = xy_sketch(
            runner,
            &format!("{label} / {group}"),
            plus(offset, [0.0, 0.0, plane]),
        )?;
        let mut fixed = Vec::new();
        for hole in holes {
            if let Some(diameter) = hole.diameter_mm {
                fixed.extend(circle(
                    runner,
                    &sk,
                    hole.center_mm,
                    diameter + 2.0 * margin,
                    false,
                )?);
            } else {
                fixed.extend(point(runner, &sk, hole.center_mm)?);
            }
            if include_lands && let Some(diameter) = hole.land_diameter_mm {
                fixed.extend(circle(runner, &sk, hole.center_mm, diameter, true)?);
            }
        }
        fix(runner, &sk, &fixed)?;
        finish(runner)?;
        sketches.push(sk);
    }
    Ok(sketches)
}

pub(crate) fn insert_model(
    runner: &mut impl Runner,
    catalog: &Catalog,
    selected: &Selection<'_>,
    params: &Params,
) -> Result<Value> {
    let plan = model_plan(catalog, selected, params)?;
    let [min, max] = plan.bounds()?;
    let record = selected.record(catalog)?;
    let component = ActiveComponent::create(runner, &format!("{} reference", selected.name()))?;
    let mut bodies = Vec::new();
    let mut sketch_ids = Vec::new();
    for group in &plan.groups {
        for (index, part) in group.parts.iter().enumerate() {
            let holes = if index == 0 {
                group
                    .holes
                    .iter()
                    .filter(|hole| hole.kind.is_through())
                    .collect::<Vec<_>>()
            } else {
                vec![]
            };
            let label = if plan.groups.len() == 1 {
                part.name.clone()
            } else {
                format!("{} / {}", group.label, part.name)
            };
            bodies.push(draw_part(runner, part, &holes, group.offset_mm, &label)?);
        }
        let references = group
            .holes
            .iter()
            .filter(|hole| hole.kind.is_mount() && !hole.kind.is_through())
            .collect::<Vec<_>>();
        sketch_ids.extend(draw_mount_sketches(
            runner,
            &references,
            group.offset_mm,
            &group.label,
            0.0,
            false,
        )?);
    }
    let mut port_sketches = Vec::new();
    // Keep the connector faces visible on the reference model, including
    // shells whose socket openings lack verified cavity dimensions.
    let asset = selected.reference_asset(catalog)?;
    for port in &asset.ports {
        port_sketches.push(draw_port_sketch(
            runner,
            port,
            params.offset(),
            params.rotation_deg,
            0.0,
            &format!("Port / {}", port.name),
        )?);
    }
    let id = component.restore(
        runner,
        &json!({
            "plugin_version":env!("CARGO_PKG_VERSION"),
            "entry":"insert","params":params,"record":record,
            "model_plan":plan,"body_names":bodies,"reference_sketches":sketch_ids,
            "port_sketches":port_sketches
        }),
    )?;
    Ok(json!({
        "asset_id":params.asset_id,"component":id,"representation":"model",
        "body_count":bodies.len(),"body_names":bodies,"reference_sketches":sketch_ids,
        "port_sketches":port_sketches,"port_count":port_sketches.len(),
        "bounds_mm":[min,max],
        "size_mm":std::array::from_fn::<_,3,_>(|i| max[i]-min[i]),
        "settings":plan.settings,
        "warning":"Reference geometry includes drawing estimates and planning assumptions; review the record for omitted and unknown dimensions."
    }))
}

pub(crate) fn insert_mounting(
    runner: &mut impl Runner,
    catalog: &Catalog,
    selected: &Selection<'_>,
    asset: &Asset,
    params: &Params,
) -> Result<Value> {
    let holes = asset
        .holes
        .iter()
        .filter(|hole| hole.kind.is_mount())
        .collect::<Vec<_>>();
    if holes.is_empty() {
        return Err(Error::Unsupported(format!(
            "{} has no mounting pattern in the catalog",
            selected.name()
        )));
    }
    let margin = params.margin_mm.unwrap_or(0.0);
    let rotated = holes
        .iter()
        .map(|hole| {
            let mut hole = (**hole).clone();
            hole.center_mm = params.rotation_deg.xy(hole.center_mm);
            if params.hole_diameter_mm > 0.0 {
                hole.diameter_mm = Some(params.hole_diameter_mm);
            }
            hole
        })
        .collect::<Vec<_>>();
    let generated_holes = rotated.iter().map(|hole| {
        json!({
            "name":hole.name,
            "center_mm":[hole.center_mm[0]+params.x_mm,hole.center_mm[1]+params.y_mm,hole.plane_mm+params.z_mm],
            "diameter_mm":hole.diameter_mm.map(|diameter| diameter+2.0*margin)
        })
    }).collect::<Vec<_>>();
    let record = selected.record(catalog)?;
    let component = ReferenceOutput::create(
        runner,
        params.reference_target,
        &format!("{} mounting references", selected.name()),
    )?;
    let sketches = draw_mount_sketches(
        runner,
        &rotated.iter().collect::<Vec<_>>(),
        params.offset(),
        &asset.name,
        margin,
        true,
    )?;
    let first = sketches
        .first()
        .ok_or_else(|| Error::Host("missing mounting sketch".into()))?;
    let id = component.complete(
        runner,
        "mounting",
        first,
        &json!({
            "plugin_version":env!("CARGO_PKG_VERSION"),
            "entry":"mounting","params":params,"record":record,"sketches":sketches,"generated_holes":generated_holes
        }),
    )?;
    Ok(json!({
        "asset_id":params.asset_id,"component":id,"representation":"mounting",
        "sketches":sketches,"hole_count":holes.len(),"holes":holes,"margin_mm":margin,
        "generated_holes":generated_holes,"rotation_deg":params.rotation_deg,"reference_target":params.reference_target,
        "warning":"The catalog retains nominal thread and bore sizes. Generated circles use the selected diameter and margin. Unknown diameters remain points unless overridden."
    }))
}

pub(crate) fn insert_pins(
    runner: &mut impl Runner,
    catalog: &Catalog,
    selected: &Selection<'_>,
    asset: &Asset,
    params: &Params,
) -> Result<Value> {
    if asset.pins.is_empty() {
        return Err(Error::Unsupported(format!(
            "{} has no documented pin rows",
            selected.name()
        )));
    }
    let record = selected.record(catalog)?;
    let component = ReferenceOutput::create(
        runner,
        params.reference_target,
        &format!("{} pin positions", selected.name()),
    )?;
    let mut planes: Vec<f64> = asset.pins.iter().map(|row| row.plane_mm).collect();
    planes.sort_by(f64::total_cmp);
    planes.dedup();
    let mut sketches = Vec::new();
    let mut count = 0;
    for plane in planes {
        let sk = xy_sketch(
            runner,
            &format!("{} pin rows", asset.name),
            plus(params.offset(), [0.0, 0.0, plane]),
        )?;
        let mut fixed = Vec::new();
        for row in asset.pins.iter().filter(|row| row.plane_mm == plane) {
            for index in 0..row.count {
                let center = params.rotation_deg.xy(row.point(index));
                if let Some(diameter) = row.diameter_mm {
                    fixed.extend(circle(runner, &sk, center, diameter, false)?);
                } else {
                    fixed.extend(point(runner, &sk, center)?);
                }
                count += 1;
            }
        }
        fix(runner, &sk, &fixed)?;
        finish(runner)?;
        sketches.push(sk);
    }
    let first = sketches
        .first()
        .ok_or_else(|| Error::Host("missing pin sketch".into()))?;
    let id = component.complete(
        runner,
        "pins",
        first,
        &json!({
            "plugin_version":env!("CARGO_PKG_VERSION"),
            "entry":"pins","params":params,"record":record,"sketches":sketches
        }),
    )?;
    Ok(
        json!({"asset_id":params.asset_id,"component":id,"representation":"pins",
        "pin_count":count,"sketches":sketches,"rows":asset.pins,"rotation_deg":params.rotation_deg,"reference_target":params.reference_target}),
    )
}

/// Use a connector face rectangle in the asset's frame and sweep its
/// user-specified straight access distance outwards.
pub(crate) fn clearance_bounds(port: &Port, margin: f64, travel: f64) -> [[f64; 3]; 2] {
    let axis = port.axis.index();
    let [u, v] = port.axis.transverse();
    let mut min = [0.0; 3];
    let mut max = [0.0; 3];
    min[u] = port.min_uv_mm[0] - margin;
    max[u] = port.max_uv_mm[0] + margin;
    min[v] = port.min_uv_mm[1] - margin;
    max[v] = port.max_uv_mm[1] + margin;
    if port.axis.positive() {
        min[axis] = port.plane_mm;
        max[axis] = port.plane_mm + travel;
    } else {
        min[axis] = port.plane_mm - travel;
        max[axis] = port.plane_mm;
    }
    [min, max]
}

fn draw_port_sketch(
    runner: &mut impl Runner,
    port: &Port,
    offset: [f64; 3],
    rotation: Rotation,
    margin: f64,
    name: &str,
) -> Result<String> {
    let [u, v] = port.axis.transverse();
    let mut origin = [0.0; 3];
    origin[port.axis.index()] = port.plane_mm;
    let mut x_dir = [0.0; 3];
    let mut y_dir = [0.0; 3];
    x_dir[u] = 1.0;
    y_dir[v] = 1.0;
    let sk = sketch(
        runner,
        name,
        plus(offset, rotation.xyz(origin)),
        rotation.xyz(x_dir),
        rotation.xyz(y_dir),
    )?;
    runner.run(
        "sketch.rectangle.two_point",
        json!({
            "p0":port.min_uv_mm.map(|value| value-margin),
            "p1":port.max_uv_mm.map(|value| value+margin),
            "connect":false,"sketch":sk
        }),
    )?;
    finish(runner)?;
    Ok(sk)
}

pub(crate) fn insert_ports(
    runner: &mut impl Runner,
    catalog: &Catalog,
    selected: &Selection<'_>,
    asset: &Asset,
    params: &Params,
) -> Result<Value> {
    let ports: Vec<_> = asset
        .ports
        .iter()
        .filter(|port| params.port == "all" || port.name == params.port)
        .collect();
    if ports.is_empty() {
        return Err(Error::Unsupported(
            "no available port matches the selection".into(),
        ));
    }
    let record = selected.record(catalog)?;
    let component = ReferenceOutput::create(
        runner,
        params.reference_target,
        &format!("{} port access", selected.name()),
    )?;
    let mut bodies = Vec::new();
    let mut sketches = Vec::new();
    let mut bounds = Vec::new();
    let mut first_reference = None;
    for port in &ports {
        let [min, max] = clearance_bounds(port, params.margin_mm.unwrap_or(1.0), params.travel_mm);
        let [min, max] = params.rotation_deg.bounds(min, max);
        let name = format!("Access / {}", port.name);
        match params.access_mode {
            AccessMode::Volume => {
                let size: [f64; 3] = std::array::from_fn(|i| max[i] - min[i]);
                let reply = runner.run("solid.box",json!({
                    "length":size[0],"width":size[1],"height":size[2],
                    "corner":plus(min,params.offset()),"operation":"new","body_name":name,"name":name
                }))?;
                first_reference.get_or_insert(number(&reply, "feature")?.to_string());
                bodies.push(body_name(&reply)?);
                bounds.push([plus(min, params.offset()), plus(max, params.offset())]);
            }
            AccessMode::Sketch => {
                let sk = draw_port_sketch(
                    runner,
                    port,
                    params.offset(),
                    params.rotation_deg,
                    params.margin_mm.unwrap_or(1.0),
                    &name,
                )?;
                first_reference.get_or_insert_with(|| sk.clone());
                sketches.push(sk);
            }
        }
    }
    let first = first_reference.ok_or_else(|| Error::Host("missing port reference".into()))?;
    let id = component.complete(
        runner,
        "port-access",
        &first,
        &json!({
            "plugin_version":env!("CARGO_PKG_VERSION"),
            "entry":"port-access","params":params,"record":record,
            "ports":ports,"body_names":bodies,"sketches":sketches,"bounds_mm":bounds
        }),
    )?;
    Ok(json!({
        "asset_id":params.asset_id,"component":id,"representation":"port-access",
        "body_names":bodies,"sketches":sketches,"ports":ports,"bounds_mm":bounds,
        "rotation_deg":params.rotation_deg,"reference_target":params.reference_target,
        "warning":"Access geometry is a rectangular opening or straight travel corridor with user-selected margin. Real plug housings, locking tabs and cable bend radii require individual verification."
    }))
}
