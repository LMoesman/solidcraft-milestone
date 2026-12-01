//! Reading and extending a project's CHANGELOG.md.
//!
//! A version is a level-2 heading `## vN`, optionally followed by more text on the same line
//! (`## v29 — 2026-11-18`). New entries go above the newest one, below the `# Changelog` title.

/// The title a new CHANGELOG.md starts with.
pub const TITLE: &str = "# Changelog";

/// The version number of a `## vN …` heading line, if the line is one.
pub fn version_of(line: &str) -> Option<u64> {
    let rest = line.trim().strip_prefix("##")?;
    // `###` is a lower heading, not a version.
    if rest.starts_with('#') {
        return None;
    }
    let rest = rest.trim_start();
    let rest = rest.strip_prefix('v').or_else(|| rest.strip_prefix('V'))?;
    let digits: String = rest.chars().take_while(char::is_ascii_digit).collect();
    if digits.is_empty() {
        return None;
    }
    // `## v2.1` or `## v2b` is not a whole version number.
    match rest[digits.len()..].chars().next() {
        Some(c) if c.is_alphanumeric() || c == '.' || c == '_' => None,
        _ => digits.parse().ok(),
    }
}

/// The highest `## vN` in the changelog, or `None` when it has no version yet.
pub fn highest_version(text: &str) -> Option<u64> {
    text.lines().filter_map(version_of).max()
}

/// The version after the changelog's highest one: v1 for a missing or empty changelog.
pub fn next_version(text: Option<&str>) -> u64 {
    text.and_then(highest_version).map_or(1, |n| n + 1)
}

/// The entry for version `version`: its heading, then the note on the next line.
pub fn entry(version: u64, stamp: &str, note: &str) -> String {
    format!("## v{version} — {stamp}\n{}\n", note_text(note))
}

/// The note as it goes into the changelog: Unix line ends, no blank lines around it, and a line
/// that starts with `#` escaped so it never reads as a heading (or a version) later.
fn note_text(note: &str) -> String {
    note.replace("\r\n", "\n")
        .replace('\r', "\n")
        .trim()
        .lines()
        .map(|line| if line.trim_start().starts_with('#') { format!("\\{}", line.trim_start()) } else { line.trim_end().to_string() })
        .collect::<Vec<_>>()
        .join("\n")
}

/// The changelog with the new entry at the top: before the first `## ` heading, or after the
/// title (and anything else) when there is none yet. A missing or empty changelog gets a title.
pub fn insert_entry(text: Option<&str>, version: u64, stamp: &str, note: &str) -> String {
    let entry = entry(version, stamp, note);
    let text = text.unwrap_or("");
    if text.trim().is_empty() {
        return format!("{TITLE}\n\n{entry}");
    }
    let mut at = 0;
    for line in text.split_inclusive('\n') {
        if line.trim_start().starts_with("## ") || version_of(line).is_some() {
            return format!("{}{entry}\n{}", &text[..at], &text[at..]);
        }
        at += line.len();
    }
    format!("{}\n\n{entry}", text.trim_end())
}

#[cfg(test)]
mod tests {
    use super::*;

    const STAMP: &str = "2026-12-01 18:05";

    #[test]
    fn reads_version_headings() {
        assert_eq!(version_of("## v29"), Some(29));
        assert_eq!(version_of("## v13 — 2026-11-18"), Some(13));
        assert_eq!(version_of("##v7"), Some(7));
        assert_eq!(version_of("  ## V8: note"), Some(8));
        assert_eq!(version_of("## v2.1"), None);
        assert_eq!(version_of("## version 3"), None);
        assert_eq!(version_of("### v4"), None);
        assert_eq!(version_of("# v5"), None);
        assert_eq!(version_of("v6"), None);
    }

    #[test]
    fn next_version_follows_the_highest() {
        assert_eq!(next_version(None), 1);
        assert_eq!(next_version(Some("# Changelog\n")), 1);
        assert_eq!(next_version(Some("# Changelog\n\n## v29\nFrom Fusion\n")), 30);
        assert_eq!(next_version(Some("## v3\n\n## v12\n\n## v4\n")), 13);
    }

    #[test]
    fn a_missing_changelog_gets_a_title() {
        assert_eq!(insert_entry(None, 1, STAMP, "First print"), "# Changelog\n\n## v1 — 2026-12-01 18:05\nFirst print\n");
    }

    #[test]
    fn the_template_gets_its_first_entry_below_the_title() {
        assert_eq!(insert_entry(Some("# Changelog\n"), 1, STAMP, "First"), "# Changelog\n\n## v1 — 2026-12-01 18:05\nFirst\n");
    }

    #[test]
    fn a_new_entry_goes_above_the_newest() {
        let old = "# Changelog\n\n## v29 — 2026-11-18\nMigrated from Fusion 360.\n";
        assert_eq!(
            insert_entry(Some(old), 30, STAMP, "Thicker base"),
            "# Changelog\n\n## v30 — 2026-12-01 18:05\nThicker base\n\n## v29 — 2026-11-18\nMigrated from Fusion 360.\n"
        );
    }

    #[test]
    fn an_intro_paragraph_stays_above_the_entries() {
        let old = "# Changelog\n\nAll notable changes.\n\n## v2\nB\n";
        assert_eq!(insert_entry(Some(old), 3, STAMP, "C"), "# Changelog\n\nAll notable changes.\n\n## v3 — 2026-12-01 18:05\nC\n\n## v2\nB\n");
    }

    #[test]
    fn notes_are_tidied_and_never_become_headings() {
        assert_eq!(entry(4, STAMP, "  \r\n## v9 looks like a heading\r\nsecond line   \n\n"), "## v4 — 2026-12-01 18:05\n\\## v9 looks like a heading\nsecond line\n");
        let text = insert_entry(Some("## v3\n"), 4, STAMP, "## v99");
        assert_eq!(highest_version(&text), Some(4));
    }
}
