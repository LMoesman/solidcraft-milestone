//! Milestone: numbered milestones of a design, with a changelog, and 3MF exports of its bodies.
//!
//! - **Save Milestone** (`save-milestone`) saves the open design, as it is on screen, as
//!   `design/versions/<Name> vN.sc`, adds the note to the project's CHANGELOG.md, records the
//!   version in the design's metadata and, with Export 3MF on, exports the picked bodies as vN.
//! - **Export Parts** (`export-parts`) exports the picked bodies, labelled with the last
//!   milestone's version.
//!
//! Exports go to the project's `exports/` folder as `<Project>-<Body>-v<N>.3mf`, one file per body.
//! Older versions stay there (a plugin can't move a 3MF file). A file it exported before is
//! replaced only with Replace existing files on. The bodies picked are remembered in the design's
//! metadata, and a dialog hook fills the Bodies field with them when the form opens.
//!
//! It never writes the design's own file. A plugin run works on a copy of the open design, so a
//! save there would leave the open design marked unsaved, with the file's old date, and the
//! app's own Save would then refuse ("changed by another program"). Cmd+S saves the design
//! itself. The metadata is a design edit, which does come back to the open design: one undo step,
//! and the design is unsaved until Cmd+S.
//!
//! Every path is given explicitly: the design's own file comes from `doc.info`, and the granted
//! folder's root from `doc.recovery_list`, which echoes the folder `grant:designs` resolves to
//! without changing anything. Files the `files` interface writes (the changelog, the READMEs) are
//! staged and appear only when the whole run succeeds; `file.save` and `file.save_mesh` act at
//! once, so they come after every check.

wit_bindgen::generate!({ path: "wit", world: "command-dialog-plugin" });

mod changelog;
mod export;
mod metadata;
mod paths;
mod time;

use craft::plugin::log::Level;
use craft::plugin::types::{FieldFailure, PluginError};
use craft::plugin::{clock, commands, files, log};
use exports::craft::plugin::dialog_provider::Guest as DialogGuest;
use exports::craft::plugin::entry::Guest as EntryGuest;
use paths::Layout;
use serde_json::{Value, json};

/// The folder grant's name in plugin.json.
const GRANT: &str = "designs";

struct Plugin;

impl EntryGuest for Plugin {
    fn execute(entry: String, params: String) -> Result<String, PluginError> {
        let params: Value = serde_json::from_str(&params).map_err(|e| invalid("params", e))?;
        // The form's Preview (on when it opens) runs the entry on a throwaway copy of the design
        // without any of the plugin's grants, so doc.info and the files would be refused. Neither
        // entry has anything to draw, so a preview does nothing; Apply runs it with its grants.
        if run("plugin.preview", json!({}))?["preview"].as_bool() == Some(true) {
            return Ok(json!({"message": "Apply runs it", "preview": true}).to_string());
        }
        match entry.as_str() {
            "save-milestone" => save_milestone(&params),
            "export-parts" => export_parts(&params),
            _ => Err(invalid("entry", format!("no entry `{entry}`"))),
        }
        .map(|reply| reply.to_string())
    }
}

impl DialogGuest for Plugin {
    /// Fills the Bodies field with the bodies picked last time that the design still has, or
    /// with none: the viewport's selection is not used. A field the user changed is never
    /// overwritten (the host keeps it), and a call supplying `bodies` keeps its own.
    fn update_fields(_entry: String, _values: String) -> Result<String, PluginError> {
        let Design { shared, bodies: existing } = design()?;
        let bodies: Vec<String> = metadata::remembered_bodies(&shared).into_iter().filter(|b| existing.contains(b)).collect();
        Ok(json!({"bodies": {"value": bodies, "default": bodies}}).to_string())
    }
}

/// The open design's project, and `doc.info` about it.
struct Project {
    layout: Layout,
    info: Value,
}

