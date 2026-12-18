//! Standard ball/linear bearing seats with inner relief shoulders, plus D-shaft bores.
//! Pure planning without host calls, so it can be tested natively.

use serde_json::{Value, json};

use crate::heat_set::{PlanError, field};
use crate::i18n::tf;
use crate::label::rounded;
use crate::nut::{Pick, parse_picks, round};

const DEFAULT_PRESET: &str = "608";
const DEFAULT_CLEARANCE: f64 = 0.15;

const DIAM_RANGE: (f64, f64) = (0.0, 200.0);
const WIDTH_RANGE: (f64, f64) = (0.0, 100.0);
const EXTRA_RANGE: (f64, f64) = (0.0, 20.0);
const DEPTH_RANGE: (f64, f64) = (0.0, 200.0);
const RELIEF_RANGE: (f64, f64) = (0.2, 10.0);
const CHAMFER_RANGE: (f64, f64) = (0.0, 3.0);
const ANGLE_RANGE: (f64, f64) = (0.0, 360.0);
const CLEARANCE_RANGE: (f64, f64) = (0.0, 2.0);

/// (preset, outer_d_mm, inner_d_mm, width_mm)
pub const BEARINGS: &[(&str, f64, f64, f64)] = &[
    ("608", 22.0, 8.0, 7.0),
    ("6000", 26.0, 10.0, 8.0),
    ("625", 16.0, 5.0, 5.0),
    ("624", 13.0, 4.0, 5.0),
    ("623", 10.0, 3.0, 4.0),
    ("MR105", 10.0, 5.0, 4.0),
    ("MR128", 12.0, 8.0, 3.5),
    ("6700", 15.0, 10.0, 4.0),
    ("6800", 19.0, 10.0, 5.0),
    ("LM8UU", 15.0, 8.0, 24.0),
    ("LM10UU", 19.0, 10.0, 29.0),
];

/// (preset, diameter_mm, flat_height_mm)
pub const D_SHAFTS: &[(&str, f64, f64)] = &[
    ("d-shaft-5", 5.0, 4.5),
    ("d-shaft-6", 6.0, 5.5),
    ("d-shaft-8", 8.0, 7.5),
];

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Kind {
    Bearing {
        outer_d: f64,
        inner_d: f64,
        width: f64,
        extra_depth: f64,
        bore_depth: f64,
        inner_clearance: f64,
        chamfer: f64,
    },
    DShaft {
        diameter: f64,
        flat_height: f64,
        shaft_depth: f64,
        angle: f64,
    },
}

#[derive(Debug, Clone, PartialEq)]
pub struct Request {
    pub picks: Vec<Pick>,
    pub preset: String,
    pub kind: Kind,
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
    let preset = match params.get("preset") {
        None | Some(Value::Null) => DEFAULT_PRESET,
        Some(v) => v.as_str().ok_or_else(|| field("preset", "must be text"))?,
    };
    let clearance_in = number(params, "clearance", 0.0, CLEARANCE_RANGE)?;
    let (clearance, clearance_source) = if clearance_in > 0.0 {
        (clearance_in, "parameter")
    } else if let Some(saved) = saved_clearance.filter(|c| *c > 0.0 && *c <= CLEARANCE_RANGE.1) {
        (saved, "saved")
    } else {
        (DEFAULT_CLEARANCE, "default")
    };

