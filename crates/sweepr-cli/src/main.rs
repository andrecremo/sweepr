//! sweepr — rule-driven Windows maintenance toolkit (CLI).
//!
//! Subcommands:
//!   disk      — rule-pack driven file cleanup (Recycle Bin on --apply)
//!   registry  — find orphaned registry references (backup + delete on --apply)
//!
//! Everything is dry-run by default and prompts before changing anything.

use std::io::Write;
use std::path::PathBuf;

use anyhow::{Context, Result};
use clap::{Parser, Subcommand};
use sweepr_core::{scan, RulesPack};

#[derive(Parser, Debug)]
#[command(name = "sweepr", version, about = "Rule-driven Windows maintenance toolkit")]
struct Cli {
    #[command(subcommand)]
    cmd: Cmd,
}

#[derive(Subcommand, Debug)]
enum Cmd {
    /// Disk cleanup driven by a TOML rule pack (dry-run by default).
    Disk(DiskArgs),
    /// Windows registry cleanup: orphaned references (dry-run by default).
    Registry(RegistryArgs),
    /// Manage Windows logon startup entries (list / enable / disable / remove).
    Startup(StartupArgs),
    /// One-click maintenance: disk + registry (+ startup health), one report.
    Oneclick(OneclickArgs),
    /// Installed programs: list/search, or launch a program's own uninstaller.
    Uninstall(UninstallArgs),
    /// Privacy eraser: Recent items, Explorer/IE MRUs, browser history.
    Privacy(PrivacyArgs),
}

#[derive(Parser, Debug)]
struct DiskArgs {
    /// Path to a TOML rule pack.
    #[arg(long, default_value = "rules/windows-default.toml")]
    rules: PathBuf,
    /// Only run these category ids (repeatable). Default: all enabled.
    #[arg(long = "only", value_name = "ID")]
    only: Vec<String>,
    /// List categories in the pack and exit.
    #[arg(long)]
    list: bool,
    /// Actually clean: send matched files to the Recycle Bin.
    #[arg(long)]
    apply: bool,
    /// Skip the confirmation prompt when using --apply.
    #[arg(long)]
    yes: bool,
}

#[derive(Parser, Debug)]
struct RegistryArgs {
    /// Only run these category ids: startup, app_paths, shared_dlls.
    #[arg(long = "only", value_name = "ID")]
    only: Vec<String>,
    /// List supported categories and exit.
    #[arg(long)]
    list: bool,
    /// Actually delete flagged entries (a .reg backup is written first).
    #[arg(long)]
    apply: bool,
    /// Skip the confirmation prompt when using --apply.
    #[arg(long)]
    yes: bool,
    /// Where to write .reg backups (default: ./sweepr-backups/<timestamp>).
    #[arg(long)]
    backup_dir: Option<PathBuf>,
}

#[derive(Parser, Debug)]
struct StartupArgs {
    /// The entry to act on (its name, or a shortcut's name). Required for actions.
    #[arg(long)]
    name: Option<String>,
    /// Disambiguate by source id: hklm-run, hklm-run32, hkcu-run, startup-user, startup-common.
    #[arg(long)]
    source: Option<String>,
    /// Enable the matched entry (reversible).
    #[arg(long)]
    enable: bool,
    /// Disable the matched entry (reversible; nothing is deleted).
    #[arg(long)]
    disable: bool,
    /// Remove the matched entry (registry value backed up; shortcut to Recycle Bin).
    #[arg(long)]
    remove: bool,
    /// Skip the confirmation prompt when using --remove.
    #[arg(long)]
    yes: bool,
    /// Where to write .reg backups for registry removals.
    #[arg(long)]
    backup_dir: Option<PathBuf>,
}

#[derive(Parser, Debug)]
struct OneclickArgs {
    /// Path to the disk-cleanup TOML rule pack.
    #[arg(long, default_value = "rules/windows-default.toml")]
    rules: PathBuf,
    /// Apply fixes: clean disk (Recycle Bin) + delete registry orphans (backed up).
    #[arg(long)]
    apply: bool,
    /// Skip the confirmation prompt when using --apply.
    #[arg(long)]
    yes: bool,
    /// Where to write .reg backups for registry removals.
    #[arg(long)]
    backup_dir: Option<PathBuf>,
}