/// Where the open design lives inside the granted folder, refusing a design that has no file,
/// is outside that folder, or is itself a milestone.
fn locate(params: &Value) -> Result<Project, PluginError> {
    // For scripts and tests: where the design is taken to live, for a design without a file or
    // one opened from outside the granted folder.
    let design_file = params.get("design_file").and_then(Value::as_str).map(str::trim).filter(|s| !s.is_empty());

    let info = run("doc.info", json!({}))?;
    let root = run("doc.recovery_list", json!({"dir": format!("grant:{GRANT}")}))?["dir"].as_str().unwrap_or_default().to_string();

    let inside = info["path"].as_str().and_then(|path| paths::relative_to(&root, path));
    let components = match (info["path"].as_str(), inside, design_file) {
        (Some(_), Some(components), None) => components,
        (Some(path), Some(_), Some(_)) => {
            return Err(invalid("design_file", format!("only for a design that has no file or is outside the granted folder; this one is {path}")));
        }
        (Some(path), None, None) => {
            return Err(PluginError::Unsupported(format!(
                "{path} is not inside the folder Milestone may write ({root}). Save the design in that folder, or install the plugin again and choose the folder that holds your designs."
            )));
        }
        (None, _, None) => {
            return Err(PluginError::Unsupported(format!(
                "this design has not been saved yet. Save it once with File › Save As… in a project folder inside {root}, then use Milestone."
            )));
        }
        (_, _, Some(rel)) => paths::checked_relative(rel).map_err(|e| invalid("design_file", e))?,
    };
    let layout = Layout::new(&components).map_err(PluginError::Unsupported)?;
    Ok(Project { layout, info })
}

fn save_milestone(params: &Value) -> Result<Value, PluginError> {
    let note = params.get("note").and_then(Value::as_str).unwrap_or("").trim();
    let with_export = params.get("export").and_then(Value::as_bool).unwrap_or(false);
    let bodies = picked_bodies(params);
    let replace = params.get("replace").and_then(Value::as_bool).unwrap_or(false);

    let Project { layout, .. } = locate(params)?;
    if note.is_empty() {
        return Err(invalid("note", "type what changed for this milestone. To only save the design, use File › Save (Cmd+S)."));
    }
    if with_export {
        check_bodies(&bodies)?;
    }

    let now = clock::now();
    if now == 0 {
        return Err(PluginError::PermissionDenied("the clock, to date the changelog entry; install Milestone again and allow it".into()));
    }
    let old = read_text(&layout.changelog)?;
    let version = changelog::next_version(old.as_deref());
    let stamp = time::amsterdam_stamp(now);
    let milestone = layout.version_copy(version);
    // Never replace a milestone. (A file over 1 MiB already there fails this read, which also stops the run.)
    if read_bytes(&milestone)?.is_some() {
        return Err(PluginError::Unsupported(format!(
            "{milestone} already exists, but {} ends at v{}. Move that file away, or add its ## v{version} entry to the changelog.",
            layout.changelog,
            version - 1
        )));
    }

    // Staged: published only if everything below succeeds. Writing the README also makes the
    // versions folder when it is missing, which file.save needs.
    if read_bytes(&layout.versions_readme())?.is_none() {
        write_text(&layout.versions_readme(), &versions_readme(&layout.name))?;
    }
    write_text(&layout.changelog, &changelog::insert_entry(old.as_deref(), version, &stamp, note))?;

    // The 3MF files, from the design as it is now, which is what the milestone saves.
    let shared = design()?.shared;
    let mut sections = vec![(metadata::MILESTONE, metadata::milestone(version, &stamp))];
    let exported = if with_export {
        let (exported, section) = export_bodies(&layout, &shared, &bodies, version, replace)?;
        sections.push((metadata::EXPORT, section));
        Some(exported)
    } else {
        None
    };

    // The version (and the export) in the design's metadata, before the milestone is saved so
    // that it has them too. Only Milestone's own sections change.
    run("document.metadata.set", json!({"key": metadata::KEY, "value": metadata::with_sections(&shared, &sections)}))?;

    // The design as it is on screen, unsaved changes included. A save to another file renames
    // the design after that file ("HeartStand v30"); going back to the checkpoint undoes that,
    // so the open design keeps its name; the checkpoint comes after the metadata, which stays.
    let checkpoint = run("edit.checkpoint", json!({}))?["checkpoint"].clone();
    let saved = run("file.save", json!({"path": format!("grant:{GRANT}/{milestone}")}))?;
    run("edit.restore_checkpoint", json!({"checkpoint": checkpoint}))?;

    let name = &layout.name;
    let message = match &exported {
        Some(e) => format!("Saved {name} v{version} and exported {}. Press Cmd+S to save {name} itself with it", parts_count(e)),
        None => format!("Saved {name} v{version}. Press Cmd+S to save {name} itself with it"),
    };
    log::log(Level::Info, &message);
    Ok(json!({
        "message": message,
        "version": version,
        "milestone": saved["path"],
        "changelog": layout.changelog,
        "entry": format!("## v{version} — {stamp}"),
        "exports": exported,
        "metadata": metadata_reply()?,
    }))
}

