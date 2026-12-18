//! Per-user default fit clearance stored in `user_storage` under key `clearance`.

use serde_json::{Value, json};

use crate::heat_set::{PlanError, field};
use crate::i18n::{decimal, tf};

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

pub fn dialog_patch(stored: &Value) -> Value {
    match active(stored) {
        Some(c) => json!({
            "fields": {
                "clearance": {
                    "default": c,
                    "hint": tf("Saved default: {0} mm", &[&decimal(c, 3)]),
                }
            }
        }),
        None => json!({}),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn save_and_reset_clearance() {
        let (stored, reply) = save(&json!({ "clearance": 0.25 })).expect("save");
        let stored = stored.expect("stored");
        assert_eq!(active(&stored), Some(0.25));
        assert_eq!(reply["clearance"], json!(0.25));
        let patch = dialog_patch(&stored);
        assert_eq!(patch["fields"]["clearance"]["default"], json!(0.25));
        let (cleared, reset_reply) = save(&json!({ "reset": true })).expect("reset");
        assert!(cleared.is_none());
        assert_eq!(reset_reply["reset"], json!(true));
    }
}
