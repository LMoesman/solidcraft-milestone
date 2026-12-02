//! The design metadata Milestone keeps in the `.sc` file.
//!
//! SolidCraft stores a tool's data in a design under a reverse-DNS key, one JSON object per key,
//! and `document.metadata.set` replaces that object as a whole. Milestone's key holds the section
//! `milestone` (the last milestone). A write changes only its own section and keeps anything else
//! under the key: read, merge, write back.

use serde_json::{Map, Value, json};

/// Milestone's design metadata key.
pub const KEY: &str = "com.lmoesman.solidcraft.milestone";
/// The last milestone: `{version, saved}`.
pub const MILESTONE: &str = "milestone";

/// The key's object with `sections` set and every other section as it was. Anything under the
/// key that is not an object is not this format, and is replaced.
pub fn with_sections(shared: &Value, sections: &[(&str, Value)]) -> Value {
    let mut object = shared.as_object().cloned().unwrap_or_else(Map::new);
    for (name, value) in sections {
        object.insert((*name).into(), value.clone());
    }
    Value::Object(object)
}

/// The milestone section for version `version`, saved at `saved` (Dutch time).
pub fn milestone(version: u64, saved: &str) -> Value {
    json!({"version": version, "saved": saved})
}

/// The last milestone this design records, as `v30 · 2026-12-01 23:10`, or `None`.
pub fn last_milestone(shared: &Value) -> Option<String> {
    let section = &shared[MILESTONE];
    let version = section["version"].as_u64()?;
    Some(match section["saved"].as_str().filter(|s| !s.is_empty()) {
        Some(saved) => format!("v{version} · {saved}"),
        None => format!("v{version}"),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn starts_the_object_when_there_is_none() {
        assert_eq!(
            with_sections(&Value::Null, &[(MILESTONE, milestone(1, "2026-12-01 23:10"))]),
            json!({"milestone": {"version": 1, "saved": "2026-12-01 23:10"}})
        );
    }

    #[test]
    fn keeps_other_sections_and_replaces_its_own() {
        let shared = json!({"export": {"bodies": ["Base"]}, "milestone": {"version": 29, "saved": "old"}, "other": 1});
        assert_eq!(
            with_sections(&shared, &[(MILESTONE, milestone(30, "t"))]),
            json!({"export": {"bodies": ["Base"]}, "milestone": {"version": 30, "saved": "t"}, "other": 1})
        );
    }

    #[test]
    fn describes_the_last_milestone() {
        assert_eq!(last_milestone(&json!({"milestone": {"version": 30, "saved": "2026-12-01 23:10"}})).as_deref(), Some("v30 · 2026-12-01 23:10"));
        assert_eq!(last_milestone(&json!({"milestone": {"version": 3}})).as_deref(), Some("v3"));
        assert_eq!(last_milestone(&json!({"milestone": {"version": "x"}})), None);
        assert_eq!(last_milestone(&Value::Null), None);
    }

    #[test]
    fn replaces_a_value_that_is_not_an_object() {
        assert_eq!(with_sections(&json!("v3"), &[(MILESTONE, milestone(4, "t"))]), json!({"milestone": {"version": 4, "saved": "t"}}));
    }
}
