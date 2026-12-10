//! Startup manager: enumerate what runs at Windows logon and enable/disable or
//! remove entries.
//!
//! Sources covered: the `Run` keys (HKLM, HKLM\WOW6432Node, HKCU) and the two
//! Startup shell folders (per-user and all-users). Enable/disable is done the
//! same reversible way the Task Manager does it — via the `StartupApproved`
//! keys — so nothing is deleted when you just toggle an entry off.

#![cfg(windows)]

use std::path::{Path, PathBuf};

use winreg::enums::*;
use winreg::{RegKey, RegValue};

use crate::error::Result;
use crate::registry::{expand_env_percent, extract_target_path, looks_absolute};

/// Where a startup entry lives.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StartupSource {
    HklmRun,
    HklmRun32,
    HkcuRun,
    StartupUser,
    StartupCommon,
}

impl StartupSource {
    pub const ALL: [StartupSource; 5] = [
        StartupSource::HklmRun,
        StartupSource::HklmRun32,
        StartupSource::HkcuRun,
        StartupSource::StartupUser,
        StartupSource::StartupCommon,
    ];

    pub fn id(self) -> &'static str {
        match self {
            StartupSource::HklmRun => "hklm-run",
            StartupSource::HklmRun32 => "hklm-run32",
            StartupSource::HkcuRun => "hkcu-run",
            StartupSource::StartupUser => "startup-user",
            StartupSource::StartupCommon => "startup-common",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            StartupSource::HklmRun => "HKLM\\...\\Run",
            StartupSource::HklmRun32 => "HKLM\\WOW6432Node\\...\\Run",
            StartupSource::HkcuRun => "HKCU\\...\\Run",
            StartupSource::StartupUser => "Startup folder (user)",
            StartupSource::StartupCommon => "Startup folder (all users)",
        }
    }

    pub fn from_id(s: &str) -> Option<StartupSource> {
        StartupSource::ALL.into_iter().find(|src| src.id().eq_ignore_ascii_case(s))
    }

    fn is_registry(self) -> bool {
        matches!(
            self,
            StartupSource::HklmRun | StartupSource::HklmRun32 | StartupSource::HkcuRun
        )
    }
}

/// One startup entry.
#[derive(Debug, Clone)]
pub struct StartupEntry {
    /// Canonical identifier: the Run value name, or the shortcut filename
    /// (with extension) for folder entries. Use this for enable/disable/remove.
    pub name: String,
    pub source: StartupSource,
    /// The raw command (Run) or the shortcut's full path (folder).
    pub command: String,
    /// Extracted, expanded executable path when we could determine one.
    pub target: Option<String>,
    /// False only when `target` is an absolute path that does not exist.
    pub target_exists: bool,
    pub enabled: bool,
}

impl StartupEntry {
    /// Friendly name for display (drops a trailing .lnk/.url for folder items).
    pub fn display_name(&self) -> String {
        let lower = self.name.to_ascii_lowercase();
        for ext in [".lnk", ".url"] {
            if lower.ends_with(ext) {
                return self.name[..self.name.len() - ext.len()].to_string();
            }
        }
        self.name.clone()
    }
}

const APPROVED_BASE: &str =
    "SOFTWARE\\Microsoft\\Windows\\CurrentVersion\\Explorer\\StartupApproved";

/// (hive, Run key path) for a registry source.
fn run_location(src: StartupSource) -> Option<(isize, &'static str)> {
    match src {
        StartupSource::HklmRun => Some((
            HKEY_LOCAL_MACHINE,
            "SOFTWARE\\Microsoft\\Windows\\CurrentVersion\\Run",
        )),
        StartupSource::HklmRun32 => Some((
            HKEY_LOCAL_MACHINE,
            "SOFTWARE\\WOW6432Node\\Microsoft\\Windows\\CurrentVersion\\Run",
        )),
        StartupSource::HkcuRun => Some((
            HKEY_CURRENT_USER,
            "SOFTWARE\\Microsoft\\Windows\\CurrentVersion\\Run",
        )),
        _ => None,
    }
}

/// (hive, StartupApproved subkey) where the enabled/disabled flag lives.
fn approved_location(src: StartupSource) -> (isize, String) {
    match src {
        StartupSource::HklmRun => (HKEY_LOCAL_MACHINE, format!("{APPROVED_BASE}\\Run")),
        StartupSource::HklmRun32 => (HKEY_LOCAL_MACHINE, format!("{APPROVED_BASE}\\Run32")),
        StartupSource::HkcuRun => (HKEY_CURRENT_USER, format!("{APPROVED_BASE}\\Run")),
        StartupSource::StartupUser => {
            (HKEY_CURRENT_USER, format!("{APPROVED_BASE}\\StartupFolder"))
        }
        StartupSource::StartupCommon => {
            (HKEY_LOCAL_MACHINE, format!("{APPROVED_BASE}\\StartupFolder"))
        }
    }
}

/// The Startup shell folder path for a folder source.
fn folder_path(src: StartupSource) -> Option<PathBuf> {
    let raw = match src {
        StartupSource::StartupUser => {
            "%APPDATA%\\Microsoft\\Windows\\Start Menu\\Programs\\Startup"
        }
        StartupSource::StartupCommon => {
            "%PROGRAMDATA%\\Microsoft\\Windows\\Start Menu\\Programs\\Startup"
        }
        _ => return None,
    };
    Some(PathBuf::from(expand_env_percent(raw)))
}

