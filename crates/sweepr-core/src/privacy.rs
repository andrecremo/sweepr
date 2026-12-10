//! Privacy eraser: clears usage traces. It spans two kinds of target — files
//! (Recent items, jump lists, browser *history* databases) and registry MRUs
//! (Run box, Explorer typed paths, IE typed URLs) — which is why it has its own
//! module rather than reusing the file-only disk engine.
//!
//! Deliberately excluded: saved passwords, cookies and autofill. Clearing those
//! logs you out / loses data, so this eraser leaves them alone.

#![cfg(windows)]

use std::path::PathBuf;

use winreg::enums::*;
use winreg::RegKey;

use crate::error::Result;
use crate::registry::expand_env_percent;

/// A single trace to erase. Fields are public so the CLI can act on each.
#[derive(Debug, Clone)]
pub enum PrivacyItem {
    File {
        category: &'static str,
        path: PathBuf,
        size: u64,
    },
    RegValue {
        category: &'static str,
        /// Always "HKCU" for the traces we touch.
        hive: &'static str,
        key: &'static str,
        value: String,
    },
}

impl PrivacyItem {
    pub fn category(&self) -> &'static str {
        match self {
            PrivacyItem::File { category, .. } => category,
            PrivacyItem::RegValue { category, .. } => category,
        }
    }

    pub fn size(&self) -> u64 {
        match self {
            PrivacyItem::File { size, .. } => *size,
            PrivacyItem::RegValue { .. } => 0,
        }
    }

    pub fn kind(&self) -> &'static str {
        match self {
            PrivacyItem::File { .. } => "file",
            PrivacyItem::RegValue { .. } => "registry",
        }
    }

    pub fn describe(&self) -> String {
        match self {
            PrivacyItem::File { path, .. } => path.to_string_lossy().to_string(),
            PrivacyItem::RegValue { hive, key, value, .. } => format!("{hive}\\{key} :: {value}"),
        }
    }
}

/// The category ids this eraser understands.
pub const CATEGORIES: [&str; 3] = ["recent_documents", "explorer_mru", "chromium_history"];

fn wanted(only: &[String], id: &str) -> bool {
    only.is_empty() || only.iter().any(|o| o.eq_ignore_ascii_case(id))
}

/// Scan for privacy traces. Read-only; nothing is removed here.
pub fn scan_privacy(only: &[String]) -> Result<Vec<PrivacyItem>> {
    let mut out = Vec::new();
    if wanted(only, "recent_documents") {
        scan_recent(&mut out);
    }
    if wanted(only, "explorer_mru") {
        scan_mru(&mut out);
    }
    if wanted(only, "chromium_history") {
        scan_chromium(&mut out);
    }
    Ok(out)
}

fn scan_recent(out: &mut Vec<PrivacyItem>) {
    let base = PathBuf::from(expand_env_percent("%APPDATA%\\Microsoft\\Windows\\Recent"));
    collect_files("recent_documents", &base, &["*.lnk"], out);
    collect_files(
        "recent_documents",
        &base.join("AutomaticDestinations"),
        &["*.automaticdestinations-ms"],
        out,
    );
    collect_files(
        "recent_documents",
        &base.join("CustomDestinations"),
        &["*.customdestinations-ms"],
        out,
    );
}

const MRU_KEYS: [&str; 3] = [
    "SOFTWARE\\Microsoft\\Windows\\CurrentVersion\\Explorer\\RunMRU",
    "SOFTWARE\\Microsoft\\Windows\\CurrentVersion\\Explorer\\TypedPaths",
    "SOFTWARE\\Microsoft\\Internet Explorer\\TypedURLs",
];

fn scan_mru(out: &mut Vec<PrivacyItem>) {
    for key in MRU_KEYS {
        let k = match RegKey::predef(HKEY_CURRENT_USER).open_subkey(key) {
            Ok(k) => k,
            Err(_) => continue,
        };
        for name in k.enum_values().filter_map(|r| r.ok()).map(|(n, _)| n) {
            // Keep the ordering indices; only clear the actual entries.
            if name.is_empty()
                || name.eq_ignore_ascii_case("MRUList")
                || name.eq_ignore_ascii_case("MRUListEx")
            {
                continue;
            }
            out.push(PrivacyItem::RegValue {
                category: "explorer_mru",
                hive: "HKCU",
                key,
                value: name,
            });
        }
    }
}

fn scan_chromium(out: &mut Vec<PrivacyItem>) {
    let local = expand_env_percent("%LOCALAPPDATA%");
    let profiles = [
        format!("{local}\\Google\\Chrome\\User Data\\Default"),
        format!("{local}\\Microsoft\\Edge\\User Data\\Default"),
        format!("{local}\\BraveSoftware\\Brave-Browser\\User Data\\Default"),
    ];
    // History traces only — never Login Data / Cookies / Web Data.
    let files = ["history", "history-journal", "top sites", "visited links"];
    for prof in profiles {
        let dir = PathBuf::from(&prof);
        collect_files("chromium_history", &dir, &files, out);
    }
}

/// Add file items from `dir` whose name matches one of `patterns`
/// (`*.ext` suffix match or an exact name; case-insensitive).
fn collect_files(category: &'static str, dir: &PathBuf, patterns: &[&str], out: &mut Vec<PrivacyItem>) {
    let rd = match std::fs::read_dir(dir) {
        Ok(rd) => rd,
        Err(_) => return,
    };
    for entry in rd.filter_map(|e| e.ok()) {
        let path = entry.path();
        if !path.is_file() {
            continue;
        }
        let name = entry.file_name().to_string_lossy().to_ascii_lowercase();
        if patterns.iter().any(|p| matches_pattern(p, &name)) {
            let size = entry.metadata().map(|m| m.len()).unwrap_or(0);
            out.push(PrivacyItem::File { category, path, size });
        }
    }
}

fn matches_pattern(pattern: &str, name_lower: &str) -> bool {
    let p = pattern.to_ascii_lowercase();
    match p.strip_prefix("*.") {
        Some(ext) => name_lower.ends_with(&format!(".{ext}")),
        None => name_lower == p,
    }
}

/// Delete a single registry value (used when applying). HKCU only here.
pub fn delete_reg_value(key: &str, value: &str) -> Result<()> {
    let k = RegKey::predef(HKEY_CURRENT_USER).open_subkey_with_flags(key, KEY_SET_VALUE)?;
    k.delete_value(value)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pattern_suffix_and_exact() {
        assert!(matches_pattern("*.lnk", "report.lnk"));
        assert!(!matches_pattern("*.lnk", "report.txt"));
        assert!(matches_pattern("History", "history"));
        assert!(matches_pattern("Top Sites", "top sites"));
        assert!(!matches_pattern("History", "history-journal"));
    }

    #[test]
    fn item_accessors() {
        let f = PrivacyItem::File {
            category: "recent_documents",
            path: PathBuf::from("C:\\x\\a.lnk"),
            size: 42,
        };
        assert_eq!(f.size(), 42);
        assert_eq!(f.kind(), "file");
        assert_eq!(f.category(), "recent_documents");

        let r = PrivacyItem::RegValue {
            category: "explorer_mru",
            hive: "HKCU",
            key: "SOFTWARE\\X",
            value: "a".into(),
        };
        assert_eq!(r.size(), 0);
        assert_eq!(r.kind(), "registry");
        assert!(r.describe().contains("SOFTWARE\\X :: a"));
    }
}
