mod catalog;
mod geometry;
mod manifest;

#[cfg(target_arch = "wasm32")]
// The WIT-generated ABI exports contain compiler-generated unsafe glue.
#[allow(unsafe_code)]
mod guest;

pub use catalog::Catalog;
pub use manifest::manifest;

use catalog::Asset;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::fmt;

pub type Result<T> = std::result::Result<T, Error>;

#[derive(Debug)]
pub enum Error {
    Invalid { field: String, reason: String },
    Unsupported(String),
    Host(String),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Invalid { field, reason } => write!(f, "{field}: {reason}"),
            Self::Unsupported(reason) | Self::Host(reason) => f.write_str(reason),
        }
    }
}

impl std::error::Error for Error {}

impl From<serde_json::Error> for Error {
    fn from(error: serde_json::Error) -> Self {
        invalid("json", error.to_string())
    }
}

pub fn invalid(field: impl Into<String>, reason: impl Into<String>) -> Error {
    Error::Invalid {
        field: field.into(),
        reason: reason.into(),
    }
}

/// Commands are native, editable SolidCraft operations. A host refusal ends
/// the transaction. The guest does not retry or modify existing model bodies.
pub trait Runner {
    fn run(&mut self, command: &str, params: Value) -> Result<Value>;
    fn save_snapshot(&mut self, path: &str, bytes: &[u8]) -> Result<()>;
}

#[derive(Clone, Copy, Debug, Default, Deserialize, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum AccessMode {
    #[default]
    Volume,
    Sketch,
}

/// Planar orientation around the catalog datum.
#[derive(Clone, Copy, Debug, Default, Deserialize, Serialize)]
pub enum Rotation {
    #[default]
    #[serde(rename = "0")]
    Zero,
    #[serde(rename = "90")]
    Quarter,
    #[serde(rename = "180")]
    Half,
    #[serde(rename = "-90")]
    NegativeQuarter,
}

impl Rotation {
    pub(crate) fn xy(self, [x, y]: [f64; 2]) -> [f64; 2] {
        match self {
            Self::Zero => [x, y],
            Self::Quarter => [-y, x],
            Self::Half => [-x, -y],
            Self::NegativeQuarter => [y, -x],
        }
    }

    pub(crate) fn xyz(self, [x, y, z]: [f64; 3]) -> [f64; 3] {
        let [x, y] = self.xy([x, y]);
        [x, y, z]
    }

    pub(crate) fn bounds(self, min: [f64; 3], max: [f64; 3]) -> [[f64; 3]; 2] {
        let a = self.xyz(min);
        let b = self.xyz(max);
        [
            std::array::from_fn(|i| a[i].min(b[i])),
            std::array::from_fn(|i| a[i].max(b[i])),
        ]
    }
}

#[derive(Clone, Copy, Debug, Default, Deserialize, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum ReferenceTarget {
    #[default]
    Component,
    Active,
}

fn default_port() -> String {
    "all".into()
}
fn default_travel() -> f64 {
    12.0
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Params {
    pub asset_id: String,
    #[serde(default)]
    pub model_filter: String,
    #[serde(default)]
    pub x_mm: f64,
    #[serde(default)]
    pub y_mm: f64,
    #[serde(default)]
    pub z_mm: f64,
    #[serde(default)]
    pub rotation_deg: Rotation,
    #[serde(default)]
    pub panel_thickness_mm: Option<f64>,
    #[serde(default)]
    pub stack_gap_mm: Option<f64>,
    #[serde(default)]
    pub fan_height_mm: Option<f64>,
    #[serde(default)]
    pub transformer_height_mm: Option<f64>,
    #[serde(default = "default_port")]
    pub port: String,
    #[serde(default)]
    pub access_mode: AccessMode,
    #[serde(default = "default_travel")]
    pub travel_mm: f64,
    #[serde(default)]
    pub margin_mm: Option<f64>,
    #[serde(default)]
    pub hole_diameter_mm: f64,
    #[serde(default)]
    pub reference_target: ReferenceTarget,
}

impl Params {
    pub fn validate(&self) -> Result<()> {
        if self.model_filter.chars().count() > 128 {
            return Err(invalid("model_filter", "use at most 128 characters"));
        }
        for (field, value) in [
            ("x_mm", self.x_mm),
            ("y_mm", self.y_mm),
            ("z_mm", self.z_mm),
        ] {
            if !value.is_finite() || value.abs() > 100_000.0 {
                return Err(invalid(field, "expected a finite offset within 100000 mm"));
            }
        }
        for (field, value, min, max) in [
            ("panel_thickness_mm", self.panel_thickness_mm, 0.0, 6.0),
            ("stack_gap_mm", self.stack_gap_mm, 0.5, 50.0),
            ("fan_height_mm", self.fan_height_mm, 0.5, 50.0),
            (
                "transformer_height_mm",
                self.transformer_height_mm,
                0.5,
                50.0,
            ),
            ("travel_mm", Some(self.travel_mm), 0.1, 100.0),
            ("margin_mm", self.margin_mm, 0.0, 20.0),
            ("hole_diameter_mm", Some(self.hole_diameter_mm), 0.0, 100.0),
        ] {
            if value.is_some_and(|value| !value.is_finite() || !(min..=max).contains(&value)) {
                return Err(invalid(field, format!("expected {min} to {max} mm")));
            }
        }
        Ok(())
    }

    pub fn offset(&self) -> [f64; 3] {
        [self.x_mm, self.y_mm, self.z_mm]
    }
}

pub fn execute(
    runner: &mut impl Runner,
    catalog: &Catalog,
    entry: &str,
    params: &Params,
) -> Result<Value> {
    params.validate()?;
    let selected = catalog.select(&params.asset_id)?;
    // Validate applicability and prepare the complete plan before any edit.
    match entry {
        "dimensions" => {
            let plan = geometry::model_plan(catalog, &selected, params)?;
            let [min, max] = plan.bounds()?;
            Ok(json!({
                "asset_id": params.asset_id,
                "record": selected.record(catalog)?,
                "reference_bounds_mm": [min, max],
                "reference_size_mm": std::array::from_fn::<_, 3, _>(|i| max[i] - min[i]),
                "settings": plan.settings,
            }))
        }
        "insert" => geometry::insert_model(runner, catalog, &selected, params),
        "mounting" | "pins" | "port-access" => {
            let asset: &Asset = selected.reference_asset(catalog)?;
            match entry {
                "mounting" => geometry::insert_mounting(runner, catalog, &selected, asset, params),
                "pins" => geometry::insert_pins(runner, catalog, &selected, asset, params),
                _ => geometry::insert_ports(runner, catalog, &selected, asset, params),
            }
        }
        _ => Err(invalid("entry", "unknown plugin entry")),
    }
}

#[cfg(test)]
mod tests;
