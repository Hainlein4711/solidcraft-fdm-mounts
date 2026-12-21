//! Screwless snap-in PCB retention clips joined onto flat faces.
//! Pure planning without host calls, so it can be tested natively.

use serde_json::{Value, json};

use crate::heat_set::{PlanError, field};
use crate::i18n::{decimal, tf};
use crate::label::rounded;
use crate::nut::{Pick, parse_picks, round};

const DEFAULT_CLEARANCE: f64 = 0.2;

#[derive(Debug, Clone, PartialEq)]
pub struct Request {
    pub picks: Vec<Pick>,
    pub pcb_thickness: f64,
    pub standoff_height: f64,
    pub clip_width: f64,
    pub arm_thickness: f64,
    pub hook_overhang: f64,
    pub angle: f64,
    pub clearance: f64,
    pub clearance_source: &'static str,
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
    let picks = parse_picks(params, "at most 64 PCB clips at once")?;
    let pcb_thickness = number(params, "pcb_thickness", 1.6, (0.8, 4.0))?;
    let standoff_height = number(params, "standoff_height", 5.0, (2.0, 30.0))?;
    let clip_width = number(params, "clip_width", 6.0, (3.0, 20.0))?;
    let arm_thickness = number(params, "arm_thickness", 1.8, (1.0, 4.0))?;
    let hook_overhang = number(params, "hook_overhang", 1.4, (0.6, 4.0))?;
    let angle = number(params, "angle", 0.0, (0.0, 360.0))?;

    let cl_in = number(params, "clearance", 0.0, (0.0, 1.5))?;
    let (clearance, clearance_source) = if cl_in > 0.0 {
        (cl_in, "parameter")
    } else if let Some(saved) = saved_clearance.filter(|c| *c > 0.0 && *c <= 1.5) {
        (saved, "saved")
    } else {
        (DEFAULT_CLEARANCE, "default")
    };

    Ok(Request {
        picks,
        pcb_thickness,
        standoff_height,
        clip_width,
        arm_thickness,
        hook_overhang,
        angle,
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

/// Side-profile sketch in the `(u, n)` plane centered in `v` (`-clip_width/2`).
pub fn clip_sketch_call(r: &Request, pick: &Pick, n: [f64; 3], u: [f64; 3], v: [f64; 3]) -> Value {
    let hw = r.clip_width / 2.0;
    let origin = [
        pick.point[0] - v[0] * hw - n[0] * 0.2,
        pick.point[1] - v[1] * hw - n[1] * 0.2,
        pick.point[2] - v[2] * hw - n[2] * 0.2,
    ];
    json!({
        "plane": {
            "origin": rounded(origin),
            "x_dir": rounded(u),
            "y_dir": rounded(n),
        },
        "name": "PCB snap clip",
    })
}

pub fn clip_line_call(r: &Request, sketch: &Value) -> Value {
    let pad_l = 3.2;
    let sh = r.standoff_height + 0.2;
    let slot_h = r.pcb_thickness + r.clearance;
    let top_z = sh + slot_h + 1.4;
    let arm_x0 = -r.arm_thickness;
    let hook_x = round(r.hook_overhang);

    // Closed side profile: standoff ledge on +X, cantilever arm on -X, 45° ramp & catch hook at top
    let pts = [
        [arm_x0, 0.0],
        [pad_l, 0.0],
        [pad_l, round(sh)],
        [0.0, round(sh)],
        [0.0, round(sh + slot_h)],
        [hook_x, round(sh + slot_h)],
        [0.0, round(top_z)],
        [arm_x0, round(top_z)],
    ];
    json!({
        "points": pts,
        "closed": true,
        "sketch": sketch,
    })
}

pub fn clip_extrude_call(r: &Request, body: &str, sketch: &Value) -> Value {
    json!({
        "sketch": sketch,
        "distance": round(r.clip_width),
        "direction": "negative",
        "operation": "join",
        "targets": [body],
    })
}

pub fn reply(r: &Request) -> Value {
    json!({
        "count": r.picks.len(),
        "pcb_thickness": r.pcb_thickness,
        "standoff_height": r.standoff_height,
        "clearance": r.clearance,
        "clearance_source": r.clearance_source,
        "notes": [
            tf("PCB snap clip for {0} mm board ({1}×).", &[&decimal(r.pcb_thickness, 2), &r.picks.len()]),
        ],
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plans_pcb_snap_clip() {
        let p = json!({
            "faces": [{"type": "face", "body": "Body1", "index": 0, "point": [0.0, 0.0, 0.0]}],
            "pcb_thickness": 1.6,
            "standoff_height": 5.0
        });
        let r = request(&p, Some(0.2)).unwrap();
        let (u, v) = rotate_frame([1.0, 0.0, 0.0], [0.0, 1.0, 0.0], 0.0);
        assert_eq!(
            clip_sketch_call(&r, &r.picks[0], [0.0, 0.0, 1.0], u, v)["name"],
            "PCB snap clip"
        );
        assert_eq!(clip_line_call(&r, &json!(1))["closed"], true);
        assert_eq!(
            clip_extrude_call(&r, "Body1", &json!(1))["operation"],
            "join"
        );
        assert_eq!(reply(&r)["count"], 1);
    }
}
