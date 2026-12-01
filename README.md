# Save Milestone for SolidCraft

A SolidCraft plugin that brings back Fusion 360's version history: each time you click **Save
Milestone** and type what changed, it saves the design as it is on screen as the next numbered
milestone and writes the note into the project's `CHANGELOG.md`.

```text
Decor/HeartStand/
  CHANGELOG.md                     ← "## v30 — 2026-12-01 18:05" + your note, newest on top
  design/
    HeartStand.sc                  ← your design; Cmd+S saves it as always
    versions/
      HeartStand v29.sc
      HeartStand v30.sc            ← the milestone Save Milestone just made
      README.md                    ← added once, if the folder had none
```

Requires SolidCraft 0.52.0 or later.

## Using it

1. Work as usual and press **Cmd+S** to save the design.
2. When you reach a milestone, open **Save Milestone** (Model tab › Plugins group, or the **Plugins**
   menu), type **What changed?** and click Apply.

The milestone is the design exactly as it is on screen, so it also holds changes you have not
saved yet. Save Milestone also records the version in the design's metadata (below), which is a
change to the design, so the message reminds you to save it:
`Saved HeartStand v30. Press Cmd+S to save HeartStand itself with it`.

- **Version number:** the highest `## vN` in the project's `CHANGELOG.md` plus one; v1 when there
  is no changelog yet (it is then created with a `# Changelog` title). A migrated project whose
  changelog ends at `## v29` gets `v30` next.
- **Changelog entry:** `## vN — YYYY-MM-DD HH:MM`, then the note on the next line, inserted above
  the newest entry (below the `# Changelog` title). The time is Dutch time (CET/CEST): SolidCraft
  gives plugins only UTC, not the computer's time zone, so the Europe/Amsterdam rules are built in.
- **Where:** the project folder is the folder above `design/`, so the changelog goes there and the
  milestone into `design/versions/`. A design that is not in a folder named `design` uses its own
  folder for both.
- **Never replaced:** if `versions/<Name> vN.sc` already exists, nothing is written and the message
  says so.
- **In the design's metadata:** the design file gets
  `"com.lmoesman.solidcraft.metadata": {"milestone": {"version": 30, "saved": "2026-12-01 23:10"}}`.
  The milestone file has it at once; the design itself after your next Cmd+S. Setting it is one undo
  step ("Change Design Properties"). The design's own properties, such as Revision, are left alone.
  The `com.lmoesman.solidcraft.metadata` object is meant to be shared by several plugins, each with
  its own section: Save Milestone changes only `milestone` and keeps the rest.

Save Milestone refuses, and writes nothing, when:

- the note is empty: Cmd+S already does a plain save;
- the design has never been saved, so it has no project folder yet;
- the design is outside the folder you granted at install;
- the open design is itself a milestone (it is in a `versions` folder).

### Why it doesn't save the design itself, and why not Cmd+S

A plugin run in SolidCraft 0.52 works on a copy of the open design. If the plugin saved over the
design's own file, the open design would still look unsaved and SolidCraft's own Save would refuse
it ("the file was changed by another program"). So the plugin writes only the milestone and the
changelog, and the open design comes out of the run unchanged: no undo step, and the same
saved/unsaved state as before.

Plugin entries can't have a keyboard shortcut in SolidCraft 0.52 and 0.53: File › Keyboard
Shortcuts binds only SolidCraft's own commands, and Cmd+S is reserved for Save. Plugins aren't told
about saves either, so Save Milestone is a button you click when you reach a milestone.

## Installing

