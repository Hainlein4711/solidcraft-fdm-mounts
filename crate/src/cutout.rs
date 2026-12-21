//! Panel cutouts for standard connectors, switches, cable glands and displays.
//! Pure planning without host calls, so it can be tested natively.

use serde_json::{Value, json};

use crate::dflat::DHole;
use crate::heat_set::{PlanError, field, screw_clearance_diameter};
use crate::i18n::{decimal, t, tf};
use crate::label::rounded;
use crate::nut::{Pick, parse_picks, pick_name, round};

const DEFAULT_PRESET: &str = "kcd1";
const DEFAULT_CLEARANCE: f64 = 0.25;

const DIM_RANGE: (f64, f64) = (0.0, 300.0);
const DEPTH_RANGE: (f64, f64) = (0.5, 200.0);
const ANGLE_RANGE: (f64, f64) = (0.0, 360.0);
const CLEARANCE_RANGE: (f64, f64) = (0.0, 2.0);

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Shape {
    Round {
        diameter: f64,
    },
    Rect {
        width: f64,
        height: f64,
    },
    Stadium {
        width: f64,
        height: f64,
    },
    Beveled {
        width: f64,
        height: f64,
        bevel: f64,
    },
    /// A D-sub shell opening: the wide end towards `+v`, both sides leaning in by
    /// `side_angle` degrees from the vertical.
    Trapezoid {
        top_width: f64,
        height: f64,
        side_angle: f64,
    },
    /// A round hole with one flat on the `+u` side; `flat` is the distance from the flat to
    /// the far side of the circle, as datasheets give it.
    DFlat {
        diameter: f64,
        flat: f64,
    },
}

#[derive(Debug, Clone, PartialEq)]
pub struct MountSpec {
    /// Finished hole diameter (screw clearance or tab hole), without the fit clearance.
    pub diameter: f64,
    pub offsets: Vec<[f64; 2]>,
}

fn screw_holes(size: &str, offsets: Vec<[f64; 2]>) -> MountSpec {
    MountSpec {
        diameter: screw_clearance_diameter(size, 2.2),
        offsets,
    }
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
        "usb-c" => (
            Shape::Stadium {
                width: 9.0,
                height: 3.2,
            },
            None,
        ),
        "usb-a" => (
            Shape::Rect {
                width: 14.5,
                height: 7.0,
            },
            None,
        ),
        "micro-usb" => (
            Shape::Rect {
                width: 8.0,
                height: 3.0,
            },
            None,
        ),
        "hdmi" => (
            Shape::Rect {
                width: 15.0,
                height: 5.5,
            },
            None,
        ),
        "rj45" => (
            Shape::Rect {
                width: 16.0,
                height: 13.5,
            },
            None,
        ),
        "keystone" => (
            Shape::Rect {
                width: 14.7,
                height: 19.3,
            },
            None,
        ),
        "xt60" => (
            Shape::Beveled {
                width: 15.8,
                height: 8.1,
                bevel: 2.0,
            },
            None,
        ),
        "xt30" => (
            Shape::Beveled {
                width: 10.5,
                height: 5.4,
                bevel: 1.5,
            },
            None,
        ),
        "iec-c14" => (
            Shape::Beveled {
                width: 27.5,
                height: 20.0,
                bevel: 2.5,
            },
            Some(screw_holes("M3", vec![[-20.0, 0.0], [20.0, 0.0]])),
        ),
        "dc-5521" => (Shape::Round { diameter: 11.0 }, None),
        "toggle-6mm" => (Shape::Round { diameter: 6.3 }, None),
        "banana-4mm" => (Shape::Round { diameter: 8.0 }, None),
        "kcd1" => (
            Shape::Rect {
                width: 19.2,
                height: 13.0,
            },
            None,
        ),
        "pg7" => (Shape::Round { diameter: 12.5 }, None),
        "pg9" => (Shape::Round { diameter: 15.2 }, None),
        "m12" => (Shape::Round { diameter: 12.0 }, None),
        "gx16" => (Shape::Round { diameter: 16.0 }, None),
        "oled-096" => (
            Shape::Rect {
                width: 26.0,
                height: 14.0,
            },
            Some(screw_holes("M2", rect_4(11.5, 11.5))),
        ),
        "lcd-1602" => (
            Shape::Rect {
                width: 72.0,
                height: 25.0,
            },
            Some(screw_holes("M2.5", rect_4(37.5, 15.5))),
        ),
        // D-sub shells, rear-mount opening (connector fitted from behind the panel) after the
        // CECC 75301-802 table: wide end × height, 10° sides, two holes on the centre line.
        "de9" => d_sub(20.5, 25.0),
        "da15" => d_sub(28.8, 33.3),
        "db25" => d_sub(42.5, 47.0),
        // XLR D-series housing: Ø 23.6 mm opening, two M3 holes on one diagonal of the
        // 19 × 24 mm pattern (seen from the face that is picked).
        "xlr-d" => (
            Shape::Round { diameter: 23.6 },
            Some(screw_holes("M3", vec![[-9.5, 12.0], [9.5, -12.0]])),
        ),
        "jack-3.5" => (Shape::Round { diameter: 6.2 }, None),
        "jack-6.35" => (Shape::Round { diameter: 9.7 }, None),
        "bnc" => (
            Shape::DFlat {
                diameter: 9.7,
                flat: 8.9,
            },
            None,
        ),
        "sma" => (
            Shape::DFlat {
                diameter: 6.5,
                flat: 6.0,
            },
            None,
        ),
        "led-3mm" => (Shape::Round { diameter: 4.5 }, None),
        "led-5mm" => (Shape::Round { diameter: 6.5 }, None),
        "tact-12mm" => (Shape::Round { diameter: 12.2 }, None),
        // Potentiometers: bushing hole plus the hole for the anti-rotation tab above it.
        "pot-7mm" => (
            Shape::Round { diameter: 7.2 },
            Some(MountSpec {
                diameter: 2.5,
                offsets: vec![[0.0, 7.8]],
            }),
        ),
        "pot-9.5mm" => (
            Shape::Round { diameter: 9.7 },
            Some(MountSpec {
                diameter: 2.0,
                offsets: vec![[0.0, 7.9]],
            }),
        ),
        _ => return None,
    })
}

