# Milestone for SolidCraft

A SolidCraft plugin that brings back Fusion 360's version history, and exports your parts:

- **Save Milestone** saves the design as it is on screen as the next numbered milestone, writes
  what changed into the project's `CHANGELOG.md` and, with **Export 3MF** on, exports the bodies
  you pick as 3MF files with that version in their names.
- **Export Parts** exports the bodies you pick again, labelled with the last milestone's version.

```text
Decor/HeartStand/
  CHANGELOG.md                     ← "## v30 — 2026-12-01 18:05" + your note, newest on top
  design/
    HeartStand.sc                  ← your design; Cmd+S saves it as always
    versions/
      HeartStand v29.sc
      HeartStand v30.sc            ← the milestone Save Milestone just made
      README.md                    ← added once, if the folder had none
  exports/
    HeartStand-Base-v29.3mf
    HeartStand-Base-v30.3mf        ← one 3MF per picked body, named after the milestone
    HeartStand-Lid-v30.3mf
```

Requires SolidCraft 0.52.0 or later.

## Save Milestone

1. Work as usual and press **Cmd+S** to save the design.
2. When you reach a milestone, open **Save Milestone** (Model tab › Plugins group, or the
   **Plugins** menu) and type **What changed?**.
3. To export parts too, tick **Export 3MF** and pick the **Bodies** in the view (below).
4. Click Apply.

The milestone is the design exactly as it is on screen, so it also holds changes you have not
saved yet. The plugin also records the version in the design's metadata (below), which is a change
to the design, so the message reminds you to save it:
`Saved HeartStand v30. Press Cmd+S to save HeartStand itself with it`.

- **Version number:** the highest `## vN` in the project's `CHANGELOG.md` plus one; v1 when there
  is no changelog yet (it is then created with a `# Changelog` title). A migrated project whose
  changelog ends at `## v29` gets `v30` next.
- **Changelog entry:** `## vN — YYYY-MM-DD HH:MM`, then the note on the next line, inserted above
  the newest entry (below the `# Changelog` title). The time is Dutch time (CET/CEST): SolidCraft
  gives plugins only UTC, not the computer's time zone, so the Europe/Amsterdam rules are built in.
- **Where:** the project folder is the folder above `design/`, so the changelog goes there and the
  milestone into `design/versions/`. A design that is not in a folder named `design` uses its own
  folder as the project folder.
- **Never replaced:** if `versions/<Name> vN.sc` already exists, nothing is written and the message
  says so.

Save Milestone refuses, and writes nothing, when:

- the note is empty: Cmd+S already does a plain save;
- the design has never been saved, so it has no project folder yet;
- the design is outside the folder you granted at install;
- the open design is itself a milestone (it is in a `versions` folder);
- Export 3MF is on but no body is picked.

## Exporting parts

Both **Save Milestone** (with Export 3MF on) and **Export Parts** write one 3MF file per picked
body into the project's `exports/` folder:

```text
exports/<Project>-<Body>-v<N>.3mf        e.g. MilestoneTest-Base-v1.3mf, HeartStand-Lid-v31.3mf
```

- **Project** is the project folder's name, **Body** the body's name. Characters file names can't
  hold (`/ \ : * ? " < > |`) become `_`.
- **N** is the milestone: the new one with Save Milestone; the last one (the highest `## vN` in
  `CHANGELOG.md`) with Export Parts. Export Parts on a project without a milestone is refused. If
  the design has unsaved changes, the message says the files show it as it is on screen.
- **Bodies:** pick them in the view, as with Extrude's profiles. The form opens with the bodies you
  exported last time picked again (those the design still has), or with none. It never starts
  from what happens to be selected in the view.
- **Laid flat:** a body you gave a print face in SolidCraft is exported laid on it.
- **Older versions stay** in `exports/`; move them away yourself. (In SolidCraft 0.52 a plugin can
  write a 3MF file but not move or remove one: `file.move`, `file.copy` and `file.trash` take design
  files only.)
