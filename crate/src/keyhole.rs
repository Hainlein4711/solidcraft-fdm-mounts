//! Keyhole mounting slots for flat back faces: entry hole, front narrow slot, and wider
//! rear undercut chamber for the screw head. Pure planning without host calls.

use serde_json::{Value, json};

use crate::heat_set::{PlanError, field};
use crate::i18n::tf;
use crate::label::rounded;
use crate::nut::{Pick, parse_picks, round};

const DEFAULT_SIZE: &str = "M4";
const CUSTOM: &str = "custom";
const DEFAULT_CLEARANCE: f64 = 0.3;

const LENGTH_RANGE: (f64, f64) = (4.0, 60.0);
const ANGLE_RANGE: (f64, f64) = (0.0, 360.0);
const WALL_RANGE: (f64, f64) = (1.0, 15.0);
const HEAD_D_RANGE: (f64, f64) = (0.0, 40.0);
const SHANK_D_RANGE: (f64, f64) = (0.0, 25.0);
const HEAD_H_RANGE: (f64, f64) = (0.0, 20.0);
const EXTRA_RANGE: (f64, f64) = (0.0, 20.0);
const CLEARANCE_RANGE: (f64, f64) = (0.0, 2.0);

/// (size, head_diameter_mm, shank_diameter_mm, head_height_mm)
pub const SIZES: &[(&str, f64, f64, f64)] = &[
    ("M3", 6.0, 3.4, 2.5),
    ("M4", 8.0, 4.5, 3.2),
    ("M5", 10.0, 5.5, 4.0),
    ("M6", 12.0, 6.6, 4.8),
];

#[derive(Debug, Clone, PartialEq)]
pub struct Request {
    pub picks: Vec<Pick>,
    pub size: String,
    pub slot_length: f64,
    pub angle: f64,
    pub front_wall: f64,
    pub head_diameter: f64,
    pub shank_diameter: f64,
    pub head_height: f64,
    pub extra_depth: f64,
    pub clearance: f64,
    pub clearance_source: &'static str,
}

impl Request {
    pub fn eff_head_d(&self) -> f64 {
        round(self.head_diameter + 2.0 * self.clearance)
    }

    pub fn eff_shank_d(&self) -> f64 {
        round(self.shank_diameter + 2.0 * self.clearance)
    }

    pub fn rear_depth(&self) -> f64 {
        round(self.head_height + self.extra_depth)
    }

