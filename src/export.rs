//! Which 3MF files an export writes: one per body, `<Project>-v<N>-<Body>.3mf` in `exports/`.
//!
//! Older versions stay in `exports/`: in SolidCraft 0.52 a plugin can write a 3MF file but not
//! move, copy or remove one (file.move, file.copy and file.trash take design files only).
//! `file.save_mesh` replaces a file of the same name, which happens only when a body is exported
//! again at the same version; SolidCraft has no flag to refuse that, so it is not checked.

use serde_json::{Map, Value};

/// One body's export.
#[derive(Debug, PartialEq, Eq)]
pub struct Part {
    pub body: String,
    /// The file's name, e.g. `HeartStand-v30-Base.3mf`.
    pub file: String,
}

/// The file name for `body` of `project` at `version`.
pub fn file_name(project: &str, body: &str, version: u64) -> String {
    format!("{}-v{version}-{}.3mf", clean(project), clean(body))
}

/// The parts to export, in the order the bodies were picked (each body once).
pub fn plan(project: &str, bodies: &[String], version: u64) -> Vec<Part> {
    let mut parts: Vec<Part> = Vec::new();
    for body in bodies {
        if !parts.iter().any(|p| &p.body == body) {
            parts.push(Part { body: body.clone(), file: file_name(project, body, version) });
        }
    }
    parts
}

/// The files map after this export: the new file for each exported body, the others as they were.
pub fn files_after(previous: &Map<String, Value>, parts: &[Part]) -> Map<String, Value> {
    let mut files = previous.clone();
    for part in parts {
        files.insert(part.body.clone(), Value::String(part.file.clone()));
    }
    files
}

/// A name usable in a file name on macOS, Windows and Linux: characters those refuse become `_`,
/// and surrounding spaces and dots go.
fn clean(name: &str) -> String {
    let cleaned: String = name.chars().map(|c| if c.is_control() || r#"/\:*?"<>|"#.contains(c) { '_' } else { c }).collect();
    let trimmed = cleaned.trim().trim_matches('.').trim();
    if trimmed.is_empty() { "_".into() } else { trimmed.into() }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn names(b: &[&str]) -> Vec<String> {
        b.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn names_files_after_project_version_and_body() {
        assert_eq!(file_name("MilestoneTest", "Base", 1), "MilestoneTest-v1-Base.3mf");
        assert_eq!(file_name("HeartStand", "Lid", 31), "HeartStand-v31-Lid.3mf");
    }

    #[test]
    fn replaces_characters_file_names_refuse() {
        assert_eq!(file_name("Box", "Lid/Top: v2?", 3), "Box-v3-Lid_Top_ v2_.3mf");
        assert_eq!(file_name("Box", " .hidden. ", 1), "Box-v1-hidden.3mf");
        assert_eq!(file_name("Box", "///", 1), "Box-v1-___.3mf");
        assert_eq!(file_name("Box", "", 1), "Box-v1-_.3mf");
    }

    #[test]
    fn each_body_once_in_pick_order() {
        let parts = plan("P", &names(&["Lid", "Base", "Lid"]), 2);
        assert_eq!(
            parts,
            vec![Part { body: "Lid".into(), file: "P-v2-Lid.3mf".into() }, Part { body: "Base".into(), file: "P-v2-Base.3mf".into() }]
        );
    }

    #[test]
    fn records_the_new_files_and_keeps_the_rest() {
        let previous = json!({"Base": "P-v1-Base.3mf", "Lid": "P-v1-Lid.3mf"}).as_object().unwrap().clone();
        let files = files_after(&previous, &plan("P", &names(&["Base", "New"]), 2));
        assert_eq!(files["Base"], "P-v2-Base.3mf");
        assert_eq!(files["Lid"], "P-v1-Lid.3mf", "a body not exported keeps its file");
        assert_eq!(files["New"], "P-v2-New.3mf");
    }
}
