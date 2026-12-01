//! Where a design's version copy and changelog go, as paths inside the granted folder.
//!
//! Paths here are lists of plain names relative to the grant's root, joined with `/` for the
//! `files` interface and `grant:designs/…` command parameters.

/// The design file and the places Milestone writes for it, relative to the grant's root.
#[derive(Debug, PartialEq, Eq)]
pub struct Layout {
    /// The design file, e.g. `Decor/HeartStand/design/HeartStand.sc`.
    pub design: String,
    /// Its name without the extension, e.g. `HeartStand`.
    pub name: String,
    /// Its extension with the dot, e.g. `.sc`.
    pub extension: String,
    /// The folder for numbered copies, e.g. `Decor/HeartStand/design/versions`.
    pub versions: String,
    /// The project's changelog, e.g. `Decor/HeartStand/CHANGELOG.md`.
    pub changelog: String,
    /// The project folder's name, e.g. `HeartStand` (the design's name for a design at the root).
    pub project: String,
    /// The project's export folder, e.g. `Decor/HeartStand/exports`.
    pub exports: String,
}

impl Layout {
    /// The layout for a design at `components` inside the grant. The project folder is the
    /// parent of a `design` folder that holds the file, or else the file's own folder.
    pub fn new(components: &[String]) -> Result<Layout, String> {
        let (file, folder) = components.split_last().ok_or("the design has no file name")?;
        let (name, extension) = match file.rfind('.') {
            Some(dot) if dot > 0 => (&file[..dot], &file[dot..]),
            _ => return Err(format!("{file} has no extension")),
        };
        if folder.last().is_some_and(|f| f.eq_ignore_ascii_case("versions")) {
            return Err(format!(
                "{file} is a milestone (it is in a versions folder). Open the design itself, one folder up, and save milestones of that."
            ));
        }
        let project = match folder.split_last() {
            Some((last, parent)) if last.eq_ignore_ascii_case("design") => parent,
            _ => folder,
        };
        let versions: Vec<&str> = folder.iter().map(String::as_str).chain(["versions"]).collect();
        let changelog: Vec<&str> = project.iter().map(String::as_str).chain(["CHANGELOG.md"]).collect();
        let exports: Vec<&str> = project.iter().map(String::as_str).chain(["exports"]).collect();
        Ok(Layout {
            design: components.join("/"),
            name: name.to_string(),
            extension: extension.to_string(),
            versions: versions.join("/"),
            changelog: changelog.join("/"),
            project: project.last().map_or(name, String::as_str).to_string(),
            exports: exports.join("/"),
        })
    }

    /// The numbered copy of version `version`: `<versions>/<Name> vN.sc`.
    pub fn version_copy(&self, version: u64) -> String {
        format!("{}/{} v{version}{}", self.versions, self.name, self.extension)
    }

    /// The README that explains the versions folder (and makes the folder when it is missing).
    pub fn versions_readme(&self) -> String {
        format!("{}/README.md", self.versions)
    }

    /// The README written to make a missing `exports` folder.
    pub fn exports_readme(&self) -> String {
        format!("{}/README.md", self.exports)
    }
}

/// The plain names of an absolute path, without empty or `.` parts.
fn components(path: &str) -> Vec<&str> {
    path.split('/').filter(|c| !c.is_empty() && *c != ".").collect()
}

/// `path` relative to `root`, as plain names, when it lies inside `root`. Names are compared
/// exactly first, then ignoring case (macOS folders usually ignore case).
pub fn relative_to(root: &str, path: &str) -> Option<Vec<String>> {
    let (root, path) = (components(root), components(path));
    if path.len() <= root.len() || path.contains(&"..") || root.contains(&"..") {
        return None;
    }
    let same = root.iter().zip(&path).all(|(a, b)| a == b) || root.iter().zip(&path).all(|(a, b)| a.to_lowercase() == b.to_lowercase());
    same.then(|| path[root.len()..].iter().map(|c| c.to_string()).collect())
}

