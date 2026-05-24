use std::path::{Path, PathBuf};

use ignore::WalkBuilder;

const MAX_DEPTH: usize = 3;

pub fn collect(root: &Path) -> Vec<PathBuf> {
    let mut dirs = Vec::new();

    let walker = WalkBuilder::new(root)
        .git_ignore(true)
        .git_global(true)
        .git_exclude(true)
        .ignore(true)
        .max_depth(Some(MAX_DEPTH))
        .build();

    for entry in walker.flatten() {
        let entry_path = entry.path();
        if entry_path == root {
            continue;
        }
        if !entry.file_type().is_some_and(|t| t.is_dir()) {
            continue;
        }
        if should_skip_dir_name(entry_path) {
            continue;
        }
        dirs.push(
            entry_path
                .strip_prefix(root)
                .unwrap_or(entry_path)
                .to_path_buf(),
        );
    }

    dirs.sort();
    dirs
}

pub fn format_lines(dirs: &[PathBuf]) -> Vec<String> {
    let mut lines = Vec::new();
    for dir in dirs {
        let depth = dir.components().count();
        let indent = "  ".repeat(depth.saturating_sub(1));
        let name = dir
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or_else(|| dir.to_str().unwrap_or(""));
        lines.push(format!("{indent}{name}/"));
    }
    lines
}

fn should_skip_dir_name(path: &Path) -> bool {
    path.file_name()
        .and_then(|n| n.to_str())
        .is_some_and(|name| {
            name == "node_modules"
                || name == "target"
                || name == ".git"
                || name == "dist"
                || name == "build"
                || name == "vendor"
                || name == "__pycache__"
        })
}
