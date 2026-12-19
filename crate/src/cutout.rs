//! Panel cutouts for standard connectors, switches, cable glands and displays.
//! Pure planning without host calls, so it can be tested natively.

use serde_json::{Value, json};

use crate::heat_set::{PlanError, field, screw_clearance_diameter};
use crate::i18n::tf;
use crate::label::rounded;
use crate::nut::{Pick, parse_picks, round};

const DEFAULT_PRESET: &str = "kcd1";
const DEFAULT_CLEARANCE: f64 = 0.25;

const DIM_RANGE: (f64, f64) = (0.0, 300.0);
const DEPTH_RANGE: (f64, f64) = (0.5, 200.0);
const ANGLE_RANGE: (f64, f64) = (0.0, 360.0);
const CLEARANCE_RANGE: (f64, f64) = (0.0, 2.0);

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Shape {
    Round { diameter: f64 },
    Rect { width: f64, height: f64 },
    Stadium { width: f64, height: f64 },
    Beveled { width: f64, height: f64, bevel: f64 },
}

#[derive(Debug, Clone, PartialEq)]
pub struct MountSpec {
    pub size: &'static str,
    pub offsets: Vec<[f64; 2]>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Request {
    pub picks: Vec<Pick>,
    pub preset: String,
    pub shape: Shape,
    pub depth: f64,
    pub angle: f64,
    pub clearance: f64,
    pub clearance_source: &'static str,
    pub mount: Option<MountSpec>,
    pub mounting_holes: bool,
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

fn rect_4(hx: f64, hy: f64) -> Vec<[f64; 2]> {
    vec![[-hx, -hy], [hx, -hy], [hx, hy], [-hx, hy]]
}

fn preset_info(preset: &str) -> Option<(Shape, Option<MountSpec>)> {
    Some(match preset {
        "usb-c" => (Shape::Stadium { width: 9.0, height: 3.2 }, None),
        "usb-a" => (Shape::Rect { width: 14.5, height: 7.0 }, None),
        "micro-usb" => (Shape::Rect { width: 8.0, height: 3.0 }, None),
        "hdmi" => (Shape::Rect { width: 15.0, height: 5.5 }, None),
        "rj45" => (Shape::Rect { width: 16.0, height: 13.5 }, None),
        "keystone" => (Shape::Rect { width: 14.7, height: 19.3 }, None),
        "xt60" => (Shape::Beveled { width: 15.8, height: 8.1, bevel: 2.0 }, None),
        "xt30" => (Shape::Beveled { width: 10.5, height: 5.4, bevel: 1.5 }, None),
        "iec-c14" => (
            Shape::Beveled { width: 27.5, height: 20.0, bevel: 2.5 },
            Some(MountSpec { size: "M3", offsets: vec![[-20.0, 0.0], [20.0, 0.0]] }),
        ),
        "dc-5521" => (Shape::Round { diameter: 11.0 }, None),
        "toggle-6mm" => (Shape::Round { diameter: 6.3 }, None),
        "banana-4mm" => (Shape::Round { diameter: 8.0 }, None),
        "kcd1" => (Shape::Rect { width: 19.2, height: 13.0 }, None),
        "pg7" => (Shape::Round { diameter: 12.5 }, None),
        "pg9" => (Shape::Round { diameter: 15.2 }, None),
        "m12" => (Shape::Round { diameter: 12.0 }, None),
        "gx16" => (Shape::Round { diameter: 16.0 }, None),
        "oled-096" => (
            Shape::Rect { width: 26.0, height: 14.0 },
            Some(MountSpec { size: "M2", offsets: rect_4(11.5, 11.5) }),
        ),
        "lcd-1602" => (
            Shape::Rect { width: 72.0, height: 25.0 },
            Some(MountSpec { size: "M2.5", offsets: rect_4(37.5, 15.5) }),
        ),
        _ => return None,
    })
}

pub fn request(params: &Value, saved_clearance: Option<f64>) -> Result<Request, PlanError> {
    if !params.is_object() {
        return Err(field("params", "must be an object"));
    }
    let preset = match params.get("preset") {
        None | Some(Value::Null) => DEFAULT_PRESET,
        Some(v) => v.as_str().ok_or_else(|| field("preset", "must be text"))?,
    };
    let (shape, mount) = if preset == "custom-round" {
        let d = number(params, "diameter", 0.0, DIM_RANGE)?;
        if d <= 0.0 {
            return Err(field("diameter", "a custom round cutout needs a diameter above 0"));
        }
        (Shape::Round { diameter: d }, None)
    } else if preset == "custom-rect" {
        let w = number(params, "width", 0.0, DIM_RANGE)?;
        let h = number(params, "height", 0.0, DIM_RANGE)?;
        if w <= 0.0 {
            return Err(field("width", "a custom rectangular cutout needs a width above 0"));
        }
        if h <= 0.0 {
            return Err(field("height", "a custom rectangular cutout needs a height above 0"));
        }
        (Shape::Rect { width: w, height: h }, None)
    } else {
        preset_info(preset).ok_or_else(|| field("preset", tf("unknown preset `{0}`", &[&preset])))?
    };

    let depth = number(params, "depth", 5.0, DEPTH_RANGE)?;
    let angle = number(params, "angle", 0.0, ANGLE_RANGE)?;
    let clearance_in = number(params, "clearance", 0.0, CLEARANCE_RANGE)?;
    let (clearance, clearance_source) = if clearance_in > 0.0 {
        (clearance_in, "parameter")
    } else if let Some(saved) = saved_clearance.filter(|c| *c > 0.0 && *c <= CLEARANCE_RANGE.1) {
        (saved, "saved")
    } else {
        (DEFAULT_CLEARANCE, "default")
    };
    let mounting_holes = match params.get("mounting_holes") {
        None | Some(Value::Null) => false,
        Some(v) => v
            .as_bool()
            .ok_or_else(|| field("mounting_holes", "must be true or false"))?,
    };
    let picks = parse_picks(params, "at most 64 cutouts at once")?;
    Ok(Request {
        picks,
        preset: preset.to_string(),
        shape,
        depth,
        angle,
        clearance,
        clearance_source,
        mount,
        mounting_holes,
    })
}

pub fn round_cut_call(pick: &Pick, n: [f64; 3], diameter: f64, depth: f64) -> Value {
    let base = [
        pick.point[0] + n[0] * 0.1,
        pick.point[1] + n[1] * 0.1,
        pick.point[2] + n[2] * 0.1,
    ];
    json!({
        "base": rounded(base),
        "axis": rounded([-n[0], -n[1], -n[2]]),
        "diameter": round(diameter),
        "height": round(depth + 0.1),
        "operation": "cut",
        "targets": [&pick.body],
    })
}

pub fn sketch_call(pick: &Pick, u: [f64; 3], v: [f64; 3]) -> Value {
    json!({
        "plane": {
            "origin": rounded(pick.point),
            "x_dir": rounded(u),
            "y_dir": rounded(v),
        },
        "name": "Panel cutout",
    })
}

pub fn poly_line_call(pts: Vec<[f64; 2]>, sketch: &Value) -> Value {
    json!({
        "points": pts,
        "closed": true,
        "sketch": sketch,
    })
}

pub fn extrude_call(body: &str, depth: f64, sketch: &Value) -> Value {
    json!({
        "sketch": sketch,
        "distance": round(depth),
        "direction": "negative",
        "operation": "cut",
        "targets": [body],
    })
}

pub fn stadium_end_cuts(
    r: &Request,
    pick: &Pick,
    n: [f64; 3],
    u: [f64; 3],
    width: f64,
    height: f64,
) -> Vec<Value> {
    let eff_w = width + 2.0 * r.clearance;
    let eff_h = height + 2.0 * r.clearance;
    let rad = eff_h / 2.0;
    let span = (eff_w / 2.0 - rad).max(0.1);
    [-span, span]
        .into_iter()
        .map(|dx| {
            let p = Pick {
                body: pick.body.clone(),
                index: pick.index,
                point: [
                    pick.point[0] + u[0] * dx,
                    pick.point[1] + u[1] * dx,
                    pick.point[2] + u[2] * dx,
                ],
            };
            round_cut_call(&p, n, eff_h, r.depth)
        })
        .collect()
}

pub fn mounting_hole_calls(r: &Request, pick: &Pick, u: [f64; 3], v: [f64; 3]) -> Vec<Value> {
    if !r.mounting_holes {
        return Vec::new();
    }
    let Some(m) = &r.mount else {
        return Vec::new();
    };
    let d = screw_clearance_diameter(m.size, 2.2);
    m.offsets
        .iter()
        .map(|[ox, oy]| {
            let pos = rounded([
                pick.point[0] + u[0] * ox + v[0] * oy,
                pick.point[1] + u[1] * ox + v[1] * oy,
                pick.point[2] + u[2] * ox + v[2] * oy,
            ]);
            json!({
                "position": pos,
                "diameter": d,
                "depth": r.depth,
                "targets": [&pick.body],
            })
        })
        .collect()
}

pub fn reply(r: &Request) -> Value {
    let mut out = json!({
        "cutouts": r.picks.len(),
        "preset": r.preset,
        "depth": r.depth,
        "clearance": r.clearance,
        "clearance_source": r.clearance_source,
    });
    match r.shape {
        Shape::Round { diameter } => {
            out["effective_diameter"] = json!(round(diameter + 2.0 * r.clearance));
        }
        Shape::Rect { width, height }
        | Shape::Stadium { width, height }
        | Shape::Beveled { width, height, .. } => {
            out["effective_width"] = json!(round(width + 2.0 * r.clearance));
            out["effective_height"] = json!(round(height + 2.0 * r.clearance));
        }
    }
    if r.mounting_holes && r.mount.is_some() {
        out["mounting_holes"] = json!(true);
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
    fn cutout_variants_planning() {
        let kcd = request(&json!({"faces": [pick()], "preset": "kcd1"}), Some(0.2)).expect("kcd1");
        assert_eq!(reply(&kcd)["effective_width"], 19.6);
        assert_eq!(sketch_call(&kcd.picks[0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0])["name"], "Panel cutout");
        assert_eq!(poly_line_call(vec![[0.0, 0.0]], &json!("sk1"))["closed"], true);
        assert_eq!(extrude_call("Block", 5.0, &json!("sk1"))["direction"], "negative");

        let usbc = request(&json!({"faces": [pick()], "preset": "usb-c"}), None).expect("usb-c");
        assert_eq!(stadium_end_cuts(&usbc, &usbc.picks[0], [0.0, 0.0, 1.0], [1.0, 0.0, 0.0], 9.0, 3.2).len(), 2);

        let oled = request(&json!({"faces": [pick()], "preset": "oled-096", "mounting_holes": true}), None).expect("oled");
        assert_eq!(mounting_hole_calls(&oled, &oled.picks[0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]).len(), 4);
        assert_eq!(reply(&oled)["mounting_holes"], true);
    }

    #[test]
    fn hostile_params_never_panic() {
        for v in [
            json!(null),
            json!({"faces": []}),
            json!({"faces": [pick()], "preset": "unknown"}),
            json!({"faces": [pick()], "preset": "custom-round"}),
            json!({"faces": [pick()], "preset": "custom-rect"}),
            json!({"faces": [pick()], "preset": "custom-rect", "width": 10.0}),
        ] {
            assert!(request(&v, None).is_err(), "{v}");
        }
    }
}
