mod ci;
mod commands;
mod docs;
mod entry_points;
mod languages;
mod layout;
mod monorepo;
mod package_managers;

use std::path::Path;

pub fn run(path: &Path) -> Result<(), String> {
    let path = path
        .canonicalize()
        .map_err(|e| format!("invalid path {}: {e}", path.display()))?;

    if !path.is_dir() {
        return Err(format!("not a directory: {}", path.display()));
    }

    let distribution = languages::collect(&path)?;
    let managers = package_managers::detect(&path);
    let layout_dirs = layout::collect(&path);
    let entry_points = entry_points::detect(&path);
    let docs = docs::detect(&path);
    let commands = commands::detect(&path);
    let monorepo = monorepo::detect(&path);
    let ci = ci::detect(&path);

    print_report(
        &distribution,
        &managers,
        &layout_dirs,
        &entry_points,
        &docs,
        &commands,
        &monorepo,
        &ci,
    );
    Ok(())
}

fn print_report(
    distribution: &languages::LanguageDistribution,
    managers: &[String],
    layout_dirs: &[std::path::PathBuf],
    entry_points: &[String],
    docs: &docs::DocsInfo,
    commands: &commands::Commands,
    monorepo: &[String],
    ci: &[String],
) {
    println!("Codebase language distribution:");
    if distribution.entries.is_empty() {
        println!("  (none detected)");
    } else {
        for entry in &distribution.entries {
            println!(
                "  {}: {} lines ({:.1}%)",
                entry.name, entry.code, entry.percent
            );
        }
        println!(
            "  Total: {} lines across {} languages",
            distribution.total_code,
            distribution.entries.len()
        );
    }

    println!();
    println!("Codebase tools/package managers:");
    print_none_or_joined(managers);

    println!();
    println!("Project layout:");
    if layout_dirs.is_empty() {
        println!("  (none detected)");
    } else {
        for line in layout::format_lines(layout_dirs) {
            println!("  {line}");
        }
    }

    println!();
    println!("Entry points:");
    print_none_or_list(entry_points);

    println!();
    println!("Docs:");
    if docs.files.is_empty() && docs.docs_dir_entries.is_empty() {
        println!("  (none detected)");
    } else {
        for file in &docs.files {
            println!("  {file}");
        }
        if !docs.docs_dir_entries.is_empty() {
            println!("  docs/: {}", docs.docs_dir_entries.join(", "));
        }
    }

    println!();
    println!("Suggested commands:");
    if commands.entries.is_empty() {
        println!("  (none detected)");
    } else {
        for (name, cmd) in &commands.entries {
            println!("  {name}: {cmd}");
        }
    }

    if !monorepo.is_empty() {
        println!();
        println!("Monorepo:");
        for line in monorepo {
            println!("  {line}");
        }
    }

    println!();
    println!("CI:");
    if ci.is_empty() {
        println!("  (none detected)");
    } else {
        for entry in ci {
            println!("  {entry}");
        }
    }
}

fn print_none_or_joined(items: &[String]) {
    if items.is_empty() {
        println!("  (none detected)");
    } else {
        println!("  {}", items.join(", "));
    }
}

fn print_none_or_list(items: &[String]) {
    if items.is_empty() {
        println!("  (none detected)");
    } else {
        for item in items {
            println!("  {item}");
        }
    }
}