    pub fn total_depth(&self) -> f64 {
        round(self.front_wall + self.rear_depth())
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
    let size = match params.get("size") {
        None | Some(Value::Null) => DEFAULT_SIZE,
        Some(v) => v.as_str().ok_or_else(|| field("size", "must be text"))?,
    };
    let table = SIZES.iter().find(|(s, _, _, _)| *s == size);
    if table.is_none() && size != CUSTOM {
        return Err(field("size", tf("unknown size `{0}`", &[&size])));
    }

    let head_in = number(params, "head_diameter", 0.0, HEAD_D_RANGE)?;
    let head_diameter = if head_in > 0.0 {
        head_in
    } else if let Some((_, hd, _, _)) = table {
        *hd
    } else {
        return Err(field(
            "head_diameter",
            "a custom size needs a head diameter above 0",
        ));
    };

    let shank_in = number(params, "shank_diameter", 0.0, SHANK_D_RANGE)?;
    let shank_diameter = if shank_in > 0.0 {
        shank_in
    } else if let Some((_, _, sd, _)) = table {
        *sd
    } else {
        return Err(field(
            "shank_diameter",
            "a custom size needs a shank diameter above 0",
        ));
    };

    let hh_in = number(params, "head_height", 0.0, HEAD_H_RANGE)?;
    let head_height = if hh_in > 0.0 {
        hh_in
    } else if let Some((_, _, _, hh)) = table {
        *hh
    } else {
        return Err(field(
            "head_height",
            "a custom size needs a head height above 0",
        ));
    };

    if head_diameter <= shank_diameter {
        return Err(field(
            "head_diameter",
            "must be wider than the shank diameter",
        ));
    }

    let slot_length = number(params, "slot_length", 12.0, LENGTH_RANGE)?;
    let angle = number(params, "angle", 90.0, ANGLE_RANGE)?;
    let front_wall = number(params, "front_wall", 2.5, WALL_RANGE)?;
    let extra_depth = number(params, "extra_depth", 0.5, EXTRA_RANGE)?;
    let clearance_in = number(params, "clearance", 0.0, CLEARANCE_RANGE)?;
    let (clearance, clearance_source) = if clearance_in > 0.0 {
        (clearance_in, "parameter")
    } else if let Some(saved) = saved_clearance.filter(|c| *c > 0.0 && *c <= CLEARANCE_RANGE.1) {
        (saved, "saved")
    } else {
        (DEFAULT_CLEARANCE, "default")
    };

    let picks = parse_picks(params, "at most 64 keyholes at once")?;
    Ok(Request {
        picks,
        size: size.to_string(),
        slot_length,
        angle,
        front_wall,
        head_diameter,
        shank_diameter,
        head_height,
        extra_depth,
        clearance,
        clearance_source,
    })
}

pub fn entry_cylinder_call(r: &Request, pick: &Pick, n: [f64; 3]) -> Value {
    let base = [
        pick.point[0] + n[0] * 0.1,
        pick.point[1] + n[1] * 0.1,
        pick.point[2] + n[2] * 0.1,
    ];
    json!({
        "base": rounded(base),
        "axis": rounded([-n[0], -n[1], -n[2]]),
        "diameter": r.eff_head_d(),
        "height": round(r.total_depth() + 0.1),
        "operation": "cut",
        "targets": [&pick.body],
    })
}

pub fn slot_sketch_call(
    pick: &Pick,
    n: [f64; 3],
    u: [f64; 3],
    v: [f64; 3],
    depth_offset: f64,
) -> Value {
    let origin = [
        pick.point[0] - n[0] * depth_offset,
        pick.point[1] - n[1] * depth_offset,
        pick.point[2] - n[2] * depth_offset,
    ];
    json!({
        "plane": {
            "origin": rounded(origin),
            "x_dir": rounded(u),
            "y_dir": rounded(v),
        },
        "name": "Keyhole slot",
    })
}

pub fn slot_line_call(slot_length: f64, half_width: f64, sketch: &Value) -> Value {
    let hw = round(half_width);
    let len = round(slot_length);
    json!({
        "points": [[0.0, -hw], [len, -hw], [len, hw], [0.0, hw]],
        "closed": true,
        "sketch": sketch,
    })
}

pub fn slot_extrude_call(body: &str, depth: f64, sketch: &Value) -> Value {
    json!({
        "sketch": sketch,
        "distance": round(depth),
        "direction": "negative",
        "operation": "cut",
        "targets": [body],
    })
}

pub fn end_cylinder_call(
    pick: &Pick,
    n: [f64; 3],
    u: [f64; 3],
    slot_length: f64,
    start_depth: f64,
    diameter: f64,
    height: f64,
) -> Value {
    let base = [
        pick.point[0] + u[0] * slot_length - n[0] * start_depth,
        pick.point[1] + u[1] * slot_length - n[1] * start_depth,
        pick.point[2] + u[2] * slot_length - n[2] * start_depth,
    ];
    json!({
        "base": rounded(base),
        "axis": rounded([-n[0], -n[1], -n[2]]),
        "diameter": round(diameter),
        "height": round(height),
        "operation": "cut",
        "targets": [&pick.body],
    })
}

pub fn reply(r: &Request) -> Value {
    json!({
        "keyholes": r.picks.len(),
        "size": r.size,
        "slot_length": r.slot_length,
        "front_wall": r.front_wall,
        "total_depth": r.total_depth(),
        "effective_head_diameter": r.eff_head_d(),
        "effective_shank_diameter": r.eff_shank_d(),
        "clearance": r.clearance,
        "clearance_source": r.clearance_source,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pick() -> Value {
        json!({"type": "face", "body": "Block", "index": 0, "point": [10.0, 10.0, 10.0]})
    }

    #[test]
    fn m4_keyhole_planning() {
        let r = request(&json!({"faces": [pick()]}), Some(0.2)).expect("m4 keyhole");
        assert_eq!(r.eff_head_d(), 8.4);
        assert_eq!(r.eff_shank_d(), 4.9);
        assert_eq!(r.total_depth(), 6.2);
        let entry = entry_cylinder_call(&r, &r.picks[0], [0.0, 0.0, 1.0]);
        assert_eq!(entry["diameter"], 8.4);
        let sk = slot_sketch_call(
            &r.picks[0],
            [0.0, 0.0, 1.0],
            [1.0, 0.0, 0.0],
            [0.0, 1.0, 0.0],
            2.5,
        );
        assert_eq!(sk["plane"]["origin"], json!([10.0, 10.0, 7.5]));
        assert_eq!(slot_line_call(12.0, 2.45, &json!("sk1"))["closed"], true);
        assert_eq!(
            slot_extrude_call("Block", 2.7, &json!("sk1"))["direction"],
            "negative"
        );
        let end = end_cylinder_call(
            &r.picks[0],
            [0.0, 0.0, 1.0],
            [1.0, 0.0, 0.0],
            12.0,
            2.5,
            8.4,
            3.7,
        );
        assert_eq!(end["base"], json!([22.0, 10.0, 7.5]));
        assert_eq!(reply(&r)["keyholes"], 1);
    }

    #[test]
    fn hostile_params_never_panic() {
        for v in [
            json!(null),
            json!({"faces": []}),
            json!({"faces": [pick()], "size": "M99"}),
            json!({"faces": [pick()], "size": "custom"}),
            json!({"faces": [pick()], "head_diameter": 4.0, "shank_diameter": 5.0}),
        ] {
            assert!(request(&v, None).is_err(), "{v}");
        }
    }
}
