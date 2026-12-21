//! Sliding dovetail joints (socket cuts and matching clearance-compensated pins) on flat faces.
//! Pure planning without host calls, so it can be tested natively.

use serde_json::{Value, json};

use crate::heat_set::{PlanError, field};
use crate::i18n::tf;
use crate::label::rounded;
use crate::nut::{Pick, parse_picks, round};

const DEFAULT_CLEARANCE: f64 = 0.2;

const NECK_RANGE: (f64, f64) = (3.0, 100.0);
const DEPTH_RANGE: (f64, f64) = (1.5, 50.0);
const TAPER_RANGE: (f64, f64) = (5.0, 35.0);
const LENGTH_RANGE: (f64, f64) = (2.0, 200.0);
const ANGLE_RANGE: (f64, f64) = (0.0, 360.0);
const CLEARANCE_RANGE: (f64, f64) = (0.0, 2.0);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    Socket,
    Pin,
}

impl Mode {
    pub fn as_str(self) -> &'static str {
        match self {
            Mode::Socket => "socket",
            Mode::Pin => "pin",
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Request {
    pub picks: Vec<Pick>,
    pub mode: Mode,
    pub neck_width: f64,
    pub depth: f64,
    pub taper_angle: f64,
    pub length: f64,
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
    let mode = match params.get("mode") {
        None | Some(Value::Null) => Mode::Socket,
        Some(v) => match v.as_str() {
            Some("socket") => Mode::Socket,
            Some("pin") => Mode::Pin,
            _ => return Err(field("mode", "must be `socket` or `pin`")),
        },
    };
    let neck_width = number(params, "neck_width", 10.0, NECK_RANGE)?;
    let depth = number(params, "depth", 5.0, DEPTH_RANGE)?;
    let taper_angle = number(params, "taper_angle", 15.0, TAPER_RANGE)?;
    let length = number(params, "length", 20.0, LENGTH_RANGE)?;
    let angle = number(params, "angle", 0.0, ANGLE_RANGE)?;
    let clearance_in = number(params, "clearance", 0.0, CLEARANCE_RANGE)?;
    let (clearance, clearance_source) = if clearance_in > 0.0 {
        (clearance_in, "parameter")
    } else if let Some(saved) = saved_clearance.filter(|c| *c > 0.0 && *c <= CLEARANCE_RANGE.1) {
        (saved, "saved")
    } else {
        (DEFAULT_CLEARANCE, "default")
    };
    if mode == Mode::Pin {
        let dx = clearance / taper_angle.to_radians().cos();
        if neck_width / 2.0 - dx <= 0.5 {
            return Err(field(
                "neck_width",
                "too narrow for the requested clearance",
            ));
        }
        if depth - clearance <= 0.5 {
            return Err(field("depth", "too shallow for the requested clearance"));
        }
    }
    let picks = parse_picks(params, "at most 64 dovetails at once")?;
    Ok(Request {
        picks,
        mode,
        neck_width,
        depth,
        taper_angle,
        length,
        angle,
        clearance,
        clearance_source,
    })
}

pub fn sketch_call(r: &Request, pick: &Pick, u: [f64; 3], v: [f64; 3], n: [f64; 3]) -> Value {
    let half_l = r.length / 2.0;
    let origin = [
        pick.point[0] - u[0] * half_l,
        pick.point[1] - u[1] * half_l,
        pick.point[2] - u[2] * half_l,
    ];
    json!({
        "plane": {
            "origin": rounded(origin),
            "x_dir": rounded(v),
            "y_dir": rounded(n),
        },
        "name": "Dovetail joint",
    })
}

pub fn line_call(r: &Request, sketch: &Value) -> Value {
    let rad = r.taper_angle.to_radians();
    let tan_a = rad.tan();
    let pts = match r.mode {
        Mode::Socket => {
            let top_half = round((r.neck_width / 2.0 - 0.1 * tan_a).max(0.5));
            let bot_half = round(r.neck_width / 2.0 + r.depth * tan_a);
            vec![
                [-bot_half, round(-r.depth)],
                [bot_half, round(-r.depth)],
                [top_half, 0.1],
                [-top_half, 0.1],
            ]
        }
        Mode::Pin => {
            let dx = r.clearance / rad.cos();
            let pin_h = round((r.depth - r.clearance).max(0.5));
            let bot_half = round((r.neck_width / 2.0 - dx - 0.2 * tan_a).max(0.5));
            let top_half = round(r.neck_width / 2.0 + pin_h * tan_a - dx);
            vec![
                [-bot_half, -0.2],
                [bot_half, -0.2],
                [top_half, pin_h],
                [-top_half, pin_h],
            ]
        }
    };
    json!({
        "points": pts,
        "closed": true,
        "sketch": sketch,
    })
}

pub fn extrude_call(r: &Request, body: &str, sketch: &Value) -> Value {
    let op = match r.mode {
        Mode::Socket => "cut",
        Mode::Pin => "join",
    };
    json!({
        "sketch": sketch,
        "distance": round(r.length),
        "direction": "positive",
        "operation": op,
        "targets": [body],
    })
}

pub fn reply(r: &Request) -> Value {
    json!({
        "dovetails": r.picks.len(),
        "mode": r.mode.as_str(),
        "neck_width": r.neck_width,
        "depth": r.depth,
        "taper_angle": r.taper_angle,
        "length": r.length,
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
    fn socket_and_pin_planning() {
        let sock = request(&json!({"faces": [pick()]}), Some(0.15)).expect("socket");
        assert_eq!(sock.mode, Mode::Socket);
        let sk = sketch_call(
            &sock,
            &sock.picks[0],
            [1.0, 0.0, 0.0],
            [0.0, 1.0, 0.0],
            [0.0, 0.0, 1.0],
        );
        assert_eq!(sk["plane"]["origin"], json!([0.0, 10.0, 10.0]));
        assert_eq!(line_call(&sock, &json!("sk1"))["closed"], true);
        assert_eq!(
            extrude_call(&sock, "Block", &json!("sk1"))["operation"],
            "cut"
        );
        assert_eq!(reply(&sock)["dovetails"], 1);

        let pin = request(&json!({"faces": [pick()], "mode": "pin"}), None).expect("pin");
        assert_eq!(
            extrude_call(&pin, "Block", &json!("sk1"))["operation"],
            "join"
        );
    }

    #[test]
    fn hostile_params_never_panic() {
        for v in [
            json!(null),
            json!({"faces": []}),
            json!({"faces": [pick()], "mode": "bad"}),
            json!({"faces": [pick()], "mode": "pin", "neck_width": 3.0, "clearance": 1.5}),
            json!({"faces": [pick()], "mode": "pin", "depth": 1.5, "clearance": 1.5}),
        ] {
            assert!(request(&v, None).is_err(), "{v}");
        }
    }
}
