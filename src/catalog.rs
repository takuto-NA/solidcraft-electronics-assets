fn default_hole_group() -> String {
    "Mounting".into()
}
use crate::{Result, invalid};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeSet;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Shape {
    Box,
    RoundedRectangle,
    Cylinder,
    Ring,
    Polygon,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Role {
    #[default]
    Ordinary,
    Mating,
    PanelNut,
    Fan,
    Transformer,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum HoleKind {
    BoardThrough,
    ComponentThrough,
    ThreadNominal,
    PanelCutout,
    Reference,
}

impl HoleKind {
    pub fn is_through(self) -> bool {
        matches!(self, Self::BoardThrough | Self::ComponentThrough)
    }

    pub fn is_mount(self) -> bool {
        self != Self::ComponentThrough
    }
}

#[derive(Clone, Copy, Debug, Deserialize, Serialize)]
pub enum Axis {
    #[serde(rename = "+x")]
    PositiveX,
    #[serde(rename = "-x")]
    NegativeX,
    #[serde(rename = "+y")]
    PositiveY,
    #[serde(rename = "-y")]
    NegativeY,
    #[serde(rename = "+z")]
    PositiveZ,
    #[serde(rename = "-z")]
    NegativeZ,
}

impl Axis {
    pub fn index(self) -> usize {
        match self {
            Self::PositiveX | Self::NegativeX => 0,
            Self::PositiveY | Self::NegativeY => 1,
            Self::PositiveZ | Self::NegativeZ => 2,
        }
    }

    pub fn positive(self) -> bool {
        matches!(self, Self::PositiveX | Self::PositiveY | Self::PositiveZ)
    }

    pub fn transverse(self) -> [usize; 2] {
        match self.index() {
            0 => [1, 2],
            1 => [0, 2],
            _ => [0, 1],
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Basis {
    Published,
    DrawingEstimate,
    PhotoEstimate,
    PlanningAssumption,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Evidence {
    pub source: String,
    pub basis: Basis,
    pub detail: String,
}

impl Evidence {
    pub fn assumption(detail: impl Into<String>) -> Self {
        Self {
            source: String::new(),
            basis: Basis::PlanningAssumption,
            detail: detail.into(),
        }
    }
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Source {
    pub id: String,
    pub url: String,
    pub locator: String,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Relief {
    pub min_xy_mm: [f64; 2],
    pub max_xy_mm: [f64; 2],
    pub evidence: Evidence,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Part {
    pub name: String,
    pub shape: Shape,
    pub min_mm: [f64; 3],
    pub max_mm: [f64; 3],
    pub xy: Evidence,
    pub z: Evidence,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub radius_mm: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub inner_diameter_mm: Option<f64>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub outline_xy_mm: Vec<[f64; 2]>,
    #[serde(default)]
    pub role: Role,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub reliefs: Vec<Relief>,
}

impl Part {
    pub fn size(&self) -> [f64; 3] {
        std::array::from_fn(|i| self.max_mm[i] - self.min_mm[i])
    }

    pub fn approximate(&self) -> bool {
        self.xy.basis != Basis::Published || self.z.basis != Basis::Published
    }
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Hole {
    pub name: String,
    pub center_mm: [f64; 2],
    pub diameter_mm: Option<f64>,
    pub kind: HoleKind,
    #[serde(default = "default_hole_group")]
    pub group: String,
    pub plane_mm: f64,
    pub evidence: Evidence,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub land_diameter_mm: Option<f64>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Port {
    pub name: String,
    pub axis: Axis,
    pub plane_mm: f64,
    pub min_uv_mm: [f64; 2],
    pub max_uv_mm: [f64; 2],
    pub evidence: Evidence,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct PinRow {
    pub name: String,
    pub start_mm: [f64; 2],
    pub step_mm: [f64; 2],
    pub count: u32,
    pub diameter_mm: Option<f64>,
    pub plane_mm: f64,
    pub evidence: Evidence,
}

impl PinRow {
    pub fn point(&self, index: u32) -> [f64; 2] {
        std::array::from_fn(|i| self.start_mm[i] + f64::from(index) * self.step_mm[i])
    }
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Panel {
    pub diameter_mm: f64,
    pub tolerance_mm: f64,
    pub max_thickness_mm: f64,
    pub default_thickness_mm: f64,
    pub evidence: Evidence,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Asset {
    pub id: String,
    pub manufacturer: String,
    pub name: String,
    pub aliases: Vec<String>,
    pub title_size: String,
    pub hint: String,
    pub frame: String,
    pub sources: Vec<Source>,
    pub parts: Vec<Part>,
    pub holes: Vec<Hole>,
    pub ports: Vec<Port>,
    pub pins: Vec<PinRow>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub panel: Option<Panel>,
    pub notes: Vec<String>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Assembly {
    pub id: String,
    pub name: String,
    pub aliases: Vec<String>,
    pub title_size: String,
    pub hint: String,
    pub board_id: String,
    pub hat_id: String,
    pub default_gap_mm: f64,
    pub default_fan_height_mm: f64,
    pub default_transformer_height_mm: f64,
    pub gap_evidence: String,
    pub spacer_diameter_mm: f64,
    pub spacer_evidence: String,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Catalog {
    pub assets: Vec<Asset>,
    pub assemblies: Vec<Assembly>,
}

pub enum Selection<'a> {
    Asset(&'a Asset),
    Assembly(&'a Assembly),
}

impl<'a> Selection<'a> {
    pub fn name(&self) -> &'a str {
        match self {
            Self::Asset(asset) => &asset.name,
            Self::Assembly(assembly) => &assembly.name,
        }
    }

    pub fn reference_asset(&self, catalog: &'a Catalog) -> Result<&'a Asset> {
        match self {
            Self::Asset(asset) => Ok(asset),
            Self::Assembly(assembly) => catalog.asset(&assembly.board_id),
        }
    }

    pub fn record(&self, catalog: &Catalog) -> Result<Value> {
        match self {
            Self::Asset(asset) => Ok(serde_json::to_value(asset)?),
            Self::Assembly(assembly) => Ok(serde_json::json!({
                "assembly": assembly,
                "board": catalog.asset(&assembly.board_id)?,
                "hat": catalog.asset(&assembly.hat_id)?,
            })),
        }
    }
}

impl Catalog {
    pub fn embedded() -> Result<Self> {
        Ok(serde_json::from_str(include_str!(concat!(
            env!("OUT_DIR"),
            "/catalog.json"
        )))?)
    }

    pub fn asset(&self, id: &str) -> Result<&Asset> {
        self.assets
            .iter()
            .find(|asset| asset.id == id)
            .ok_or_else(|| invalid("asset_id", format!("unknown hardware {id}")))
    }

    pub fn select(&self, id: &str) -> Result<Selection<'_>> {
        if let Some(asset) = self.assets.iter().find(|asset| asset.id == id) {
            return Ok(Selection::Asset(asset));
        }
        self.assemblies
            .iter()
            .find(|assembly| assembly.id == id)
            .map(Selection::Assembly)
            .ok_or_else(|| invalid("asset_id", format!("unknown hardware {id}")))
    }

    pub fn validate(&self) -> Result<()> {
        let mut ids = BTreeSet::new();
        for asset in &self.assets {
            if !valid_id(&asset.id) || !ids.insert(&asset.id) {
                return Err(invalid(
                    "catalog",
                    format!("duplicate or invalid ID {}", asset.id),
                ));
            }
            asset.validate()?;
        }
        for assembly in &self.assemblies {
            if !valid_id(&assembly.id) || !ids.insert(&assembly.id) {
                return Err(invalid(
                    "catalog",
                    format!("duplicate or invalid ID {}", assembly.id),
                ));
            }
            let board = self.asset(&assembly.board_id)?;
            let hat = self.asset(&assembly.hat_id)?;
            let mounts = |asset: &Asset| {
                asset
                    .holes
                    .iter()
                    .filter(|hole| hole.kind == HoleKind::BoardThrough)
                    .map(|hole| hole.center_mm)
                    .collect::<Vec<_>>()
            };
            let board_mounts = mounts(board);
            if board_mounts.len() != 4 || board_mounts != mounts(hat) {
                return Err(invalid(
                    "catalog",
                    format!("{}: mount frames do not align", assembly.id),
                ));
            }
            if [
                assembly.default_gap_mm,
                assembly.default_fan_height_mm,
                assembly.default_transformer_height_mm,
                assembly.spacer_diameter_mm,
            ]
            .into_iter()
            .any(|value| !positive(value))
                || assembly.gap_evidence.is_empty()
                || assembly.spacer_evidence.is_empty()
                || !hat.parts.iter().any(|part| part.role == Role::Fan)
                || !hat.parts.iter().any(|part| part.role == Role::Transformer)
            {
                return Err(invalid(
                    "catalog",
                    format!("incomplete stack {}", assembly.id),
                ));
            }
        }
        Ok(())
    }
}

fn valid_id(id: &str) -> bool {
    !id.is_empty()
        && id.len() <= 64
        && id
            .bytes()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == b'-')
}

fn positive(value: f64) -> bool {
    value.is_finite() && value > 0.0
}

fn span<const N: usize>(min: [f64; N], max: [f64; N]) -> bool {
    min.iter()
        .zip(max)
        .all(|(&a, b)| a.is_finite() && b.is_finite() && a < b)
}

fn edge_side(a: [f64; 2], b: [f64; 2], p: [f64; 2]) -> f64 {
    (b[0] - a[0]) * (p[1] - a[1]) - (b[1] - a[1]) * (p[0] - a[0])
}

fn valid_convex_outline(part: &Part) -> bool {
    let outline = &part.outline_xy_mm;
    if !(3..=64).contains(&outline.len()) || outline.iter().flatten().any(|v| !v.is_finite()) {
        return false;
    }
    for axis in 0..2 {
        let min = outline
            .iter()
            .map(|p| p[axis])
            .fold(f64::INFINITY, f64::min);
        let max = outline
            .iter()
            .map(|p| p[axis])
            .fold(f64::NEG_INFINITY, f64::max);
        if (min - part.min_mm[axis]).abs() > 1e-6 || (max - part.max_mm[axis]).abs() > 1e-6 {
            return false;
        }
    }
    // Each other vertex must be strictly to the left of each directed
    // edge. This accepts a simple, counterclockwise convex outline.
    for (i, &a) in outline.iter().enumerate() {
        let j = (i + 1) % outline.len();
        let b = outline[j];
        if outline.iter().enumerate().any(|(k, &p)| {
            let side = edge_side(a, b, p);
            k != i && k != j && (!side.is_finite() || side <= 1e-9)
        }) {
            return false;
        }
    }
    true
}

fn polygon_contains_bore(part: &Part, center: [f64; 2], radius: f64) -> bool {
    part.outline_xy_mm
        .iter()
        .zip(part.outline_xy_mm.iter().cycle().skip(1))
        .all(|(&a, &b)| {
            let edge_length = (b[0] - a[0]).hypot(b[1] - a[1]);
            edge_side(a, b, center) > radius * edge_length
        })
}

impl Asset {
    fn validate(&self) -> Result<()> {
        let bad = |detail: &str| invalid("catalog", format!("{}: {detail}", self.id));
        let sources: BTreeSet<_> = self
            .sources
            .iter()
            .map(|source| source.id.as_str())
            .collect();
        if sources.len() != self.sources.len()
            || sources.is_empty()
            || self
                .sources
                .iter()
                .any(|s| !s.url.starts_with("https://") || s.locator.is_empty())
        {
            return Err(bad("invalid source list"));
        }
        let check_evidence = |ev: &Evidence| {
            if ev.detail.is_empty()
                || (ev.basis != Basis::PlanningAssumption && !sources.contains(ev.source.as_str()))
            {
                Err(bad("missing evidence source or detail"))
            } else {
                Ok(())
            }
        };
        let base = self.parts.first().ok_or_else(|| bad("empty geometry"))?;
        if self.hint.len() > 900 || self.frame.is_empty() {
            return Err(bad("invalid picker hint or coordinate frame"));
        }
        for part in &self.parts {
            if !span(part.min_mm, part.max_mm) || part.name.is_empty() {
                return Err(bad("invalid part envelope"));
            }
            if part.shape != Shape::Polygon && !part.outline_xy_mm.is_empty() {
                return Err(bad("only polygon parts define outline vertices"));
            }
            let [x, y, _] = part.size();
            match part.shape {
                Shape::RoundedRectangle => {
                    let r = part.radius_mm.ok_or_else(|| bad("missing radius"))?;
                    if !positive(r) || r * 2.0 >= x.min(y) {
                        return Err(bad("corner radius exceeds part size"));
                    }
                }
                Shape::Cylinder | Shape::Ring => {
                    if (x - y).abs() > 1e-6 {
                        return Err(bad("cylinder X and Y diameters differ"));
                    }
                    if part.shape == Shape::Ring
                        && !part.inner_diameter_mm.is_some_and(|d| positive(d) && d < x)
                    {
                        return Err(bad("invalid ring bore"));
                    }
                }
                Shape::Box => {}
                Shape::Polygon => {
                    if !valid_convex_outline(part) {
                        return Err(bad(
                            "polygon must be convex, counterclockwise and match its bounds",
                        ));
                    }
                }
            }
            check_evidence(&part.xy)?;
            check_evidence(&part.z)?;
            for relief in &part.reliefs {
                if !span(relief.min_xy_mm, relief.max_xy_mm) {
                    return Err(bad("invalid edge relief"));
                }
                check_evidence(&relief.evidence)?;
            }
        }
        for hole in &self.holes {
            if hole.name.is_empty()
                || !hole.plane_mm.is_finite()
                || hole.center_mm.iter().any(|value| !value.is_finite())
                || hole.diameter_mm.is_some_and(|d| !positive(d))
            {
                return Err(bad("invalid hole record"));
            }
            check_evidence(&hole.evidence)?;
            if hole.kind.is_through() {
                let radius = hole
                    .diameter_mm
                    .ok_or_else(|| bad("missing through-hole diameter"))?
                    / 2.0;
                if !(0..2).all(|i| {
                    hole.center_mm[i] - radius > base.min_mm[i]
                        && hole.center_mm[i] + radius < base.max_mm[i]
                }) {
                    return Err(bad("through-hole leaves the base outline"));
                }
                if base.shape == Shape::Polygon
                    && !polygon_contains_bore(base, hole.center_mm, radius)
                {
                    return Err(bad("through-hole leaves the polygon outline"));
                }
            }
        }
        for port in &self.ports {
            if !span(port.min_uv_mm, port.max_uv_mm) || !port.plane_mm.is_finite() {
                return Err(bad("invalid connector opening"));
            }
            check_evidence(&port.evidence)?;
        }
        for row in &self.pins {
            if row.count == 0
                || row.count > 64
                || !row.plane_mm.is_finite()
                || !row
                    .start_mm
                    .iter()
                    .chain(&row.step_mm)
                    .all(|v| v.is_finite())
                || row.diameter_mm.is_some_and(|d| !positive(d))
            {
                return Err(bad("invalid pin row"));
            }
            check_evidence(&row.evidence)?;
        }
        if let Some(panel) = &self.panel {
            if !positive(panel.diameter_mm)
                || !positive(panel.tolerance_mm)
                || !(0.0..=panel.max_thickness_mm).contains(&panel.default_thickness_mm)
            {
                return Err(bad("invalid panel specification"));
            }
            check_evidence(&panel.evidence)?;
        }
        Ok(())
    }
}