const D_SUB_HEIGHT: f64 = 11.4;
const D_SUB_SIDE_ANGLE: f64 = 10.0;

fn d_sub(top_width: f64, hole_spacing: f64) -> (Shape, Option<MountSpec>) {
    let h = hole_spacing / 2.0;
    (
        Shape::Trapezoid {
            top_width,
            height: D_SUB_HEIGHT,
            side_angle: D_SUB_SIDE_ANGLE,
        },
        Some(screw_holes("M3", vec![[-h, 0.0], [h, 0.0]])),
    )
}

/// The English name of a preset; `t` gives it in the plugin language.
fn preset_name(preset: &str) -> Option<&'static str> {
    Some(match preset {
        "kcd1" => "KCD1 rocker switch",
        "iec-c14" => "IEC C14 power inlet",
        "usb-c" => "USB-C port",
        "usb-a" => "USB-A port",
        "micro-usb" => "Micro-USB port",
        "hdmi" => "HDMI port",
        "rj45" => "RJ45 Ethernet jack",
        "keystone" => "Keystone jack",
        "xt60" => "XT60 connector",
        "xt30" => "XT30 connector",
        "dc-5521" => "DC barrel jack 5.5 × 2.1",
        "toggle-6mm" => "6 mm toggle switch",
        "banana-4mm" => "4 mm banana jack",
        "pg7" => "PG7 cable gland",
        "pg9" => "PG9 cable gland",
        "m12" => "M12 panel part or gland",
        "gx16" => "GX16 aviation connector",
        "oled-096" => "0.96\" OLED window",
        "lcd-1602" => "16×2 LCD window",
        "de9" => "D-sub DE-9, mounted from behind",
        "da15" => "D-sub DA-15, mounted from behind",
        "db25" => "D-sub DB-25, mounted from behind",
        "xlr-d" => "XLR panel connector, D-series housing",
        "jack-3.5" => "3.5 mm panel jack (M6 thread)",
        "jack-6.35" => "6.35 mm panel jack (3/8\" thread)",
        "bnc" => "BNC bulkhead connector",
        "sma" => "SMA bulkhead connector",
        "led-3mm" => "3 mm LED clip holder",
        "led-5mm" => "5 mm LED clip holder",
        "tact-12mm" => "12 mm push button",
        "pot-7mm" => "Potentiometer with M7 bushing",
        "pot-9.5mm" => "Potentiometer with 3/8\" bushing",
        "custom-rect" => "Custom rectangle",
        "custom-round" => "Custom circle",
        _ => return None,
    })
}

