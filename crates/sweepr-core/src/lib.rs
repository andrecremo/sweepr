//! sweepr-core — data-driven cleanup engine.
//!
//! Design: the engine is generic. *What* gets scanned and cleaned lives in
//! editable rule packs (TOML), not in code. This mirrors the data-driven
//! architecture common to maintenance suites, implemented independently here.

mod error;
mod placeholder;
mod rules;
mod engine;
#[cfg(windows)]
mod registry;
#[cfg(windows)]
mod startup;
#[cfg(windows)]
mod uninstall;
#[cfg(windows)]
mod privacy;

pub use error::{Error, Result};
pub use placeholder::expand_placeholders;
pub use rules::{Category, RulesPack};
pub use engine::{scan, ScanItem, ScanReport, CategorySummary};
#[cfg(windows)]
pub use registry::{apply_finding, scan_registry, RegAction, RegFinding, CATEGORIES as REGISTRY_CATEGORIES};
#[cfg(windows)]
pub use startup::{
    list_startup, remove_run_value, run_backup_key, set_enabled, StartupEntry, StartupSource,
};
#[cfg(windows)]
pub use uninstall::{list_installed, InstalledApp, UninstallSource};
#[cfg(windows)]
pub use privacy::{
    delete_reg_value, scan_privacy, PrivacyItem, CATEGORIES as PRIVACY_CATEGORIES,
};
