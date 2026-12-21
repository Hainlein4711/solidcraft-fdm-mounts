//! D-shaped holes (a circle with one straight flat), shared by D-shaft bores and bulkhead
//! connector cut-outs. Built from exact host geometry: a tool cylinder, a rectangle cut off one
//! side of it, then the tool is cut from the part.
//!
//! The flat is given as datasheets dimension it: the distance from the flat to the far side of
//! the circle. In the sketch frame the flat lies on the `+u` side.

use serde_json::{Value, json};

use crate::label::rounded;
use crate::nut::{Pick, round};

/// A D-hole after the fit clearance is added on every side.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DHole {
    pub diameter: f64,
    pub flat: f64,
}

impl DHole {
    /// Grows a nominal D-hole by `clearance` per side: the circle grows by twice the clearance,
    /// and so does the flat-to-far-side distance (the flat moves out by one clearance and the
    /// far side by another).
    pub fn with_clearance(diameter: f64, flat: f64, clearance: f64) -> DHole {
        DHole {
            diameter: diameter + 2.0 * clearance,
            flat: flat + 2.0 * clearance,
        }
    }

    /// Where the flat sits in the sketch, measured from the circle's centre along `+u`.
    pub fn flat_offset(&self) -> f64 {
        self.flat - self.diameter / 2.0
    }
}

fn along(point: [f64; 3], dir: [f64; 3], distance: f64) -> [f64; 3] {
    [
        point[0] + dir[0] * distance,
        point[1] + dir[1] * distance,
        point[2] + dir[2] * distance,
    ]
}

/// The tool cylinder: starts 0.2 mm above the face and runs `depth` into the part.
pub fn tool_cylinder_call(
    pick: &Pick,
    n: [f64; 3],
    hole: DHole,
    depth: f64,
    tool_name: &str,
) -> Value {
    json!({
        "base": rounded(along(pick.point, n, 0.2)),
        "axis": rounded([-n[0], -n[1], -n[2]]),
        "diameter": round(hole.diameter),
        "height": round(depth + 0.2),
        "operation": "new",
        "body_name": tool_name,
    })
}

/// The sketch for the flat, 0.3 mm above the face so its cut starts outside the tool.
pub fn flat_sketch_call(pick: &Pick, n: [f64; 3], u: [f64; 3], v: [f64; 3], name: &str) -> Value {
    json!({
        "plane": {
            "origin": rounded(along(pick.point, n, 0.3)),
            "x_dir": rounded(u),
            "y_dir": rounded(v),
        },
        "name": name,
    })
}

/// The rectangle beyond the flat, 1 mm wider than the circle on every side.
pub fn flat_line_call(hole: DHole, sketch: &Value) -> Value {
    let flat_x = round(hole.flat_offset());
    let extent = round(hole.diameter / 2.0 + 1.0);
    json!({
        "points": [[flat_x, -extent], [extent, -extent], [extent, extent], [flat_x, extent]],
        "closed": true,
        "sketch": sketch,
    })
}

/// Cuts the rectangle from the tool cylinder only.
pub fn flat_extrude_call(tool_body: &str, depth: f64, sketch: &Value) -> Value {
    json!({
        "sketch": sketch,
        "distance": round(depth + 0.4),
        "direction": "negative",
        "operation": "cut",
        "targets": [tool_body],
    })
}

/// Cuts the finished D-shaped tool from the part and removes the tool.
pub fn combine_cut_call(target_body: &str, tool_body: &str) -> Value {
    json!({
        "target": target_body,
        "tools": [tool_body],
        "operation": "cut",
        "keep_tools": false,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pick() -> Pick {
        Pick {
            body: "Plate".to_string(),
            index: 0,
            point: [0.0, 0.0, 5.0],
        }
    }

    #[test]
    fn clearance_grows_circle_and_flat_alike() {
        let h = DHole::with_clearance(6.5, 6.0, 0.25);
        assert!((h.diameter - 7.0).abs() < 1e-9);
        assert!((h.flat - 6.5).abs() < 1e-9);
        // The flat stays 0.25 mm closer to the centre than the circle's edge was moved out.
        assert!((h.flat_offset() - 3.0).abs() < 1e-9);
    }

    #[test]
    fn calls_carry_the_hole() {
        let h = DHole::with_clearance(9.7, 8.9, 0.0);
        let cyl = tool_cylinder_call(&pick(), [0.0, 0.0, 1.0], h, 5.0, "Tool");
        assert_eq!(cyl["diameter"], 9.7);
        assert_eq!(cyl["height"], 5.2);
        assert_eq!(cyl["base"], json!([0.0, 0.0, 5.2]));
        assert_eq!(cyl["axis"], json!([0.0, 0.0, -1.0]));
        let line = flat_line_call(h, &json!("sk"));
        assert_eq!(line["points"][0], json!([4.05, -5.85]));
        let sk = flat_sketch_call(
            &pick(),
            [0.0, 0.0, 1.0],
            [1.0, 0.0, 0.0],
            [0.0, 1.0, 0.0],
            "D",
        );
        assert_eq!(sk["plane"]["origin"], json!([0.0, 0.0, 5.3]));
        assert_eq!(
            flat_extrude_call("Tool", 5.0, &json!("sk"))["distance"],
            5.4
        );
        assert_eq!(combine_cut_call("Plate", "Tool")["keep_tools"], false);
    }
}