fn export_parts(params: &Value) -> Result<Value, PluginError> {
    let bodies = picked_bodies(params);
    let replace = params.get("replace").and_then(Value::as_bool).unwrap_or(false);
    let Project { layout, info } = locate(params)?;
    check_bodies(&bodies)?;
    let Some(version) = read_text(&layout.changelog)?.as_deref().and_then(changelog::highest_version) else {
        return Err(PluginError::Unsupported(format!(
            "{} has no milestone yet, so there is no version to export. Save a milestone first (Save Milestone, with Export 3MF on).",
            layout.name
        )));
    };

    let shared = design()?.shared;
    let (exported, section) = export_bodies(&layout, &shared, &bodies, version, replace)?;
    run("document.metadata.set", json!({"key": metadata::KEY, "value": metadata::with_sections(&shared, &[(metadata::EXPORT, section)])}))?;

    let name = &layout.name;
    let mut message = format!("Exported {} as v{version}", parts_count(&exported));
    if info["unsaved"].as_bool() == Some(true) {
        message.push_str(&format!(". {name} has unsaved changes: the files show it as it is on screen"));
    }
    message.push_str(&format!(". Press Cmd+S to keep the export in {name}"));
    log::log(Level::Info, &message);
    Ok(json!({"message": message, "version": version, "exports": exported, "metadata": metadata_reply()?}))
}

/// Writes one 3MF per body into `exports/`. A file the design's metadata says was exported
/// before is replaced only with `replace`; otherwise nothing is written and the reply names them.
/// Returns what it wrote, and the metadata `export` section to keep.
fn export_bodies(layout: &Layout, shared: &Value, bodies: &[String], version: u64, replace: bool) -> Result<(Value, Value), PluginError> {
    let existing = design()?.bodies;
    if let Some(missing) = bodies.iter().find(|b| !existing.contains(b)) {
        return Err(invalid("bodies", format!("the design has no body named {missing}")));
    }
    let previous = metadata::exported_files(shared);
    let parts = export::plan(&layout.project, bodies, version, &previous);

    let there: Vec<&str> = parts.iter().filter(|p| p.exported_before).map(|p| p.file.as_str()).collect();
    if !there.is_empty() && !replace {
        return Err(invalid(
            "replace",
            format!("{} already exported as v{version}: {}. Tick Replace existing files to export them again.", layout.exports, there.join(", ")),
        ));
    }

    // file.save_mesh doesn't make folders. Writing the exports README (once) makes `exports/`
    // when it is missing: the files interface makes folders at once.
    if read_bytes(&layout.exports_readme())?.is_none() {
        write_text(&layout.exports_readme(), EXPORTS_README)?;
    }

    let mut files = Vec::new();
    for part in &parts {
        let path = format!("grant:{GRANT}/{}/{}", layout.exports, part.file);
        run("file.save_mesh", json!({"path": path, "format": "3mf", "bodies": [part.body], "lay_on_print_faces": true}))?;
        files.push(format!("{}/{}", layout.exports, part.file));
    }

    let bodies: Vec<&str> = parts.iter().map(|p| p.body.as_str()).collect();
    let section = json!({"bodies": bodies, "version": version, "files": export::files_after(&previous, &parts)});
    let replaced: Vec<String> = there.iter().map(|f| format!("{}/{f}", layout.exports)).collect();
    Ok((json!({"files": files, "replaced": replaced}), section))
}

