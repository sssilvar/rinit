use std::path::Path;

use ignore::WalkBuilder;

const DOC_FILES: &[&str] = &[
    "README.md",
    "README",
    "README.txt",
    "AGENTS.md",
    "CLAUDE.md",
    "CONTRIBUTING.md",
    "CONTRIBUTING",
    "CHANGELOG.md",
    "LICENSE",
    "LICENSE.md",
];

const DOC_EXTENSIONS: &[&str] = &["md", "rst", "txt", "adoc", "asciidoc", "org"];

pub struct DocsInfo {
    pub files: Vec<String>,
    pub docs_dir_entries: Vec<String>,
}

pub fn detect(root: &Path) -> DocsInfo {
    let mut files = Vec::new();
    for name in DOC_FILES {
        if root.join(name).is_file() {
            files.push((*name).to_string());
        }
    }

    let docs_dir = root.join("docs");
    let docs_dir_entries = if docs_dir.is_dir() {
        list_top_level(&docs_dir, 15)
    } else {
        Vec::new()
    };

    DocsInfo {
        files,
        docs_dir_entries,
    }
}

/// Top-level `docs/` entries, respecting `.gitignore` (and friends).
fn list_top_level(docs_dir: &Path, limit: usize) -> Vec<String> {
    let mut names: Vec<String> = WalkBuilder::new(docs_dir)
        .git_ignore(true)
        .git_global(true)
        .git_exclude(true)
        .ignore(true)
        .max_depth(Some(1))
        .build()
        .flatten()
        .filter(|e| e.depth() > 0)
        .filter_map(|e| {
            let path = e.path();
            let name = path.file_name()?.to_str()?;
            let is_dir = e.file_type().is_some_and(|t| t.is_dir());
            if should_list_docs_entry(name, is_dir) {
                Some(format_entry(name, is_dir))
            } else {
                None
            }
        })
        .collect();
    names.sort();
    names.truncate(limit);
    names
}

/// Filters for paths that may be tracked but are not useful in an LLM doc index.
fn should_list_docs_entry(name: &str, is_dir: bool) -> bool {
    if matches!(name, "Makefile" | "makefile" | "Justfile" | "justfile") {
        return false;
    }
    if is_dir {
        return true;
    }
    if is_doc_file(name) {
        return true;
    }
    !is_binary_or_artifact(name)
}

fn is_doc_file(name: &str) -> bool {
    DOC_EXTENSIONS
        .iter()
        .any(|ext| name.ends_with(&format!(".{ext}")))
}

fn is_binary_or_artifact(name: &str) -> bool {
    const SKIP_EXTENSIONS: &[&str] = &[
        "jpg", "jpeg", "png", "gif", "webp", "ico", "svg", "pdf", "zip", "tar", "gz", "pyc",
        "lock", "woff", "woff2", "ttf", "eot",
    ];
    name.rsplit('.')
        .next()
        .is_some_and(|ext| SKIP_EXTENSIONS.contains(&ext))
}

fn format_entry(name: &str, is_dir: bool) -> String {
    if is_dir {
        format!("{name}/")
    } else {
        name.to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::{format_entry, list_top_level, should_list_docs_entry};

    #[test]
    fn skips_non_doc_artifacts() {
        assert!(!should_list_docs_entry("annotations.jpg", false));
        assert!(!should_list_docs_entry("Makefile", false));
    }

    #[test]
    fn keeps_doc_sources() {
        assert!(should_list_docs_entry("source", true));
        assert!(should_list_docs_entry("index.md", false));
        assert_eq!(format_entry("source", true), "source/");
    }

    #[test]
    fn respects_gitignore_in_docs() {
        let dir = std::env::temp_dir().join("rinit_test_docs_gitignore");
        let _ = std::fs::remove_dir_all(&dir);
        let docs = dir.join("docs");
        std::fs::create_dir_all(docs.join(".mypy_cache")).unwrap();
        std::fs::create_dir_all(docs.join("source")).unwrap();
        std::fs::write(dir.join(".gitignore"), ".mypy_cache/\n").unwrap();

        let entries = list_top_level(&docs, 15);
        assert!(entries.iter().any(|e| e == "source/"));
        assert!(!entries.iter().any(|e| e.contains("mypy_cache")));

        let _ = std::fs::remove_dir_all(&dir);
    }
}
