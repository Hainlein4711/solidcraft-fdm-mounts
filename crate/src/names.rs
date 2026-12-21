//! Free names for the sketches a tool creates.
//!
//! SolidCraft refuses a feature whose name another feature already has ("another feature is
//! called …"), and a refused command ends the whole run. A tool that names its sketches
//! "Magnet pocket" or "Keyhole front 1" therefore failed on its second pick or its second run.
//! `FeatureNames` starts from the names in the design's timeline and hands out the wanted name,
//! or the first free "name (2)", "name (3)", …

use std::collections::HashSet;

use serde_json::Value;

/// How many numbered variants are tried before the counter itself is used as a last resort.
const MAX_SUFFIX: u32 = 10_000;

#[derive(Debug, Default)]
pub struct FeatureNames {
    taken: HashSet<String>,
}

impl FeatureNames {
    /// The names of the design's timeline features and sketches, from a `document.inspect` reply.
    /// A reply without those lists gives an empty set; the host still refuses a clash then.
    pub fn from_document(doc: &Value) -> Self {
        let mut taken = HashSet::new();
        for list in ["timeline", "sketches"] {
            if let Some(items) = doc.get(list).and_then(Value::as_array) {
                for item in items {
                    if let Some(name) = item.get("name").and_then(Value::as_str) {
                        taken.insert(name.to_string());
                    }
                }
            }
        }
        FeatureNames { taken }
    }

    /// `wanted` if no feature has it yet, else the first free `wanted (n)`; the name is then taken.
    pub fn claim(&mut self, wanted: &str) -> String {
        let base = if wanted.trim().is_empty() {
            "Sketch"
        } else {
            wanted
        };
        let mut name = base.to_string();
        let mut n = 2;
        while self.taken.contains(&name) && n <= MAX_SUFFIX {
            name = format!("{base} ({n})");
            n += 1;
        }
        self.taken.insert(name.clone());
        name
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn a_free_name_is_kept() {
        let mut names = FeatureNames::from_document(&json!({"timeline": [{"name": "Box1"}]}));
        assert_eq!(names.claim("Magnet pocket"), "Magnet pocket");
    }

    #[test]
    fn a_name_in_the_timeline_gets_a_number() {
        let doc = json!({"timeline": [{"name": "Box1"}, {"name": "Keyhole front 1"}]});
        let mut names = FeatureNames::from_document(&doc);
        assert_eq!(names.claim("Keyhole front 1"), "Keyhole front 1 (2)");
    }

    #[test]
    fn sketch_names_count_as_taken() {
        let doc = json!({"timeline": [], "sketches": [{"name": "PCB snap clip"}]});
        let mut names = FeatureNames::from_document(&doc);
        assert_eq!(names.claim("PCB snap clip"), "PCB snap clip (2)");
    }

    #[test]
    fn names_claimed_in_one_run_do_not_clash() {
        let mut names = FeatureNames::from_document(&json!({}));
        assert_eq!(names.claim("Dovetail joint"), "Dovetail joint");
        assert_eq!(names.claim("Dovetail joint"), "Dovetail joint (2)");
        assert_eq!(names.claim("Dovetail joint"), "Dovetail joint (3)");
    }

    #[test]
    fn numbered_names_already_present_are_skipped() {
        let doc = json!({"timeline": [{"name": "Magnet pocket"}, {"name": "Magnet pocket (2)"}]});
        let mut names = FeatureNames::from_document(&doc);
        assert_eq!(names.claim("Magnet pocket"), "Magnet pocket (3)");
    }

    #[test]
    fn hostile_replies_give_an_empty_set() {
        for doc in [
            json!(null),
            json!("text"),
            json!({"timeline": "x"}),
            json!({"timeline": [1, null, {"name": 5}, {"id": 3}]}),
        ] {
            let mut names = FeatureNames::from_document(&doc);
            assert_eq!(names.claim("Zip-tie bridge 1"), "Zip-tie bridge 1");
        }
    }

    #[test]
    fn an_empty_wanted_name_becomes_sketch() {
        let mut names = FeatureNames::from_document(&json!({}));
        assert_eq!(names.claim("  "), "Sketch");
        assert_eq!(names.claim(""), "Sketch (2)");
    }
}
