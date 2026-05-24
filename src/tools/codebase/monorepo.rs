use std::path::Path;

pub fn detect(root: &Path) -> Vec<String> {
    let mut workspaces = Vec::new();
    workspaces.extend(from_cargo_workspace(root));
    workspaces.extend(from_pnpm_workspace(root));
    workspaces.extend(from_npm_workspaces(root));
    workspaces.extend(from_go_work(root));
    workspaces
}

fn from_cargo_workspace(root: &Path) -> Vec<String> {
    let path = root.join("Cargo.toml");
    let Ok(content) = std::fs::read_to_string(path) else {
        return Vec::new();
    };
    let Ok(value) = toml::from_str::<toml::Value>(&content) else {
        return Vec::new();
    };
    let Some(members) = value
        .get("workspace")
        .and_then(|w| w.get("members"))
        .and_then(|m| m.as_array())
    else {
        return Vec::new();
    };

    let mut out = vec!["[cargo workspace]".to_string()];
    for member in members {
        if let Some(s) = member.as_str() {
            out.push(format!("  {s}"));
        }
    }
    out
}

fn from_pnpm_workspace(root: &Path) -> Vec<String> {
    let path = root.join("pnpm-workspace.yaml");
    let Ok(content) = std::fs::read_to_string(path) else {
        return Vec::new();
    };
    parse_pnpm_packages_line_by_line(&content)
}

fn from_npm_workspaces(root: &Path) -> Vec<String> {
    let path = root.join("package.json");
    let Ok(content) = std::fs::read_to_string(path) else {
        return Vec::new();
    };
    let Ok(value) = serde_json::from_str::<serde_json::Value>(&content) else {
        return Vec::new();
    };
    let Some(workspaces) = value.get("workspaces") else {
        return Vec::new();
    };

    let mut out = vec!["[npm workspaces]".to_string()];
    match workspaces {
        serde_json::Value::Array(items) => {
            for item in items {
                if let Some(s) = item.as_str() {
                    out.push(format!("  {s}"));
                }
            }
        }
        serde_json::Value::Object(obj) => {
            if let Some(packages) = obj.get("packages").and_then(|p| p.as_array()) {
                for pkg in packages {
                    if let Some(s) = pkg.as_str() {
                        out.push(format!("  {s}"));
                    }
                }
            }
        }
        _ => {}
    }
    if out.len() == 1 {
        return Vec::new();
    }
    out
}

fn from_go_work(root: &Path) -> Vec<String> {
    let path = root.join("go.work");
    let Ok(content) = std::fs::read_to_string(path) else {
        return Vec::new();
    };
    let mut out = vec!["[go workspace]".to_string()];
    for line in content.lines() {
        let trimmed = line.trim();
        if let Some(dir) = trimmed.strip_prefix("use ") {
            out.push(format!("  {dir}"));
        }
    }
    if out.len() == 1 { Vec::new() } else { out }
}

fn parse_pnpm_packages_line_by_line(content: &str) -> Vec<String> {
    let mut out = vec!["[pnpm workspace]".to_string()];
    let mut in_packages = false;
    for line in content.lines() {
        let trimmed = line.trim();
        if trimmed == "packages:" {
            in_packages = true;
            continue;
        }
        if in_packages {
            if trimmed.starts_with("- ") {
                out.push(format!("  {}", trimmed.trim_start_matches("- ").trim()));
            } else if !trimmed.is_empty() && !trimmed.starts_with('#') {
                break;
            }
        }
    }
    if out.len() == 1 { Vec::new() } else { out }
}
