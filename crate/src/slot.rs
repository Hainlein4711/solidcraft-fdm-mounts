//! Adjustable slotted mounting holes for flat faces, with optional stepped counterbore.
//! Pure planning without host calls, so it can be tested natively.

use serde_json::{Value, json};

use crate::heat_set::{PlanError, field, screw_clearance_diameter};
use crate::i18n::{decimal, tf};
use crate::label::rounded;
use crate::nut::{Pick, parse_picks, round};

const DEFAULT_SIZE: &str = "M4";
const CUSTOM: &str = "custom";
const DEFAULT_CLEARANCE: f64 = 0.2;

const SLOT_RANGE: (f64, f64) = (2.0, 80.0);
const DEPTH_RANGE: (f64, f64) = (1.0, 100.0);
const ANGLE_RANGE: (f64, f64) = (0.0, 360.0);
const CLEARANCE_RANGE: (f64, f64) = (0.0, 2.0);

fn head_diameter_for(size: &str, shank: f64) -> f64 {
    match size {
        "M2" => 3.8,
        "M2.5" => 4.5,
        "M3" => 5.5,
        "M3.5" => 6.2,
        "M4" => 7.0,
        "M5" => 8.5,
        "M6" => 10.0,
        "M8" => 13.0,
        _ => round(shank * 1.65),
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Request {
    pub picks: Vec<Pick>,
    pub size: String,
    pub width: f64,
    pub slot_length: f64,
    pub depth: f64,
    pub angle: f64,
    pub counterbore: bool,
    pub head_diameter: f64,
    pub head_depth: f64,
    pub clearance: f64,
    pub clearance_source: &'static str,
}

impl Request {
    pub fn eff_width(&self) -> f64 {
        round(self.width + 2.0 * self.clearance)
    }

    pub fn eff_head_width(&self) -> f64 {
        round(self.head_diameter + 2.0 * self.clearance)
    }
}

fn number(
    params: &Value,
    key: &'static str,
    default: f64,
    range: (f64, f64),
) -> Result<f64, PlanError> {
    match params.get(key) {
        None | Some(Value::Null) => Ok(default),
        Some(v) => {
            let n = v.as_f64().ok_or_else(|| field(key, "must be a number"))?;
            if n.is_finite() && n >= range.0 && n <= range.1 {
                Ok(n)
            } else {
                Err(field(
                    key,
                    tf("must be between {0} and {1}", &[&range.0, &range.1]),
                ))
            }
        }
    }
}

pub fn request(params: &Value, saved_clearance: Option<f64>) -> Result<Request, PlanError> {
    if !params.is_object() {
        return Err(field("params", "must be an object"));
    }
    let picks = parse_picks(params, "at most 64 slots at once")?;
    let size = match params.get("size") {
        None | Some(Value::Null) => DEFAULT_SIZE,
        Some(v) => v.as_str().ok_or_else(|| field("size", "must be text"))?,
    };
    let custom_w = number(params, "width", 0.0, (0.0, 40.0))?;
    let width = if size == CUSTOM {
        if custom_w <= 0.0 {
            return Err(field("width", "a custom slot needs a width above 0"));
        }
        custom_w
    } else if matches!(
        size,
        "M2" | "M2.5" | "M3" | "M3.5" | "M4" | "M5" | "M6" | "M8"
    ) {
        if custom_w > 0.0 {
            custom_w
        } else {
            screw_clearance_diameter(size, 4.3)
        }
    } else {
        return Err(field("size", "unknown screw size"));
    };

    let slot_length = number(params, "slot_length", 10.0, SLOT_RANGE)?;
    let depth = number(params, "depth", 10.0, DEPTH_RANGE)?;
    let angle = number(params, "angle", 0.0, ANGLE_RANGE)?;
    let counterbore = match params.get("counterbore") {
        None | Some(Value::Null) => false,
        Some(v) => v
            .as_bool()
            .ok_or_else(|| field("counterbore", "must be true or false"))?,
    };
    let head_diameter = head_diameter_for(size, width);
    let head_depth = number(params, "head_depth", 3.2, (1.0, 30.0))?;
    if counterbore && head_depth >= depth - 0.5 {
        return Err(field(
            "head_depth",
            "must be less than total depth minus 0.5 mm",
        ));
    }

    let cl_in = number(params, "clearance", 0.0, CLEARANCE_RANGE)?;
    let (clearance, clearance_source) = if cl_in > 0.0 {
        (cl_in, "parameter")
    } else if let Some(saved) = saved_clearance.filter(|c| *c > 0.0 && *c <= CLEARANCE_RANGE.1) {
        (saved, "saved")
    } else {
        (DEFAULT_CLEARANCE, "default")
    };

    Ok(Request {
        picks,
        size: size.to_string(),
        width,
        slot_length,
        depth,
        angle,
        counterbore,
        head_diameter,
        head_depth,
        clearance,
        clearance_source,
    })
}

pub fn rotate_frame(x: [f64; 3], y: [f64; 3], angle_deg: f64) -> ([f64; 3], [f64; 3]) {
    let rad = angle_deg.to_radians();
    let (s, c) = (rad.sin(), rad.cos());
    (
        [
            round(x[0] * c + y[0] * s),
            round(x[1] * c + y[1] * s),
            round(x[2] * c + y[2] * s),
        ],
        [
            round(-x[0] * s + y[0] * c),
            round(-x[1] * s + y[1] * c),
            round(-x[2] * s + y[2] * c),
        ],
    )
}

pub fn end_cylinder_calls(
    pick: &Pick,
    n: [f64; 3],
    u: [f64; 3],
    slot_length: f64,
    diameter: f64,
    depth: f64,
) -> [Value; 2] {
    let half = slot_length / 2.0;
    let mk = |sign: f64| {
        let base = [
            pick.point[0] + u[0] * (sign * half) + n[0] * 0.1,
            pick.point[1] + u[1] * (sign * half) + n[1] * 0.1,
            pick.point[2] + u[2] * (sign * half) + n[2] * 0.1,
        ];
        json!({
            "base": rounded(base),
            "axis": rounded([-n[0], -n[1], -n[2]]),
            "diameter": round(diameter),
            "height": round(depth + 0.1),
            "operation": "cut",
            "targets": [&pick.body],
        })
    };
    [mk(-1.0), mk(1.0)]
}

pub fn bridge_sketch_call(pick: &Pick, u: [f64; 3], v: [f64; 3]) -> Value {
    json!({
        "plane": {
            "origin": rounded(pick.point),
            "x_dir": rounded(u),
            "y_dir": rounded(v),
        },
    })
}

pub fn bridge_line_call(slot_length: f64, width: f64, sketch: &Value) -> Value {
    let hl = round(slot_length / 2.0);
    let hw = round(width / 2.0);
    json!({
        "points": [[-hl, -hw], [hl, -hw], [hl, hw], [-hl, hw]],
        "closed": true,
        "sketch": sketch,
    })
}

pub fn bridge_extrude_call(body: &str, depth: f64, sketch: &Value) -> Value {
    json!({
        "sketch": sketch,
        "distance": round(depth),
        "direction": "negative",
        "operation": "cut",
        "targets": [body],
    })
}

pub fn reply(r: &Request) -> Value {
    json!({
        "count": r.picks.len(),
        "size": r.size,
        "effective_width": r.eff_width(),
        "slot_length": r.slot_length,
        "depth": r.depth,
        "counterbore": r.counterbore,
        "clearance": r.clearance,
        "clearance_source": r.clearance_source,
        "notes": [
            tf("Slotted hole {0} × {1} mm ({2}×).", &[&decimal(r.eff_width(), 2), &decimal(r.slot_length + r.eff_width(), 1), &r.picks.len()]),
        ],
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plans_slotted_hole() {
        let p = json!({
            "faces": [{"type": "face", "body": "Body1", "index": 0, "point": [0.0, 0.0, 0.0]}],
            "size": "M4",
            "slot_length": 12.0,
            "counterbore": true
        });
        let r = request(&p, Some(0.2)).unwrap();
        assert!((r.eff_width() - 4.7).abs() < 1e-6);
        assert!((r.eff_head_width() - 7.4).abs() < 1e-6);
        let (u, v) = rotate_frame([1.0, 0.0, 0.0], [0.0, 1.0, 0.0], 0.0);
        let cyls = end_cylinder_calls(
            &r.picks[0],
            [0.0, 0.0, 1.0],
            u,
            r.slot_length,
            r.eff_width(),
            r.depth,
        );
        assert_eq!(cyls[0]["operation"], "cut");
        assert!(bridge_sketch_call(&r.picks[0], u, v).get("plane").is_some());
        assert_eq!(
            bridge_line_call(r.slot_length, r.eff_width(), &json!(1))["closed"],
            true
        );
        assert_eq!(
            bridge_extrude_call("Body1", r.depth, &json!(1))["operation"],
            "cut"
        );
        assert_eq!(reply(&r)["count"], 1);
    }
}