/// The `bodies` parameter: body names, as the Bodies field sends them.
fn picked_bodies(params: &Value) -> Vec<String> {
    params.get("bodies").and_then(Value::as_array).map(|b| b.iter().filter_map(Value::as_str).map(str::to_owned).collect()).unwrap_or_default()
}

fn check_bodies(bodies: &[String]) -> Result<(), PluginError> {
    if bodies.is_empty() {
        return Err(invalid("bodies", "pick the bodies to export in the view"));
    }
    Ok(())
}

/// "1 part" or "3 parts", from an export reply.
fn parts_count(exported: &Value) -> String {
    match exported["files"].as_array().map_or(0, Vec::len) {
        1 => "1 part".into(),
        n => format!("{n} parts"),
    }
}

/// What the plugin reads of the open design: Milestone's metadata object (or `null`) and the
/// names of its bodies. Both come from `document.inspect`, a read command, which a dialog hook may
/// call (`document.metadata` counts as an edit command, which it may not).
struct Design {
    shared: Value,
    bodies: Vec<String>,
}

fn design() -> Result<Design, PluginError> {
    let reply = run("document.inspect", json!({"bodies": "names", "timeline": false}))?;
    let bodies = reply["bodies"].as_array().map(|b| b.iter().filter_map(Value::as_str).map(str::to_owned).collect()).unwrap_or_default();
    Ok(Design { shared: reply["metadata"][metadata::KEY].clone(), bodies })
}

/// `{KEY: object}` as the design now has it, for replies.
fn metadata_reply() -> Result<Value, PluginError> {
    Ok(Value::Object([(metadata::KEY.to_string(), design()?.shared)].into_iter().collect()))
}

/// A SolidCraft command's reply.
fn run(command: &str, args: Value) -> Result<Value, PluginError> {
    let reply = commands::run(command, &args.to_string())?;
    serde_json::from_str(&reply).map_err(|e| PluginError::CommandFailed(craft::plugin::types::CommandFailure { command: command.into(), reason: e.to_string() }))
}

/// A file in the granted folder, or `None` when there is none. (A file over 1 MiB fails the run:
/// the host reads at most that much.)
fn read_bytes(path: &str) -> Result<Option<Vec<u8>>, PluginError> {
    match files::read_file(GRANT, path) {
        Ok(bytes) => Ok(Some(bytes)),
        Err(PluginError::InvalidInput(failure)) if failure.reason == "no such file" => Ok(None),
        Err(error) => Err(error),
    }
}

/// A text file in the granted folder, or `None` when there is none.
fn read_text(path: &str) -> Result<Option<String>, PluginError> {
    read_bytes(path)?.map(|bytes| String::from_utf8(bytes).map_err(|_| invalid("path", format!("{path} is not UTF-8 text")))).transpose()
}

fn write_text(path: &str, text: &str) -> Result<(), PluginError> {
    files::write_file(GRANT, path, text.as_bytes())
}

fn versions_readme(name: &str) -> String {
    format!(
        "# Versions\n\nMilestones of {name}, saved by SolidCraft's Milestone plugin. What changed in each\nversion is in the project's CHANGELOG.md. Open one to look back; save new work in the design itself.\n"
    )
}

const EXPORTS_README: &str = "# Exports\n\n3MF files exported by SolidCraft's Milestone plugin, one per part: <Project>-<Part>-v<N>.3mf,\nN being the milestone the design was exported at. Newer versions don't replace older ones.\n";

fn invalid(field: &str, reason: impl ToString) -> PluginError {
    PluginError::InvalidInput(FieldFailure { field: field.into(), reason: reason.to_string() })
}

export!(Plugin);
