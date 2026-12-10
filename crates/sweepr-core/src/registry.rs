//! Windows registry cleaner: find references to files/programs that no longer
//! exist, in well-known, well-bounded locations. Read-only scanning; deletion
//! is a separate, explicit step the caller performs (with a backup first).
//!
//! Scope is deliberately conservative — we only flag an entry when we can
//! extract an *absolute* filesystem path from it and that path is missing.
//! Bare commands (`rundll32 ...`), relative tokens and non-path values are
//! left alone, so false positives stay low and nothing outside these keys is
//! ever touched.

#![cfg(windows)]

use std::path::Path;

use winreg::enums::*;
use winreg::RegKey;

use crate::error::Result;

/// What to do with a flagged entry.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RegAction {
    /// Delete a single named value inside `key_path`.
    DeleteValue,
    /// Delete the whole subkey named by `key_path`.
    DeleteKey,
}

/// One orphaned registry reference.
#[derive(Debug, Clone)]
pub struct RegFinding {
    pub category: &'static str,
    /// "HKLM" or "HKCU".
    pub hive: &'static str,
    /// Subkey path under the hive (backslash-separated).
    pub key_path: String,
    /// The value to delete, for `DeleteValue`; `None` for `DeleteKey`.
    pub value_name: Option<String>,
    /// Human-readable source (the raw command or value).
    pub detail: String,
    /// The absolute path that does not exist.
    pub missing_path: String,
    pub action: RegAction,
}

impl RegFinding {
    /// Full "HIVE\key" string, for display and `reg export`.
    pub fn full_key(&self) -> String {
        format!("{}\\{}", self.hive, self.key_path)
    }
}

const HIVES: [(&str, isize); 2] = [
    ("HKLM", HKEY_LOCAL_MACHINE),
    ("HKCU", HKEY_CURRENT_USER),
];

const RUN_KEYS: [&str; 4] = [
    "SOFTWARE\\Microsoft\\Windows\\CurrentVersion\\Run",
    "SOFTWARE\\Microsoft\\Windows\\CurrentVersion\\RunOnce",
    "SOFTWARE\\WOW6432Node\\Microsoft\\Windows\\CurrentVersion\\Run",
    "SOFTWARE\\WOW6432Node\\Microsoft\\Windows\\CurrentVersion\\RunOnce",
];

const APP_PATHS_KEYS: [&str; 2] = [
    "SOFTWARE\\Microsoft\\Windows\\CurrentVersion\\App Paths",
    "SOFTWARE\\WOW6432Node\\Microsoft\\Windows\\CurrentVersion\\App Paths",
];

const SHARED_DLLS_KEY: &str = "SOFTWARE\\Microsoft\\Windows\\CurrentVersion\\SharedDLLs";

/// The category ids this scanner understands.
pub const CATEGORIES: [&str; 3] = ["startup", "app_paths", "shared_dlls"];

fn wanted(only: &[String], id: &str) -> bool {
    only.is_empty() || only.iter().any(|o| o.eq_ignore_ascii_case(id))
}

/// Scan the registry for orphaned references. Per-key access errors are
/// swallowed (missing key / access denied) so the scan always returns what it
/// could read.
pub fn scan_registry(only: &[String]) -> Result<Vec<RegFinding>> {
    let mut out = Vec::new();
    if wanted(only, "startup") {
        scan_run(&mut out);
    }
    if wanted(only, "app_paths") {
        scan_app_paths(&mut out);
    }
    if wanted(only, "shared_dlls") {
        scan_shared_dlls(&mut out);
    }
    Ok(out)
}

fn scan_run(out: &mut Vec<RegFinding>) {
    for (hive, hkey) in HIVES {
        for sub in RUN_KEYS {
            let key = match RegKey::predef(hkey).open_subkey(sub) {
                Ok(k) => k,
                Err(_) => continue,
            };
            for name in key.enum_values().filter_map(|r| r.ok()).map(|(n, _)| n) {
                let data: String = match key.get_value(&name) {
                    Ok(s) => s,
                    Err(_) => continue, // non-string value (e.g. DWORD)
                };
                if let Some(missing) = missing_target(&data) {
                    out.push(RegFinding {
                        category: "startup",
                        hive,
                        key_path: sub.to_string(),
                        value_name: Some(name),
                        detail: data,
                        missing_path: missing,
                        action: RegAction::DeleteValue,
                    });
                }
            }
        }
    }
}