#[derive(Parser, Debug)]
struct UninstallArgs {
    /// Filter the list to programs whose name contains this text.
    #[arg(long)]
    search: Option<String>,
    /// Sort order: name (default) or size.
    #[arg(long, default_value = "name")]
    sort: String,
    /// The program to uninstall (used with --run).
    #[arg(long)]
    name: Option<String>,
    /// Disambiguate by source id: hklm, hklm-wow, hkcu.
    #[arg(long)]
    source: Option<String>,
    /// Launch the matched program's own uninstaller.
    #[arg(long)]
    run: bool,
    /// Prefer the program's quiet/silent uninstall command.
    #[arg(long)]
    quiet: bool,
    /// Skip the confirmation prompt when using --run.
    #[arg(long)]
    yes: bool,
}

#[derive(Parser, Debug)]
struct PrivacyArgs {
    /// Only run these category ids: recent_documents, explorer_mru, chromium_history.
    #[arg(long = "only", value_name = "ID")]
    only: Vec<String>,
    /// List supported categories and exit.
    #[arg(long)]
    list: bool,
    /// Actually erase: files to the Recycle Bin; registry values cleared (backed up).
    #[arg(long)]
    apply: bool,
    /// Skip the confirmation prompt when using --apply.
    #[arg(long)]
    yes: bool,
    /// Where to write .reg backups for registry clears.
    #[arg(long)]
    backup_dir: Option<PathBuf>,
}

fn main() -> Result<()> {
    match Cli::parse().cmd {
        Cmd::Disk(a) => run_disk(a),
        Cmd::Registry(a) => run_registry(a),
        Cmd::Startup(a) => run_startup(a),
        Cmd::Oneclick(a) => run_oneclick(a),
        Cmd::Uninstall(a) => run_uninstall(a),
        Cmd::Privacy(a) => run_privacy(a),
    }
}

// ---- disk ---------------------------------------------------------------

fn run_disk(args: DiskArgs) -> Result<()> {
    let pack = RulesPack::load(&args.rules)
        .with_context(|| format!("loading rule pack {}", args.rules.display()))?;
    println!("Rule pack: {} (v{})\n", pack.name, pack.version);

    if args.list {
        println!("{:<20} {:<35} {:>7}", "ID", "LABEL", "STATE");
        println!("{}", "-".repeat(64));
        for c in &pack.categories {
            println!("{:<20} {:<35} {:>7}", c.id, c.label, if c.enabled { "on" } else { "off" });
        }
        return Ok(());
    }

    print!("Scanning...");
    std::io::stdout().flush().ok();
    let report = scan(&pack, &args.only).context("scan failed")?;
    println!("\r{:<40}", "Scan complete.");

    let summaries = report.summaries();
    if summaries.is_empty() {
        println!("Nothing to clean. You're tidy. ✨");
        return Ok(());
    }

    println!("\n{:<35} {:>8} {:>12}", "CATEGORY", "FILES", "SIZE");
    println!("{}", "-".repeat(57));
    for s in &summaries {
        println!("{:<35} {:>8} {:>12}", s.label, s.count, format_bytes(s.bytes));
    }
    println!("{}", "-".repeat(57));
    println!("{:<35} {:>8} {:>12}", "TOTAL", report.items.len(), format_bytes(report.total_bytes));

    report_skipped(&report.errors);

    if !args.apply {
        println!("\n(dry-run) Re-run with --apply to send these to the Recycle Bin.");
        return Ok(());
    }
    if !args.yes && !confirm(&format!(
        "Send {} file(s) ({}) to the Recycle Bin?",
        report.items.len(),
        format_bytes(report.total_bytes)
    ))? {
        println!("Aborted. Nothing was removed.");
        return Ok(());
    }

    let (mut ok, mut failed, mut freed) = (0usize, 0usize, 0u64);
    for item in &report.items {
        match trash::delete(&item.path) {
            Ok(()) => {
                ok += 1;
                freed += item.size_bytes;
            }
            Err(_) => failed += 1,
        }
    }
    println!("\nDone. Sent {ok} file(s) to the Recycle Bin, freeing {}.", format_bytes(freed));
    if failed > 0 {
        println!("{failed} file(s) could not be removed (in use or protected).");
    }
    Ok(())
}

// ---- registry -----------------------------------------------------------

