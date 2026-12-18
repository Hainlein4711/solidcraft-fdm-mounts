//! Minimal face-frame and rounding helpers for flat-face planning.

use serde_json::Value;

use crate::bottom::vec3;

const LEVEL: f64 = 0.999;

fn dot(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn cross(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

fn unit(a: [f64; 3]) -> Option<[f64; 3]> {
    let len = dot(a, a).sqrt();
    if len < 1e-12 || !len.is_finite() {
        None
    } else {
        Some([a[0] / len, a[1] / len, a[2] / len])
    }
}

pub fn face_normal(faces: &Value, index: u64) -> Option<[f64; 3]> {
    let f = faces
        .get("faces")?
        .as_array()?
        .iter()
        .find(|f| f.get("index").and_then(Value::as_u64) == Some(index))?;
    unit(vec3(f.get("plane_normal"))?)
}

/// The sketch's x and y directions on a face with outward normal `n`: x × y = n.
pub fn frame(n: [f64; 3]) -> Option<([f64; 3], [f64; 3])> {
    let x = if n[2].abs() > LEVEL {
        let k = n[0];
        unit([1.0 - k * n[0], -k * n[1], -k * n[2]])?
    } else {
        unit(cross([0.0, 0.0, 1.0], n))?
    };
    let y = cross(n, x);
    Some((x, y))
}

pub fn rounded(a: [f64; 3]) -> [f64; 3] {
    a.map(|v| {
        let r = (v * 1e9).round() / 1e9;
        if r == 0.0 { 0.0 } else { r }
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn frame_on_top_and_side_faces() {
        let faces = json!({
            "faces": [
                { "index": 0, "plane_normal": [0.0, 0.0, 1.0] },
                { "index": 1, "plane_normal": [1.0, 0.0, 0.0] }
            ]
        });
        let n0 = face_normal(&faces, 0).expect("n0");
        assert_eq!(frame(n0), Some(([1.0, 0.0, 0.0], [0.0, 1.0, 0.0])));
        let n1 = face_normal(&faces, 1).expect("n1");
        assert!(frame(n1).is_some());
        assert_eq!(rounded([-0.0, 1.0, 2.0]), [0.0, 1.0, 2.0]);
    }
}
