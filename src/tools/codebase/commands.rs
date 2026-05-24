use std::collections::BTreeMap;
use std::path::Path;

const SCRIPT_KEYS: &[&str] = &[
    "test", "lint", "check", "build", "start", "dev", "fmt", "format",
];

pub struct Commands {
    pub entries: BTreeMap<String, String>,
}

pub fn detect(root: &Path) -> Commands {
    let mut entries = BTreeMap::new();

    merge(
        &mut entries,
        from_package_json(root, super::package_managers::node_script_runner(root)),
    );
    merge(&mut entries, from_cargo(root));
    merge(&mut entries, from_makefile(root));
    merge(&mut entries, from_justfile(root));
    merge(&mut entries, from_pyproject(root));

    Commands { entries }
}

fn merge(target: &mut BTreeMap<String, String>, source: BTreeMap<String, String>) {
    for (k, v) in source {
        target.entry(k).or_insert(v);
    }
}

fn from_package_json(root: &Path, runner: &str) -> BTreeMap<String, String> {
    let mut out = BTreeMap::new();
    let path = root.join("package.json");
    let Ok(content) = std::fs::read_to_string(path) else {
        return out;
    };
    let Ok(value) = serde_json::from_str::<serde_json::Value>(&content) else {
        return out;
    };
    let Some(scripts) = value.get("scripts").and_then(|s| s.as_object()) else {
        return out;
    };

    for key in SCRIPT_KEYS {
        if let Some(cmd) = scripts.get(*key).and_then(|v| v.as_str()) {
            out.insert(
                (*key).to_string(),
                super::package_managers::format_script_command(runner, key, cmd),
            );
        }
    }
    out
}

fn from_cargo(root: &Path) -> BTreeMap<String, String> {
    let mut out = BTreeMap::new();
    if !root.join("Cargo.toml").is_file() {
        return out;
    }
    out.insert("test".to_string(), "cargo test".to_string());
    out.insert("build".to_string(), "cargo build".to_string());
    out.insert("run".to_string(), "cargo run".to_string());
    out.insert("lint".to_string(), "cargo clippy".to_string());
    out.insert("fmt".to_string(), "cargo fmt".to_string());
    out
}

fn from_makefile(root: &Path) -> BTreeMap<String, String> {
    let mut out = BTreeMap::new();
    let path = root
        .join("Makefile")
        .exists()
        .then(|| root.join("Makefile"))
        .or_else(|| {
            root.join("makefile")
                .exists()
                .then(|| root.join("makefile"))
        });
    let Some(path) = path else {
        return out;
    };
    let Ok(content) = std::fs::read_to_string(path) else {
        return out;
    };
    for key in SCRIPT_KEYS {
        if makefile_has_target(&content, key) {
            out.insert((*key).to_string(), format!("make {key}"));
        }
    }
    out
}

fn makefile_has_target(content: &str, name: &str) -> bool {
    let prefix = format!("{name}:");
    content.lines().any(|line| {
        let trimmed = line.trim_start();
        trimmed == prefix || trimmed.starts_with(&prefix)
    })
}

fn from_justfile(root: &Path) -> BTreeMap<String, String> {
    let mut out = BTreeMap::new();
    let path = root.join("justfile");
    if !path.is_file() {
        return out;
    }
    let Ok(content) = std::fs::read_to_string(path) else {
        return out;
    };
    for key in SCRIPT_KEYS {
        if justfile_has_recipe(&content, key) {
            out.insert((*key).to_string(), format!("just {key}"));
        }
    }
    out
}

fn justfile_has_recipe(content: &str, name: &str) -> bool {
    let prefix = format!("{name}:");
    content.lines().any(|line| {
        let trimmed = line.trim();
        trimmed == prefix || trimmed.starts_with(&format!("{prefix} "))
    })
}

fn from_pyproject(root: &Path) -> BTreeMap<String, String> {
    let mut out = BTreeMap::new();
    let path = root.join("pyproject.toml");
    let Ok(content) = std::fs::read_to_string(path) else {
        return out;
    };
    let Ok(value) = toml::from_str::<toml::Value>(&content) else {
        return out;
    };

    if value.get("tool").and_then(|t| t.get("poetry")).is_some()
        || root.join("poetry.lock").is_file()
    {
        out.insert("test".to_string(), "poetry run pytest".to_string());
        out.insert("run".to_string(), "poetry run python".to_string());
    }
    if root.join("uv.lock").is_file() {
        out.entry("test".to_string())
            .or_insert_with(|| "uv run pytest".to_string());
        out.entry("run".to_string())
            .or_insert_with(|| "uv run".to_string());
    }
    if root.join("manage.py").is_file() {
        out.insert("test".to_string(), "python manage.py test".to_string());
        out.insert("run".to_string(), "python manage.py runserver".to_string());
    }
    out
}

#[cfg(test)]
mod tests {
    use super::{justfile_has_recipe, makefile_has_target};

    #[test]
    fn makefile_targets() {
        let content = "test:\n\tcargo test\n\nlint:\n\tcargo clippy\n";
        assert!(makefile_has_target(content, "test"));
        assert!(makefile_has_target(content, "lint"));
        assert!(!makefile_has_target(content, "dev"));
    }

    #[test]
    fn justfile_recipes() {
        let content = "test:\n    cargo test\n\ndev:\n    cargo run\n";
        assert!(justfile_has_recipe(content, "test"));
        assert!(!justfile_has_recipe(content, "lint"));
    }
}
