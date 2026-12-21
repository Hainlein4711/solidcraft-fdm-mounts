//! Magnet pockets & embedded magnet chambers for neodymium magnets.
//! Pure planning without host calls, so it can be tested natively.

use serde_json::{Value, json};

use crate::heat_set::{PlanError, field};
use crate::i18n::tf;
use crate::label::rounded;
use crate::nut::{Pick, parse_picks, round};

const DEFAULT_PRESET: &str = "6x3";
const DEFAULT_CLEARANCE: f64 = 0.15;
const VENT_DIAMETER: f64 = 2.0;

const DIM_RANGE: (f64, f64) = (0.0, 100.0);
const THICKNESS_RANGE: (f64, f64) = (0.0, 50.0);
const EXTRA_RANGE: (f64, f64) = (0.0, 20.0);
const CLEARANCE_RANGE: (f64, f64) = (0.0, 2.0);
const CHAMFER_RANGE: (f64, f64) = (0.0, 3.0);
const COVER_RANGE: (f64, f64) = (0.2, 5.0);
const ANGLE_RANGE: (f64, f64) = (0.0, 360.0);
const VENT_RANGE: (f64, f64) = (1.0, 200.0);

/// (preset, diameter_mm, thickness_mm)
pub const ROUND_PRESETS: &[(&str, f64, f64)] = &[
    ("6x2", 6.0, 2.0),
    ("6x3", 6.0, 3.0),
    ("8x2", 8.0, 2.0),
    ("8x3", 8.0, 3.0),
    ("10x2", 10.0, 2.0),
    ("10x3", 10.0, 3.0),
    ("12x3", 12.0, 3.0),
    ("15x3", 15.0, 3.0),
];

/// (preset, width_mm, length_mm, thickness_mm)
pub const RECT_PRESETS: &[(&str, f64, f64, f64)] =
    &[("10x5x2", 5.0, 10.0, 2.0), ("20x5x2", 5.0, 20.0, 2.0)];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    Open,
    Embedded,
}

