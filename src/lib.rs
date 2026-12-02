//! Milestone: numbered milestones of a design, with a changelog, and 3MF exports of its bodies.
//!
//! - **Save Milestone** (`save-milestone`) saves the open design, as it is on screen, as
//!   `design/versions/<Name> vN.sc`, adds the note to the project's CHANGELOG.md, records the
//!   version in the design's metadata and, with Export 3MF on, exports the picked bodies as vN.
//! - **Export Parts** (`export-parts`) exports the picked bodies, labelled with the last
//!   milestone's version.
//! - **Milestone Panel** (`milestone-panel`) opens a docked panel with the last milestone the open
//!   design records. The same entry is the panel's `design.changed` listener, which keeps it
//!   current while it is open; both forms show the same line as a hint.
//!
//! Exports go to the project's `exports/` folder as `<Project>-v<N>-<Body>.3mf`, one file per body.
//! Older versions stay there (a plugin can't move a 3MF file). A dialog hook makes the Bodies field
//! start empty, rather than with whatever is selected in the view. Exporting changes nothing in the
//! design.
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

wit_bindgen::generate!({ path: "wit", world: "panel-dialog-plugin" });

mod changelog;
mod export;
mod metadata;
mod paths;
mod time;

use craft::plugin::log::Level;
use craft::plugin::types::{Datum, FieldFailure, PluginError, Value as UiValue};
use craft::plugin::ui::{Declarations, DockZone, Layout as UiLayout, ListSpec, Node, PanelSpec, UiEvent, Widget};
use craft::plugin::{clock, commands, files, log, ui};
use exports::craft::plugin::dialog_provider::Guest as DialogGuest;
use exports::craft::plugin::entry::Guest as EntryGuest;
use exports::craft::plugin::ui_provider::Guest as UiGuest;
use paths::Layout;
use serde_json::{Value, json};

/// The folder grant's name in plugin.json.
const GRANT: &str = "designs";

struct Plugin;

impl EntryGuest for Plugin {
    fn execute(entry: String, params: String) -> Result<String, PluginError> {
        let params: Value = serde_json::from_str(&params).map_err(|e| invalid("params", e))?;
        // A read entry: never previewed, and also run by the host as the panel's listener.
        if entry == "milestone-panel" {
            return milestone_panel(&params).map(|reply| reply.to_string());
        }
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
    /// Starts the Bodies field empty: the host would otherwise fill it with what is selected in
    /// the view. A field the user changed is never overwritten (the host keeps it), and a call
    /// supplying `bodies` keeps its own. Adds the last milestone the design records as a hint.
    ///
    /// A hook runs without the plugin's grants (no `doc.info`, no files), and a hook that fails
    /// fails the call it belongs to: so it uses `document.inspect` only, and drops the hint
    /// rather than fail.
    fn update_fields(entry: String, _values: String) -> Result<String, PluginError> {
        let mut reply = json!({"bodies": {"value": [], "default": []}});
        if let Ok(design) = design() {
            let hint = milestone_line(&design.shared);
            match entry.as_str() {
                "save-milestone" => reply["note"] = json!({"hint": hint}),
                "export-parts" => reply["bodies"]["hint"] = json!(hint),
                _ => {}
            }
        }
        Ok(reply.to_string())
    }
}

impl UiGuest for Plugin {
    /// The panel, as `runtime.ui` in plugin.json declares it (the host checks they are equal).
    fn describe() -> Declarations {
        Declarations {
            ui_version: 1,
            panels: vec![PanelSpec {
                id: PANEL.into(),
                title: "Milestone".into(),
                // The left column, under the Browser: out of the design view.
                zones: vec![DockZone::Left],
                // One list row and nothing else, to keep the panel small: a list row's text uses the
                // panel's full width, so `Last: v30 · 2026-12-01 23:10` fits the default column.
                layout: UiLayout { root: 0, nodes: vec![Node { widget: Widget::ItemList(ListSpec { bind: "/milestone".into(), on_select: None }) }] },
            }],
            workspaces: vec![],
        }
    }

    fn on_event(_event: UiEvent) -> Result<(), PluginError> {
        Ok(())
    }

    fn on_enter(_workspace: String) -> Result<(), PluginError> {
        Ok(())
    }

