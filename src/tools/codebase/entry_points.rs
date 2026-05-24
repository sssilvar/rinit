use std::path::Path;

const CANDIDATES: &[&str] = &[
    "src/main.rs",
    "main.rs",
    "src/lib.rs",
    "lib.rs",
    "src/main.py",
    "main.py",
    "manage.py",
    "app.py",
    "src/index.ts",
    "src/index.tsx",
    "src/main.ts",
    "src/main.tsx",
    "index.ts",
    "index.tsx",
    "index.js",
    "app/page.tsx",
    "app/layout.tsx",
    "pages/index.tsx",
    "pages/_app.tsx",
    "cmd",
    "bin",
    "main.go",
    "Dockerfile",
    "docker-compose.yml",
    "docker-compose.yaml",
];

pub fn detect(root: &Path) -> Vec<String> {
    let mut found = Vec::new();

    for candidate in CANDIDATES {
        let path = root.join(candidate);
        if !path.exists() {
            continue;
        }
        if path.is_dir() {
            if let Some(entries) = list_dir_children(&path, 8) {
                if entries.is_empty() {
                    found.push(format!("{candidate}/"));
                } else {
                    for entry in entries {
                        found.push(format!("{candidate}/{entry}"));
                    }
                }
            } else {
                found.push(format!("{candidate}/"));
            }
        } else {
            found.push((*candidate).to_string());
        }
    }

    if let Some(pkg) = package_json_entry(root) {
        if !found.iter().any(|e| e.contains("package.json")) {
            found.push(pkg);
        }
    }

    found
}

fn list_dir_children(dir: &Path, limit: usize) -> Option<Vec<String>> {
    let mut names: Vec<String> = std::fs::read_dir(dir)
        .ok()?
        .flatten()
        .filter_map(|e| e.file_name().into_string().ok())
        .collect();
    names.sort();
    names.truncate(limit);
    Some(names)
}

fn package_json_entry(root: &Path) -> Option<String> {
    let path = root.join("package.json");
    let content = std::fs::read_to_string(path).ok()?;
    let value: serde_json::Value = serde_json::from_str(&content).ok()?;
    if let Some(main) = value.get("main").and_then(|v| v.as_str()) {
        return Some(format!("package.json (main: {main})"));
    }
    if let Some(bin) = value.get("bin") {
        return Some(format!("package.json (bin: {bin})"));
    }
    if value.get("scripts").and_then(|s| s.get("start")).is_some() {
        return Some("package.json (scripts.start)".to_string());
    }
    Some("package.json".to_string())
}
