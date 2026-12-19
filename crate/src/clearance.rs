//! Per-user default fit clearance stored in `user_storage` under key `clearance`.

use serde_json::{Value, json};

use crate::heat_set::{PlanError, field};
use crate::i18n::{decimal, t, tf};

const CLEARANCE_RANGE: (f64, f64) = (0.0, 2.0);

pub fn active(stored: &Value) -> Option<f64> {
    stored
        .get("clearance")
        .and_then(Value::as_f64)
        .filter(|c| c.is_finite() && *c >= CLEARANCE_RANGE.0 && *c <= CLEARANCE_RANGE.1)
}

pub fn save(params: &Value) -> Result<(Option<Value>, Value), PlanError> {
    if !params.is_object() {
        return Err(field("params", "must be an object"));
    }
    let reset = params
        .get("reset")
        .and_then(Value::as_bool)
        .unwrap_or(false);
    if reset {
        return Ok((None, json!({ "clearance": null, "reset": true })));
    }
    let c = match params.get("clearance") {
        None | Some(Value::Null) => {
            return Err(field("clearance", "must be a number"));
        }
        Some(v) => {
            let n = v.as_f64().ok_or_else(|| field("clearance", "must be a number"))?;
            if !n.is_finite() || n < CLEARANCE_RANGE.0 || n > CLEARANCE_RANGE.1 {
                return Err(field(
                    "clearance",
                    tf(
                        "must be between {0} and {1}",
                        &[&CLEARANCE_RANGE.0, &CLEARANCE_RANGE.1],
                    ),
                ));
            }
            n
        }
    };
    let next = json!({ "clearance": c });
    let reply = json!({
        "clearance": c,
        "summary": tf("Saved default clearance: {0} mm", &[&decimal(c, 3)]),
    });
    Ok((Some(next), reply))
}

/// The `clearance` entry's dialog patch: the saved value as default, or a hint on taking it from
/// FDM Toolkit's tolerance test. Keys are the entry's field names (SolidCraft ignores a reply
/// with any other key, such as a `fields` wrapper).
pub fn dialog_patch(stored: &Value) -> Value {
    match active(stored) {
        Some(c) => json!({
            "clearance": {
                "default": c,
                "hint": tf("Saved default: {0} mm", &[&decimal(c, 3)]),
            }
        }),
        None => json!({
            "clearance": { "hint": t(TOOLKIT_HINT) }
        }),
    }
}

/// FDM Toolkit's tolerance test saves the difference in diameter between hole and pin; this
/// plugin's clearance is per side, so it is half of that.
pub const TOOLKIT_HINT: &str =
    "From FDM Toolkit's tolerance test: enter half of its saved clearance, which is the difference in diameter.";

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn save_and_reset_clearance() {
        let (stored, reply) = save(&json!({ "clearance": 0.25 })).expect("save");
        let stored = stored.expect("stored");
        assert_eq!(active(&stored), Some(0.25));
        assert_eq!(reply["clearance"], json!(0.25));
        // A dialog hook's reply maps the entry's own field names to patches; a `fields` wrapper
        // is the importer file-hook format and makes SolidCraft ignore the whole reply.
        let patch = dialog_patch(&stored);
        assert_eq!(patch["clearance"]["default"], json!(0.25));
        assert!(patch.get("fields").is_none());
        // Nothing saved yet: the hint says how to take the value from FDM Toolkit's tolerance
        // test, which saves the difference in diameter, not the clearance per side.
        let hint = dialog_patch(&json!({}))["clearance"]["hint"].clone();
        assert!(
            hint.as_str().is_some_and(|h| h.contains("half")),
            "{hint}"
        );
        let (cleared, reset_reply) = save(&json!({ "reset": true })).expect("reset");
        assert!(cleared.is_none());
        assert_eq!(reset_reply["reset"], json!(true));
    }
}