    let dshaft_preset = D_SHAFTS.iter().find(|(p, _, _)| *p == preset);
    let bearing_preset = BEARINGS.iter().find(|(p, _, _, _)| *p == preset);
    let kind = if preset == "custom-d-shaft" || dshaft_preset.is_some() {
        let d_in = number(params, "outer_diameter", 0.0, DIAM_RANGE)?;
        let diameter = if d_in > 0.0 {
            d_in
        } else if let Some((_, d, _)) = dshaft_preset {
            *d
        } else {
            return Err(field("outer_diameter", "a custom D-shaft needs a diameter above 0"));
        };
        let f_in = number(params, "flat_height", 0.0, DIAM_RANGE)?;
        let flat_height = if f_in > 0.0 {
            f_in
        } else if let Some((_, _, f)) = dshaft_preset {
            *f
        } else {
            return Err(field("flat_height", "a custom D-shaft needs a flat height above 0"));
        };
        if flat_height >= diameter || flat_height <= diameter * 0.5 {
            return Err(field(
                "flat_height",
                "must be between half and full shaft diameter",
            ));
        }
        let shaft_depth = number(params, "shaft_depth", 10.0, (1.0, 200.0))?;
        let angle = number(params, "angle", 0.0, ANGLE_RANGE)?;
        Kind::DShaft {
            diameter,
            flat_height,
            shaft_depth,
            angle,
        }
    } else if preset == "custom-bearing" || bearing_preset.is_some() {
        let od_in = number(params, "outer_diameter", 0.0, DIAM_RANGE)?;
        let outer_d = if od_in > 0.0 {
            od_in
        } else if let Some((_, od, _, _)) = bearing_preset {
            *od
        } else {
            return Err(field("outer_diameter", "a custom bearing needs an outer diameter above 0"));
        };
        let id_in = number(params, "inner_diameter", 0.0, DIAM_RANGE)?;
        let inner_d = if id_in > 0.0 {
            id_in
        } else if let Some((_, _, id, _)) = bearing_preset {
            *id
        } else {
            return Err(field("inner_diameter", "a custom bearing needs an inner diameter above 0"));
        };
        if inner_d >= outer_d - 1.0 {
            return Err(field(
                "inner_diameter",
                "must be at least 1 mm smaller than outer diameter",
            ));
        }
        let w_in = number(params, "width", 0.0, WIDTH_RANGE)?;
        let width = if w_in > 0.0 {
            w_in
        } else if let Some((_, _, _, w)) = bearing_preset {
            *w
        } else {
            return Err(field("width", "a custom bearing needs a width above 0"));
        };
        let extra_depth = number(params, "extra_depth", 0.2, EXTRA_RANGE)?;
        let bore_depth = number(params, "bore_depth", 12.0, DEPTH_RANGE)?;
        let inner_clearance = number(params, "inner_clearance", 1.5, RELIEF_RANGE)?;
        let chamfer = number(params, "chamfer", 0.4, CHAMFER_RANGE)?;
        Kind::Bearing {
            outer_d,
            inner_d,
            width,
            extra_depth,
            bore_depth,
            inner_clearance,
            chamfer,
        }
    } else {
        return Err(field("preset", tf("unknown preset `{0}`", &[&preset])));
    };

    let picks = parse_picks(params, "at most 64 seats at once")?;
    Ok(Request {
        picks,
        preset: preset.to_string(),
        kind,
        clearance,
        clearance_source,
    })
}

pub fn bearing_seat_hole_call(r: &Request, pick: &Pick) -> Option<Value> {
    let Kind::Bearing {
        outer_d,
        width,
        extra_depth,
        chamfer,
        ..
    } = r.kind
    else {
        return None;
    };
    let eff_od = round(outer_d + 2.0 * r.clearance);
    let mut call = json!({
        "position": rounded(pick.point),
        "diameter": eff_od,
        "depth": round(width + extra_depth),
        "targets": [&pick.body],
    });
    if chamfer > 0.0 {
        call["type"] = json!("countersink");
        call["cs_diameter"] = json!(round(eff_od + 2.0 * chamfer));
        call["cs_angle"] = json!(90.0);
    }
    Some(call)
}

pub fn bearing_relief_cut_call(r: &Request, pick: &Pick, n: [f64; 3]) -> Option<Value> {
    let Kind::Bearing {
        outer_d,
        inner_d,
        width,
        extra_depth,
        bore_depth,
        inner_clearance,
        ..
    } = r.kind
    else {
        return None;
    };
    let seat_d = round(width + extra_depth);
    if bore_depth <= seat_d {
        return None;
    }
    let relief_d = round((inner_d + 2.0 * inner_clearance).min(outer_d - 0.8));
    let overlap = (0.2_f64).min(seat_d * 0.5);
    let base = [
        pick.point[0] - n[0] * (seat_d - overlap),
        pick.point[1] - n[1] * (seat_d - overlap),
        pick.point[2] - n[2] * (seat_d - overlap),
    ];
    Some(json!({
        "base": rounded(base),
        "axis": rounded([-n[0], -n[1], -n[2]]),
        "diameter": relief_d,
        "height": round(bore_depth - seat_d + overlap),
        "operation": "cut",
        "targets": [&pick.body],
    }))
}

pub fn dshaft_tool_cylinder_call(r: &Request, pick: &Pick, n: [f64; 3], tool_name: &str) -> Option<Value> {
    let Kind::DShaft {
        diameter,
        shaft_depth,
        ..
    } = r.kind
    else {
        return None;
    };
    let base = [
        pick.point[0] + n[0] * 0.2,
        pick.point[1] + n[1] * 0.2,
        pick.point[2] + n[2] * 0.2,
    ];
    Some(json!({
        "base": rounded(base),
        "axis": rounded([-n[0], -n[1], -n[2]]),
        "diameter": round(diameter + 2.0 * r.clearance),
        "height": round(shaft_depth + 0.2),
        "operation": "new",
        "body_name": tool_name,
    }))
}