#[cfg(windows)]
fn run_registry(args: RegistryArgs) -> Result<()> {
    use std::collections::BTreeSet;
    use sweepr_core::{apply_finding, scan_registry, REGISTRY_CATEGORIES};

    println!("Registry cleanup\n");
    if args.list {
        println!("Supported categories:");
        for c in REGISTRY_CATEGORIES {
            println!("  - {c}");
        }
        return Ok(());
    }

    print!("Scanning registry...");
    std::io::stdout().flush().ok();
    let findings = scan_registry(&args.only).context("registry scan failed")?;
    println!("\r{:<40}", "Scan complete.");

    if findings.is_empty() {
        println!("No orphaned references found. ✨");
        return Ok(());
    }

    // Per-category rollup.
    println!("\n{:<14} {:>7}", "CATEGORY", "COUNT");
    println!("{}", "-".repeat(22));
    for cat in REGISTRY_CATEGORIES {
        let n = findings.iter().filter(|f| f.category == cat).count();
        if n > 0 {
            println!("{:<14} {:>7}", cat, n);
        }
    }
    println!("{}", "-".repeat(22));
    println!("{:<14} {:>7}", "TOTAL", findings.len());

    // Show a sample so the user sees what would go.
    println!("\nExamples (missing target → entry):");
    for f in findings.iter().take(10) {
        let what = match &f.value_name {
            Some(v) => format!("{}\\{} [{}]", f.hive, f.key_path, v),
            None => format!("{}\\{}", f.hive, f.key_path),
        };
        println!("  - {}\n      {}", f.missing_path, what);
    }
    if findings.len() > 10 {
        println!("  ... and {} more", findings.len() - 10);
    }

    if !args.apply {
        println!("\n(dry-run) Re-run with --apply to delete these (a .reg backup is written first).");
        return Ok(());
    }

    // Backup location.
    let backup_dir = args
        .backup_dir
        .unwrap_or_else(|| PathBuf::from("sweepr-backups").join(timestamp()));
    std::fs::create_dir_all(&backup_dir)
        .with_context(|| format!("creating backup dir {}", backup_dir.display()))?;

    if !args.yes && !confirm(&format!(
        "Delete {} registry entrie(s)? A .reg backup will be written to {}",
        findings.len(),
        backup_dir.display()
    ))? {
        println!("Aborted. Nothing was changed.");
        return Ok(());
    }

    // Back up every distinct key we are about to touch, before deleting.
    let keys: BTreeSet<String> = findings.iter().map(|f| f.full_key()).collect();
    let mut backed = 0usize;
    for key in &keys {
        let file = backup_dir.join(format!("{}.reg", sanitize(key)));
        if export_key(key, &file) {
            backed += 1;
        } else {
            eprintln!("warning: could not back up {key}");
        }
    }
    println!("\nBacked up {backed}/{} key(s) to {}", keys.len(), backup_dir.display());

    // Delete.
    let (mut ok, mut failed) = (0usize, 0usize);
    let mut first_errs = Vec::new();
    for f in &findings {
        match apply_finding(f) {
            Ok(()) => ok += 1,
            Err(e) => {
                failed += 1;
                if first_errs.len() < 5 {
                    first_errs.push(format!("{}: {e}", f.full_key()));
                }
            }
        }
    }
    println!("\nDone. Removed {ok} entrie(s); {failed} failed.");
    if failed > 0 {
        println!("Failures (HKLM usually needs an elevated/Administrator prompt):");
        for e in &first_errs {
            println!("  - {e}");
        }
        println!("Restore anything by double-clicking a .reg file in the backup dir.");
    }
    Ok(())
}

#[cfg(not(windows))]
fn run_registry(_args: RegistryArgs) -> Result<()> {
    anyhow::bail!("the `registry` command is only available on Windows");
}

/// Export a registry key to a .reg file via reg.exe. Returns success.
#[cfg(windows)]
fn export_key(key: &str, file: &std::path::Path) -> bool {
    std::process::Command::new("reg")
        .args(["export", key, &file.to_string_lossy(), "/y"])
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .status()
        .map(|s| s.success())
        .unwrap_or(false)
}

#[cfg(windows)]
fn sanitize(key: &str) -> String {
    key.chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '_' })
        .collect()
}

#[cfg(windows)]
fn timestamp() -> String {
    let secs = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    secs.to_string()
}

// ---- startup ------------------------------------------------------------

