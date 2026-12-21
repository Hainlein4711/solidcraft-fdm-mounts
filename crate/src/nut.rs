//! Shared face-pick parsing, rounding, and in-plane rotation helpers.

use serde_json::Value;

use crate::bottom::vec3;
use crate::heat_set::{PlanError, field};

const MAX_PICKS: usize = 64;

#[derive(Debug, Clone, PartialEq)]
pub struct Pick {
    pub body: String,
    pub index: u64,
    pub point: [f64; 3],
}

pub(crate) fn round(x: f64) -> f64 {
    let r = (x * 1e6).round() / 1e6;
    if r == 0.0 { 0.0 } else { r }
}

/// A feature name that tells the picked points apart: SolidCraft refuses a second feature
/// with a name the design already holds, so a name used once per pick carries the point.
pub(crate) fn pick_name(base: &str, pick: &Pick) -> String {
    let [x, y, z] = pick.point.map(|v| {
        let r = (v * 100.0).round() / 100.0;
        if r == 0.0 { 0.0 } else { r }
    });
    format!("{base} at {x}, {y}, {z}")
}

pub(crate) fn parse_picks(params: &Value, max_err: &'static str) -> Result<Vec<Pick>, PlanError> {
    let faces = params
        .get("faces")
        .and_then(Value::as_array)
        .ok_or_else(|| field("faces", "pick at least one point on a face"))?;
    if faces.is_empty() {
        return Err(field("faces", "pick at least one point on a face"));
    }
    if faces.len() > MAX_PICKS {
        return Err(field("faces", max_err));
    }
    let mut picks = Vec::with_capacity(faces.len());
    for pick in faces {
        if pick.get("type").and_then(Value::as_str) != Some("face") {
            return Err(field("faces", "pick faces only"));
        }
        let body = pick
            .get("body")
            .and_then(Value::as_str)
            .filter(|b| !b.is_empty())
            .ok_or_else(|| field("faces", "the selection has no valid body"))?;
        let index = pick
            .get("index")
            .and_then(Value::as_u64)
            .ok_or_else(|| field("faces", "the selection has no valid face"))?;
        let point = vec3(pick.get("point"))
            .ok_or_else(|| field("faces", "the selection has no valid point"))?;
        picks.push(Pick {
            body: body.to_string(),
            index,
            point,
        });
    }
    Ok(picks)
}

pub fn rotated_frame(x: [f64; 3], y: [f64; 3], angle_deg: f64) -> ([f64; 3], [f64; 3]) {
    let rad = angle_deg.to_radians();
    let (s, c) = (rad.sin(), rad.cos());
    let u = [
        x[0] * c + y[0] * s,
        x[1] * c + y[1] * s,
        x[2] * c + y[2] * s,
    ];
    let v = [
        -x[0] * s + y[0] * c,
        -x[1] * s + y[1] * c,
        -x[2] * s + y[2] * c,
    ];
    (u, v)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn parses_picks_and_rotates() {
        let p = json!({
            "faces": [{ "type": "face", "body": "Block", "index": 0, "point": [0.0, 0.0, 10.0] }]
        });
        let picks = parse_picks(&p, "too many").expect("picks");
        assert_eq!(picks.len(), 1);
        let (u, v) = rotated_frame([1.0, 0.0, 0.0], [0.0, 1.0, 0.0], 90.0);
        assert!((u[1] - 1.0).abs() < 1e-6);
        assert!((v[0] + 1.0).abs() < 1e-6);
    }
}