impl Mode {
    pub fn as_str(self) -> &'static str {
        match self {
            Mode::Open => "open",
            Mode::Embedded => "embedded",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Shape {
    Round { diameter: f64 },
    Rect { width: f64, length: f64 },
}

#[derive(Debug, Clone, PartialEq)]
pub struct Request {
    pub picks: Vec<Pick>,
    pub preset: String,
    pub mode: Mode,
    pub shape: Shape,
    pub thickness: f64,
    pub extra_depth: f64,
    pub clearance: f64,
    pub clearance_source: &'static str,
    pub chamfer: f64,
    pub cover_thickness: f64,
    pub angle: f64,
    pub vent_hole: bool,
    pub vent_depth: f64,
}

impl Request {
    pub fn pocket_depth(&self) -> f64 {
        round(self.thickness + self.extra_depth)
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
    let preset = match params.get("preset") {
        None | Some(Value::Null) => DEFAULT_PRESET,
        Some(v) => v.as_str().ok_or_else(|| field("preset", "must be text"))?,
    };
    let round_preset = ROUND_PRESETS.iter().find(|(p, _, _)| *p == preset);
    let rect_preset = RECT_PRESETS.iter().find(|(p, _, _, _)| *p == preset);
    let is_custom_round = preset == "custom-round";
    let is_custom_rect = preset == "custom-rect";
    if round_preset.is_none() && rect_preset.is_none() && !is_custom_round && !is_custom_rect {
        return Err(field("preset", tf("unknown preset `{0}`", &[&preset])));
    }

    let mode = match params.get("mode") {
        None | Some(Value::Null) => Mode::Open,
        Some(v) => match v.as_str() {
            Some("open") => Mode::Open,
            Some("embedded") => Mode::Embedded,
            _ => return Err(field("mode", "must be `open` or `embedded`")),
        },
    };

    let t_in = number(params, "thickness", 0.0, THICKNESS_RANGE)?;
    let thickness = if t_in > 0.0 {
        t_in
    } else if let Some((_, _, t)) = round_preset {
        *t
    } else if let Some((_, _, _, t)) = rect_preset {
        *t
    } else {
        return Err(field(
            "thickness",
            "a custom magnet needs a thickness above 0",
        ));
    };

    let shape = if is_custom_rect || rect_preset.is_some() {
        let w_in = number(params, "width", 0.0, DIM_RANGE)?;
        let l_in = number(params, "length", 0.0, DIM_RANGE)?;
        let width = if w_in > 0.0 {
            w_in
        } else if let Some((_, w, _, _)) = rect_preset {
            *w
        } else {
            return Err(field(
                "width",
                "a custom rectangular magnet needs a width above 0",
            ));
        };
        let length = if l_in > 0.0 {
            l_in
        } else if let Some((_, _, l, _)) = rect_preset {
            *l
        } else {
            return Err(field(
                "length",
                "a custom rectangular magnet needs a length above 0",
            ));
        };
        Shape::Rect { width, length }
    } else {
        let d_in = number(params, "diameter", 0.0, DIM_RANGE)?;
        let diameter = if d_in > 0.0 {
            d_in
        } else if let Some((_, d, _)) = round_preset {
            *d
        } else {
            return Err(field(
                "diameter",
                "a custom round magnet needs a diameter above 0",
            ));
        };
        Shape::Round { diameter }
    };

    let extra_depth = number(params, "extra_depth", 0.2, EXTRA_RANGE)?;
    let clearance_in = number(params, "clearance", 0.0, CLEARANCE_RANGE)?;
    let (clearance, clearance_source) = if clearance_in > 0.0 {
        (clearance_in, "parameter")
    } else if let Some(saved) = saved_clearance.filter(|c| *c > 0.0 && *c <= CLEARANCE_RANGE.1) {
        (saved, "saved")
    } else {
        (DEFAULT_CLEARANCE, "default")
    };
    let chamfer = number(params, "chamfer", 0.3, CHAMFER_RANGE)?;
    let cover_thickness = number(params, "cover_thickness", 0.6, COVER_RANGE)?;
    let angle = number(params, "angle", 0.0, ANGLE_RANGE)?;
    let vent_hole = match params.get("vent_hole") {
        None | Some(Value::Null) => false,
        Some(v) => v
            .as_bool()
            .ok_or_else(|| field("vent_hole", "must be true or false"))?,
    };
    let vent_depth = number(params, "vent_depth", 10.0, VENT_RANGE)?;

    let picks = parse_picks(params, "at most 64 pockets at once")?;
    Ok(Request {
        picks,
        preset: preset.to_string(),
        mode,
        shape,
        thickness,
        extra_depth,
        clearance,
        clearance_source,
        chamfer,
        cover_thickness,
        angle,
        vent_hole,
        vent_depth,
    })
}

pub fn round_open_hole_call(r: &Request, pick: &Pick, diameter: f64) -> Value {
    let eff_d = round(diameter + 2.0 * r.clearance);
    let mut call = json!({
        "position": rounded(pick.point),
        "diameter": eff_d,
        "depth": r.pocket_depth(),
        "targets": [&pick.body],
    });
    if r.chamfer > 0.0 {
        call["type"] = json!("countersink");
        call["cs_diameter"] = json!(round(eff_d + 2.0 * r.chamfer));
        call["cs_angle"] = json!(90.0);
    }
    call
}

pub fn round_embedded_cut_call(r: &Request, pick: &Pick, n: [f64; 3], diameter: f64) -> Value {
    let base = [
        pick.point[0] - n[0] * r.cover_thickness,
        pick.point[1] - n[1] * r.cover_thickness,
        pick.point[2] - n[2] * r.cover_thickness,
    ];
    let axis = [-n[0], -n[1], -n[2]];
    json!({
        "base": rounded(base),
        "axis": rounded(axis),
        "diameter": round(diameter + 2.0 * r.clearance),
        "height": r.pocket_depth(),
        "operation": "cut",
        "targets": [&pick.body],
    })
}

pub fn rect_sketch_call(r: &Request, pick: &Pick, n: [f64; 3], u: [f64; 3], v: [f64; 3]) -> Value {
    let offset = match r.mode {
        Mode::Open => 0.0,
        Mode::Embedded => r.cover_thickness,
    };
    let origin = [
        pick.point[0] - n[0] * offset,
        pick.point[1] - n[1] * offset,
        pick.point[2] - n[2] * offset,
    ];
    json!({
        "plane": {
            "origin": rounded(origin),
            "x_dir": rounded(u),
            "y_dir": rounded(v),
        },
        "name": "Magnet pocket",
    })
}

pub fn rect_line_call(r: &Request, width: f64, length: f64, sketch: &Value) -> Value {
    let hw = round(width / 2.0 + r.clearance);
    let hl = round(length / 2.0 + r.clearance);
    json!({
        "points": [[-hl, -hw], [hl, -hw], [hl, hw], [-hl, hw]],
        "closed": true,
        "sketch": sketch,
    })
}

pub fn rect_extrude_call(r: &Request, body: &str, sketch: &Value) -> Value {
    json!({
        "sketch": sketch,
        "distance": r.pocket_depth(),
        "direction": "negative",
        "operation": "cut",
        "targets": [body],
    })
}

pub fn vent_hole_call(r: &Request, pick: &Pick) -> Option<Value> {
    if !r.vent_hole || r.mode != Mode::Open {
        return None;
    }
    let depth = round(r.vent_depth.max(r.pocket_depth() + 1.0));
    Some(json!({
        "position": rounded(pick.point),
        "diameter": VENT_DIAMETER,
        "depth": depth,
        "targets": [&pick.body],
    }))
}

pub fn reply(r: &Request) -> Value {
    let mut out = json!({
        "pockets": r.picks.len(),
        "preset": r.preset,
        "mode": r.mode.as_str(),
        "pocket_depth": r.pocket_depth(),
        "clearance": r.clearance,
        "clearance_source": r.clearance_source,
    });
    match r.shape {
        Shape::Round { diameter } => {
            out["effective_diameter"] = json!(round(diameter + 2.0 * r.clearance));
        }
        Shape::Rect { width, length } => {
            out["effective_width"] = json!(round(width + 2.0 * r.clearance));
            out["effective_length"] = json!(round(length + 2.0 * r.clearance));
        }
    }
    if r.mode == Mode::Embedded {
        out["cover_thickness"] = json!(r.cover_thickness);
    } else if r.vent_hole {
        out["vent_hole"] = json!(true);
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
    fn round_open_and_embedded_planning() {
        let r = request(
            &json!({"faces": [pick()], "preset": "8x3", "vent_hole": true}),
            Some(0.1),
        )
        .expect("open round");
        assert_eq!(r.mode, Mode::Open);
        assert_eq!(r.pocket_depth(), 3.2);
        let hole = round_open_hole_call(&r, &r.picks[0], 8.0);
        assert_eq!(hole["diameter"], 8.2);
        assert_eq!(hole["type"], "countersink");
        let vent = vent_hole_call(&r, &r.picks[0]).expect("vent");
        assert_eq!(vent["diameter"], 2.0);
        assert_eq!(reply(&r)["effective_diameter"], 8.2);

        let emb = request(
            &json!({"faces": [pick()], "preset": "6x3", "mode": "embedded", "cover_thickness": 0.6}),
            None,
        )
        .expect("embedded round");
        let cut = round_embedded_cut_call(&emb, &emb.picks[0], [0.0, 0.0, 1.0], 6.0);
        assert_eq!(cut["base"], json!([10.0, 10.0, 9.4]));
        assert_eq!(cut["height"], 3.2);
        assert!(vent_hole_call(&emb, &emb.picks[0]).is_none());
        assert_eq!(reply(&emb)["cover_thickness"], 0.6);
    }

    #[test]
    fn rect_magnet_planning() {
        let r = request(&json!({"faces": [pick()], "preset": "10x5x2"}), None).expect("rect");
        let sk = rect_sketch_call(
            &r,
            &r.picks[0],
            [0.0, 0.0, 1.0],
            [1.0, 0.0, 0.0],
            [0.0, 1.0, 0.0],
        );
        assert_eq!(sk["name"], "Magnet pocket");
        let ln = rect_line_call(&r, 5.0, 10.0, &json!("sk1"));
        assert_eq!(ln["closed"], true);
        let ext = rect_extrude_call(&r, "Block", &json!("sk1"));
        assert_eq!(ext["direction"], "negative");
        assert_eq!(reply(&r)["effective_width"], 5.3);
    }

    #[test]
    fn hostile_params_never_panic() {
        for v in [
            json!(null),
            json!({"faces": []}),
            json!({"faces": [pick()], "preset": "unknown"}),
            json!({"faces": [pick()], "mode": "bad"}),
            json!({"faces": [pick()], "preset": "custom-round"}),
            json!({"faces": [pick()], "preset": "custom-round", "thickness": 2.0}),
            json!({"faces": [pick()], "preset": "custom-rect", "thickness": 2.0}),
        ] {
            assert!(request(&v, None).is_err(), "{v}");
        }
    }
}