#[cfg(windows)]
fn run_startup(args: StartupArgs) -> Result<()> {
    use sweepr_core::{list_startup, remove_run_value, run_backup_key, set_enabled};

    if args.enable && args.disable {
        anyhow::bail!("choose either --enable or --disable, not both");
    }
    let acting = args.enable || args.disable || args.remove;
    let entries = list_startup().context("enumerating startup entries")?;

    if !acting {
        println!("Startup entries\n");
        if entries.is_empty() {
            println!("None found.");
            return Ok(());
        }
        println!("{:<15} {:<24} {:<9} {}", "SOURCE", "NAME", "STATE", "TARGET");
        println!("{}", "-".repeat(84));
        for e in &entries {
            let state = if e.enabled { "enabled" } else { "disabled" };
            let target = e.target.clone().unwrap_or_else(|| e.command.clone());
            let miss = if e.target_exists { "" } else { "  [MISSING]" };
            println!(
                "{:<15} {:<24} {:<9} {}{}",
                e.source.id(),
                truncate(&e.display_name(), 24),
                state,
                truncate(&target, 36),
                miss
            );
        }
        println!(
            "\n{} entrie(s). Act with --name \"<name>\" + --enable/--disable/--remove (add --source to disambiguate).",
            entries.len()
        );
        return Ok(());
    }

    let name = args
        .name
        .clone()
        .context("an action needs --name \"<entry name>\"")?;
    let mut matches: Vec<&sweepr_core::StartupEntry> = entries
        .iter()
        .filter(|e| {
            e.name.eq_ignore_ascii_case(&name) || e.display_name().eq_ignore_ascii_case(&name)
        })
        .filter(|e| match &args.source {
            Some(s) => e.source.id().eq_ignore_ascii_case(s),
            None => true,
        })
        .collect();

    if matches.is_empty() {
        anyhow::bail!("no startup entry named {name:?}");
    }
    if matches.len() > 1 {
        println!("Multiple entries match {name:?}; pick one with --source:");
        for e in &matches {
            println!("  --source {:<14} ({})", e.source.id(), e.source.label());
        }
        return Ok(());
    }
    let e = matches.remove(0);

    if args.enable || args.disable {
        let want = args.enable;
        set_enabled(e.source, &e.name, want).with_context(|| {
            format!("toggling {} (HKLM entries need an elevated shell)", e.display_name())
        })?;
        println!(
            "{} is now {}.",
            e.display_name(),
            if want { "enabled" } else { "disabled" }
        );
        return Ok(());
    }

    // Remove.
    if !args.yes
        && !confirm(&format!(
            "Remove startup entry {:?} from {}?",
            e.display_name(),
            e.source.label()
        ))?
    {
        println!("Aborted. Nothing was changed.");
        return Ok(());
    }

    if let Some(key) = run_backup_key(e.source) {
        // Registry source: back up the Run key, then delete the value.
        let backup_dir = args
            .backup_dir
            .clone()
            .unwrap_or_else(|| PathBuf::from("sweepr-backups").join(timestamp()));
        std::fs::create_dir_all(&backup_dir)
            .with_context(|| format!("creating backup dir {}", backup_dir.display()))?;
        let file = backup_dir.join(format!("{}.reg", sanitize(&key)));
        if !export_key(&key, &file) {
            anyhow::bail!("backup of {key} failed; aborting without deleting");
        }
        println!("Backed up {key} to {}", file.display());
        remove_run_value(e.source, &e.name)
            .context("deleting Run value (HKLM entries need an elevated shell)")?;
        println!("Removed {} from the registry.", e.display_name());
    } else {
        // Folder source: send the shortcut to the Recycle Bin.
        trash::delete(&e.command)
            .with_context(|| format!("sending {} to the Recycle Bin", e.command))?;
        println!("Sent {} to the Recycle Bin.", e.display_name());
    }
    Ok(())
}

#[cfg(not(windows))]
fn run_startup(_args: StartupArgs) -> Result<()> {
    anyhow::bail!("the `startup` command is only available on Windows");
}

// ---- one-click ----------------------------------------------------------

