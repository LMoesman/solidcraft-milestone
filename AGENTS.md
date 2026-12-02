# AGENTS.md

Instructions for coding agents working in this repository. The README is the user-facing
documentation; this file is what you need to change the code safely.

## What this is

Milestone is a SolidCraft plugin (SolidCraft 0.53.0 or later) with three entries:

- **Save Milestone** (`save-milestone`): saves the open design as it is on screen as
  `design/versions/<Name> vN.sc`, adds `## vN — YYYY-MM-DD HH:MM` plus the note to the project's
  `CHANGELOG.md`, records the version in the design's metadata and, with Export 3MF on, exports the
  picked bodies as vN.
- **Export Parts** (`export-parts`): exports the picked bodies, labelled with the last milestone's
  version (the highest `## vN` in `CHANGELOG.md`).
- **Milestone Panel** (`milestone-panel`, effect `read`): fills and shows the docked panel
  `milestone` (left dock only, an `item-list` with the single row `Last: v30 · 2026-12-01 23:10`:
  the user tried a form field and chose this list row, which fits the time at the default width;
  they want it small, above the Browser, out of the design view; don't add rows). The entry is in the Plugins
  menu only (`model_group: false`, just a menu slot for its title): the user hid its ribbon button with the open design's last milestone (no name: a plugin run's design has no path,
  and its own name can differ from the file's). The same entry is the panel's
  `design.changed` listener; called by the listener its params hold `design`, and it doesn't call
  `show-panel` (listeners may not change panel visibility).

Both forms show the last milestone as a hint (`Last milestone in this design: v30 · 2026-12-01 23:10`), set by the
dialog hook.

Exports are one 3MF per body: `<project>/exports/<Project>-v<N>-<Body>.3mf`. It never saves the
design's own file: Cmd+S does that.

It is a Rust crate compiled to a WebAssembly component (`wasm32-unknown-unknown`, no WASI) against
SolidCraft's plugin interface `wit/plugin.wit` (`craft:plugin@0.2.0`, world
`panel-dialog-plugin`: command entries, a docked panel (`ui@0.1`, exporting `ui-provider`) and a
dialog hook (`dialog@0.1`); the listener needs `design@0.1`).

## Layout

- `src/lib.rs`: the entries, the dialog hook, the panel (`describe` must equal `runtime.ui` in
  plugin.json: change both together) and the export. `locate` finds the design inside the
  granted folder (`doc.info` and the grant root from `doc.recovery_list {"dir":"grant:designs"}`);
  Save Milestone writes the changelog and `versions/README.md` through the `files` interface,
  exports, sets the metadata, then saves the milestone with `file.save` between `edit.checkpoint`
  and `edit.restore_checkpoint`.
- `src/export.rs`: the 3MF file names.
- `src/metadata.rs`: the metadata key and its `milestone` section. `src/changelog.rs`: the highest `## vN` and
  inserting an entry. `src/paths.rs`: where the milestone, changelog and exports go.
  `src/time.rs`: Dutch time (CET/CEST) from UTC.
- `milestone/`: the package (what the zip holds): `plugin.json`, `icons/`, and `tests/` (plugin
  test cases, the test designs `parts.sc` and `parts-milestone.sc`, and fixtures; left out of the
  zip).
- `wit/plugin.wit`: copied unchanged from SolidCraft v0.52.0 (identical in v0.53.0) (Apache-2.0, see `wit/NOTICE.md`). Do
  not edit it; replace it with a newer copy from SolidCraft when raising `min_host_version`.
- `build.sh`: build, check, test and zip. `release.sh`: tag and publish a GitHub release.

## Build and test

