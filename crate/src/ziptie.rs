//! Cable/zip-tie anchors: raised saddle bridges or recessed flush channels on flat faces,
//! printable without supports. Pure planning without host calls.

use serde_json::{Value, json};

use crate::heat_set::{PlanError, field};
use crate::i18n::tf;
use crate::label::rounded;
use crate::nut::{Pick, parse_picks, round};

const DEFAULT_SIZE: &str = "3.6";
const CUSTOM: &str = "custom";
const DEFAULT_CLEARANCE: f64 = 0.3;

const WIDTH_RANGE: (f64, f64) = (0.0, 20.0);
const HEIGHT_RANGE: (f64, f64) = (0.0, 10.0);
const BRIDGE_RANGE: (f64, f64) = (3.0, 50.0);
const WALL_RANGE: (f64, f64) = (1.0, 10.0);
const ANGLE_RANGE: (f64, f64) = (0.0, 360.0);
const CLEARANCE_RANGE: (f64, f64) = (0.0, 2.0);

/// (size, width_mm, thickness_mm)
pub const SIZES: &[(&str, f64, f64)] = &[
    ("2.5", 2.5, 1.1),
    ("3.6", 3.6, 1.3),
    ("4.8", 4.8, 1.5),
    ("7.6", 7.6, 1.8),
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    Raised,
    Recessed,
}

