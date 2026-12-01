//! The design metadata Milestone keeps in the `.sc` file.
//!
//! SolidCraft stores a tool's data in a design under a reverse-DNS key, one JSON object per key,
//! and `document.metadata.set` replaces that object as a whole. Milestone's key holds one section
//! per feature: `milestone` (the last milestone) and `export` (the last 3MF export). A write
//! changes only its own sections and keeps the rest: read, merge, write back.

use serde_json::{Map, Value, json};

/// Milestone's design metadata key.
pub const KEY: &str = "com.lmoesman.solidcraft.milestone";
/// The last milestone: `{version, saved}`.
pub const MILESTONE: &str = "milestone";
/// The last export: `{bodies, version, files: {body: file name}}`.
pub const EXPORT: &str = "export";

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

/// The bodies picked for the last export, in their order.
pub fn remembered_bodies(shared: &Value) -> Vec<String> {
    shared[EXPORT]["bodies"].as_array().map(|b| b.iter().filter_map(Value::as_str).map(str::to_owned).collect()).unwrap_or_default()
}

/// The file each body was last exported to, by body name.
pub fn exported_files(shared: &Value) -> Map<String, Value> {
    shared[EXPORT]["files"].as_object().cloned().unwrap_or_default()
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
    fn replaces_a_value_that_is_not_an_object() {
        assert_eq!(with_sections(&json!("v3"), &[(MILESTONE, milestone(4, "t"))]), json!({"milestone": {"version": 4, "saved": "t"}}));
    }

    #[test]
    fn reads_the_last_export() {
        let shared = json!({"export": {"bodies": ["Base", 3, "Lid"], "files": {"Base": "P-Base-v2.3mf"}}});
        assert_eq!(remembered_bodies(&shared), ["Base", "Lid"]);
        assert_eq!(exported_files(&shared)["Base"], "P-Base-v2.3mf");
        assert!(remembered_bodies(&Value::Null).is_empty());
        assert!(exported_files(&json!({"export": "x"})).is_empty());
    }
}
