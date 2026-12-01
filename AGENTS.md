# AGENTS.md

Instructions for coding agents working in this repository. The README is the user-facing
documentation; this file is what you need to change the code safely.

## What this is

Save Milestone is a SolidCraft plugin (SolidCraft 0.52.0 or later). Its one entry, "What changed?",
saves the open design as it is on screen as `design/versions/<Name> vN.sc`, adds
`## vN — YYYY-MM-DD HH:MM` plus the note to the project's `CHANGELOG.md`, and records the version in
the design's metadata. It never saves the design's
own file: Cmd+S does that.

It is a Rust crate compiled to a WebAssembly component (`wasm32-unknown-unknown`, no WASI) against
SolidCraft's plugin interface `wit/plugin.wit` (`craft:plugin@0.2.0`, world `command-plugin`).

## Layout

- `src/lib.rs`: the entry `save-milestone`. Reads the design's path (`doc.info`) and the granted
  folder's root (`doc.recovery_list {"dir":"grant:designs"}`), works out the next version, writes
  the changelog and `versions/README.md` through the `files` interface, then saves the milestone
  with `file.save` between `edit.checkpoint` and `edit.restore_checkpoint`.
- `src/metadata.rs`: the shared metadata key and Save Milestone's section of it.
- `src/changelog.rs`: the highest `## vN` and inserting an entry. `src/paths.rs`: where the
  milestone and changelog go. `src/time.rs`: Dutch time (CET/CEST) from UTC.
- `save-milestone/`: the package (what the zip holds): `plugin.json`, `icons/`, and `tests/` (plugin
  test cases and fixtures, left out of the zip).
- `wit/plugin.wit`: copied unchanged from SolidCraft v0.52.0 (Apache-2.0, see `wit/NOTICE.md`). Do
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
`dist/save-milestone-<version>.zip`, which it checks again. Every change must leave it passing.
`./build.sh --no-test` skips the tests. `SOLIDCRAFT_CLI` points it at another `solidcraft-cli`.

Add a case to `save-milestone/tests/` for each new behaviour or refusal. `plugin test` opens a case's
design from `tests/`, which is never inside the granted folder, so cases that make a version pass
`design_file` (a path inside the grant); the plugin honours it only for a design without a file.

## Rules

- **Keep the plugin id and entry name.** The id `save-milestone` and entry `save-milestone` (command
  `save-milestone.save-milestone`) must not change again: SolidCraft matches updates and the user's
  folder grant by id, so a new id is a new plugin that has to be installed and granted from scratch.
  Entry names allow only lowercase letters, digits and dashes.
- **Versions:** `version` in `save-milestone/plugin.json` and in `Cargo.toml` must be the same
  `major.minor.patch`. Raise both for every release.
- **Releases** are made locally with `./release.sh` (needs `gh`): it refuses a dirty tree, another
  branch, mismatched or already-released versions, runs `build.sh`, tags `v<version>`, pushes and
  uploads the zip. Do not add GitHub Actions; they are turned off for this repository on purpose.
  Do not move or delete release tags: SolidCraft's update check reads the releases.
- **Commit messages:** a short past-tense sentence starting with a capital letter, no trailing period,
  no ticket numbers (for example `Fixed the preview error in the form`).
- **Permissions:** don't ask for more in `plugin.json` than the plugin uses. Every SolidCraft
  command the plugin runs must be listed in `runtime.commands`.
- **Shared design metadata:** `com.lmoesman.solidcraft.metadata` is one JSON object in the design,
  shared by all of the author's SolidCraft plugins. Each plugin owns one section of it (Save
  Milestone: `milestone`, holding `version` and `saved`, no note) and leaves the others alone.
  `document.metadata.set` replaces the key's whole object, so always read it with
  `document.metadata`, change only your section, and write it back. Never touch the design's own
  properties (`revision`, `part_number`, …): they are the user's.
- **No personal data** in the repository: paths in tests and docs use placeholders
  (`/Users/me/…`).

## SolidCraft facts this code depends on (0.52 / 0.53)

- A plugin run works on a scratch copy of the design. Only design edits and the selection come back
  to the window; its path, saved state and file date do not. So a plugin that saved the design's
  own file would leave the window marked unsaved, and its next save would be refused as "changed by
  another program". That is why the plugin only writes milestones.
- Inside a run, `file.save` without a `path` fails ("the design has no file yet"); with another path
  it renames the design after that file, hence the checkpoint and restore around it.
- `file.save` and `file.copy` don't create folders; `files.write-file` does (it creates the folders
  at once, while the file itself is staged and published only if the run succeeds). Writing
  `versions/README.md` first makes a missing `versions` folder. `files.read-file` is capped at
  1 MiB; a missing file is `InvalidInput { reason: "no such file" }`.
- The form's Preview box runs an edit entry on a throwaway copy without any grants. The entry asks
  `plugin.preview` first and does nothing in a preview.
- A plugin command's title (button and form) is its `menu` slot's name if it has one, else the
  plugin's name. That is why there is no File menu slot.
- Plugins get only UTC (`clock.now`), never the computer's time zone; the Amsterdam rules are in
  `src/time.rs`.
- Plugin entries can't have keyboard shortcuts, and plugins can't follow saves or reach the control
  channel. Don't try to work around this with programs outside SolidCraft; the user decided against
  that.
- SolidCraft's own docs: `docs/plugins.md` and `docs/control-protocol.md` in
  [tangency-labs/solidcraft](https://github.com/tangency-labs/solidcraft).
