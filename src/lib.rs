//! Save Milestone: saves the open design, as it is on screen, as a numbered milestone
//! `design/versions/<Name> vN.sc`, adds the note to the project's CHANGELOG.md, and records the
//! version in the design's metadata (`com.lmoesman.solidcraft.metadata`, section `milestone`).
//!
//! It never writes the design's own file. A plugin run works on a copy of the open design, so a
//! save there would leave the open design marked unsaved, with the file's old date, and the
//! app's own Save would then refuse ("changed by another program"). Cmd+S saves the design
//! itself. The metadata is a design edit, which does come back to the open design: one undo step,
//! and the design is unsaved until Cmd+S. The milestone file has it at once.
//!
//! Every path is given explicitly: the design's own file comes from `doc.info`, and the granted
//! folder's root from `doc.recovery_list`, which echoes the folder `grant:designs` resolves to
//! without changing anything. Files the `files` interface writes (the changelog, the versions
//! README) are staged and appear only when the whole run succeeds; `file.save` writes at once, so
//! it comes last.

wit_bindgen::generate!({ path: "wit", world: "command-plugin" });

mod changelog;
mod metadata;
mod paths;
mod time;

use craft::plugin::types::{FieldFailure, PluginError};
use craft::plugin::{clock, commands, files, log};
use exports::craft::plugin::entry::Guest;
use paths::Layout;
use serde_json::{Value, json};

/// The folder grant's name in plugin.json.
const GRANT: &str = "designs";

struct Plugin;

impl Guest for Plugin {
    fn execute(entry: String, params: String) -> Result<String, PluginError> {
        let params: Value = serde_json::from_str(&params).map_err(|e| invalid("params", e))?;
        match entry.as_str() {
            "save-milestone" => save_milestone(&params).map(|reply| reply.to_string()),
            _ => Err(invalid("entry", format!("no entry `{entry}`"))),
        }
    }
}

fn save_milestone(params: &Value) -> Result<Value, PluginError> {
    // The form's Preview (on when it opens) runs the entry on a throwaway copy of the design
    // without any of the plugin's grants, so doc.info and the files would be refused. A milestone
    // has nothing to draw, so a preview does nothing; Apply runs it with its grants.
    if run("plugin.preview", json!({}))?["preview"].as_bool() == Some(true) {
        return Ok(json!({"message": "Apply saves the milestone", "preview": true}));
    }
    let note = params.get("note").and_then(Value::as_str).unwrap_or("").trim();
    // For scripts and tests: where the design would be, for a design that has no file yet.
    let design_file = params.get("design_file").and_then(Value::as_str).map(str::trim).filter(|s| !s.is_empty());

    let info = run("doc.info", json!({}))?;
    let root = run("doc.recovery_list", json!({"dir": format!("grant:{GRANT}")}))?["dir"].as_str().unwrap_or_default().to_string();

    // The design file, as names inside the granted folder.
    let components = match (info["path"].as_str(), design_file) {
        (Some(path), None) => paths::relative_to(&root, path).ok_or_else(|| {
            PluginError::Unsupported(format!(
                "{path} is not inside the folder Save Milestone may write ({root}). Save the design in that folder, or install the plugin again and choose the folder that holds your designs."
            ))
        })?,
        (None, None) => {
            return Err(PluginError::Unsupported(format!(
                "this design has not been saved yet. Save it once with File › Save As… in a project folder inside {root}, then use Save Milestone."
            )));
        }
        (Some(path), Some(_)) => {
            return Err(invalid("design_file", format!("only for a design that has never been saved; this one is {path}")));
        }
        (None, Some(rel)) => paths::checked_relative(rel).map_err(|e| invalid("design_file", e))?,
    };
    let layout = Layout::new(&components).map_err(PluginError::Unsupported)?;

    if note.is_empty() {
        return Err(invalid("note", "type what changed for this version. To only save the design, use File › Save (Cmd+S)."));
    }

    let now = clock::now();
    if now == 0 {
        return Err(PluginError::PermissionDenied("the clock, to date the changelog entry; install Save Milestone again and allow it".into()));
    }
    let old = read_text(&layout.changelog)?;
    let version = changelog::next_version(old.as_deref());
    let stamp = time::amsterdam_stamp(now);
    let milestone = layout.version_copy(version);
    // Never replace a version. (A file over 1 MiB already there fails this read, which also stops the run.)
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

    // The version in the design's metadata, before the milestone is saved so that it has it too.
    // The key's object is shared with other plugins: read it, change only our section.
    let shared = run("document.metadata", json!({}))?["metadata"][metadata::KEY].clone();
    run("document.metadata.set", json!({"key": metadata::KEY, "value": metadata::with_milestone(&shared, version, &stamp)}))?;

    // The design as it is on screen, unsaved changes included. A save to another file renames
    // the design after that file ("HeartStand v30"); going back to the checkpoint undoes that,
    // so the open design keeps its name; the checkpoint comes after the metadata, which stays.
    let checkpoint = run("edit.checkpoint", json!({}))?["checkpoint"].clone();
    let saved = run("file.save", json!({"path": format!("grant:{GRANT}/{milestone}")}))?;
    run("edit.restore_checkpoint", json!({"checkpoint": checkpoint}))?;

    let written = run("document.metadata", json!({}))?["metadata"][metadata::KEY].clone();
    let message = format!("Saved {name} v{version}. Press Cmd+S to save {name} itself with it", name = layout.name);
    log::log(craft::plugin::log::Level::Info, &message);
    Ok(json!({
        "message": message,
        "version": version,
        "milestone": saved["path"],
        "changelog": layout.changelog,
        "entry": format!("## v{version} — {stamp}"),
        "metadata": Value::Object([(metadata::KEY.to_string(), written)].into_iter().collect()),
    }))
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
        "# Versions\n\nMilestones of {name}, saved by SolidCraft's Save Milestone plugin. What changed in each\nversion is in the project's CHANGELOG.md. Open one to look back; save new work in the design itself.\n"
    )
}

fn invalid(field: &str, reason: impl ToString) -> PluginError {
    PluginError::InvalidInput(FieldFailure { field: field.into(), reason: reason.to_string() })
}

export!(Plugin);
