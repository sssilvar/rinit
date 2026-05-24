use std::path::Path;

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

fn list_top_level(dir: &Path, limit: usize) -> Vec<String> {
    let mut names: Vec<String> = std::fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|e| e.file_name().into_string().ok())
        .collect();
    names.sort();
    names.truncate(limit);
    names
}