impl Mode {
    pub fn as_str(self) -> &'static str {
        match self {
            Mode::Raised => "raised",
            Mode::Recessed => "recessed",
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Request {
    pub picks: Vec<Pick>,
    pub size: String,
    pub mode: Mode,
    pub tie_width: f64,
    pub tie_height: f64,
    pub bridge_length: f64,
    pub wall: f64,
    pub angle: f64,
    pub clearance: f64,
    pub clearance_source: &'static str,
}

impl Request {
    pub fn tunnel_width(&self) -> f64 {
        round(self.tie_width + 2.0 * self.clearance)
    }

    pub fn tunnel_height(&self) -> f64 {
        round(self.tie_height + 2.0 * self.clearance)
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
    let table = SIZES.iter().find(|(s, _, _)| *s == size);
    if table.is_none() && size != CUSTOM {
        return Err(field("size", tf("unknown size `{0}`", &[&size])));
    }
    let mode = match params.get("mode") {
        None | Some(Value::Null) => Mode::Raised,
        Some(v) => match v.as_str() {
            Some("raised") => Mode::Raised,
            Some("recessed") => Mode::Recessed,
            _ => return Err(field("mode", "must be `raised` or `recessed`")),
        },
    };
    let w_in = number(params, "tie_width", 0.0, WIDTH_RANGE)?;
    let tie_width = if w_in > 0.0 {
        w_in
    } else if let Some((_, w, _)) = table {
        *w
    } else {
        return Err(field(
            "tie_width",
            "a custom size needs a tie width above 0",
        ));
    };
    let h_in = number(params, "tie_height", 0.0, HEIGHT_RANGE)?;
    let tie_height = if h_in > 0.0 {
        h_in
    } else if let Some((_, _, h)) = table {
        *h
    } else {
        return Err(field(
            "tie_height",
            "a custom size needs a tie height above 0",
        ));
    };
    let bridge_length = number(params, "bridge_length", 8.0, BRIDGE_RANGE)?;
    let wall = number(params, "wall", 2.0, WALL_RANGE)?;
    let angle = number(params, "angle", 0.0, ANGLE_RANGE)?;
    let clearance_in = number(params, "clearance", 0.0, CLEARANCE_RANGE)?;
    let (clearance, clearance_source) = if clearance_in > 0.0 {
        (clearance_in, "parameter")
    } else if let Some(saved) = saved_clearance.filter(|c| *c > 0.0 && *c <= CLEARANCE_RANGE.1) {
        (saved, "saved")
    } else {
        (DEFAULT_CLEARANCE, "default")
    };
    let picks = parse_picks(params, "at most 64 anchors at once")?;
    Ok(Request {
        picks,
        size: size.to_string(),
        mode,
        tie_width,
        tie_height,
        bridge_length,
        wall,
        angle,
        clearance,
        clearance_source,
    })
}

/// Sketch in `(v, n)` plane (`x_dir = v`, `y_dir = n`, `v × n = +u`) for raised saddle bridge.
pub fn raised_sketch_call(
    pick: &Pick,
    n: [f64; 3],
    u: [f64; 3],
    v: [f64; 3],
    u_offset: f64,
) -> Value {
    let origin = [
        pick.point[0] + u[0] * u_offset,
        pick.point[1] + u[1] * u_offset,
        pick.point[2] + u[2] * u_offset,
    ];
    json!({
        "plane": {
            "origin": rounded(origin),
            "x_dir": rounded(v),
            "y_dir": rounded(n),
        },
        "name": "Zip-tie anchor",
    })
}

pub fn raised_outer_line_call(r: &Request, sketch: &Value) -> Value {
    let top_h = round(r.tunnel_height() + r.wall);
    let top_half = round(r.tunnel_width() / 2.0 + r.wall);
    let base_half = round(top_half + top_h * 0.6);
    json!({
        "points": [[-base_half, -0.2], [base_half, -0.2], [top_half, top_h], [-top_half, top_h]],
        "closed": true,
        "sketch": sketch,
    })
}

pub fn raised_inner_line_call(r: &Request, sketch: &Value) -> Value {
    let hw = round(r.tunnel_width() / 2.0);
    let th = r.tunnel_height();
    json!({
        "points": [[-hw, -0.1], [hw, -0.1], [hw, th], [-hw, th]],
        "closed": true,
        "sketch": sketch,
    })
}

pub fn raised_extrude_call(body: &str, distance: f64, op: &str, sketch: &Value) -> Value {
    json!({
        "sketch": sketch,
        "distance": round(distance),
        "direction": "positive",
        "operation": op,
        "targets": [body],
    })
}

pub fn recessed_sketch_call(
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
        "name": "Zip-tie channel",
    })
}

pub fn recessed_cuts(r: &Request) -> Vec<(f64, Vec<[f64; 2]>, f64)> {
    let hw = round(r.tunnel_width() / 2.0);
    let half_b = round(r.bridge_length / 2.0);
    let entry_len = round((r.tunnel_height() + 1.5).max(3.0));
    let total_d = round(r.wall + r.tunnel_height());
    vec![
        (
            0.0,
            vec![
                [round(-(half_b + entry_len)), -hw],
                [-half_b, -hw],
                [-half_b, hw],
                [round(-(half_b + entry_len)), hw],
            ],
            total_d,
        ),
        (
            0.0,
            vec![
                [half_b, -hw],
                [round(half_b + entry_len), -hw],
                [round(half_b + entry_len), hw],
                [half_b, hw],
            ],
            total_d,
        ),
        (
            r.wall,
            vec![
                [round(-(half_b + entry_len)), -hw],
                [round(half_b + entry_len), -hw],
                [round(half_b + entry_len), hw],
                [round(-(half_b + entry_len)), hw],
            ],
            r.tunnel_height(),
        ),
    ]
}

pub fn reply(r: &Request) -> Value {
    json!({
        "anchors": r.picks.len(),
        "size": r.size,
        "mode": r.mode.as_str(),
        "tunnel_width": r.tunnel_width(),
        "tunnel_height": r.tunnel_height(),
        "bridge_length": r.bridge_length,
        "wall": r.wall,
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
    fn raised_and_recessed_planning() {
        let r = request(&json!({"faces": [pick()]}), Some(0.2)).expect("raised");
        assert_eq!(r.mode, Mode::Raised);
        assert_eq!(r.tunnel_width(), 4.0);
        assert_eq!(r.tunnel_height(), 1.7);
        let sk = raised_sketch_call(
            &r.picks[0],
            [0.0, 0.0, 1.0],
            [1.0, 0.0, 0.0],
            [0.0, 1.0, 0.0],
            -4.0,
        );
        assert_eq!(sk["plane"]["origin"], json!([6.0, 10.0, 10.0]));
        assert_eq!(raised_outer_line_call(&r, &json!("sk1"))["closed"], true);
        assert_eq!(raised_inner_line_call(&r, &json!("sk2"))["closed"], true);
        assert_eq!(
            raised_extrude_call("Block", 8.0, "join", &json!("sk1"))["operation"],
            "join"
        );
        assert_eq!(reply(&r)["anchors"], 1);

        let rec = request(&json!({"faces": [pick()], "mode": "recessed"}), None).expect("recessed");
        let rsk = recessed_sketch_call(
            &rec.picks[0],
            [0.0, 0.0, 1.0],
            [1.0, 0.0, 0.0],
            [0.0, 1.0, 0.0],
            2.0,
        );
        assert_eq!(rsk["plane"]["origin"], json!([10.0, 10.0, 8.0]));
        assert_eq!(recessed_cuts(&rec).len(), 3);
    }

    #[test]
    fn hostile_params_never_panic() {
        for v in [
            json!(null),
            json!({"faces": []}),
            json!({"faces": [pick()], "size": "99"}),
            json!({"faces": [pick()], "mode": "other"}),
            json!({"faces": [pick()], "size": "custom"}),
            json!({"faces": [pick()], "size": "custom", "tie_width": 4.0}),
        ] {
            assert!(request(&v, None).is_err(), "{v}");
        }
    }
}