#[cfg(windows)]
fn run_oneclick(args: OneclickArgs) -> Result<()> {
    use std::collections::BTreeSet;
    use sweepr_core::{apply_finding, list_startup, scan_registry};

    println!("One-Click Maintenance\n=====================\n");

    // Phase 1 — disk.
    let pack = RulesPack::load(&args.rules)
        .with_context(|| format!("loading rule pack {}", args.rules.display()))?;
    print!("[1/3] Disk cleanup scan...");
    std::io::stdout().flush().ok();
    let disk = scan(&pack, &[]).context("disk scan failed")?;
    println!("\r{:<40}", "[1/3] Disk cleanup");
    for s in disk.summaries() {
        println!("      {:<30} {:>8} {:>12}", s.label, s.count, format_bytes(s.bytes));
    }
    println!(
        "      {:<30} {:>8} {:>12}",
        "subtotal",
        disk.items.len(),
        format_bytes(disk.total_bytes)
    );

    // Phase 2 — registry.
    print!("[2/3] Registry orphan scan...");
    std::io::stdout().flush().ok();
    let findings = scan_registry(&[]).context("registry scan failed")?;
    println!("\r{:<40}", "[2/3] Registry orphans");
    println!("      {} orphaned reference(s)", findings.len());

    // Phase 3 — startup health (report-only; never auto-changed).
    let entries = list_startup().context("startup enumeration failed")?;
    let broken: Vec<_> = entries.iter().filter(|e| !e.target_exists).collect();
    println!("[3/3] Startup health");
    println!(
        "      {} entr(y/ies), {} with a missing target",
        entries.len(),
        broken.len()
    );
    for e in &broken {
        println!("      ! {} ({})", e.display_name(), e.source.id());
    }

    // Grand summary.
    println!("\nSummary:");
    println!(
        "  - Disk:     {} reclaimable in {} file(s)",
        format_bytes(disk.total_bytes),
        disk.items.len()
    );
    println!("  - Registry: {} orphaned reference(s)", findings.len());
    println!("  - Startup:  {} entr(y/ies) point to a missing target", broken.len());
    report_skipped(&disk.errors);

    if !args.apply {
        println!(
            "\n(dry-run) Re-run with --apply to clean disk + registry. Startup is only reported — toggle those yourself with `sweepr startup`."
        );
        return Ok(());
    }

    if disk.items.is_empty() && findings.is_empty() {
        println!("\nNothing to apply. ✨");
        return Ok(());
    }
    if !args.yes
        && !confirm(&format!(
            "Apply now? Send {} file(s) ({}) to the Recycle Bin and delete {} registry entrie(s) (backed up first)?",
            disk.items.len(),
            format_bytes(disk.total_bytes),
            findings.len()
        ))?
    {
        println!("Aborted. Nothing was changed.");
        return Ok(());
    }

    // Disk apply.
    let (mut dok, mut dfail, mut freed) = (0usize, 0usize, 0u64);
    for item in &disk.items {
        match trash::delete(&item.path) {
            Ok(()) => {
                dok += 1;
                freed += item.size_bytes;
            }
            Err(_) => dfail += 1,
        }
    }
    println!(
        "\nDisk: {dok} file(s) to the Recycle Bin ({} freed); {dfail} failed.",
        format_bytes(freed)
    );

    // Registry apply (backup, then delete).
    if !findings.is_empty() {
        let backup_dir = args
            .backup_dir
            .clone()
            .unwrap_or_else(|| PathBuf::from("sweepr-backups").join(timestamp()));
        std::fs::create_dir_all(&backup_dir)
            .with_context(|| format!("creating backup dir {}", backup_dir.display()))?;
        let keys: BTreeSet<String> = findings.iter().map(|f| f.full_key()).collect();
        for key in &keys {
            let file = backup_dir.join(format!("{}.reg", sanitize(key)));
            if !export_key(key, &file) {
                eprintln!("warning: backup of {key} failed");
            }
        }
        let (mut rok, mut rfail) = (0usize, 0usize);
        for f in &findings {
            match apply_finding(f) {
                Ok(()) => rok += 1,
                Err(_) => rfail += 1,
            }
        }
        println!(
            "Registry: removed {rok} entrie(s); {rfail} failed (HKLM needs elevation). Backups in {}",
            backup_dir.display()
        );
    }

    println!("\nOne-Click Maintenance complete.");
    Ok(())
}

#[cfg(not(windows))]
fn run_oneclick(_args: OneclickArgs) -> Result<()> {
    anyhow::bail!("the `oneclick` command is only available on Windows");
}

// ---- uninstall ----------------------------------------------------------

