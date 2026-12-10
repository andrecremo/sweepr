//! Installed-programs inventory (the "uninstaller" view), read from the
//! Uninstall registry keys — the same source Windows' "Programs and Features"
//! uses. Listing is read-only; launching a program's own uninstaller is a
//! separate, explicit action the caller performs.

#![cfg(windows)]

use winreg::enums::*;
use winreg::RegKey;

use crate::error::Result;

/// Which Uninstall hive an app was found in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UninstallSource {
    Hklm,
    HklmWow,
    Hkcu,
}

impl UninstallSource {
    pub const ALL: [UninstallSource; 3] =
        [UninstallSource::Hklm, UninstallSource::HklmWow, UninstallSource::Hkcu];

    pub fn id(self) -> &'static str {
        match self {
            UninstallSource::Hklm => "hklm",
            UninstallSource::HklmWow => "hklm-wow",
            UninstallSource::Hkcu => "hkcu",
        }
    }

    pub fn from_id(s: &str) -> Option<UninstallSource> {
        UninstallSource::ALL.into_iter().find(|x| x.id().eq_ignore_ascii_case(s))
    }

    fn location(self) -> (isize, &'static str) {
        match self {
            UninstallSource::Hklm => (
                HKEY_LOCAL_MACHINE,
                "SOFTWARE\\Microsoft\\Windows\\CurrentVersion\\Uninstall",
            ),
            UninstallSource::HklmWow => (
                HKEY_LOCAL_MACHINE,
                "SOFTWARE\\WOW6432Node\\Microsoft\\Windows\\CurrentVersion\\Uninstall",
            ),
            UninstallSource::Hkcu => (
                HKEY_CURRENT_USER,
                "SOFTWARE\\Microsoft\\Windows\\CurrentVersion\\Uninstall",
            ),
        }
    }
}

/// One installed program.
#[derive(Debug, Clone)]
pub struct InstalledApp {
    /// The Uninstall subkey name (stable identifier).
    pub key_name: String,
    pub source: UninstallSource,
    pub name: String,
    pub version: Option<String>,
    pub publisher: Option<String>,
    /// EstimatedSize, in kilobytes.
    pub size_kb: Option<u64>,
    /// InstallDate as stored (often "YYYYMMDD").
    pub install_date: Option<String>,
    pub uninstall_string: Option<String>,
    pub quiet_uninstall_string: Option<String>,
    pub install_location: Option<String>,
}

impl InstalledApp {
    /// The command to run to uninstall; prefers the quiet form when asked.
    pub fn uninstall_command(&self, prefer_quiet: bool) -> Option<&str> {
        if prefer_quiet {
            self.quiet_uninstall_string
                .as_deref()
                .or(self.uninstall_string.as_deref())
        } else {
            self.uninstall_string.as_deref()
        }
    }
}

/// Enumerate installed programs, filtering out OS updates and system
/// components (matching how Programs and Features presents the list).
pub fn list_installed() -> Result<Vec<InstalledApp>> {
    let mut out = Vec::new();
    for src in UninstallSource::ALL {
        let (hive, base) = src.location();
        let root = match RegKey::predef(hive).open_subkey(base) {
            Ok(k) => k,
            Err(_) => continue,
        };
        for key_name in root.enum_keys().filter_map(|r| r.ok()) {
            let sub = match root.open_subkey(&key_name) {
                Ok(k) => k,
                Err(_) => continue,
            };

            let name = match get_sz(&sub, "DisplayName") {
                Some(n) => n,
                None => continue, // no display name -> not a user-facing program
            };
            if is_update_or_component(&sub) {
                continue;
            }

            out.push(InstalledApp {
                key_name,
                source: src,
                name,
                version: get_sz(&sub, "DisplayVersion"),
                publisher: get_sz(&sub, "Publisher"),
                size_kb: get_dword(&sub, "EstimatedSize").map(|v| v as u64),
                install_date: get_sz(&sub, "InstallDate"),
                uninstall_string: get_sz(&sub, "UninstallString"),
                quiet_uninstall_string: get_sz(&sub, "QuietUninstallString"),
                install_location: get_sz(&sub, "InstallLocation"),
            });
        }
    }
    out.sort_by(|a, b| a.name.to_ascii_lowercase().cmp(&b.name.to_ascii_lowercase()));
    Ok(out)
}

fn is_update_or_component(sub: &RegKey) -> bool {
    if get_dword(sub, "SystemComponent").unwrap_or(0) == 1 {
        return true;
    }
    if get_sz(sub, "ParentKeyName").is_some() || get_sz(sub, "ParentDisplayName").is_some() {
        return true;
    }
    matches!(
        get_sz(sub, "ReleaseType").as_deref(),
        Some("Security Update") | Some("Update") | Some("Hotfix") | Some("Update Rollup")
    )
}

fn get_sz(key: &RegKey, name: &str) -> Option<String> {
    key.get_value::<String, _>(name)
        .ok()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
}

fn get_dword(key: &RegKey, name: &str) -> Option<u32> {
    key.get_value::<u32, _>(name).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn source_id_roundtrip() {
        for s in UninstallSource::ALL {
            assert_eq!(UninstallSource::from_id(s.id()), Some(s));
        }
        assert_eq!(UninstallSource::from_id("HKLM-WOW"), Some(UninstallSource::HklmWow));
        assert_eq!(UninstallSource::from_id("???"), None);
    }

    #[test]
    fn quiet_command_falls_back_to_plain() {
        let app = InstalledApp {
            key_name: "k".into(),
            source: UninstallSource::Hkcu,
            name: "App".into(),
            version: None,
            publisher: None,
            size_kb: None,
            install_date: None,
            uninstall_string: Some("setup.exe /uninstall".into()),
            quiet_uninstall_string: None,
            install_location: None,
        };
        assert_eq!(app.uninstall_command(true), Some("setup.exe /uninstall"));
        assert_eq!(app.uninstall_command(false), Some("setup.exe /uninstall"));
    }
}