Needs Rust with the `wasm32-unknown-unknown` target, `wasm-tools` and `solidcraft-cli` (comes with
SolidCraft; on macOS Homebrew's rustup is keg-only, which `build.sh` handles).

```bash
./build.sh
```

This runs `cargo test` (unit tests), builds and wraps the component, runs
`solidcraft-cli plugin check` and `solidcraft-cli plugin test --require-cases`, and writes
`dist/milestone-<version>.zip`, which it checks again. Every change must leave it passing.
`./build.sh --no-test` skips the tests. `SOLIDCRAFT_CLI` points it at another `solidcraft-cli`.

Add a case to `milestone/tests/` for each new behaviour or refusal; every entry needs at least one.
`plugin test` opens a case's design from `tests/`, which is never inside the granted folder, so
cases pass `design_file` (a path inside the grant where the design is taken to live); the plugin
honours it only for a design without a file or outside the granted folder. Case expectations match
reply values loosely (keys left out are not checked).

## Rules

- **Keep the plugin id and entry names.** The id `milestone` and the entries `save-milestone` and
  `export-parts` (commands `milestone.save-milestone`, `milestone.export-parts`) must not change
  again: SolidCraft matches updates and the user's folder grant by id, so a new id is a new plugin
  that has to be installed and granted from scratch. Entry names allow only lowercase letters,
  digits and dashes.
- **Titles:** each entry has a `menu` slot named after its title ("Save Milestone", "Export
  Parts"). A plugin with several entries otherwise shows the bare entry name; a menu slot not named
  File or Help adds no menu item.
- **Versions:** `version` in `milestone/plugin.json` and in `Cargo.toml` must be the same
  `major.minor.patch`. Raise both for every release.
- **Releases** are made locally with `./release.sh` (needs `gh`): it refuses a dirty tree, another
  branch, mismatched or already-released versions, runs `build.sh`, tags `v<version>`, pushes and
  uploads the zip. Do not add GitHub Actions; they are turned off for this repository on purpose.
  Do not move or delete release tags: SolidCraft's update check reads the releases.
- **Commit messages:** a short past-tense sentence starting with a capital letter, no trailing period,
  no ticket numbers (for example `Fixed the preview error in the form`).
- **Permissions:** don't ask for more in `plugin.json` than the plugin uses. Every SolidCraft
  command the plugin runs must be listed in `runtime.commands`.
- **Design metadata:** the key `com.lmoesman.solidcraft.milestone` is one JSON object in the
  design with one section, `milestone` (`version`, `saved`; no note). Exports record nothing in the
  design (the user removed that: no `export` section, no remembered bodies). `document.metadata.set` replaces the key's whole
  object, so always read it first (`document.inspect`), change only your section, and write it
  back. Never touch the design's own properties (`revision`, `part_number`, …): they are the user's.
- **Exports:** older versions stay in `exports/`. Exporting a body again at the same version
  replaces its file without asking: SolidCraft has no flag to refuse it, and the user didn't want
  a check that guesses. Don't add one unless SolidCraft gets such a flag.
- **Version display:** the hint and the panel read the `milestone` section through
  `document.inspect`, never `CHANGELOG.md`: hooks run without grants and a failing hook fails the
  call it belongs to, so the hook must not call anything that needs a grant, and must not fail.
- **Bodies field:** it starts empty each time, never from the view's selection (the user's choice):
  the hook sends `{"bodies": {"value": [], "default": []}}`. Don't add
  `minItems` to `bodies`: a hook value of `[]` would then break the schema and the host would
  ignore the whole reply. The entries check for an empty pick themselves.
- **No personal data** in the repository: paths in tests and docs use placeholders
  (`/Users/me/…`); check test designs with `solidcraft-cli textconv` before committing them.

## SolidCraft facts this code depends on (0.52 / 0.53)

- A plugin run works on a scratch copy of the design. Only design edits and the selection come back
  to the window; its path, saved state and file date do not. So a plugin that saved the design's
  own file would leave the window marked unsaved, and its next save would be refused as "changed by
  another program". That is why the plugin only writes milestones.
- Inside a run, `file.save` without a `path` fails ("the design has no file yet"); with another path
  it renames the design after that file, hence the checkpoint and restore around it.
- `file.save`, `file.save_mesh` and `file.copy` don't create folders; `files.write-file` does (it
  creates the folders at once, while the file itself is staged and published only if the run
  succeeds). Writing `versions/README.md` or `exports/README.md` first makes a missing folder. In
  testing, a failed `file.save_mesh` failed the whole run even though the plugin handled the error
  and tried again, so check before you call rather than retry after. `files.read-file` is capped at 1 MiB (a bigger file fails the run); a
  missing file is `InvalidInput { reason: "no such file" }`.
- `file.save_mesh` replaces an existing file without asking. `file.move`, `file.copy` and
  `file.trash` take design files only (`.sc`, `.solidcraft`, `.json`): a plugin can't move, copy or
  remove a 3MF.
- A dialog hook runs as a read entry: it may call read commands only. `document.metadata` counts
  as an edit command there; `document.inspect` (`{"bodies": "names", "timeline": false}`) gives
  the body names and the metadata. A hook's `choices` can only narrow a field's declared `oneOf`, so
  a checklist of a design's bodies isn't possible; a `bodies` array field is a body pick field and
  accepts body names as `value`.
- A hook's reply can only patch declared fields (`visible`, `enabled`, `choices`, `default`,
  `value`, `hint`). A hook gets none of the plugin's grants: `doc.info` is refused there.
- Panels: the `text` widget shows fixed text; changing values go in read-only form fields
  (`on_change: null`) bound to data paths. There is no menu that opens a plugin panel: an entry
  calls `ui.show-panel`. A plugin can't set a panel's height; the user drags it once and SolidCraft
  remembers it. A form field needs a printable label and gets a fixed label column (its box
  holds about 20 characters at the default 250 points); a list row uses the full width. A new
  plugin panel always opens below the first panel in its zone (the Browser), at half the column;
  the plugin can't choose "above" or its height. The user drags it above the Browser and small
  once, and SolidCraft remembers order, height and column width. The 0.53
  `controls` widget (a `label` control) can't be used: `describe` must equal `runtime.ui`, and the
  WIT has no `controls` case yet. Only from SolidCraft 0.53 does a listener's `ui.set-data` reach an open
  panel; listeners run only while the panel is open, as read entries.
- The form's Preview box runs an edit entry on a throwaway copy without any grants. The entries ask
  `plugin.preview` first and do nothing in a preview.
- Plugins get only UTC (`clock.now`), never the computer's time zone; the Amsterdam rules are in
  `src/time.rs`.
- Plugin entries can't have keyboard shortcuts, and plugins can't follow saves or reach the control
  channel. Don't try to work around this with programs outside SolidCraft; the user decided against
  that.
- SolidCraft's own docs: `docs/plugins.md` and `docs/control-protocol.md` in
  [tangency-labs/solidcraft](https://github.com/tangency-labs/solidcraft).