/// The preset's size before fit clearance, in the plugin language.
fn size_text(shape: Shape) -> String {
    let mm = |n: f64| decimal(n, 2);
    match shape {
        Shape::Round { diameter } => tf("Ø {0} mm", &[&mm(diameter)]),
        Shape::Rect { width, height }
        | Shape::Stadium { width, height }
        | Shape::Beveled { width, height, .. } => tf("{0} × {1} mm", &[&mm(width), &mm(height)]),
        Shape::Trapezoid {
            top_width,
            height,
            side_angle,
        } => tf(
            "D-shape {0} × {1} mm, sides at {2}°",
            &[&mm(top_width), &mm(height), &mm(side_angle)],
        ),
        Shape::DFlat { diameter, flat } => tf(
            "Ø {0} mm with a flat {1} mm from the far side",
            &[&mm(diameter), &mm(flat)],
        ),
    }
}

/// One line describing a preset, for the dialog hint and the reply.
pub fn describe(preset: &str) -> Option<String> {
    let name = t(preset_name(preset)?);
    match preset {
        "custom-rect" => return Some(tf("{0}: enter width and height.", &[&name])),
        "custom-round" => return Some(tf("{0}: enter the diameter.", &[&name])),
        _ => {}
    }
    let (shape, mount) = preset_info(preset)?;
    let mut text = tf("{0}: {1}", &[&name, &size_text(shape)]);
    if let Some(m) = mount {
        text.push_str(&tf(
            "; {0} × Ø {1} mm extra holes as an option",
            &[&m.offsets.len(), &decimal(m.diameter, 2)],
        ));
    }
    text.push_str(&t(", before fit clearance."));
    Some(text)
}

/// The dialog hook's reply: a hint under the preset field naming the chosen part and its size.
pub fn dialog_patch(values: &Value) -> Value {
    let preset = values
        .get("preset")
        .and_then(Value::as_str)
        .unwrap_or(DEFAULT_PRESET);
    match describe(preset) {
        Some(hint) => json!({ "preset": { "hint": hint } }),
        None => json!({}),
    }
}

/// The straight-edged outline to sketch and cut, in the face frame, fit clearance included.
/// Round and D-flat holes are not sketched and give `None`.
pub fn outline(r: &Request) -> Option<Vec<[f64; 2]>> {
    let c = r.clearance;
    match r.shape {
        Shape::Round { .. } | Shape::DFlat { .. } => None,
        Shape::Rect { width, height } => {
            let hw = (width + 2.0 * c) / 2.0;
            let hh = (height + 2.0 * c) / 2.0;
            Some(vec![[-hw, -hh], [hw, -hh], [hw, hh], [-hw, hh]])
        }
        Shape::Stadium { width, height } => {
            // The straight middle part; the two round ends come from `stadium_end_cuts`.
            let eff_w = width + 2.0 * c;
            let eff_h = height + 2.0 * c;
            let span = (eff_w / 2.0 - eff_h / 2.0).max(0.1);
            let hh = eff_h / 2.0;
            Some(vec![[-span, -hh], [span, -hh], [span, hh], [-span, hh]])
        }
        Shape::Beveled {
            width,
            height,
            bevel,
        } => {
            let hw = (width + 2.0 * c) / 2.0;
            let hh = (height + 2.0 * c) / 2.0;
            let b = bevel.min(hw * 0.5).min(hh * 0.5);
            Some(vec![
                [-hw, -hh],
                [hw - b, -hh],
                [hw, -hh + b],
                [hw, hh - b],
                [hw - b, hh],
                [-hw, hh],
            ])
        }
        Shape::Trapezoid {
            top_width,
            height,
            side_angle,
        } => Some(trapezoid_points(top_width, height, side_angle, c)),
    }
}

