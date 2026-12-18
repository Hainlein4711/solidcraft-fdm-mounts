//! Cylindrical standoff boss call builders used by `mount_pattern`.

use serde_json::{Value, json};

use crate::label::rounded;

const OVERLAP: f64 = 0.2;

#[derive(Debug, Clone, PartialEq)]
pub struct Pick {
    pub body: String,
    pub index: u64,
    pub point: [f64; 3],
}

#[derive(Debug, Clone, PartialEq)]
pub struct Request {
    pub picks: Vec<Pick>,
    pub size: String,
    pub hole_diameter: f64,
    pub hole_depth: f64,
    pub chamfer: f64,
    pub wall_thickness: f64,
    pub boss_diameter: f64,
    pub boss_height: f64,
    pub base_chamfer: f64,
}

fn round(x: f64) -> f64 {
    let r = (x * 1e6).round() / 1e6;
    if r == 0.0 { 0.0 } else { r }
}

pub fn cylinder_call(r: &Request, pick: &Pick, n: [f64; 3]) -> Value {
    let base = [
        pick.point[0] - n[0] * OVERLAP,
        pick.point[1] - n[1] * OVERLAP,
        pick.point[2] - n[2] * OVERLAP,
    ];
    json!({
        "base": rounded(base),
        "axis": rounded(n),
        "diameter": r.boss_diameter,
        "height": round(r.boss_height + OVERLAP),
        "operation": "join",
        "targets": [&pick.body],
    })
}

pub fn cone_call(r: &Request, pick: &Pick, n: [f64; 3]) -> Option<Value> {
    if r.base_chamfer <= 0.0 {
        return None;
    }
    let base = [
        pick.point[0] - n[0] * OVERLAP,
        pick.point[1] - n[1] * OVERLAP,
        pick.point[2] - n[2] * OVERLAP,
    ];
    Some(json!({
        "base": rounded(base),
        "axis": rounded(n),
        "diameter": round(r.boss_diameter + 2.0 * (r.base_chamfer + OVERLAP)),
        "top_diameter": r.boss_diameter,
        "height": round(r.base_chamfer + OVERLAP),
        "operation": "join",
        "targets": [&pick.body],
    }))
}

pub fn hole_call(r: &Request, pick: &Pick, _n: [f64; 3]) -> Value {
    let top = [
        pick.point[0] + _n[0] * r.boss_height,
        pick.point[1] + _n[1] * r.boss_height,
        pick.point[2] + _n[2] * r.boss_height,
    ];
    let mut call = json!({
        "position": rounded(top),
        "diameter": r.hole_diameter,
        "depth": r.hole_depth,
        "targets": [&pick.body],
    });
    if r.chamfer > 0.0 {
        call["type"] = json!("countersink");
        call["cs_diameter"] = json!(round(r.hole_diameter + 2.0 * r.chamfer));
        call["cs_angle"] = json!(90.0);
    }
    call
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_boss_calls() {
        let pick = Pick {
            body: "Block".into(),
            index: 0,
            point: [0.0, 0.0, 10.0],
        };
        let req = Request {
            picks: vec![pick.clone()],
            size: "M3".into(),
            hole_diameter: 4.0,
            hole_depth: 7.0,
            chamfer: 0.4,
            wall_thickness: 2.0,
            boss_diameter: 8.0,
            boss_height: 8.0,
            base_chamfer: 1.0,
        };
        let cyl = cylinder_call(&req, &pick, [0.0, 0.0, 1.0]);
        assert_eq!(cyl["diameter"], json!(8.0));
        let cone = cone_call(&req, &pick, [0.0, 0.0, 1.0]).expect("cone");
        assert_eq!(cone["top_diameter"], json!(8.0));
        let hole = hole_call(&req, &pick, [0.0, 0.0, 1.0]);
        assert_eq!(hole["diameter"], json!(4.0));
    }
}
