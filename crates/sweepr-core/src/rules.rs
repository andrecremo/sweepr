//! Rule-pack model. A pack is authored TOML; see `rules/windows-default.toml`.
//!
//! This is our own schema — do not import vendor rule databases verbatim.

use serde::Deserialize;
use std::path::Path;

use crate::error::Result;

fn default_true() -> bool {
    true
}

/// A full cleanup rule pack.
#[derive(Debug, Clone, Deserialize)]
pub struct RulesPack {
    pub name: String,
    #[serde(default)]
    pub version: u32,
    /// Path globs that are NEVER touched, whatever a category says.
    #[serde(default)]
    pub global_exclude: Vec<String>,
    /// Cleanup categories. TOML key is `[[category]]`.
    #[serde(default, rename = "category")]
    pub categories: Vec<Category>,
}

/// One toggleable cleanup category (e.g. "Temporary Files").
#[derive(Debug, Clone, Deserialize)]
pub struct Category {
    pub id: String,
    pub label: String,
    #[serde(default = "default_true")]
    pub enabled: bool,
    /// Root directories to scan. May contain `{PLACEHOLDER}` tokens.
    #[serde(default)]
    pub roots: Vec<String>,
    /// Filename globs that mark a file as removable (e.g. `*.tmp`).
    #[serde(default)]
    pub include: Vec<String>,
    /// Path globs (forward-slash, case-insensitive) excluded from this category.
    #[serde(default)]
    pub exclude: Vec<String>,
    /// Recurse into subdirectories of each root. Default true.
    #[serde(default = "default_true")]
    pub recursive: bool,
}

impl RulesPack {
    /// Parse a pack from a TOML string.
    pub fn from_toml(s: &str) -> Result<Self> {
        Ok(toml::from_str(s)?)
    }

    /// Load and parse a pack from a file path.
    pub fn load(path: impl AsRef<Path>) -> Result<Self> {
        let text = std::fs::read_to_string(path)?;
        Self::from_toml(&text)
    }

    /// Categories that are enabled, optionally filtered to a set of ids.
    pub fn active_categories<'a>(&'a self, only: &[String]) -> Vec<&'a Category> {
        self.categories
            .iter()
            .filter(|c| c.enabled)
            .filter(|c| only.is_empty() || only.iter().any(|o| o.eq_ignore_ascii_case(&c.id)))
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_minimal_pack() {
        let src = r#"
name = "Test"
version = 1
global_exclude = ["*/system volume information/*"]

[[category]]
id = "temp"
label = "Temporary Files"
roots = ["{USER_TEMP}"]
include = ["*.tmp", "*.log"]
"#;
        let pack = RulesPack::from_toml(src).unwrap();
        assert_eq!(pack.name, "Test");
        assert_eq!(pack.categories.len(), 1);
        let c = &pack.categories[0];
        assert!(c.enabled, "enabled should default to true");
        assert!(c.recursive, "recursive should default to true");
        assert_eq!(c.include, vec!["*.tmp", "*.log"]);
    }

    #[test]
    fn active_filter_respects_enabled_and_ids() {
        let src = r#"
name = "T"
[[category]]
id = "a"
label = "A"
[[category]]
id = "b"
label = "B"
enabled = false
"#;
        let pack = RulesPack::from_toml(src).unwrap();
        assert_eq!(pack.active_categories(&[]).len(), 1); // b disabled
        assert_eq!(pack.active_categories(&["A".into()]).len(), 1);
        assert_eq!(pack.active_categories(&["b".into()]).len(), 0);
    }
}