fn scan_app_paths(out: &mut Vec<RegFinding>) {
    for (hive, hkey) in HIVES {
        for base in APP_PATHS_KEYS {
            let root = match RegKey::predef(hkey).open_subkey(base) {
                Ok(k) => k,
                Err(_) => continue,
            };
            for entry in root.enum_keys().filter_map(|r| r.ok()) {
                let sub = match root.open_subkey(&entry) {
                    Ok(k) => k,
                    Err(_) => continue,
                };
                // Default value holds the executable path.
                let exe: String = match sub.get_value("") {
                    Ok(s) => s,
                    Err(_) => continue,
                };
                // The default value is a pure path, not a command line.
                if let Some(missing) = missing_direct(&exe) {
                    out.push(RegFinding {
                        category: "app_paths",
                        hive,
                        key_path: format!("{base}\\{entry}"),
                        value_name: None,
                        detail: exe,
                        missing_path: missing,
                        action: RegAction::DeleteKey,
                    });
                }
            }
        }
    }
}

fn scan_shared_dlls(out: &mut Vec<RegFinding>) {
    // HKLM only. The value NAME is the DLL path; data is a refcount.
    let key = match RegKey::predef(HKEY_LOCAL_MACHINE).open_subkey(SHARED_DLLS_KEY) {
        Ok(k) => k,
        Err(_) => return,
    };
    for name in key.enum_values().filter_map(|r| r.ok()).map(|(n, _)| n) {
        // The value NAME is itself the DLL path.
        if let Some(missing) = missing_direct(&name) {
            out.push(RegFinding {
                category: "shared_dlls",
                hive: "HKLM",
                key_path: SHARED_DLLS_KEY.to_string(),
                value_name: Some(name.clone()),
                detail: name,
                missing_path: missing,
                action: RegAction::DeleteValue,
            });
        }
    }
}

/// Apply one finding: delete the value or subkey it names. Needs write access
/// (HKLM typically requires elevation); errors are returned to the caller.
pub fn apply_finding(f: &RegFinding) -> Result<()> {
    let root = RegKey::predef(hkey_of(f.hive));
    match f.action {
        RegAction::DeleteValue => {
            let key = root.open_subkey_with_flags(&f.key_path, KEY_SET_VALUE | KEY_QUERY_VALUE)?;
            if let Some(name) = &f.value_name {
                key.delete_value(name)?;
            }
        }
        RegAction::DeleteKey => {
            let (parent, child) = split_last(&f.key_path);
            let p = root.open_subkey_with_flags(parent, KEY_ALL_ACCESS)?;
            p.delete_subkey_all(child)?;
        }
    }
    Ok(())
}

fn hkey_of(hive: &str) -> isize {
    match hive {
        "HKLM" => HKEY_LOCAL_MACHINE,
        _ => HKEY_CURRENT_USER,
    }
}

// ---- pure helpers (unit-tested) ----------------------------------------

/// If `cmd` references an absolute path that doesn't exist, return that path.
fn missing_target(cmd: &str) -> Option<String> {
    let raw = extract_target_path(cmd)?;
    let expanded = expand_env_percent(&raw);
    if looks_absolute(&expanded) && !Path::new(&expanded).exists() {
        Some(expanded)
    } else {
        None
    }
}

/// Treat the value as a plain path (App Paths default, SharedDLLs name):
/// expand env vars and flag it if it's an absolute path that doesn't exist.
fn missing_direct(value: &str) -> Option<String> {
    let p = expand_env_percent(value.trim().trim_matches('"'));
    if looks_absolute(&p) && !Path::new(&p).exists() {
        Some(p)
    } else {
        None
    }
}

