//! Shared thread size tables and field error helper.

use crate::i18n::t;
use serde_json::Value;

/// Hole diameter per thread size in mm (standard heat-set insert pilot holes).
pub const SIZES: &[(&str, f64)] = &[
    ("M2", 3.2),
    ("M2.5", 3.5),
    ("M3", 4.0),
    ("M3.5", 4.8),
    ("M4", 5.6),
    ("M5", 6.4),
    ("M6", 8.0),
    ("M8", 10.0),
];

/// Metric medium-fit screw clearance hole diameter (ISO 273) in mm.
pub fn screw_clearance_diameter(size: &str, fallback_ref: f64) -> f64 {
    match size {
        "M2" => 2.2,
        "M2.5" => 2.7,
        "M3" => 3.2,
        "M3.5" => 3.7,
        "M4" => 4.3,
        "M5" => 5.3,
        "M6" => 6.4,
        "M8" => 8.4,
        _ => ((fallback_ref * 0.8).max(1.0) * 10.0).round() / 10.0,
    }
}

pub const DEFAULT_DEPTH_RESERVE: f64 = 1.0;
pub const DEFAULT_CHAMFER: f64 = 0.5;

#[derive(Debug, PartialEq)]
pub enum PlanError {
    Field { field: &'static str, reason: String },
}

/// An input error; the reason is translated when it is a known English text.
pub(crate) fn field(field: &'static str, reason: impl Into<String>) -> PlanError {
    PlanError::Field {
        field,
        reason: t(&reason.into()),
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Dims {
    pub diameter: Option<f64>,
    pub reserve: f64,
    pub chamfer: f64,
}

/// Default heat-set insert dimensions for a size.
pub fn defaults(size: &str, _stored: &Value) -> Dims {
    let diameter = SIZES.iter().find(|(s, _)| *s == size).map(|(_, d)| *d);
    Dims {
        diameter,
        reserve: DEFAULT_DEPTH_RESERVE,
        chamfer: DEFAULT_CHAMFER,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn defaults_and_clearance() {
        assert_eq!(screw_clearance_diameter("M3", 5.0), 3.2);
        assert_eq!(screw_clearance_diameter("custom", 5.0), 4.0);
        assert_eq!(defaults("M3", &json!({})).diameter, Some(4.0));
        let err = field("size", "must be text");
        assert_eq!(
            err,
            PlanError::Field {
                field: "size",
                reason: "must be text".into()
            }
        );
    }
}