    fn on_exit(_workspace: String) -> Result<(), PluginError> {
        Ok(())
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
    let exported = if with_export { Some(export_bodies(&layout, &bodies, version)?) } else { None };

    // The version in the design's metadata, before the milestone is saved so that it has it too.
    // Only Milestone's own section changes.
    let shared = design()?.shared;
    let sections = [(metadata::MILESTONE, metadata::milestone(version, &stamp))];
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
    let Project { layout, info } = locate(params)?;
    check_bodies(&bodies)?;
    let Some(version) = read_text(&layout.changelog)?.as_deref().and_then(changelog::highest_version) else {
        return Err(PluginError::Unsupported(format!(
            "{} has no milestone yet, so there is no version to export. Save a milestone first (Save Milestone, with Export 3MF on).",
            layout.name
        )));
    };

    let exported = export_bodies(&layout, &bodies, version)?;

    let mut message = format!("Exported {} as v{version}", parts_count(&exported));
    if info["unsaved"].as_bool() == Some(true) {
        message.push_str(&format!(". {} has unsaved changes: the files show it as it is on screen", layout.name));
    }
    log::log(Level::Info, &message);
    Ok(json!({"message": message, "version": version, "exports": exported}))
}

/// The panel's id in `runtime.ui`.
const PANEL: &str = "milestone";

/// Milestone Panel: fills the panel with the open design's last milestone and, when clicked
/// (not when the host runs it as the panel's listener), shows the panel.
fn milestone_panel(params: &Value) -> Result<Value, PluginError> {
    let from_listener = params.get("design").is_some();
    if from_listener && params["design"].is_null() {
        // No design open: an empty panel.
        ui::clear_data(PANEL)?;
        return Ok(json!({"message": "No design is open"}));
    }
    let design = design()?;
    let line = milestone_line(&design.shared);
    // No design name: in a plugin run the design has no file path, and its own name can differ
    // from the file's (a copied file), so the tab is left to say which design it is.
    let last = metadata::last_milestone(&design.shared).unwrap_or_else(|| "none yet".into());
    let data = [Datum { path: "/milestone/0/label".into(), value: UiValue::Text(format!("Last: {last}")) }];
    ui::set_data(PANEL, &data)?;
    if !from_listener {
        ui::show_panel(PANEL, true)?;
    }
    Ok(json!({"message": format!("{}: {line}", design.name), "design": design.name, "milestone": metadata::last_milestone(&design.shared)}))
}

/// "Last milestone in this design: v30 (2026-12-01 23:10)", or that there is none.
fn milestone_line(shared: &Value) -> String {
    match metadata::last_milestone(shared) {
        Some(last) => format!("Last milestone in this design: {last}"),
        None => "No milestone recorded in this design yet".into(),
    }
}

/// Writes one 3MF per body into `exports/`, replacing a file of the same name. Returns what it
/// wrote.
fn export_bodies(layout: &Layout, bodies: &[String], version: u64) -> Result<Value, PluginError> {
    let existing = design()?.bodies;
    if let Some(missing) = bodies.iter().find(|b| !existing.contains(b)) {
        return Err(invalid("bodies", format!("the design has no body named {missing}")));
    }
    let parts = export::plan(&layout.project, bodies, version);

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

    Ok(json!({"files": files}))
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
    name: String,
    shared: Value,
    bodies: Vec<String>,
}

fn design() -> Result<Design, PluginError> {
    let reply = run("document.inspect", json!({"bodies": "names", "timeline": false}))?;
    let bodies = reply["bodies"].as_array().map(|b| b.iter().filter_map(Value::as_str).map(str::to_owned).collect()).unwrap_or_default();
    let name = reply["name"].as_str().unwrap_or_default().to_string();
    Ok(Design { name, shared: reply["metadata"][metadata::KEY].clone(), bodies })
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

const EXPORTS_README: &str = "# Exports\n\n3MF files exported by SolidCraft's Milestone plugin, one per part: <Project>-v<N>-<Part>.3mf,\nN being the milestone the design was exported at. Newer versions don't replace older ones.\n";

fn invalid(field: &str, reason: impl ToString) -> PluginError {
    PluginError::InvalidInput(FieldFailure { field: field.into(), reason: reason.to_string() })
}

export!(Plugin);