#[cfg(windows)]
fn run_uninstall(args: UninstallArgs) -> Result<()> {
    use sweepr_core::list_installed;

    let mut apps = list_installed().context("reading installed programs")?;

    // --run: launch a program's own uninstaller.
    if args.run {
        let name = args
            .name
            .clone()
            .context("--run needs --name \"<program>\"")?;
        let needle = name.to_ascii_lowercase();
        let mut matches: Vec<&sweepr_core::InstalledApp> = apps
            .iter()
            .filter(|a| {
                a.name.eq_ignore_ascii_case(&name)
                    || a.name.to_ascii_lowercase().contains(&needle)
            })
            .filter(|a| match &args.source {
                Some(s) => a.source.id().eq_ignore_ascii_case(s),
                None => true,
            })
            .collect();

        if matches.is_empty() {
            anyhow::bail!("no installed program matching {name:?}");
        }
        if matches.len() > 1 {
            println!("Multiple programs match {name:?}; narrow it down (optionally --source):");
            for a in matches.iter().take(20) {
                println!("  - {} [{}] ({})", a.name, a.version.as_deref().unwrap_or("?"), a.source.id());
            }
            return Ok(());
        }
        let app = matches.remove(0);
        let cmd = match app.uninstall_command(args.quiet) {
            Some(c) => c.to_string(),
            None => anyhow::bail!("{} has no uninstall command in the registry", app.name),
        };

        println!("Program : {}", app.name);
        println!("Command : {cmd}");
        if !args.yes
            && !confirm("Launch this uninstaller now? It will run the vendor's own removal program.")?
        {
            println!("Aborted. Nothing was launched.");
            return Ok(());
        }
        std::process::Command::new("cmd")
            .args(["/C", &cmd])
            .spawn()
            .with_context(|| "launching the uninstaller")?;
        println!("Launched. Follow the program's own uninstall steps.");
        return Ok(());
    }

    // Otherwise: list / search.
    if let Some(q) = &args.search {
        let needle = q.to_ascii_lowercase();
        apps.retain(|a| a.name.to_ascii_lowercase().contains(&needle));
    }
    if args.sort.eq_ignore_ascii_case("size") {
        apps.sort_by(|a, b| b.size_kb.unwrap_or(0).cmp(&a.size_kb.unwrap_or(0)));
    }

    println!("Installed programs\n");
    if apps.is_empty() {
        println!("None found.");
        return Ok(());
    }
    println!("{:<42} {:<16} {:>10}  {}", "NAME", "VERSION", "SIZE", "PUBLISHER");
    println!("{}", "-".repeat(96));
    let mut total_kb = 0u64;
    for a in &apps {
        total_kb += a.size_kb.unwrap_or(0);
        let size = a.size_kb.map(|kb| format_bytes(kb * 1024)).unwrap_or_else(|| "-".into());
        println!(
            "{:<42} {:<16} {:>10}  {}",
            truncate(&a.name, 42),
            truncate(a.version.as_deref().unwrap_or("-"), 16),
            size,
            truncate(a.publisher.as_deref().unwrap_or("-"), 26)
        );
    }
    println!("{}", "-".repeat(96));
    println!("{} program(s), {} on disk (where reported).", apps.len(), format_bytes(total_kb * 1024));
    println!("\nTo remove one: sweepr uninstall --name \"<program>\" --run");
    Ok(())
}

#[cfg(not(windows))]
fn run_uninstall(_args: UninstallArgs) -> Result<()> {
    anyhow::bail!("the `uninstall` command is only available on Windows");
}

// ---- privacy ------------------------------------------------------------

