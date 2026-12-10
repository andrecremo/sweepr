//! The scan engine: generic, rule-driven. It never deletes anything — it only
//! reports removable files. Deletion is the caller's decision (see the CLI,
//! which sends files to the Recycle Bin).

use globset::{GlobBuilder, GlobSet, GlobSetBuilder};
use std::path::{Path, PathBuf};
use walkdir::WalkDir;

use crate::error::{Error, Result};
use crate::placeholder::expand_placeholders;
use crate::rules::{Category, RulesPack};

/// One file the engine judges removable.
#[derive(Debug, Clone)]
pub struct ScanItem {
    pub path: PathBuf,
    pub size_bytes: u64,
    pub category_id: String,
    pub category_label: String,
}

/// Per-category rollup.
#[derive(Debug, Clone)]
pub struct CategorySummary {
    pub id: String,
    pub label: String,
    pub count: usize,
    pub bytes: u64,
}

/// Full result of a scan.
#[derive(Debug, Default)]
pub struct ScanReport {
    pub items: Vec<ScanItem>,
    pub total_bytes: u64,
    /// Non-fatal problems (unreadable dirs/files) encountered while walking.
    pub errors: Vec<String>,
}

impl ScanReport {
    /// Rollup grouped by category, preserving first-seen order.
    pub fn summaries(&self) -> Vec<CategorySummary> {
        let mut out: Vec<CategorySummary> = Vec::new();
        for item in &self.items {
            if let Some(s) = out.iter_mut().find(|s| s.id == item.category_id) {
                s.count += 1;
                s.bytes += item.size_bytes;
            } else {
                out.push(CategorySummary {
                    id: item.category_id.clone(),
                    label: item.category_label.clone(),
                    count: 1,
                    bytes: item.size_bytes,
                });
            }
        }
        out
    }
}

/// Scan every active category in `pack`, filtered by `only` ids (empty = all).
pub fn scan(pack: &RulesPack, only: &[String]) -> Result<ScanReport> {
    let mut report = ScanReport::default();

    // Global excludes apply to every category.
    let global_exclude = build_path_set(&pack.global_exclude)?;

    for cat in pack.active_categories(only) {
        scan_category(cat, &global_exclude, &mut report)?;
    }
    Ok(report)
}

fn scan_category(cat: &Category, global_exclude: &GlobSet, report: &mut ScanReport) -> Result<()> {
    if cat.include.is_empty() || cat.roots.is_empty() {
        return Ok(());
    }
    let include = build_name_set(&cat.include)?;
    let cat_exclude = build_path_set(&cat.exclude)?;

    for root_tpl in &cat.roots {
        let expanded = expand_placeholders(root_tpl);
        if expanded.trim().is_empty() {
            continue;
        }
        let root = PathBuf::from(&expanded);
        if !root.exists() {
            continue;
        }

        let walker = WalkDir::new(&root)
            .follow_links(false)
            .max_depth(if cat.recursive { usize::MAX } else { 1 });

        for entry in walker {
            let entry = match entry {
                Ok(e) => e,
                Err(e) => {
                    report.errors.push(e.to_string());
                    continue;
                }
            };
            if !entry.file_type().is_file() {
                continue;
            }
            let path = entry.path();
            let norm = normalize_path(path);
            if global_exclude.is_match(&norm) || cat_exclude.is_match(&norm) {
                continue;
            }
            let name = entry.file_name().to_string_lossy();
            if !include.is_match(name.as_ref()) {
                continue;
            }
            let size = entry.metadata().map(|m| m.len()).unwrap_or(0);
            report.total_bytes += size;
            report.items.push(ScanItem {
                path: path.to_path_buf(),
                size_bytes: size,
                category_id: cat.id.clone(),
                category_label: cat.label.clone(),
            });
        }
    }
    Ok(())
}

/// Normalize a path to lowercase-able, forward-slash form for glob matching.
fn normalize_path(p: &Path) -> String {
    p.to_string_lossy().replace('\\', "/")
}