/// A path given relative to the grant (`save_as`): plain names only, no hidden names, and a
/// design file name.
pub fn checked_relative(path: &str) -> Result<Vec<String>, String> {
    let parts: Vec<&str> = path.split('/').collect();
    if parts.iter().any(|p| p.is_empty() || *p == "." || *p == ".." || p.starts_with('.') || p.contains('\\')) {
        return Err(format!("`{path}` must be a path inside the granted folder: plain names separated by /, none starting with a dot"));
    }
    if !parts.last().is_some_and(|f| f.to_lowercase().ends_with(".sc")) {
        return Err(format!("`{path}` must name a .sc design file"));
    }
    Ok(parts.into_iter().map(String::from).collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn names(parts: &[&str]) -> Vec<String> {
        parts.iter().map(|p| p.to_string()).collect()
    }

    #[test]
    fn a_design_folder_belongs_to_its_project() {
        let layout = Layout::new(&names(&["Decor", "HeartStand", "design", "HeartStand.sc"])).unwrap();
        assert_eq!(layout.design, "Decor/HeartStand/design/HeartStand.sc");
        assert_eq!(layout.name, "HeartStand");
        assert_eq!(layout.version_copy(30), "Decor/HeartStand/design/versions/HeartStand v30.sc");
        assert_eq!(layout.changelog, "Decor/HeartStand/CHANGELOG.md");
        assert_eq!(layout.versions_readme(), "Decor/HeartStand/design/versions/README.md");
        assert_eq!(layout.project, "HeartStand");
        assert_eq!(layout.exports, "Decor/HeartStand/exports");
        assert_eq!(layout.exports_readme(), "Decor/HeartStand/exports/README.md");
    }

    #[test]
    fn without_a_design_folder_the_files_own_folder_is_the_project() {
        let layout = Layout::new(&names(&["Misc", "Clip", "Clip v2 final.sc"])).unwrap();
        assert_eq!(layout.version_copy(1), "Misc/Clip/versions/Clip v2 final v1.sc");
        assert_eq!(layout.changelog, "Misc/Clip/CHANGELOG.md");
        assert_eq!((layout.project.as_str(), layout.exports.as_str()), ("Clip", "Misc/Clip/exports"));
    }

    #[test]
    fn a_design_at_the_root() {
        let layout = Layout::new(&names(&["design", "Box.sc"])).unwrap();
        assert_eq!(layout.changelog, "CHANGELOG.md");
        assert_eq!(layout.version_copy(2), "design/versions/Box v2.sc");
        assert_eq!((layout.project.as_str(), layout.exports.as_str()), ("Box", "exports"));
    }

    #[test]
    fn a_saved_version_is_refused() {
        assert!(Layout::new(&names(&["P", "design", "versions", "P v3.sc"])).unwrap_err().contains("is a milestone"));
    }

    #[test]
    fn relative_paths_inside_the_root() {
        let root = "/Users/me/Documents/3D Models/Zelfgemaakt";
        assert_eq!(
            relative_to(root, "/Users/me/Documents/3D Models/Zelfgemaakt/Decor/HeartStand/design/HeartStand.sc"),
            Some(names(&["Decor", "HeartStand", "design", "HeartStand.sc"]))
        );
        assert_eq!(relative_to(&format!("{root}/"), &format!("{root}/A/b.sc")), Some(names(&["A", "b.sc"])));
        assert_eq!(relative_to(root, "/users/me/documents/3d models/zelfgemaakt/A/b.sc"), Some(names(&["A", "b.sc"])));
        assert_eq!(relative_to(root, "/Users/me/Desktop/b.sc"), None);
        assert_eq!(relative_to(root, "/Users/me/Documents/3D Models/Zelfgemaakt2/b.sc"), None);
        assert_eq!(relative_to(root, root), None);
        assert_eq!(relative_to(root, &format!("{root}/../x.sc")), None);
    }

    #[test]
    fn save_as_paths_are_plain() {
        assert_eq!(checked_relative("A/design/B.sc").unwrap(), names(&["A", "design", "B.sc"]));
        assert!(checked_relative("../B.sc").is_err());
        assert!(checked_relative("/A/B.sc").is_err());
        assert!(checked_relative("A/.hidden/B.sc").is_err());
        assert!(checked_relative("A/B.step").is_err());
    }
}