/// Pull the program/file path out of a command line.
pub(crate) fn extract_target_path(cmd: &str) -> Option<String> {
    let s = cmd.trim();
    if s.is_empty() {
        return None;
    }
    if let Some(rest) = s.strip_prefix('"') {
        // Quoted: take up to the closing quote.
        return rest.find('"').map(|i| rest[..i].to_string());
    }
    // Unquoted: cut right after the first executable extension we find, so
    // paths with spaces (e.g. "C:\Program Files\...") survive intact.
    let lower = s.to_ascii_lowercase();
    let mut cut: Option<usize> = None;
    for ext in [".exe", ".dll", ".cmd", ".bat", ".com", ".scr"] {
        if let Some(i) = lower.find(ext) {
            let end = i + ext.len();
            cut = Some(cut.map_or(end, |c| c.min(end)));
        }
    }
    match cut {
        Some(end) => Some(s[..end].to_string()),
        None => s.split_whitespace().next().map(str::to_string),
    }
}

/// Expand `%VAR%` tokens from the environment; unknown vars are kept verbatim.
pub(crate) fn expand_env_percent(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut rest = s;
    while let Some(i) = rest.find('%') {
        out.push_str(&rest[..i]);
        if let Some(j) = rest[i + 1..].find('%') {
            let name = &rest[i + 1..i + 1 + j];
            if name.is_empty() {
                out.push('%');
            } else {
                match std::env::var(name) {
                    Ok(v) => out.push_str(&v),
                    Err(_) => {
                        out.push('%');
                        out.push_str(name);
                        out.push('%');
                    }
                }
            }
            rest = &rest[i + 1 + j + 1..];
        } else {
            out.push_str(&rest[i..]);
            return out;
        }
    }
    out.push_str(rest);
    out
}

/// True for `X:\...` or `X:/...` style absolute Windows paths.
pub(crate) fn looks_absolute(p: &str) -> bool {
    let b = p.as_bytes();
    b.len() >= 3 && b[1] == b':' && (b[2] == b'\\' || b[2] == b'/')
}

/// Split "a\\b\\c" into ("a\\b", "c").
fn split_last(path: &str) -> (&str, &str) {
    match path.rfind('\\') {
        Some(i) => (&path[..i], &path[i + 1..]),
        None => ("", path),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extracts_quoted_path() {
        assert_eq!(
            extract_target_path("\"C:\\Program Files\\App\\a.exe\" --run"),
            Some("C:\\Program Files\\App\\a.exe".to_string())
        );
    }

    #[test]
    fn extracts_unquoted_with_spaces_via_exe() {
        assert_eq!(
            extract_target_path("C:\\Program Files\\My App\\tool.exe /silent"),
            Some("C:\\Program Files\\My App\\tool.exe".to_string())
        );
    }

    #[test]
    fn bare_command_has_no_absolute_path() {
        // rundll32 with a relative dll arg -> extracted token is not absolute.
        let t = extract_target_path("rundll32.exe shell32.dll,Control_RunDLL").unwrap();
        assert!(!looks_absolute(&t));
    }

    #[test]
    fn expands_known_var_keeps_unknown() {
        std::env::set_var("SWEEPR_T", "C:\\X");
        assert_eq!(expand_env_percent("%SWEEPR_T%\\a"), "C:\\X\\a");
        assert_eq!(expand_env_percent("%NOPE_VAR%\\a"), "%NOPE_VAR%\\a");
    }

    #[test]
    fn absolute_detection() {
        assert!(looks_absolute("C:\\x"));
        assert!(looks_absolute("D:/y"));
        assert!(!looks_absolute("\\\\server\\share")); // UNC not treated as drive path
        assert!(!looks_absolute("app.exe"));
    }

    #[test]
    fn missing_direct_flags_only_absent_absolute() {
        // A path that cannot exist -> flagged (returned expanded).
        assert_eq!(
            missing_direct("Z:\\__sweepr_nope__\\x.dll"),
            Some("Z:\\__sweepr_nope__\\x.dll".to_string())
        );
        // Relative / bare -> never flagged.
        assert_eq!(missing_direct("app.dll"), None);
        // An existing absolute path -> not flagged. Use this test binary's path.
        let me = std::env::current_exe().unwrap();
        assert_eq!(missing_direct(&me.to_string_lossy()), None);
    }

    #[test]
    fn split_last_parent_child() {
        assert_eq!(split_last("A\\B\\C"), ("A\\B", "C"));
        assert_eq!(split_last("Solo"), ("", "Solo"));
    }
}