/// Globset for matching file *names* (e.g. `*.tmp`). Case-insensitive.
fn build_name_set(patterns: &[String]) -> Result<GlobSet> {
    build_set(patterns)
}

/// Globset for matching full *paths* (forward-slash). `*` crosses separators,
/// so `*/temp/*` and `*recycle*` both work as substring-style path filters.
fn build_path_set(patterns: &[String]) -> Result<GlobSet> {
    build_set(patterns)
}

fn build_set(patterns: &[String]) -> Result<GlobSet> {
    let mut b = GlobSetBuilder::new();
    for p in patterns {
        let glob = GlobBuilder::new(p)
            .case_insensitive(true)
            .literal_separator(false)
            .backslash_escape(false)
            .build()
            .map_err(|source| Error::Glob {
                pattern: p.clone(),
                source,
            })?;
        b.add(glob);
    }
    b.build().map_err(|source| Error::Glob {
        pattern: "<glob set>".to_string(),
        source,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    fn unique_dir(tag: &str) -> PathBuf {
        let mut d = std::env::temp_dir();
        d.push(format!("sweepr_test_{}_{}", std::process::id(), tag));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(&d).unwrap();
        d
    }

    fn write(path: &Path, bytes: usize) {
        fs::write(path, vec![b'x'; bytes]).unwrap();
    }

    #[test]
    fn scans_includes_and_respects_exclude() {
        let dir = unique_dir("inc");
        write(&dir.join("a.tmp"), 10);
        write(&dir.join("b.log"), 20);
        write(&dir.join("keep.txt"), 99);
        let sub = dir.join("protected");
        fs::create_dir_all(&sub).unwrap();
        write(&sub.join("c.tmp"), 30);

        let pack = RulesPack {
            name: "t".into(),
            version: 1,
            global_exclude: vec!["*/protected/*".into()],
            categories: vec![Category {
                id: "temp".into(),
                label: "Temp".into(),
                enabled: true,
                roots: vec![dir.to_string_lossy().to_string()],
                include: vec!["*.tmp".into(), "*.log".into()],
                exclude: vec![],
                recursive: true,
            }],
        };

        let report = scan(&pack, &[]).unwrap();
        let names: Vec<String> = report
            .items
            .iter()
            .map(|i| i.path.file_name().unwrap().to_string_lossy().to_string())
            .collect();

        assert!(names.contains(&"a.tmp".to_string()));
        assert!(names.contains(&"b.log".to_string()));
        assert!(!names.contains(&"keep.txt".to_string()), "non-matching kept");
        assert!(!names.contains(&"c.tmp".to_string()), "excluded path skipped");
        assert_eq!(report.total_bytes, 30); // 10 + 20
        fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn non_recursive_stays_at_top_level() {
        let dir = unique_dir("flat");
        write(&dir.join("top.tmp"), 5);
        let sub = dir.join("deep");
        fs::create_dir_all(&sub).unwrap();
        write(&sub.join("nested.tmp"), 7);

        let pack = RulesPack {
            name: "t".into(),
            version: 1,
            global_exclude: vec![],
            categories: vec![Category {
                id: "temp".into(),
                label: "Temp".into(),
                enabled: true,
                roots: vec![dir.to_string_lossy().to_string()],
                include: vec!["*.tmp".into()],
                exclude: vec![],
                recursive: false,
            }],
        };

        let report = scan(&pack, &[]).unwrap();
        assert_eq!(report.items.len(), 1);
        assert_eq!(report.total_bytes, 5);
        fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn missing_root_is_ignored() {
        let pack = RulesPack {
            name: "t".into(),
            version: 1,
            global_exclude: vec![],
            categories: vec![Category {
                id: "temp".into(),
                label: "Temp".into(),
                enabled: true,
                roots: vec!["Z:/definitely/not/here/sweepr".into()],
                include: vec!["*.tmp".into()],
                exclude: vec![],
                recursive: true,
            }],
        };
        let report = scan(&pack, &[]).unwrap();
        assert!(report.items.is_empty());
    }
}
