//! The design metadata Save Milestone keeps in the `.sc` file.
//!
//! SolidCraft stores another tool's data in a design under a reverse-DNS key, one JSON object per
//! key, and `document.metadata.set` replaces that object as a whole. `KEY` is shared by all of
//! this author's SolidCraft plugins: each owns one section of the object (Save Milestone owns
//! `milestone`) and must keep the others as they are, so a write is read, merge, write back.

use serde_json::{Map, Value, json};

/// The design metadata key shared by this author's plugins.
pub const KEY: &str = "com.lmoesman.solidcraft.metadata";
/// Save Milestone's section of it.
pub const SECTION: &str = "milestone";

/// The shared object with Save Milestone's section set to this milestone, every other section as
/// it was. Anything under the key that is not an object is not this format, and is replaced.
pub fn with_milestone(shared: &Value, version: u64, saved: &str) -> Value {
    let mut object = shared.as_object().cloned().unwrap_or_else(Map::new);
    object.insert(SECTION.into(), json!({"version": version, "saved": saved}));
    Value::Object(object)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn starts_the_object_when_there_is_none() {
        assert_eq!(with_milestone(&Value::Null, 1, "2026-12-01 23:10"), json!({"milestone": {"version": 1, "saved": "2026-12-01 23:10"}}));
    }

    #[test]
    fn keeps_other_plugins_sections_and_replaces_its_own() {
        let shared = json!({"export": {"pattern": "{name}.3mf"}, "milestone": {"version": 29, "saved": "old"}});
        assert_eq!(
            with_milestone(&shared, 30, "2026-12-01 23:10"),
            json!({"export": {"pattern": "{name}.3mf"}, "milestone": {"version": 30, "saved": "2026-12-01 23:10"}})
        );
    }

    #[test]
    fn replaces_a_value_that_is_not_an_object() {
        assert_eq!(with_milestone(&json!("v3"), 4, "t"), json!({"milestone": {"version": 4, "saved": "t"}}));
    }
}