#[cfg(windows)]
fn run_privacy(args: PrivacyArgs) -> Result<()> {
    use std::collections::BTreeSet;
    use sweepr_core::{delete_reg_value, scan_privacy, PrivacyItem, PRIVACY_CATEGORIES};

    println!("Privacy eraser\n");
    if args.list {
        println!("Supported categories:");
        for c in PRIVACY_CATEGORIES {
            println!("  - {c}");
        }
        println!("\nNote: saved passwords, cookies and autofill are never touched.");
        return Ok(());
    }

    print!("Scanning privacy traces...");
    std::io::stdout().flush().ok();
    let items = scan_privacy(&args.only).context("privacy scan failed")?;
    println!("\r{:<40}", "Scan complete.");

    if items.is_empty() {
        println!("No traces found. ✨");
        return Ok(());
    }

    println!("\n{:<20} {:>7} {:>12}", "CATEGORY", "ITEMS", "SIZE");
    println!("{}", "-".repeat(42));
    let mut total_bytes = 0u64;
    for cat in PRIVACY_CATEGORIES {
        let group: Vec<&PrivacyItem> = items.iter().filter(|i| i.category() == cat).collect();
        if group.is_empty() {
            continue;
        }
        let bytes: u64 = group.iter().map(|i| i.size()).sum();
        total_bytes += bytes;
        let size = if bytes > 0 { format_bytes(bytes) } else { "-".into() };
        println!("{:<20} {:>7} {:>12}", cat, group.len(), size);
    }
    println!("{}", "-".repeat(42));
    println!("{:<20} {:>7} {:>12}", "TOTAL", items.len(), format_bytes(total_bytes));

    if !args.apply {
        println!(
            "\n(dry-run) Re-run with --apply (files → Recycle Bin; registry values cleared after a .reg backup)."
        );
        return Ok(());
    }

    if !args.yes
        && !confirm(&format!(
            "Erase {} trace(s) ({})? Files go to the Recycle Bin; registry values are backed up first.",
            items.len(),
            format_bytes(total_bytes)
        ))?
    {
        println!("Aborted. Nothing was changed.");
        return Ok(());
    }

    // Back up distinct registry keys first.
    let reg_keys: BTreeSet<String> = items
        .iter()
        .filter_map(|i| match i {
            PrivacyItem::RegValue { hive, key, .. } => Some(format!("{hive}\\{key}")),
            PrivacyItem::File { .. } => None,
        })
        .collect();
    if !reg_keys.is_empty() {
        let backup_dir = args
            .backup_dir
            .clone()
            .unwrap_or_else(|| PathBuf::from("sweepr-backups").join(timestamp()));
        std::fs::create_dir_all(&backup_dir)
            .with_context(|| format!("creating backup dir {}", backup_dir.display()))?;
        for key in &reg_keys {
            let file = backup_dir.join(format!("{}.reg", sanitize(key)));
            if !export_key(key, &file) {
                eprintln!("warning: backup of {key} failed");
            }
        }
        println!("Backed up {} registry key(s) to {}", reg_keys.len(), backup_dir.display());
    }

    let (mut ok, mut failed, mut freed) = (0usize, 0usize, 0u64);
    for item in &items {
        match item {
            PrivacyItem::File { path, size, .. } => match trash::delete(path) {
                Ok(()) => {
                    ok += 1;
                    freed += *size;
                }
                Err(_) => failed += 1,
            },
            PrivacyItem::RegValue { key, value, .. } => match delete_reg_value(key, value) {
                Ok(()) => ok += 1,
                Err(_) => failed += 1,
            },
        }
    }
    println!(
        "\nDone. Erased {ok} trace(s), freeing {}; {failed} failed (e.g. a browser was open).",
        format_bytes(freed)
    );
    Ok(())
}

#[cfg(not(windows))]
fn run_privacy(_args: PrivacyArgs) -> Result<()> {
    anyhow::bail!("the `privacy` command is only available on Windows");
}

// ---- shared helpers -----------------------------------------------------

fn report_skipped(errors: &[String]) {
    if errors.is_empty() {
        return;
    }
    println!("\n{} path(s) were skipped (access/IO):", errors.len());
    for e in errors.iter().take(5) {
        println!("  - {e}");
    }
    if errors.len() > 5 {
        println!("  ... and {} more", errors.len() - 5);
    }
}

fn confirm(question: &str) -> Result<bool> {
    print!("\n{question} [y/N] ");
    std::io::stdout().flush().ok();
    let mut line = String::new();
    std::io::stdin().read_line(&mut line)?;
    Ok(matches!(line.trim().to_ascii_lowercase().as_str(), "y" | "yes"))
}

#[cfg(windows)]
fn truncate(s: &str, max: usize) -> String {
    if s.chars().count() <= max {
        s.to_string()
    } else {
        let t: String = s.chars().take(max.saturating_sub(1)).collect();
        format!("{t}…")
    }
}

fn format_bytes(b: u64) -> String {
    const UNITS: [&str; 5] = ["B", "KB", "MB", "GB", "TB"];
    let mut v = b as f64;
    let mut i = 0;
    while v >= 1024.0 && i < UNITS.len() - 1 {
        v /= 1024.0;
        i += 1;
    }
    if i == 0 {
        format!("{b} B")
    } else {
        format!("{v:.1} {}", UNITS[i])
    }
}
