use std::path::Path;

pub fn detect(root: &Path) -> Vec<String> {
    let mut found = Vec::new();

    found.extend(github_workflows(root));
    found.extend(gitlab_ci(root));
    found.extend(single_file(root, ".circleci/config.yml"));
    found.extend(single_file(root, "azure-pipelines.yml"));
    found.extend(single_file(root, "Jenkinsfile"));

    found.sort();
    found.dedup();
    found
}

fn github_workflows(root: &Path) -> Vec<String> {
    list_files_under(root, &root.join(".github").join("workflows"))
}

fn gitlab_ci(root: &Path) -> Vec<String> {
    let mut found = Vec::new();

    for name in [".gitlab-ci.yml", ".gitlab-ci.yaml"] {
        if root.join(name).is_file() {
            found.push(name.to_string());
        }
    }

    found.extend(list_files_under(root, &root.join(".gitlab")));

    found
}

fn single_file(root: &Path, rel: &str) -> Vec<String> {
    if root.join(rel).is_file() {
        vec![rel.to_string()]
    } else {
        Vec::new()
    }
}

fn list_files_under(root: &Path, dir: &Path) -> Vec<String> {
    if !dir.is_dir() {
        return Vec::new();
    }

    let mut paths = Vec::new();
    collect_files(root, dir, &mut paths, 4);
    paths
}

fn collect_files(root: &Path, dir: &Path, out: &mut Vec<String>, depth: usize) {
    if depth == 0 {
        return;
    }
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            collect_files(root, &path, out, depth - 1);
        } else if path.is_file() {
            let Some(name) = path.file_name().and_then(|n| n.to_str()) else {
                continue;
            };
            if is_ci_config(name) {
                if let Ok(rel) = path.strip_prefix(root) {
                    out.push(rel.display().to_string());
                }
            }
        }
    }
}

fn is_ci_config(name: &str) -> bool {
    name.ends_with(".yml") || name.ends_with(".yaml")
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::detect;

    #[test]
    fn detects_gitlab_ci_file() {
        let dir = std::env::temp_dir().join("rinit_test_gitlab_ci");
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join(".gitlab-ci.yml"), "test:\n  script: echo\n").unwrap();
        let found = detect(Path::new(&dir));
        assert!(found.iter().any(|f| f == ".gitlab-ci.yml"));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn detects_gitlab_ci_includes() {
        let dir = std::env::temp_dir().join("rinit_test_gitlab_ci_dir");
        let _ = std::fs::remove_dir_all(&dir);
        let ci_dir = dir.join(".gitlab").join("ci");
        std::fs::create_dir_all(&ci_dir).unwrap();
        std::fs::write(ci_dir.join("test.yml"), "test:\n  script: echo\n").unwrap();
        let found = detect(Path::new(&dir));
        assert!(found.iter().any(|f| f == ".gitlab/ci/test.yml"));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn detects_github_workflow() {
        let dir = std::env::temp_dir().join("rinit_test_github_ci");
        let _ = std::fs::remove_dir_all(&dir);
        let workflows = dir.join(".github").join("workflows");
        std::fs::create_dir_all(&workflows).unwrap();
        std::fs::write(workflows.join("ci.yml"), "name: ci\n").unwrap();
        let found = detect(Path::new(&dir));
        assert!(found.iter().any(|f| f == ".github/workflows/ci.yml"));
        let _ = std::fs::remove_dir_all(&dir);
    }
}
