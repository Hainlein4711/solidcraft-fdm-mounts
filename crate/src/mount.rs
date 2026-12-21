//! Standard mounting hole & boss patterns for PCBs, fans, motors and VESA mounts.
//! Pure planning without host calls, so it can be tested natively.

use serde_json::{Value, json};

use crate::bottom::vec3;
use crate::heat_set::{self, PlanError, field, screw_clearance_diameter};
use crate::i18n::tf;
use crate::label::rounded;
use crate::nut::round;

const ANGLE_RANGE: (f64, f64) = (0.0, 360.0);
const DEPTH_RANGE: (f64, f64) = (1.0, 200.0);
const BOSS_H_RANGE: (f64, f64) = (2.0, 100.0);
const WALL_RANGE: (f64, f64) = (0.8, 15.0);
const FLARE_RANGE: (f64, f64) = (0.0, 10.0);
const INSERT_L_RANGE: (f64, f64) = (1.0, 60.0);
const SPACING_RANGE: (f64, f64) = (4.0, 400.0);
const COUNT_RANGE: (f64, f64) = (1.0, 8.0);
const MAX_HOLES: usize = 64;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Style {
    InsertBoss,
    HeatSetHole,
    ClearanceHole,
}

impl Style {
    pub fn as_str(self) -> &'static str {
        match self {
            Style::InsertBoss => "insert-boss",
            Style::HeatSetHole => "heat-set-hole",
            Style::ClearanceHole => "clearance-hole",
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Request {
    pub body: String,
    pub index: u64,
    pub point: [f64; 3],
    pub preset: String,
    pub style: Style,
    pub size: String,
    pub offsets: Vec<[f64; 2]>,
    pub center_diameter: Option<f64>,
    pub angle: f64,
    pub hole_depth: f64,
    pub boss_height: f64,
    pub wall_thickness: f64,
    pub base_chamfer: f64,
    pub insert_length: f64,
    pub center_cutout: bool,
    pub center_depth: f64,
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

fn rect_4(sx: f64, sy: f64) -> Vec<[f64; 2]> {
    let (hx, hy) = (round(sx / 2.0), round(sy / 2.0));
    vec![[-hx, -hy], [hx, -hy], [hx, hy], [-hx, hy]]
}

struct PresetSpec {
    offsets: Vec<[f64; 2]>,
    default_size: &'static str,
    center_diameter: Option<f64>,
}

fn spec(
    offsets: Vec<[f64; 2]>,
    default_size: &'static str,
    center_diameter: Option<f64>,
) -> PresetSpec {
    PresetSpec {
        offsets,
        default_size,
        center_diameter,
    }
}

fn preset_spec(preset: &str) -> Option<PresetSpec> {
    Some(match preset {
        "rpi-full" => spec(rect_4(58.0, 49.0), "M2.5", None),
        "rpi-zero" => spec(rect_4(58.0, 23.0), "M2.5", None),
        "rpi-pico" => spec(rect_4(47.0, 11.4), "M2", None),
        "esp32-devkit" => spec(rect_4(46.0, 23.0), "M2.5", None),
        "arduino-uno" => {
            // Standard Arduino Uno mounting holes centered around their bounding midpoint.
            let raw = [[14.0, 2.5], [66.1, 7.6], [66.1, 35.6], [15.2, 50.8]];
            let cx = (14.0 + 66.1) / 2.0;
            let cy = (2.5 + 50.8) / 2.0;
            let pts = raw
                .iter()
                .map(|[x, y]| [round(x - cx), round(y - cy)])
                .collect();
            spec(pts, "M3", None)
        }
        "arduino-mega" => {
            // Arduino Mega 2560 main 4 corner mounting holes centered around their bounding midpoint.
            let raw = [[14.0, 2.5], [96.5, 2.5], [90.2, 50.8], [15.2, 50.8]];
            let cx = (14.0 + 96.5) / 2.0;
            let cy = (2.5 + 50.8) / 2.0;
            let pts = raw
                .iter()
                .map(|[x, y]| [round(x - cx), round(y - cy)])
                .collect();
            spec(pts, "M3", None)
        }
        "fan-40" => spec(rect_4(32.0, 32.0), "M3", Some(37.0)),
        "fan-60" => spec(rect_4(50.0, 50.0), "M4", Some(57.0)),
        "fan-80" => spec(rect_4(71.5, 71.5), "M4", Some(77.0)),
        "fan-92" => spec(rect_4(82.5, 82.5), "M4", Some(88.0)),
        "fan-120" => spec(rect_4(105.0, 105.0), "M4", Some(116.0)),
        "nema-17" => spec(rect_4(31.0, 31.0), "M3", Some(22.5)),
        "nema-23" => spec(rect_4(47.14, 47.14), "M5", Some(38.5)),
        "vesa-75" => spec(rect_4(75.0, 75.0), "M4", None),
        "vesa-100" => spec(rect_4(100.0, 100.0), "M4", None),
        _ => return None,
    })
}

pub fn request(params: &Value) -> Result<Request, PlanError> {
    if !params.is_object() {
        return Err(field("params", "must be an object"));
    }
    let pick = params
        .get("face")
        .and_then(|f| match f {
            Value::Array(a) if a.len() == 1 => a.first(),
            Value::Object(_) => Some(f),
            _ => None,
        })
        .ok_or_else(|| field("face", "pick one point on a flat face"))?;
    if pick.get("type").and_then(Value::as_str) != Some("face") {
        return Err(field("face", "pick faces only"));
    }
    let body = pick
        .get("body")
        .and_then(Value::as_str)
        .filter(|b| !b.is_empty())
        .ok_or_else(|| field("face", "pick one point on a flat face"))?;
    let index = pick
        .get("index")
        .and_then(Value::as_u64)
        .ok_or_else(|| field("face", "pick one point on a flat face"))?;
    let point =
        vec3(pick.get("point")).ok_or_else(|| field("face", "pick one point on a flat face"))?;

    let preset = match params.get("preset") {
        None | Some(Value::Null) => "rpi-full",
        Some(v) => v.as_str().ok_or_else(|| field("preset", "must be text"))?,
    };
    let PresetSpec {
        offsets,
        default_size,
        center_diameter,
    } = if preset == "custom-grid" {
        let sx = number(params, "spacing_x", 40.0, SPACING_RANGE)?;
        let sy = number(params, "spacing_y", 40.0, SPACING_RANGE)?;
        let cx = number(params, "count_x", 2.0, COUNT_RANGE)?;
        let cy = number(params, "count_y", 2.0, COUNT_RANGE)?;
        if cx.fract() != 0.0 {
            return Err(field("count_x", "must be a whole number"));
        }
        if cy.fract() != 0.0 {
            return Err(field("count_y", "must be a whole number"));
        }
        let (nx, ny) = (cx as usize, cy as usize);
        if nx * ny > MAX_HOLES {
            return Err(field("count_x", "at most 64 holes in a grid"));
        }
        let mut pts = Vec::with_capacity(nx * ny);
        for ix in 0..nx {
            let x = if nx == 1 {
                0.0
            } else {
                round((ix as f64 - (nx - 1) as f64 / 2.0) * sx)
            };
            for iy in 0..ny {
                let y = if ny == 1 {
                    0.0
                } else {
                    round((iy as f64 - (ny - 1) as f64 / 2.0) * sy)
                };
                pts.push([x, y]);
            }
        }
        spec(pts, "M3", None)
    } else {
        preset_spec(preset)
            .ok_or_else(|| field("preset", tf("unknown preset `{0}`", &[&preset])))?
    };

    let style = match params.get("style") {
        None | Some(Value::Null) => Style::InsertBoss,
        Some(v) => match v.as_str() {
            Some("insert-boss") => Style::InsertBoss,
            Some("heat-set-hole") => Style::HeatSetHole,
            Some("clearance-hole") => Style::ClearanceHole,
            _ => {
                return Err(field(
                    "style",
                    "must be `insert-boss`, `heat-set-hole` or `clearance-hole`",
                ));
            }
        },
    };

    let size = match params.get("size") {
        None | Some(Value::Null) => default_size.to_string(),
        Some(v) => {
            let s = v.as_str().ok_or_else(|| field("size", "must be text"))?;
            if s.is_empty() {
                default_size.to_string()
            } else if heat_set::SIZES.iter().any(|(k, _)| *k == s) {
                s.to_string()
            } else {
                return Err(field("size", tf("unknown size `{0}`", &[&s])));
            }
        }
    };

    let angle = number(params, "angle", 0.0, ANGLE_RANGE)?;
    let hole_depth = number(params, "hole_depth", 10.0, DEPTH_RANGE)?;
    let boss_height = number(params, "boss_height", 6.0, BOSS_H_RANGE)?;
    let wall_thickness = number(params, "wall_thickness", 1.8, WALL_RANGE)?;
    let base_chamfer = number(params, "base_chamfer", 0.8, FLARE_RANGE)?;
    if base_chamfer >= boss_height {
        return Err(field("base_chamfer", "must be smaller than boss height"));
    }
    let insert_length = number(params, "insert_length", 4.0, INSERT_L_RANGE)?;
    let center_cutout = match params.get("center_cutout") {
        None | Some(Value::Null) => false,
        Some(v) => v
            .as_bool()
            .ok_or_else(|| field("center_cutout", "must be true or false"))?,
    };
    let center_depth = number(params, "center_depth", 10.0, DEPTH_RANGE)?;

    Ok(Request {
        body: body.to_string(),
        index,
        point,
        preset: preset.to_string(),
        style,
        size,
        offsets,
        center_diameter,
        angle,
        hole_depth,
        boss_height,
        wall_thickness,
        base_chamfer,
        insert_length,
        center_cutout,
        center_depth,
    })
}

pub fn world_point(origin: [f64; 3], u: [f64; 3], v: [f64; 3], offset: [f64; 2]) -> [f64; 3] {
    rounded([
        origin[0] + u[0] * offset[0] + v[0] * offset[1],
        origin[1] + u[1] * offset[0] + v[1] * offset[1],
        origin[2] + u[2] * offset[0] + v[2] * offset[1],
    ])
}

pub fn hole_diameter(r: &Request, stored: &Value) -> f64 {
    match r.style {
        Style::ClearanceHole => screw_clearance_diameter(&r.size, 3.0),
        Style::HeatSetHole | Style::InsertBoss => {
            heat_set::defaults(&r.size, stored).diameter.unwrap_or(4.0)
        }
    }
}

pub fn center_cutout_call(r: &Request, n: [f64; 3]) -> Option<Value> {
    if !r.center_cutout {
        return None;
    }
    let cd = r.center_diameter?;
    let base = [
        r.point[0] + n[0] * 0.1,
        r.point[1] + n[1] * 0.1,
        r.point[2] + n[2] * 0.1,
    ];
    Some(json!({
        "base": rounded(base),
        "axis": rounded([-n[0], -n[1], -n[2]]),
        "diameter": cd,
        "height": round(r.center_depth + 0.1),
        "operation": "cut",
        "targets": [&r.body],
    }))
}

pub fn reply(r: &Request, hole_d: f64) -> Value {
    let mut out = json!({
        "preset": r.preset,
        "style": r.style.as_str(),
        "size": r.size,
        "holes": r.offsets.len(),
        "hole_diameter": hole_d,
    });
    if let Some(cd) = r.center_diameter.filter(|_| r.center_cutout) {
        out["center_cutout_diameter"] = json!(cd);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pick() -> Value {
        json!({"type": "face", "body": "Block", "index": 0, "point": [50.0, 50.0, 10.0]})
    }

    #[test]
    fn rpi_and_fan_patterns() {
        let r = request(&json!({"face": [pick()], "preset": "rpi-zero"}), &None).expect("rpi");
        assert_eq!(r.offsets.len(), 4);
        assert_eq!(r.size, "M2.5");
        assert_eq!(hole_diameter(&r, &json!({})), 3.5);
        assert_eq!(
            world_point(r.point, [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], r.offsets[0]),
            [21.0, 38.5, 10.0]
        );
        assert!(center_cutout_call(&r, [0.0, 0.0, 1.0]).is_none());

        let fan = request(
            &json!({"face": [pick()], "preset": "fan-40", "style": "clearance-hole", "center_cutout": true}),
            &None,
        )
        .expect("fan");
        assert_eq!(hole_diameter(&fan, &json!({})), 3.2);
        let cut = center_cutout_call(&fan, [0.0, 0.0, 1.0]).expect("center cut");
        assert_eq!(cut["diameter"], 37.0);
        assert_eq!(reply(&fan, 3.2)["center_cutout_diameter"], 37.0);
    }

    #[test]
    fn custom_grid_and_hostile() {
        let g = request(
            &json!({"face": [pick()], "preset": "custom-grid", "count_x": 3, "count_y": 2}),
            &None,
        )
        .expect("grid");
        assert_eq!(g.offsets.len(), 6);

        for v in [
            json!(null),
            json!({"face": []}),
            json!({"face": [pick()], "preset": "unknown"}),
            json!({"face": [pick()], "style": "bad"}),
            json!({"face": [pick()], "size": "M99"}),
            json!({"face": [pick()], "boss_height": 2.0, "base_chamfer": 3.0}),
            json!({"face": [pick()], "preset": "custom-grid", "count_x": 2.5}),
        ] {
            assert!(request(&v, &None).is_err(), "{v}");
        }
    }

    fn request(params: &Value, _unused: &Option<f64>) -> Result<Request, PlanError> {
        super::request(params)
    }
}