1. In SolidCraft open **Preferences › Plugins** (or **File › Plugins…**) and choose
   **Install from URL…**. Paste `LMoesman/solidcraft-save-milestone` and choose **Review package**.
   (Or download `save-milestone-<version>.zip` from the
   [releases](https://github.com/LMoesman/solidcraft-save-milestone/releases) and choose
   **Install plugin…**.)
2. Review what it asks for:
   - command groups **doc** (to read which file the open design is) and **file** (to save the
     milestone);
   - the folder **designs** with read and write access. Click **Browse…** and choose the folder
     that holds all your projects;
   - the clock, to date changelog entries.
3. Click **Install**. Save Milestone appears in the Model tab's Plugins group and the Plugins menu at once.

### Updates

SolidCraft checks this repository for a newer release when it starts and once a day (its update
setting **Check at start and once a day** turns this off too). When there is one, the plugin's card in Preferences ›
Plugins shows **Update to …**: it downloads the release, checks it against GitHub's checksum and
asks you to confirm. The folder you chose is kept. The repository must be public for this.

### Changes

- 0.1.1 drops the File menu item: SolidCraft 0.52 titles a plugin command after its menu slot, so
  the button and form read "File".
- 0.1.2 fixes "Preview: … permission denied: command doc.info needs the `doc` permission" at the
  top of the form. The form's Preview box runs the entry on a throwaway copy without any of the
  plugin's permissions; the plugin now asks `plugin.preview` first and does nothing in a preview,
  since a milestone has nothing to draw.
- 0.1.3 renames the plugin, and so its button and form, to **Save Milestone**, keeping the id
  `save-version`.
- 0.1.4 names this repository for SolidCraft's update check.
- 0.2.0 renames everything to `save-milestone`, as SolidCraft names it: the plugin id, the command
  (`save-milestone.save-milestone`), the package, the zip and this repository. SolidCraft sees a new
  id as a new plugin, so remove the old Save Milestone (id `save-version`) in Preferences › Plugins,
  then install this one and choose your folder again.
- 0.3.0 records the version in the design's metadata, `com.lmoesman.solidcraft.metadata` ›
  `milestone` (`version` and `saved`), in the milestone file and, after Cmd+S, in the design.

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
`wasm-tools component new` into `save-milestone/save-milestone.wasm`, runs `solidcraft-cli plugin check`
and `solidcraft-cli plugin test --require-cases`, and writes `dist/save-milestone-<version>.zip`
(the manifest, the component and the icon; no tests), which it checks again.

`./build.sh --no-test` skips the tests.

### Releasing

Releases are made on your own Mac with `release.sh`, which needs the [GitHub CLI](https://cli.github.com)
(`gh`, signed in to an account that can write to this repository):

1. Raise `version` in `save-milestone/plugin.json` and `Cargo.toml` (the same `major.minor.patch`),
   and commit that on `main`.
2. Run:

   ```bash
   ./release.sh
   ```

It refuses a dirty working tree, another branch, versions that differ between the two files, or a
version that was already released. Then it runs `build.sh` (all tests and checks), tags the commit
`v<version>`, pushes `main` and the tag, and uploads `dist/save-milestone-<version>.zip` as release
`v<version>`: the release SolidCraft's update check finds.

## Layout

```text
Cargo.toml, src/        the Rust crate that builds the component
  lib.rs                the entry: doc.info → paths → changelog → file.save of the milestone
  changelog.rs          finding the highest ## vN and inserting the entry
  paths.rs              where the milestone and changelog go, inside the granted folder
  time.rs               Dutch time from UTC
wit/plugin.wit          craft:plugin@0.2.0, from SolidCraft v0.52.0 (crates/craft-plugin/wit)
save-milestone/           the package: what the zip holds
  plugin.json
  icons/save-milestone.svg
  tests/                plugin test cases and their fixtures (left out of the zip)
build.sh
release.sh              tags and publishes the version as a GitHub release
AGENTS.md, CLAUDE.md    instructions for coding agents (CLAUDE.md imports AGENTS.md)
```

## How it works

- `doc.info` gives the open design's file (as it was before the run). `doc.recovery_list` with
  `dir: "grant:designs"` changes nothing and echoes the granted folder's absolute path, so the
  plugin can tell whether the design is inside it and find its path relative to the grant.
- `CHANGELOG.md` and `versions/README.md` are read and written through the `files` interface.
  Writes are staged and published only when the whole run succeeds; writing the README also makes
  a missing `versions` folder, which `file.save` needs.
- `document.metadata` reads the shared `com.lmoesman.solidcraft.metadata` object and
  `document.metadata.set` writes it back with the `milestone` section changed. `set` replaces a
  key's whole object, so reading first is what keeps other plugins' sections.
- `file.save` with `grant:designs/…/versions/<Name> vN.sc` writes the milestone. A save to another
  file renames the design after it, so the run takes an `edit.checkpoint` before and goes back to
  it after: the open design keeps its name and history and gets no undo step.

## Tests

`save-milestone/tests/*.json`, run by `solidcraft-cli plugin test save-milestone`:

| Case | What it checks |
|---|---|
| `first-version` | no changelog and no versions folder: v1, a new changelog, the folder and its README |
| `next-version` | a changelog ending at `## v29`: the milestone is v30 |
| `empty-note` | an empty note is refused; nothing is written |
| `unsaved-refused` | a design that has never been saved is refused |
| `outside-grant-refused` | a design outside the granted folder is refused |
| `version-never-replaced` | an existing `HeartStand v30.sc` is never replaced |
| `no-grants-refused` | without its permissions the plugin cannot run |

`plugin test` opens a case's design from the `tests` folder, which is never inside the granted
folder. So the cases that make a version pass `design_file` (a path inside the grant, such as
`Decor/HeartStand/design/HeartStand.sc`), which the plugin uses only for a design that has no file
yet. The dialog doesn't show it; scripts and agents may use it the same way. The unit tests
(`cargo test`) cover the changelog, path and time-zone logic.

## Using it from scripts and agents

The entry is the command `save-milestone.save-milestone` with `{"note": "…"}`, and an MCP tool of the
same name once the plugin is installed. Its reply is
`{"message", "version", "milestone", "changelog", "entry", "metadata"}`, where `metadata` is the
shared `com.lmoesman.solidcraft.metadata` object as the design now has it.

## Licence

MIT, see [LICENSE](LICENSE). `wit/plugin.wit` is SolidCraft's plugin interface, copied unchanged
from SolidCraft and licensed under the Apache License 2.0: see [wit/NOTICE.md](wit/NOTICE.md).