/// Enumerate every startup entry across all sources.
pub fn list_startup() -> Result<Vec<StartupEntry>> {
    let mut out = Vec::new();
    for src in StartupSource::ALL {
        if src.is_registry() {
            collect_run(src, &mut out);
        } else {
            collect_folder(src, &mut out);
        }
    }
    Ok(out)
}

fn collect_run(src: StartupSource, out: &mut Vec<StartupEntry>) {
    let Some((hive, run_key)) = run_location(src) else {
        return;
    };
    let key = match RegKey::predef(hive).open_subkey(run_key) {
        Ok(k) => k,
        Err(_) => return,
    };
    for name in key.enum_values().filter_map(|r| r.ok()).map(|(n, _)| n) {
        let command: String = match key.get_value(&name) {
            Ok(s) => s,
            Err(_) => continue,
        };
        let target = extract_target_path(&command).map(|p| expand_env_percent(&p));
        let target_exists = match &target {
            Some(p) if looks_absolute(p) => Path::new(p).exists(),
            _ => true, // cannot judge a non-absolute token; don't cry wolf
        };
        let enabled = approved_enabled(src, &name);
        out.push(StartupEntry {
            name,
            source: src,
            command,
            target,
            target_exists,
            enabled,
        });
    }
}

fn collect_folder(src: StartupSource, out: &mut Vec<StartupEntry>) {
    let Some(dir) = folder_path(src) else {
        return;
    };
    let rd = match std::fs::read_dir(&dir) {
        Ok(rd) => rd,
        Err(_) => return,
    };
    for entry in rd.filter_map(|e| e.ok()) {
        let path = entry.path();
        if !path.is_file() {
            continue;
        }
        let fname = entry.file_name().to_string_lossy().to_string();
        if fname.eq_ignore_ascii_case("desktop.ini") {
            continue;
        }
        let enabled = approved_enabled(src, &fname);
        out.push(StartupEntry {
            name: fname,
            source: src,
            command: path.to_string_lossy().to_string(),
            target: Some(path.to_string_lossy().to_string()),
            target_exists: true,
            enabled,
        });
    }
}

/// Read the enabled flag from StartupApproved. Absent entry means enabled.
fn approved_enabled(src: StartupSource, name: &str) -> bool {
    let (hive, key) = approved_location(src);
    match RegKey::predef(hive).open_subkey(&key) {
        Ok(k) => match k.get_raw_value(name) {
            // First byte: bit 0 set => disabled (0x03); clear => enabled (0x02).
            Ok(v) => v.bytes.first().copied().unwrap_or(0) & 1 == 0,
            Err(_) => true,
        },
        Err(_) => true,
    }
}

/// Enable or disable an entry via StartupApproved (reversible; no deletion).
pub fn set_enabled(src: StartupSource, name: &str, enabled: bool) -> Result<()> {
    let (hive, key) = approved_location(src);
    let (approved, _) = RegKey::predef(hive).create_subkey(&key)?;
    let bytes = if enabled {
        vec![0x02u8, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]
    } else {
        let mut b = vec![0x03u8, 0, 0, 0];
        b.extend_from_slice(&filetime_now());
        b
    };
    approved.set_raw_value(
        name,
        &RegValue {
            bytes,
            vtype: REG_BINARY,
        },
    )?;
    Ok(())
}

/// Delete a Run value (registry sources only). For folder entries, the caller
/// removes the shortcut file (e.g. to the Recycle Bin).
pub fn remove_run_value(src: StartupSource, name: &str) -> Result<()> {
    if let Some((hive, run_key)) = run_location(src) {
        let key = RegKey::predef(hive).open_subkey_with_flags(run_key, KEY_SET_VALUE)?;
        key.delete_value(name)?;
    }
    Ok(())
}

/// "HKLM\\<run key>" for a registry source, for `reg export` backups.
pub fn run_backup_key(src: StartupSource) -> Option<String> {
    run_location(src).map(|(hive, k)| {
        let h = if hive == HKEY_LOCAL_MACHINE { "HKLM" } else { "HKCU" };
        format!("{h}\\{k}")
    })
}

fn filetime_now() -> [u8; 8] {
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default();
    // FILETIME: 100-ns intervals since 1601-01-01 (11_644_473_600 s before epoch).
    let intervals =
        (now.as_secs() + 11_644_473_600) * 10_000_000 + (now.subsec_nanos() as u64) / 100;
    intervals.to_le_bytes()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn source_id_roundtrip() {
        for src in StartupSource::ALL {
            assert_eq!(StartupSource::from_id(src.id()), Some(src));
        }
        assert_eq!(StartupSource::from_id("HKCU-RUN"), Some(StartupSource::HkcuRun));
        assert_eq!(StartupSource::from_id("nope"), None);
    }

    #[test]
    fn display_name_strips_shortcut_ext() {
        let e = StartupEntry {
            name: "OneDrive.lnk".into(),
            source: StartupSource::StartupUser,
            command: "C:\\x\\OneDrive.lnk".into(),
            target: None,
            target_exists: true,
            enabled: true,
        };
        assert_eq!(e.display_name(), "OneDrive");
    }

    #[test]
    fn filetime_is_eight_bytes_and_nonzero() {
        let ft = filetime_now();
        assert_eq!(ft.len(), 8);
        assert!(ft.iter().any(|&b| b != 0));
    }

    #[test]
    fn registry_sources_have_backup_key() {
        assert!(run_backup_key(StartupSource::HkcuRun).unwrap().starts_with("HKCU\\"));
        assert!(run_backup_key(StartupSource::HklmRun).unwrap().starts_with("HKLM\\"));
        assert!(run_backup_key(StartupSource::StartupUser).is_none());
    }
}