pub fn dshaft_flat_sketch_call(pick: &Pick, n: [f64; 3], u: [f64; 3], v: [f64; 3]) -> Value {
    let origin = [
        pick.point[0] + n[0] * 0.3,
        pick.point[1] + n[1] * 0.3,
        pick.point[2] + n[2] * 0.3,
    ];
    json!({
        "plane": {
            "origin": rounded(origin),
            "x_dir": rounded(u),
            "y_dir": rounded(v),
        },
        "name": "D-shaft flat",
    })
}

pub fn dshaft_flat_line_call(r: &Request, sketch: &Value) -> Option<Value> {
    let Kind::DShaft {
        diameter,
        flat_height,
        ..
    } = r.kind
    else {
        return None;
    };
    let r_eff = diameter / 2.0 + r.clearance;
    let flat_x = round(flat_height - diameter / 2.0 + r.clearance);
    let extent = round(r_eff + 1.0);
    Some(json!({
        "points": [[flat_x, -extent], [extent, -extent], [extent, extent], [flat_x, extent]],
        "closed": true,
        "sketch": sketch,
    }))
}

pub fn dshaft_flat_extrude_call(r: &Request, tool_body: &str, sketch: &Value) -> Option<Value> {
    let Kind::DShaft { shaft_depth, .. } = r.kind else {
        return None;
    };
    Some(json!({
        "sketch": sketch,
        "distance": round(shaft_depth + 0.4),
        "direction": "negative",
        "operation": "cut",
        "targets": [tool_body],
    }))
}

pub fn dshaft_combine_cut_call(target_body: &str, tool_body: &str) -> Value {
    json!({
        "target": target_body,
        "tools": [tool_body],
        "operation": "cut",
        "keep_tools": false,
    })
}

pub fn reply(r: &Request) -> Value {
    let mut out = json!({
        "seats": r.picks.len(),
        "preset": r.preset,
        "clearance": r.clearance,
        "clearance_source": r.clearance_source,
    });
    match r.kind {
        Kind::Bearing {
            outer_d,
            inner_d,
            width,
            extra_depth,
            bore_depth,
            ..
        } => {
            out["effective_outer_diameter"] = json!(round(outer_d + 2.0 * r.clearance));
            out["seat_depth"] = json!(round(width + extra_depth));
            out["inner_diameter"] = json!(inner_d);
            if bore_depth > round(width + extra_depth) {
                out["bore_depth"] = json!(bore_depth);
            }
        }
        Kind::DShaft {
            diameter,
            flat_height,
            shaft_depth,
            ..
        } => {
            out["effective_diameter"] = json!(round(diameter + 2.0 * r.clearance));
            out["flat_height"] = json!(flat_height);
            out["shaft_depth"] = json!(shaft_depth);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pick() -> Value {
        json!({"type": "face", "body": "Block", "index": 0, "point": [10.0, 10.0, 10.0]})
    }

    #[test]
    fn bearing_608_and_dshaft_planning() {
        let b = request(&json!({"faces": [pick()], "preset": "608"}), Some(0.15)).expect("608");
        let h = bearing_seat_hole_call(&b, &b.picks[0]).expect("seat hole");
        assert_eq!(h["diameter"], 22.3);
        assert_eq!(h["depth"], 7.2);
        let rel = bearing_relief_cut_call(&b, &b.picks[0], [0.0, 0.0, 1.0]).expect("relief");
        assert_eq!(rel["diameter"], 11.0);
        assert_eq!(reply(&b)["effective_outer_diameter"], 22.3);

        let d = request(&json!({"faces": [pick()], "preset": "d-shaft-5"}), None).expect("d5");
        let cyl = dshaft_tool_cylinder_call(&d, &d.picks[0], [0.0, 0.0, 1.0], "Tool").expect("cyl");
        assert_eq!(cyl["diameter"], 5.3);
        assert_eq!(dshaft_flat_sketch_call(&d.picks[0], [0.0, 0.0, 1.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0])["name"], "D-shaft flat");
        assert!(dshaft_flat_line_call(&d, &json!("sk1")).is_some());
        assert!(dshaft_flat_extrude_call(&d, "Tool", &json!("sk1")).is_some());
        assert_eq!(dshaft_combine_cut_call("Block", "Tool")["operation"], "cut");
        assert_eq!(reply(&d)["effective_diameter"], 5.3);
    }

    #[test]
    fn hostile_params_never_panic() {
        for v in [
            json!(null),
            json!({"faces": []}),
            json!({"faces": [pick()], "preset": "unknown"}),
            json!({"faces": [pick()], "preset": "custom-bearing"}),
            json!({"faces": [pick()], "preset": "custom-d-shaft", "outer_diameter": 5.0, "flat_height": 6.0}),
        ] {
            assert!(request(&v, None).is_err(), "{v}");
        }
    }
}
