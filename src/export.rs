//! Which 3MF files an export writes: one per body, `<Project>-<Body>-v<N>.3mf` in `exports/`.
//!
//! Older versions stay in `exports/`: in SolidCraft 0.52 a plugin can write a 3MF file but not
//! move, copy or remove one (file.move, file.copy and file.trash take design files only).
//!
//! `file.save_mesh` replaces an existing file without asking, and a plugin can't tell whether a
//! file exists without reading it (at most 1 MiB). So an export knows the files it wrote before
//! from the design's metadata (`com.lmoesman.solidcraft.milestone` › `export` › `files`) and
//! replaces one of those only when asked to.

use serde_json::{Map, Value};

/// One body's export.
#[derive(Debug, PartialEq, Eq)]
pub struct Part {
    pub body: String,
    /// The file's name, e.g. `HeartStand-Base-v30.3mf`.
    pub file: String,
    /// Whether the metadata says this very file was exported before, so it is there already.
    pub exported_before: bool,
}

/// The file name for `body` of `project` at `version`.
pub fn file_name(project: &str, body: &str, version: u64) -> String {
    format!("{}-{}-v{version}.3mf", clean(project), clean(body))
}

/// The parts to export, in the order the bodies were picked (each body once).
pub fn plan(project: &str, bodies: &[String], version: u64, previous: &Map<String, Value>) -> Vec<Part> {
    let mut parts: Vec<Part> = Vec::new();
    for body in bodies {
        if parts.iter().any(|p| &p.body == body) {
            continue;
        }
        let file = file_name(project, body, version);
        let exported_before = previous.get(body).and_then(Value::as_str) == Some(file.as_str());
        parts.push(Part { body: body.clone(), file, exported_before });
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
    fn names_files_after_project_body_and_version() {
        assert_eq!(file_name("MilestoneTest", "Base", 1), "MilestoneTest-Base-v1.3mf");
        assert_eq!(file_name("HeartStand", "Lid", 31), "HeartStand-Lid-v31.3mf");
    }

    #[test]
    fn replaces_characters_file_names_refuse() {
        assert_eq!(file_name("Box", "Lid/Top: v2?", 3), "Box-Lid_Top_ v2_-v3.3mf");
        assert_eq!(file_name("Box", " .hidden. ", 1), "Box-hidden-v1.3mf");
        assert_eq!(file_name("Box", "///", 1), "Box-___-v1.3mf");
        assert_eq!(file_name("Box", "", 1), "Box-_-v1.3mf");
    }

    #[test]
    fn knows_the_files_it_exported_before() {
        let previous = json!({"Base": "P-Base-v2.3mf", "Lid": "P-Lid-v1.3mf", "Peg": 7}).as_object().unwrap().clone();
        let parts = plan("P", &names(&["Base", "Lid", "Base", "Peg", "New"]), 2, &previous);
        assert_eq!(
            parts,
            vec![
                Part { body: "Base".into(), file: "P-Base-v2.3mf".into(), exported_before: true },
                Part { body: "Lid".into(), file: "P-Lid-v2.3mf".into(), exported_before: false },
                Part { body: "Peg".into(), file: "P-Peg-v2.3mf".into(), exported_before: false },
                Part { body: "New".into(), file: "P-New-v2.3mf".into(), exported_before: false },
            ]
        );
    }

    #[test]
    fn records_the_new_files_and_keeps_the_rest() {
        let previous = json!({"Base": "P-Base-v1.3mf", "Lid": "P-Lid-v1.3mf"}).as_object().unwrap().clone();
        let files = files_after(&previous, &plan("P", &names(&["Base", "New"]), 2, &previous));
        assert_eq!(files["Base"], "P-Base-v2.3mf");
        assert_eq!(files["Lid"], "P-Lid-v1.3mf", "a body not exported keeps its file");
        assert_eq!(files["New"], "P-New-v2.3mf");
    }
}