- **Replace existing files:** exporting a body again at the same version (Export Parts twice) is
  refused unless you tick **Replace existing files**. The plugin knows what it exported from the
  design's metadata; a file of the same name it didn't record (one you made by hand, or an export
  whose design you didn't save afterwards) is replaced without asking.
- A project without `exports/` gets the folder, with a short README, on its first export.

## In the design's metadata

The design file keeps Milestone's record under its own key:

```json
"com.lmoesman.solidcraft.milestone": {
  "milestone": {"version": 30, "saved": "2026-12-01 23:10"},
  "export": {"bodies": ["Base", "Lid"], "version": 30,
             "files": {"Base": "HeartStand-Base-v30.3mf", "Lid": "HeartStand-Lid-v30.3mf"}}
}
```

The milestone file has it at once; the design itself after your next Cmd+S. Setting it is one
undo step ("Change Design Properties"). The design's own properties, such as Revision, are left
alone, and each button changes only its own section.

## Why it doesn't save the design itself, and why not Cmd+S

A plugin run in SolidCraft 0.52 works on a copy of the open design. If the plugin saved over the
design's own file, the open design would still look unsaved and SolidCraft's own Save would refuse
it ("the file was changed by another program"). So the plugin writes the milestone, the changelog
and the exports, and the open design keeps its name and file; its only change is the metadata.

Plugin entries can't have a keyboard shortcut in SolidCraft 0.52 and 0.53: File › Keyboard
Shortcuts binds only SolidCraft's own commands, and Cmd+S is reserved for Save. Plugins aren't told
about saves either, so Save Milestone is a button you click when you reach a milestone.

## Installing

1. In SolidCraft open **Preferences › Plugins** (or **File › Plugins…**) and choose
   **Install from URL…**. Paste `LMoesman/solidcraft-milestone` and choose **Review package**.
   (Or download `milestone-<version>.zip` from the
   [releases](https://github.com/LMoesman/solidcraft-milestone/releases) and choose
   **Install plugin…**.)
2. Review what it asks for:
   - command groups **doc** (to read which file the open design is) and **file** (to save the
     milestone and the 3MF files);
   - the folder **designs** with read and write access. Click **Browse…** and choose the folder
     that holds all your projects;
   - the clock, to date changelog entries.
3. Click **Install**. Save Milestone and Export Parts appear in the Model tab's Plugins group and
   the Plugins menu at once.

### Updates

SolidCraft checks this repository for a newer release when it starts and once a day (its update
setting **Check at start and once a day** turns this off too). When there is one, the plugin's card
in Preferences › Plugins shows **Update to …**: it downloads the release, checks it against
GitHub's checksum and asks you to confirm. The folder you chose is kept.

### Changes

- 0.4.0 renames the plugin to **Milestone** (id `milestone`, this repository
  `LMoesman/solidcraft-milestone`, the metadata key `com.lmoesman.solidcraft.milestone`) and adds
  the 3MF export: Export 3MF in Save Milestone, and Export Parts. SolidCraft sees a new id as a new
  plugin: remove Save Milestone (id `save-milestone`) in Preferences › Plugins, then install this
  one and choose your folder again.
- 0.3.0 records the version in the design's metadata.
- 0.2.0 renames the plugin's id from `save-version` to `save-milestone`.
- 0.1.4 names the repository for SolidCraft's update check.
- 0.1.3 renames the button and form to **Save Milestone**.
- 0.1.2 fixes "Preview: … permission denied: command doc.info needs the `doc` permission" at the
  top of the form. The form's Preview box runs the entry on a throwaway copy without any of the
  plugin's permissions; the plugin now does nothing in a preview, as it has nothing to draw.
- 0.1.1 drops the File menu item: SolidCraft 0.52 titles a plugin command after its menu slot, so
  the button and form read "File".

## Building

You need Rust with the WebAssembly target, `wasm-tools`, and `solidcraft-cli` (it comes with
SolidCraft and Homebrew links it as `/opt/homebrew/bin/solidcraft-cli`):

```bash
brew install rustup wasm-tools
```

```bash
/opt/homebrew/opt/rustup/bin/rustup default stable
```

```bash
/opt/homebrew/opt/rustup/bin/rustup target add wasm32-unknown-unknown
```

Homebrew's rustup is keg-only, so it is not on your PATH; `build.sh` adds it. Then:

```bash
./build.sh
```

It runs the unit tests, builds the component for `wasm32-unknown-unknown` (no WASI), wraps it with
`wasm-tools component new` into `milestone/milestone.wasm`, runs `solidcraft-cli plugin check` and
`solidcraft-cli plugin test --require-cases`, and writes `dist/milestone-<version>.zip` (the
manifest, the component and the icons; no tests), which it checks again.

`./build.sh --no-test` skips the tests.

### Releasing

Releases are made on your own Mac with `release.sh`, which needs the
[GitHub CLI](https://cli.github.com) (`gh`, signed in to an account that can write to this
repository):

1. Raise `version` in `milestone/plugin.json` and `Cargo.toml` (the same `major.minor.patch`), and
   commit that on `main`.
2. Run:

   ```bash
   ./release.sh
   ```

It refuses a dirty working tree, another branch, versions that differ between the two files, or a
version that was already released. Then it runs `build.sh` (all tests and checks), tags the commit
`v<version>`, pushes `main` and the tag, and uploads `dist/milestone-<version>.zip` as release
`v<version>`: the release SolidCraft's update check finds.

## Layout

```text
Cargo.toml, src/        the Rust crate that builds the component
  lib.rs                the two entries, the dialog hook and the export
  changelog.rs          finding the highest ## vN and inserting the entry
  export.rs             the 3MF file names, and which were exported before
  metadata.rs           the design metadata key and its sections
  paths.rs              where the milestone, changelog and exports go, inside the granted folder
  time.rs               Dutch time from UTC
wit/plugin.wit          craft:plugin@0.2.0, from SolidCraft v0.52.0 (crates/craft-plugin/wit)
milestone/              the package: what the zip holds
  plugin.json
  icons/                milestone.svg, export-parts.svg
  tests/                plugin test cases and their fixtures (left out of the zip)
build.sh
release.sh              tags and publishes the version as a GitHub release
AGENTS.md, CLAUDE.md    instructions for coding agents (CLAUDE.md imports AGENTS.md)
```

## How it works

- `doc.info` gives the open design's file (as it was before the run). `doc.recovery_list` with
  `dir: "grant:designs"` changes nothing and echoes the granted folder's absolute path, so the
  plugin can tell whether the design is inside it and find its path relative to the grant.
- `CHANGELOG.md` and the READMEs are read and written through the `files` interface. Writes are
  staged and published only when the whole run succeeds; writing a README also makes a missing
  `versions` or `exports` folder, which `file.save` and `file.save_mesh` need.
- `document.inspect` gives the body names and the design's metadata;
  `document.metadata.set` writes Milestone's key back with its sections changed. `set` replaces a
  key's whole object, so reading first keeps the other sections.
- `file.save_mesh` writes each 3MF (`format: 3mf`, one body, laid on its print face).
- `file.save` with `grant:designs/…/versions/<Name> vN.sc` writes the milestone. A save to another
  file renames the design after it, so the run takes an `edit.checkpoint` before and goes back to
  it after: the open design keeps its name.
- A **dialog hook** (`dialog@0.1`) fills the Bodies field when the form opens: the bodies of the
  last export that the design still has, or none, so the view's selection isn't used. It runs as a
  read-only entry, which is why it reads the metadata through `document.inspect`
  (`document.metadata` counts as an edit command).

## Tests

`milestone/tests/*.json`, run by `solidcraft-cli plugin test milestone`:

| Case | What it checks |
|---|---|
| `first-version` | no changelog and no versions folder: v1, a new changelog, the folder and its README |
| `next-version` | a changelog ending at `## v29`: the milestone is v30 |
| `empty-note` | an empty note is refused; nothing is written |
| `unsaved-refused` | a design that has never been saved is refused |
| `outside-grant-refused` | a design outside the granted folder is refused |
| `version-never-replaced` | an existing `HeartStand v30.sc` is never replaced |
| `no-grants-refused` | without its permissions the plugin cannot run |
| `save-milestone-export` | Export 3MF on: v30 and a 3MF per picked body, in a project without `exports/` yet |
| `export-parts` | Export Parts labels the file with the last milestone, v29 |
| `export-remembered-bodies` | without bodies, the dialog hook picks last time's again |
| `export-replace-refused` | a body already exported at this version needs Replace existing files |
| `export-unknown-body` | a body the design doesn't have is refused |
| `export-no-milestone` | Export Parts without a milestone is refused |
| `export-no-bodies` | nothing picked and nothing remembered is refused |

`plugin test` opens a case's design from the `tests` folder (`parts.sc` has the bodies Base, Peg
and Lid; `parts-exported.sc` also records an export of Lid as v29), which is never inside the
granted folder. So the cases pass `design_file`, a path inside the grant such as
`Decor/HeartStand/design/HeartStand.sc`, where the design is taken to live. The plugin uses it only
for a design without a file or outside the granted folder; the dialog doesn't show it. The unit
tests (`cargo test`) cover the changelog, paths, file names, metadata and time-zone logic.

## Using it from scripts and agents

The entries are the commands `milestone.save-milestone` (`{"note", "export"?, "bodies"?}`) and
`milestone.export-parts` (`{"bodies", "replace"?}`), and MCP tools of the same names once the
plugin is installed. Without `bodies`, the dialog hook supplies last time's. The replies hold
`message`, `version`, `exports` (`{files, replaced}`) and `metadata` (Milestone's key as the
design now has it); Save Milestone's also `milestone`, `changelog` and `entry`.

## Licence

MIT, see [LICENSE](LICENSE). `wit/plugin.wit` is SolidCraft's plugin interface, copied unchanged
from SolidCraft and licensed under the Apache License 2.0: see [wit/NOTICE.md](wit/NOTICE.md).