/// A D-sub opening grown by `clearance` on every side: the top and bottom move out by the
/// clearance, each slanted side moves out square to itself by the clearance.
pub fn trapezoid_points(
    top_width: f64,
    height: f64,
    side_angle: f64,
    clearance: f64,
) -> Vec<[f64; 2]> {
    let a = side_angle.to_radians();
    let lean = a.tan();
    let shift = clearance / a.cos();
    let y = height / 2.0 + clearance;
    let top = top_width / 2.0 + clearance * lean + shift;
    let bottom = top_width / 2.0 - (height + clearance) * lean + shift;
    [[-bottom, -y], [bottom, -y], [top, y], [-top, y]]
        .into_iter()
        .map(|[x, y]| [round(x), round(y)])
        .collect()
}

/// The D-hole with fit clearance, for D-flat presets.
pub fn d_hole(r: &Request) -> Option<DHole> {
    match r.shape {
        Shape::DFlat { diameter, flat } => Some(DHole::with_clearance(diameter, flat, r.clearance)),
        _ => None,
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
    let (shape, mount) = if preset == "custom-round" {
        let d = number(params, "diameter", 0.0, DIM_RANGE)?;
        if d <= 0.0 {
            return Err(field(
                "diameter",
                "a custom round cutout needs a diameter above 0",
            ));
        }
        (Shape::Round { diameter: d }, None)
    } else if preset == "custom-rect" {
        let w = number(params, "width", 0.0, DIM_RANGE)?;
        let h = number(params, "height", 0.0, DIM_RANGE)?;
        if w <= 0.0 {
            return Err(field(
                "width",
                "a custom rectangular cutout needs a width above 0",
            ));
        }
        if h <= 0.0 {
            return Err(field(
                "height",
                "a custom rectangular cutout needs a height above 0",
            ));
        }
        (
            Shape::Rect {
                width: w,
                height: h,
            },
            None,
        )
    } else {
        preset_info(preset)
            .ok_or_else(|| field("preset", tf("unknown preset `{0}`", &[&preset])))?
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

/// The sketch for one opening. Its name carries the preset and the picked point, because
/// SolidCraft refuses a second feature with a name the design already holds.
pub fn sketch_call(preset: &str, pick: &Pick, u: [f64; 3], v: [f64; 3]) -> Value {
    json!({
        "plane": {
            "origin": rounded(pick.point),
            "x_dir": rounded(u),
            "y_dir": rounded(v),
        },
        "name": pick_name(&format!("Panel cutout {preset}"), pick),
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
    let d = m.diameter;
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
        Shape::Trapezoid { .. } => {
            // The wide end and the height of the sketched opening.
            let pts = outline(r).unwrap_or_default();
            let top = pts.get(2).map_or(0.0, |p| p[0] * 2.0);
            let y = pts.get(2).map_or(0.0, |p| p[1] * 2.0);
            out["effective_width"] = json!(round(top));
            out["effective_height"] = json!(round(y));
        }
        Shape::DFlat { .. } => {
            if let Some(h) = d_hole(r) {
                out["effective_diameter"] = json!(round(h.diameter));
                out["effective_flat"] = json!(round(h.flat));
            }
        }
    }
    if r.mounting_holes
        && let Some(m) = &r.mount
    {
        out["mounting_holes"] = json!(true);
        out["extra_holes"] = json!(m.offsets.len() * r.picks.len());
    }
    if let Some(name) = preset_name(&r.preset) {
        out["notes"] = json!([tf("Cut-outs for {0}: {1}.", &[&t(name), &r.picks.len()])]);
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
        assert_eq!(
            sketch_call("kcd1", &kcd.picks[0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0])["name"],
            "Panel cutout kcd1 at 10, 10, 10"
        );
        assert_eq!(
            poly_line_call(vec![[0.0, 0.0]], &json!("sk1"))["closed"],
            true
        );
        assert_eq!(
            extrude_call("Block", 5.0, &json!("sk1"))["direction"],
            "negative"
        );

        let usbc = request(&json!({"faces": [pick()], "preset": "usb-c"}), None).expect("usb-c");
        assert_eq!(
            stadium_end_cuts(
                &usbc,
                &usbc.picks[0],
                [0.0, 0.0, 1.0],
                [1.0, 0.0, 0.0],
                9.0,
                3.2
            )
            .len(),
            2
        );

        let oled = request(
            &json!({"faces": [pick()], "preset": "oled-096", "mounting_holes": true}),
            None,
        )
        .expect("oled");
        assert_eq!(
            mounting_hole_calls(&oled, &oled.picks[0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]).len(),
            4
        );
        assert_eq!(reply(&oled)["mounting_holes"], true);
    }

    fn plan(preset: &str, holes: bool) -> Request {
        request(&json!({"faces": [pick()], "preset": preset, "mounting_holes": holes, "clearance": 0.25}), None)
            .unwrap_or_else(|e| panic!("{preset}: {e:?}"))
    }

    fn close(a: f64, b: f64) -> bool {
        (a - b).abs() < 1e-6
    }

    /// Every new preset's numbers, straight from the table its comment names.
    #[test]
    fn new_preset_numbers() {
        let round = |p: &str| match preset_info(p) {
            Some((Shape::Round { diameter }, _)) => diameter,
            other => panic!("{p}: {other:?}"),
        };
        assert_eq!(round("xlr-d"), 23.6);
        assert_eq!(round("jack-3.5"), 6.2);
        assert_eq!(round("jack-6.35"), 9.7);
        assert_eq!(round("led-3mm"), 4.5);
        assert_eq!(round("led-5mm"), 6.5);
        assert_eq!(round("tact-12mm"), 12.2);
        assert_eq!(round("pot-7mm"), 7.2);
        assert_eq!(round("pot-9.5mm"), 9.7);
        for p in ["jack-3.5", "jack-6.35", "led-3mm", "led-5mm", "tact-12mm"] {
            assert!(
                preset_info(p).is_some_and(|(_, m)| m.is_none()),
                "{p} has no extra holes"
            );
        }

        for (p, top, spacing) in [
            ("de9", 20.5, 25.0),
            ("da15", 28.8, 33.3),
            ("db25", 42.5, 47.0),
        ] {
            let Some((
                Shape::Trapezoid {
                    top_width,
                    height,
                    side_angle,
                },
                Some(m),
            )) = preset_info(p)
            else {
                panic!("{p}");
            };
            assert_eq!((top_width, height, side_angle), (top, 11.4, 10.0), "{p}");
            assert_eq!(m.diameter, 3.2, "{p}");
            assert_eq!(
                m.offsets,
                vec![[-spacing / 2.0, 0.0], [spacing / 2.0, 0.0]],
                "{p}"
            );
        }

        let Some((_, Some(xlr))) = preset_info("xlr-d") else {
            panic!("xlr-d")
        };
        assert_eq!(xlr.diameter, 3.2);
        assert_eq!(xlr.offsets, vec![[-9.5, 12.0], [9.5, -12.0]]);

        assert_eq!(
            preset_info("bnc").map(|s| s.0),
            Some(Shape::DFlat {
                diameter: 9.7,
                flat: 8.9
            })
        );
        assert_eq!(
            preset_info("sma").map(|s| s.0),
            Some(Shape::DFlat {
                diameter: 6.5,
                flat: 6.0
            })
        );

        let Some((_, Some(p7))) = preset_info("pot-7mm") else {
            panic!("pot-7mm")
        };
        assert_eq!((p7.diameter, p7.offsets.clone()), (2.5, vec![[0.0, 7.8]]));
        let Some((_, Some(p9))) = preset_info("pot-9.5mm") else {
            panic!("pot-9.5mm")
        };
        assert_eq!((p9.diameter, p9.offsets.clone()), (2.0, vec![[0.0, 7.9]]));
    }

    #[test]
    fn existing_screw_holes_keep_their_sizes() {
        assert_eq!(
            preset_info("iec-c14").and_then(|s| s.1).map(|m| m.diameter),
            Some(3.2)
        );
        assert_eq!(
            preset_info("oled-096")
                .and_then(|s| s.1)
                .map(|m| m.diameter),
            Some(2.2)
        );
        assert_eq!(
            preset_info("lcd-1602")
                .and_then(|s| s.1)
                .map(|m| m.diameter),
            Some(2.7)
        );
    }

    #[test]
    fn d_sub_outline_grows_square_to_each_side() {
        // Without clearance: the wide end is the table width, the narrow end is shorter by
        // twice height × tan 10°.
        let pts = trapezoid_points(20.5, 11.4, 10.0, 0.0);
        let lean = 10f64.to_radians().tan();
        assert!(close(pts[2][0], 10.25) && close(pts[2][1], 5.7), "{pts:?}");
        assert!(close(pts[0][0], -(10.25 - 11.4 * lean)), "{pts:?}");
        // With clearance every edge moves out by exactly that distance.
        let c = 0.25;
        let grown = trapezoid_points(20.5, 11.4, 10.0, c);
        assert!(close(grown[2][1], 5.7 + c));
        let (nx, ny) = (10f64.to_radians().cos(), -10f64.to_radians().sin());
        // The right side leans out towards the top, so its outward normal points right and down.
        // Distance between the old and the new right side, measured along that normal.
        let d = (grown[1][0] - pts[1][0]) * nx + (grown[1][1] - pts[1][1]) * ny;
        assert!(close(d, c), "{d}");
        let d_top = (grown[2][0] - pts[2][0]) * nx + (grown[2][1] - pts[2][1]) * ny;
        assert!(close(d_top, c), "{d_top}");

        let r = plan("de9", true);
        assert_eq!(outline(&r), Some(grown));
        let rep = reply(&r);
        assert_eq!(rep["effective_height"], 11.9);
        assert!(close(
            rep["effective_width"].as_f64().unwrap_or(0.0),
            20.5 + 2.0 * (c * lean + c / 10f64.to_radians().cos())
        ));
        assert_eq!(rep["extra_holes"], 2);
        let holes = mounting_hole_calls(&r, &r.picks[0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]);
        assert_eq!(holes.len(), 2);
        assert_eq!(holes[0]["position"], json!([-2.5, 10.0, 10.0]));
        assert_eq!(holes[1]["position"], json!([22.5, 10.0, 10.0]));
        assert_eq!(holes[0]["diameter"], 3.2);
    }

    #[test]
    fn xlr_and_pot_extra_holes_land_where_the_tables_say() {
        let xlr = plan("xlr-d", true);
        let h = mounting_hole_calls(&xlr, &xlr.picks[0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]);
        assert_eq!(h[0]["position"], json!([0.5, 22.0, 10.0]));
        assert_eq!(h[1]["position"], json!([19.5, -2.0, 10.0]));
        assert_eq!(reply(&xlr)["effective_diameter"], 24.1);

        let pot = plan("pot-7mm", true);
        let tab = mounting_hole_calls(&pot, &pot.picks[0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]);
        assert_eq!(tab.len(), 1);
        assert_eq!(tab[0]["position"], json!([10.0, 17.8, 10.0]));
        assert_eq!(tab[0]["diameter"], 2.5);
        assert_eq!(reply(&pot)["extra_holes"], 1);
        // The tab hole is an option: off by default.
        let plain = request(&json!({"faces": [pick()], "preset": "pot-7mm"}), None).expect("pot");
        assert!(
            mounting_hole_calls(&plain, &plain.picks[0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0])
                .is_empty()
        );
        assert!(reply(&plain).get("extra_holes").is_none());
    }

    #[test]
    fn d_flat_presets_plan_a_d_hole() {
        let sma = plan("sma", false);
        assert_eq!(outline(&sma), None);
        let h = d_hole(&sma).expect("sma");
        assert!(close(h.diameter, 7.0) && close(h.flat, 6.5), "{h:?}");
        let rep = reply(&sma);
        assert_eq!(rep["effective_diameter"], 7.0);
        assert_eq!(rep["effective_flat"], 6.5);
        let bnc = plan("bnc", false);
        assert!(d_hole(&bnc).is_some_and(|h| close(h.flat_offset(), 8.9 + 0.5 - 5.1)));
        assert_eq!(d_hole(&plan("kcd1", false)), None);
    }

    #[test]
    fn outlines_of_older_shapes_are_unchanged() {
        let kcd = plan("kcd1", false);
        assert_eq!(
            outline(&kcd),
            Some(vec![
                [-9.85, -6.75],
                [9.85, -6.75],
                [9.85, 6.75],
                [-9.85, 6.75]
            ])
        );
        let xt60 = plan("xt60", false);
        let pts = outline(&xt60).expect("xt60");
        assert_eq!(pts.len(), 6);
        assert!(
            close(pts[1][0], 8.15 - 2.0) && close(pts[2][1], -4.3 + 2.0),
            "{pts:?}"
        );
        let usbc = plan("usb-c", false);
        let pts = outline(&usbc).expect("usb-c");
        assert!(
            close(pts[1][0], 4.75 - 1.85) && close(pts[2][1], 1.85),
            "{pts:?}"
        );
        assert_eq!(outline(&plan("pg7", false)), None);
    }

    #[test]
    fn every_preset_has_a_name_and_a_hint_in_both_languages() {
        use crate::i18n::{Lang, set};
        let presets = [
            "kcd1",
            "iec-c14",
            "usb-c",
            "usb-a",
            "micro-usb",
            "hdmi",
            "rj45",
            "keystone",
            "xt60",
            "xt30",
            "dc-5521",
            "toggle-6mm",
            "banana-4mm",
            "pg7",
            "pg9",
            "m12",
            "gx16",
            "oled-096",
            "lcd-1602",
            "de9",
            "da15",
            "db25",
            "xlr-d",
            "jack-3.5",
            "jack-6.35",
            "bnc",
            "sma",
            "led-3mm",
            "led-5mm",
            "tact-12mm",
            "pot-7mm",
            "pot-9.5mm",
            "custom-rect",
            "custom-round",
        ];
        for p in presets {
            let name = preset_name(p).unwrap_or_else(|| panic!("{p} has no name"));
            set(Lang::De);
            let german = t(name);
            let hint = describe(p).unwrap_or_default();
            set(Lang::En);
            assert_ne!(german, name, "{p} has no German name");
            assert!(hint.starts_with(&german), "{p}: {hint}");
            assert!(describe(p).is_some_and(|h| h.starts_with(name)), "{p}");
        }
        set(Lang::En);
        assert_eq!(
            describe("de9").as_deref(),
            Some(
                "D-sub DE-9, mounted from behind: D-shape 20.5 × 11.4 mm, sides at 10°; 2 × Ø 3.2 mm extra holes as an option, before fit clearance."
            )
        );
        assert_eq!(
            describe("sma").as_deref(),
            Some(
                "SMA bulkhead connector: Ø 6.5 mm with a flat 6 mm from the far side, before fit clearance."
            )
        );
        set(Lang::De);
        let de = describe("pot-9.5mm").unwrap_or_default();
        set(Lang::En);
        assert_eq!(
            de,
            "Potentiometer mit 3/8\"-Gewindebuchse: Ø 9,7 mm; 1 × Ø 2 mm Zusatzbohrungen als Option, vor dem Passungsspiel."
        );
    }

    #[test]
    fn dialog_hint_follows_the_preset() {
        assert!(
            dialog_patch(&json!({"preset": "bnc"}))["preset"]["hint"]
                .as_str()
                .is_some_and(|h| h.starts_with("BNC bulkhead connector"))
        );
        assert!(
            dialog_patch(&json!({}))["preset"]["hint"]
                .as_str()
                .is_some_and(|h| h.starts_with("KCD1"))
        );
        assert_eq!(dialog_patch(&json!({"preset": "nope"})), json!({}));
        assert_eq!(
            dialog_patch(&json!({"preset": 5})),
            dialog_patch(&json!({}))
        );
        assert_eq!(dialog_patch(&json!(null)), dialog_patch(&json!({})));
    }

    #[test]
    fn reply_names_the_part_in_the_plugin_language() {
        use crate::i18n::{Lang, set};
        let r = plan("led-5mm", false);
        assert_eq!(
            reply(&r)["notes"][0],
            "Cut-outs for 5 mm LED clip holder: 1."
        );
        set(Lang::De);
        let de = reply(&r)["notes"][0].clone();
        set(Lang::En);
        assert_eq!(de, "Ausschnitte für 5-mm-LED-Halter (Clip): 1.");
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
            json!({"faces": [pick()], "preset": "DE9"}),
            json!({"faces": [pick()], "preset": "pot-7mm", "mounting_holes": "yes"}),
            json!({"faces": [pick()], "preset": "sma", "clearance": 2.5}),
            json!({"faces": [pick()], "preset": "bnc", "depth": 0.1}),
            json!({"faces": [pick()], "preset": ["de9"]}),
        ] {
            assert!(request(&v, None).is_err(), "{v}");
        }
    }
}
