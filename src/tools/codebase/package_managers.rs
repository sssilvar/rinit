use std::collections::BTreeSet;
use std::path::Path;

use ignore::WalkBuilder;

/// JS package manager for running `package.json` scripts (root signals only).
pub fn node_script_runner(root: &Path) -> &'static str {
    if let Some(pm) = node_pm_from_package_json(root) {
        return pm;
    }
    if root.join("pnpm-lock.yaml").is_file() || root.join("pnpm-workspace.yaml").is_file() {
        return "pnpm";
    }
    if root.join("yarn.lock").is_file() {
        return "yarn";
    }
    if root.join("bun.lock").is_file() || root.join("bun.lockb").is_file() {
        return "bun";
    }
    if root.join("package-lock.json").is_file() {
        return "npm";
    }
    "npm"
}

pub fn format_script_command(runner: &str, script: &str, script_body: &str) -> String {
    match runner {
        "pnpm" => format!("pnpm run {script}  # {script_body}"),
        "yarn" => format!("yarn {script}  # {script_body}"),
        "bun" => format!("bun run {script}  # {script_body}"),
        _ => format!("npm run {script}  # {script_body}"),
    }
}

fn node_pm_from_package_json(root: &Path) -> Option<&'static str> {
    let content = std::fs::read_to_string(root.join("package.json")).ok()?;
    let value: serde_json::Value = serde_json::from_str(&content).ok()?;
    let pm = value.get("packageManager")?.as_str()?;
    let name = pm.split('@').next()?;
    match name {
        "pnpm" => Some("pnpm"),
        "yarn" => Some("yarn"),
        "bun" => Some("bun"),
        "npm" => Some("npm"),
        _ => None,
    }
}

pub fn detect(path: &Path) -> Vec<String> {
    let mut found = BTreeSet::new();

    let walker = WalkBuilder::new(path)
        .git_ignore(true)
        .git_global(true)
        .git_exclude(true)
        .ignore(true)
        .build();

    for entry in walker.flatten() {
        let entry_path = entry.path();
        if !entry_path.is_file() {
            continue;
        }
        let Some(name) = entry_path.file_name().and_then(|n| n.to_str()) else {
            continue;
        };
        if let Some(label) = lock_file_label(name) {
            found.insert(label.to_string());
        }
    }

    found.into_iter().collect()
}

fn lock_file_label(name: &str) -> Option<&'static str> {
    match name {
        "Cargo.lock" => Some("cargo"),
        "package-lock.json" => Some("npm"),
        "yarn.lock" => Some("yarn"),
        "pnpm-lock.yaml" => Some("pnpm"),
        "pnpm-workspace.yaml" => Some("pnpm"),
        "bun.lock" | "bun.lockb" => Some("bun"),
        "poetry.lock" => Some("poetry"),
        "uv.lock" => Some("uv"),
        "Pipfile.lock" => Some("pipenv"),
        "Gemfile.lock" => Some("bundler"),
        "go.sum" => Some("go"),
        "composer.lock" => Some("composer"),
        "pubspec.lock" => Some("dart"),
        "mix.lock" => Some("mix"),
        "Package.resolved" => Some("swift-pm"),
        "Podfile.lock" => Some("cocoapods"),
        "deno.lock" => Some("deno"),
        "flake.lock" => Some("nix"),
        "gradle.lockfile" => Some("gradle"),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::{format_script_command, lock_file_label, node_script_runner};

    #[test]
    fn maps_lock_files() {
        assert_eq!(lock_file_label("Cargo.lock"), Some("cargo"));
        assert_eq!(lock_file_label("uv.lock"), Some("uv"));
        assert_eq!(lock_file_label("package.json"), None);
    }

    #[test]
    fn pnpm_script_command() {
        assert_eq!(
            format_script_command("pnpm", "build", "vite build"),
            "pnpm run build  # vite build"
        );
    }

    #[test]
    fn node_runner_defaults_to_npm() {
        let dir = std::env::temp_dir().join("rinit_test_npm_only");
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("package.json"), r#"{"name":"x"}"#).unwrap();
        assert_eq!(node_script_runner(&dir), "npm");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn node_runner_detects_pnpm_lock() {
        let dir = std::env::temp_dir().join("rinit_test_pnpm");
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("package.json"), r#"{"name":"x"}"#).unwrap();
        std::fs::write(dir.join("pnpm-lock.yaml"), "").unwrap();
        assert_eq!(node_script_runner(Path::new(&dir)), "pnpm");
        let _ = std::fs::remove_dir_all(&dir);
    }
}
