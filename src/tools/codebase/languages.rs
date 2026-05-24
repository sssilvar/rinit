use std::path::Path;

use tokei::{Config, LanguageType, Languages};

pub struct LanguageEntry {
    pub name: String,
    pub code: usize,
    pub percent: f64,
}

pub struct LanguageDistribution {
    pub entries: Vec<LanguageEntry>,
    pub total_code: usize,
}

pub fn collect(path: &Path) -> Result<LanguageDistribution, String> {
    let mut languages = Languages::new();
    languages.get_statistics(&[path], &[], &Config::default());

    let mut entries: Vec<LanguageEntry> = languages
        .iter()
        .filter_map(|(lang_type, stats)| {
            if stats.code == 0 {
                return None;
            }
            Some((lang_type, stats.code))
        })
        .map(|(lang_type, code)| LanguageEntry {
            name: language_name(lang_type),
            code,
            percent: 0.0,
        })
        .collect();

    entries.sort_by(|a, b| b.code.cmp(&a.code));

    let total_code: usize = entries.iter().map(|e| e.code).sum();
    for entry in &mut entries {
        entry.percent = if total_code == 0 {
            0.0
        } else {
            (entry.code as f64 / total_code as f64) * 100.0
        };
    }

    Ok(LanguageDistribution {
        entries,
        total_code,
    })
}

fn language_name(lang_type: &LanguageType) -> String {
    lang_type.to_string()
}
