//! sweepr-gui — a small eframe/egui desktop front-end for the sweepr modules.
//!
//! The UI never blocks: every scan/apply runs on a worker thread and reports
//! back over a channel. All destructive actions go through a confirm modal, and
//! cleanups reuse the same safety as the CLI (Recycle Bin, .reg backups).
//! The interface is localized (English / Spanish / Portuguese) via `i18n`,
//! themed (dark/light), and uses Phosphor vector icons.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod i18n;

use std::sync::mpsc::{Receiver, Sender};
use std::sync::Arc;

use eframe::egui;
use egui::{Color32, FontFamily, FontId, Frame, Margin, RichText, Rounding, Stroke, TextStyle};
use egui_phosphor::regular as ph;
use i18n::Lang;
use sweepr_core::{
    delete_reg_value, list_installed, list_startup, scan, scan_privacy, scan_registry,
    set_enabled, InstalledApp, PrivacyItem, RegFinding, RulesPack, ScanReport, StartupEntry,
};

const DEFAULT_RULES: &str = include_str!("../../../rules/windows-default.toml");

// ---- palette ------------------------------------------------------------
const ACCENT: Color32 = Color32::from_rgb(96, 148, 246); // primary blue
const ACCENT_TEXT: Color32 = Color32::from_rgb(245, 248, 255);
const OK_GREEN: Color32 = Color32::from_rgb(76, 189, 140);
const WARN: Color32 = Color32::from_rgb(232, 168, 72);
const BAD: Color32 = Color32::from_rgb(224, 108, 108);
// per-module accent colours (for icons and section headers)
const C_DASH: Color32 = Color32::from_rgb(96, 148, 246); // blue
const C_DISK: Color32 = Color32::from_rgb(72, 191, 163); // teal
const C_REG: Color32 = Color32::from_rgb(167, 139, 250); // violet
const C_START: Color32 = Color32::from_rgb(245, 166, 66); // orange
const C_PRIV: Color32 = Color32::from_rgb(99, 179, 237); // sky
const C_UNINS: Color32 = Color32::from_rgb(237, 112, 112); // red
const KOFI: Color32 = Color32::from_rgb(182, 60, 54); // deep red "support" CTA
const KOFI_URL: &str = "https://ko-fi.com/V5O82C63OP";
const APP_VERSION: &str = "v1.0";

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1000.0, 640.0])
            .with_min_inner_size([780.0, 480.0])
            .with_icon(Arc::new(app_icon()))
            .with_title("sweepr"),
        ..Default::default()
    };
    eframe::run_native("sweepr", options, Box::new(|cc| Box::new(SweeprApp::new(cc))))
}

/// Load nicer fonts (Segoe UI + Consolas from Windows) and the Phosphor icons.
fn configure_fonts(ctx: &egui::Context) {
    let mut fonts = egui::FontDefinitions::default();
    egui_phosphor::add_to_fonts(&mut fonts, egui_phosphor::Variant::Regular);

    if let Ok(bytes) = std::fs::read("C:\\Windows\\Fonts\\segoeui.ttf") {
        fonts.font_data.insert("segoe".into(), egui::FontData::from_owned(bytes));
        if let Some(fam) = fonts.families.get_mut(&FontFamily::Proportional) {
            fam.insert(0, "segoe".into());
        }
    }
    if let Ok(bytes) = std::fs::read("C:\\Windows\\Fonts\\consola.ttf") {
        fonts.font_data.insert("consola".into(), egui::FontData::from_owned(bytes));
        if let Some(fam) = fonts.families.get_mut(&FontFamily::Monospace) {
            fam.insert(0, "consola".into());
        }
    }
    // CJK fallback (Microsoft YaHei) so Chinese renders; appended as a fallback.
    if let Ok(bytes) = std::fs::read("C:\\Windows\\Fonts\\msyh.ttc") {
        fonts.font_data.insert("cjk".into(), egui::FontData::from_owned(bytes));
        for fam in [FontFamily::Proportional, FontFamily::Monospace] {
            if let Some(list) = fonts.families.get_mut(&fam) {
                list.push("cjk".into());
            }
        }
    }
    ctx.set_fonts(fonts);
}

/// Apply a cohesive theme (dark or light) with accent, rounding and spacing.
fn apply_theme(ctx: &egui::Context, dark: bool) {
    let mut v = if dark { egui::Visuals::dark() } else { egui::Visuals::light() };
    v.selection.bg_fill = Color32::from_rgba_unmultiplied(96, 148, 246, 70);
    v.selection.stroke = Stroke::new(1.0_f32, ACCENT);
    v.hyperlink_color = ACCENT;
    v.window_rounding = Rounding::same(12.0);
    v.menu_rounding = Rounding::same(10.0);
    for w in [
        &mut v.widgets.inactive,
        &mut v.widgets.hovered,
        &mut v.widgets.active,
        &mut v.widgets.open,
        &mut v.widgets.noninteractive,
    ] {
        w.rounding = Rounding::same(7.0);
    }
    if dark {
        v.panel_fill = Color32::from_rgb(22, 24, 29);
        v.window_fill = Color32::from_rgb(30, 33, 40); // cards
        v.extreme_bg_color = Color32::from_rgb(16, 18, 22); // bar tracks
        v.faint_bg_color = Color32::from_rgb(41, 45, 55); // zebra stripe (distinct from cards)
        v.widgets.noninteractive.bg_fill = Color32::from_rgb(30, 33, 40);
        v.widgets.inactive.weak_bg_fill = Color32::from_rgb(42, 46, 56);
        v.widgets.hovered.weak_bg_fill = Color32::from_rgb(52, 57, 69);
    } else {
        v.panel_fill = Color32::from_rgb(237, 239, 243);
        v.window_fill = Color32::from_rgb(252, 252, 253); // cards
        v.extreme_bg_color = Color32::from_rgb(224, 227, 233); // bar tracks
        v.faint_bg_color = Color32::from_rgb(232, 235, 241); // zebra stripe (distinct from cards)
        v.widgets.noninteractive.bg_fill = Color32::from_rgb(252, 252, 253);
        v.widgets.inactive.weak_bg_fill = Color32::from_rgb(230, 233, 239);
        v.widgets.hovered.weak_bg_fill = Color32::from_rgb(222, 226, 234);
    }
    ctx.set_visuals(v);

    let mut s = (*ctx.style()).clone();
    s.spacing.item_spacing = egui::vec2(8.0, 8.0);
    s.spacing.button_padding = egui::vec2(12.0, 7.0);
    s.spacing.window_margin = Margin::same(14.0);
    // reserve a gutter for scrollbars so they never sit on top of content
    s.spacing.scroll.floating = false;
    s.spacing.scroll.bar_width = 9.0;
    s.text_styles.insert(TextStyle::Heading, FontId::new(23.0, FontFamily::Proportional));
    s.text_styles.insert(TextStyle::Body, FontId::new(14.5, FontFamily::Proportional));
    s.text_styles.insert(TextStyle::Button, FontId::new(14.5, FontFamily::Proportional));
    s.text_styles.insert(TextStyle::Small, FontId::new(12.0, FontFamily::Proportional));
    ctx.set_style(s);
}

#[derive(PartialEq, Clone, Copy)]
enum View {
    Dashboard,
    Disk,
    Registry,
    Startup,
    Privacy,
    Uninstall,
}

impl View {
    const ALL: [View; 6] = [
        View::Dashboard,
        View::Disk,
        View::Registry,
        View::Startup,
        View::Privacy,
        View::Uninstall,
    ];

    fn icon(self) -> &'static str {
        match self {
            View::Dashboard => ph::GAUGE,
            View::Disk => ph::BROOM,
            View::Registry => ph::DATABASE,
            View::Startup => ph::ROCKET_LAUNCH,
            View::Privacy => ph::EYE_SLASH,
            View::Uninstall => ph::PACKAGE,
        }
    }

    fn title(self, l: Lang) -> &'static str {
        match self {
            View::Dashboard => l.pick("One-Click", "Un clic", "Um clique", "一键", "Un clic", "Ein-Klick"),
            View::Disk => l.pick("Disk Cleanup", "Limpieza de disco", "Limpeza de disco", "磁盘清理", "Nettoyage disque", "Bereinigung"),
            View::Registry => l.pick("Registry", "Registro", "Registro", "注册表", "Registre", "Registry"),
            View::Startup => l.pick("Startup", "Inicio", "Inicialização", "启动项", "Démarrage", "Autostart"),
            View::Privacy => l.pick("Privacy", "Privacidad", "Privacidade", "隐私", "Confidentialité", "Datenschutz"),
            View::Uninstall => l.pick("Uninstall", "Desinstalar", "Desinstalar", "卸载", "Désinstaller", "Deinstallieren"),
        }
    }

    fn color(self) -> Color32 {
        match self {
            View::Dashboard => C_DASH,
            View::Disk => C_DISK,
            View::Registry => C_REG,
            View::Startup => C_START,
            View::Privacy => C_PRIV,
            View::Uninstall => C_UNINS,
        }
    }
}

enum Msg {
    Disk(ScanReport),
    Registry(Vec<RegFinding>),
    Startup(Vec<StartupEntry>),
    Privacy(Vec<PrivacyItem>),
    Uninstall(Vec<InstalledApp>),
    Dashboard {
        report: ScanReport,
        reg_findings: Vec<RegFinding>,
        startup_total: usize,
        startup_missing: usize,
    },
    Applied(String),
    Error(String),
}

/// Lightweight counters the dashboard displays after a One-Click scan.
#[derive(Clone, Copy)]
struct DashStats {
    disk_bytes: u64,
    disk_files: usize,
    reg: usize,
    startup_total: usize,
    startup_missing: usize,
}

enum Pending {
    DiskApply(Vec<sweepr_core::ScanItem>),
    RegistryApply(Vec<RegFinding>),
    PrivacyApply(Vec<PrivacyItem>),
    UninstallLaunch { name: String, command: String },
    OneClickApply(Vec<sweepr_core::ScanItem>, Vec<RegFinding>),
}

impl Pending {
    fn prompt(&self, l: Lang) -> String {
        match self {
            Pending::DiskApply(items) => {
                let b: u64 = items.iter().map(|i| i.size_bytes).sum();
                l.confirm_disk(items.len(), &fmt_bytes(b))
            }
            Pending::RegistryApply(f) => l.confirm_registry(f.len()),
            Pending::PrivacyApply(items) => l.confirm_privacy(items.len()),
            Pending::UninstallLaunch { name, .. } => l.confirm_uninstall(name),
            Pending::OneClickApply(items, findings) => {
                let b: u64 = items.iter().map(|i| i.size_bytes).sum();
                l.confirm_oneclick(items.len(), &fmt_bytes(b), findings.len())
            }
        }
    }
}

struct SweeprApp {
    view: View,
    dark: bool,
    lang: Lang,
    tx: Sender<Msg>,
    rx: Receiver<Msg>,
    busy: bool,
    status: String,
    pending: Option<Pending>,

    disk: Option<ScanReport>,
    registry: Option<Vec<RegFinding>>,
    startup: Option<Vec<StartupEntry>>,
    privacy: Option<Vec<PrivacyItem>>,
    uninstall: Option<Vec<InstalledApp>>,
    uninstall_filter: String,
    dash: Option<DashStats>,
    logo_dark: (egui::TextureHandle, egui::Vec2),
    logo_light: (egui::TextureHandle, egui::Vec2),
}

impl SweeprApp {
    fn new(cc: &eframe::CreationContext<'_>) -> Self {
        configure_fonts(&cc.egui_ctx);
        apply_theme(&cc.egui_ctx, false);
        let logo_dark = load_logo(&cc.egui_ctx, include_bytes!("../assets/logo_dark.png"), "logo_dark");
        let logo_light = load_logo(&cc.egui_ctx, include_bytes!("../assets/logo_light.png"), "logo_light");
        let (tx, rx) = std::sync::mpsc::channel();
        let lang = Lang::En;
        Self {
            view: View::Dashboard,
            dark: false,
            logo_dark,
            logo_light,
            lang,
            tx,
            rx,
            busy: false,
            status: lang.ready().to_string(),
            pending: None,
            disk: None,
            registry: None,
            startup: None,
            privacy: None,
            uninstall: None,
            uninstall_filter: String::new(),
            dash: None,
        }
    }

    fn spawn<F>(&mut self, ctx: &egui::Context, what: &str, f: F)
    where
        F: FnOnce() -> Msg + Send + 'static,
    {
        self.busy = true;
        self.status = format!("{what}…");
        let tx = self.tx.clone();
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            let msg = f();
            let _ = tx.send(msg);
            ctx.request_repaint();
        });
    }

    fn drain(&mut self) {
        let l = self.lang;
        while let Ok(msg) = self.rx.try_recv() {
            self.busy = false;
            match msg {
                Msg::Disk(r) => {
                    self.status = l.st_disk(&fmt_bytes(r.total_bytes), r.items.len());
                    self.disk = Some(r);
                }
                Msg::Registry(f) => {
                    self.status = l.st_registry(f.len());
                    self.registry = Some(f);
                }
                Msg::Startup(s) => {
                    self.status = l.st_startup(s.len());
                    self.startup = Some(s);
                }
                Msg::Privacy(p) => {
                    let b: u64 = p.iter().map(|i| i.size()).sum();
                    self.status = l.st_privacy(p.len(), &fmt_bytes(b));
                    self.privacy = Some(p);
                }
                Msg::Uninstall(a) => {
                    self.status = l.st_installed(a.len());
                    self.uninstall = Some(a);
                }
                Msg::Dashboard { report, reg_findings, startup_total, startup_missing } => {
                    self.status = l.oneclick_done().to_string();
                    self.dash = Some(DashStats {
                        disk_bytes: report.total_bytes,
                        disk_files: report.items.len(),
                        reg: reg_findings.len(),
                        startup_total,
                        startup_missing,
                    });
                    // populate the Disk and Registry tabs too, and enable "Run maintenance"
                    self.disk = Some(report);
                    self.registry = Some(reg_findings);
                }
                Msg::Applied(s) => self.status = s,
                Msg::Error(e) => self.status = l.st_error(&e),
            }
        }
    }
}

impl eframe::App for SweeprApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.drain();
        let l = self.lang;

        egui::TopBottomPanel::top("header").show(ctx, |ui| {
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                ui.add_space(16.0); // align the logo's left edge with "MODULES"
                let (tex, sz) = if self.dark { &self.logo_dark } else { &self.logo_light };
                let hgt = 56.0;
                let wid = hgt * sz.x / sz.y;
                ui.add(egui::Image::new(egui::load::SizedTexture::new(tex.id(), egui::vec2(wid, hgt))));
                // subtitle near the logo, starting around the modules divider (~210px),
                // vertically centred like the controls (outer row is Align::Center)
                let gap = (210.0 - ui.cursor().left()).max(10.0);
                ui.add_space(gap);
                ui.label(RichText::new(l.subtitle()).size(15.0).weak());
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    // drive both controls from one interaction height so they match
                    ui.spacing_mut().interact_size.y = 30.0;
                    ui.spacing_mut().button_padding = egui::vec2(10.0, 5.0);
                    let icon = if self.dark { ph::SUN } else { ph::MOON };
                    if ui
                        .add(egui::Button::new(RichText::new(icon).size(16.0)).min_size(egui::vec2(40.0, 30.0)))
                        .on_hover_text(if self.dark { l.light() } else { l.dark() })
                        .clicked()
                    {
                        self.dark = !self.dark;
                        apply_theme(ctx, self.dark);
                    }
                    egui::ComboBox::from_id_source("lang")
                        .selected_text(format!("{}  {}", ph::TRANSLATE, self.lang.name()))
                        .width(150.0)
                        .show_ui(ui, |ui| {
                            for lang in Lang::ALL {
                                ui.selectable_value(&mut self.lang, lang, lang.name());
                            }
                        });
                    if self.busy {
                        ui.spinner();
                    }
                });
            });
            ui.add_space(8.0);
        });

        egui::TopBottomPanel::bottom("status").show(ctx, |ui| {
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                ui.set_min_height(30.0); // row height so "Ready" centres with the Ko-fi button
                ui.add_space(16.0); // align with "MODULES" / the logo
                let dot = if self.busy { WARN } else { OK_GREEN };
                ui.label(RichText::new("●").size(10.0).color(dot));
                ui.label(RichText::new(&self.status).weak());
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let btn = egui::Button::new(
                        RichText::new(format!("{}  {}", ph::COFFEE, l.kofi())).color(Color32::WHITE),
                    )
                    .fill(KOFI);
                    if ui.add(btn).on_hover_text(KOFI_URL).clicked() {
                        ui.ctx().open_url(egui::OpenUrl::new_tab(KOFI_URL));
                    }
                    ui.add_space(10.0);
                    ui.label(RichText::new(APP_VERSION).small().weak());
                });
            });
            ui.add_space(4.0);
        });

        let side_col = if self.dark {
            Color32::from_rgb(18, 20, 25)
        } else {
            Color32::from_rgb(229, 231, 236)
        };
        egui::SidePanel::left("nav")
            .resizable(false)
            .exact_width(210.0)
            .frame(egui::Frame::side_top_panel(&ctx.style()).fill(side_col))
            .show(ctx, |ui| {
                ui.add_space(12.0);
                ui.horizontal(|ui| {
                    ui.add_space(16.0);
                    ui.label(RichText::new(l.modules()).small().weak());
                });
                ui.add_space(8.0);
                for view in View::ALL {
                    let selected = self.view == view;
                    if nav_item(ui, selected, view.icon(), view.title(l), view.color()) {
                        self.view = view;
                    }
                    ui.add_space(4.0);
                }
            });

        egui::CentralPanel::default()
            .frame(
                egui::Frame::central_panel(&ctx.style())
                    .inner_margin(egui::Margin { left: 22.0, right: 16.0, top: 10.0, bottom: 8.0 }),
            )
            .show(ctx, |ui| {
            ui.add_space(2.0);
            match self.view {
                View::Dashboard => self.ui_dashboard(ui, ctx),
                View::Disk => self.ui_disk(ui, ctx),
                View::Registry => self.ui_registry(ui, ctx),
                View::Startup => self.ui_startup(ui, ctx),
                View::Privacy => self.ui_privacy(ui, ctx),
                View::Uninstall => self.ui_uninstall(ui, ctx),
            }
        });

        self.show_confirm(ctx);
    }
}

impl SweeprApp {
    fn ui_dashboard(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        let l = self.lang;
        section_header(ui, View::Dashboard.icon(), l.h_dashboard(), View::Dashboard.color());
        ui.label(RichText::new(l.dash_subtitle()).weak());
        ui.add_space(12.0);

        ui.horizontal(|ui| {
            if primary(ui, &format!("{}  {}", ph::PLAY, l.scan_now()), !self.busy) {
                let tx = self.tx.clone();
                let ctx2 = ctx.clone();
                self.busy = true;
                self.status = l.oneclick_scanning().to_string();
                std::thread::spawn(move || {
                    let report = RulesPack::from_toml(DEFAULT_RULES)
                        .and_then(|p| scan(&p, &[]))
                        .unwrap_or_default();
                    let reg_findings = scan_registry(&[]).unwrap_or_default();
                    let st = list_startup().unwrap_or_default();
                    let missing = st.iter().filter(|e| !e.target_exists).count();
                    let _ = tx.send(Msg::Dashboard {
                        report,
                        reg_findings,
                        startup_total: st.len(),
                        startup_missing: missing,
                    });
                    ctx2.request_repaint();
                });
            }
            // Run everything at once (disk clean + registry fix) after a scan
            let disk_items = self.disk.as_ref().map(|r| r.items.clone()).unwrap_or_default();
            let reg_items = self.registry.clone().unwrap_or_default();
            let can_fix = self.dash.is_some() && (!disk_items.is_empty() || !reg_items.is_empty());
            if ui
                .add_enabled(
                    !self.busy && can_fix,
                    egui::Button::new(format!("{}  {}", ph::BROOM, l.run_maintenance())),
                )
                .clicked()
            {
                self.pending = Some(Pending::OneClickApply(disk_items, reg_items));
            }
        });

        ui.add_space(16.0);
        if let Some(stats) = self.dash {
            let (db, df, rg, st, stm) = (
                stats.disk_bytes,
                stats.disk_files,
                stats.reg,
                stats.startup_total,
                stats.startup_missing,
            );

            // penalties → health per category (1.0 = perfectly healthy)
            let disk_pen = (db as f32 / (50.0 * 1024.0 * 1024.0)).min(25.0);
            let reg_pen = (rg as f32 * 3.0).min(25.0);
            let st_pen = (stm as f32 * 8.0).min(25.0);
            let score = (100.0 - disk_pen - reg_pen - st_pen).clamp(0.0, 100.0);
            let (disk_h, reg_h, st_h) =
                (1.0 - disk_pen / 25.0, 1.0 - reg_pen / 25.0, 1.0 - st_pen / 25.0);

            // health score banner
            card(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.vertical(|ui| {
                        ui.label(RichText::new(l.health()).weak());
                        ui.label(
                            RichText::new(format!("{}", score as i32))
                                .size(40.0)
                                .strong()
                                .color(score_color(score)),
                        );
                    });
                    ui.add_space(14.0);
                    ui.vertical(|ui| {
                        ui.add_space(26.0);
                        bar(ui, score / 100.0, score_color(score), ui.available_width());
                        ui.add_space(4.0);
                        ui.label(RichText::new(l.health_hint(score as i32)).small().weak());
                    });
                });
            });

            ui.add_space(12.0);
            ui.columns(3, |cols| {
                tile(&mut cols[0], ph::BROOM, l.tile_disk(), &fmt_bytes(db), &l.files_count(df), ACCENT, disk_h);
                tile(&mut cols[1], ph::DATABASE, l.tile_registry(), &rg.to_string(), l.tile_orphans(), frac_color(reg_h), reg_h);
                tile(&mut cols[2], ph::ROCKET_LAUNCH, l.tile_startup(), &format!("{stm}/{st}"), l.tile_missing_total(), frac_color(st_h), st_h);
            });
            ui.add_space(12.0);
            ui.label(RichText::new(l.dash_note()).weak());
        } else {
            empty_state(ui, ph::GAUGE, l.hint_dash());
        }
    }

    fn ui_disk(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        let l = self.lang;
        section_header(ui, View::Disk.icon(), l.h_disk(), View::Disk.color());
        ui.add_space(8.0);
        ui.horizontal(|ui| {
            if primary(ui, &format!("{}  {}", ph::MAGNIFYING_GLASS, l.scan()), !self.busy) {
                let what = l.w_scan_disk();
                self.spawn(ctx, what, || {
                    match RulesPack::from_toml(DEFAULT_RULES).and_then(|p| scan(&p, &[])) {
                        Ok(r) => Msg::Disk(r),
                        Err(e) => Msg::Error(e.to_string()),
                    }
                });
            }
            let can = self.disk.as_ref().map_or(false, |r| !r.items.is_empty());
            if ui.add_enabled(!self.busy && can, egui::Button::new(format!("{}  {}", ph::TRASH, l.clean()))).clicked() {
                if let Some(r) = &self.disk {
                    self.pending = Some(Pending::DiskApply(r.items.clone()));
                }
            }
        });
        ui.add_space(12.0);

        if let Some(r) = &self.disk {
            card(ui, |ui| {
                egui::ScrollArea::both().show(ui, |ui| {
                    egui::Grid::new("disk").striped(true).num_columns(3).spacing([28.0, 6.0]).show(
                        ui,
                        |ui| {
                            head_row(ui, &[l.c_category(), l.c_files(), l.c_size()]);
                            for s in r.summaries() {
                                ui.label(s.label);
                                ui.label(s.count.to_string());
                                ui.label(fmt_bytes(s.bytes));
                                ui.end_row();
                            }
                            ui.label(RichText::new(l.c_total()).strong());
                            ui.label(RichText::new(r.items.len().to_string()).strong());
                            ui.label(RichText::new(fmt_bytes(r.total_bytes)).strong().color(ACCENT));
                            ui.end_row();
                        },
                    );
                });
            });
        } else {
            empty_state(ui, ph::BROOM, l.hint_disk());
        }
    }

    fn ui_registry(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        let l = self.lang;
        section_header(ui, View::Registry.icon(), l.h_registry(), View::Registry.color());
        ui.add_space(8.0);
        ui.horizontal(|ui| {
            if primary(ui, &format!("{}  {}", ph::MAGNIFYING_GLASS, l.scan()), !self.busy) {
                let what = l.w_scan_registry();
                self.spawn(ctx, what, || match scan_registry(&[]) {
                    Ok(f) => Msg::Registry(f),
                    Err(e) => Msg::Error(e.to_string()),
                });
            }
            let can = self.registry.as_ref().map_or(false, |f| !f.is_empty());
            if ui.add_enabled(!self.busy && can, egui::Button::new(format!("{}  {}", ph::WRENCH, l.fix()))).clicked() {
                if let Some(f) = &self.registry {
                    self.pending = Some(Pending::RegistryApply(f.clone()));
                }
            }
        });
        ui.add_space(12.0);

        if let Some(f) = &self.registry {
            if f.is_empty() {
                card(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.label(RichText::new(ph::CHECK_CIRCLE).color(OK_GREEN));
                        ui.label(RichText::new(l.registry_clean()).color(OK_GREEN));
                    });
                });
            } else {
                card(ui, |ui| {
                    egui::ScrollArea::both().show(ui, |ui| {
                        egui::Grid::new("reg").striped(true).num_columns(3).spacing([20.0, 6.0]).show(
                            ui,
                            |ui| {
                                head_row(ui, &[l.c_category(), l.c_missing(), l.c_key()]);
                                for item in f {
                                    ui.label(item.category);
                                    ui.label(trunc(&item.missing_path, 44));
                                    ui.label(trunc(&item.full_key(), 40));
                                    ui.end_row();
                                }
                            },
                        );
                    });
                });
            }
        } else {
            empty_state(ui, ph::DATABASE, l.hint_registry());
        }
    }

    fn ui_startup(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        let l = self.lang;
        section_header(ui, View::Startup.icon(), l.h_startup(), View::Startup.color());
        ui.add_space(8.0);
        if primary(ui, &format!("{}  {}", ph::MAGNIFYING_GLASS, l.scan()), !self.busy) {
            let what = l.w_read_startup();
            self.spawn(ctx, what, || match list_startup() {
                Ok(s) => Msg::Startup(s),
                Err(e) => Msg::Error(e.to_string()),
            });
        }
        ui.add_space(12.0);

        let mut toggle: Option<(usize, bool)> = None;
        if let Some(entries) = &self.startup {
            card(ui, |ui| {
                egui::ScrollArea::both().show(ui, |ui| {
                    egui::Grid::new("startup").striped(true).num_columns(4).spacing([18.0, 6.0]).show(
                        ui,
                        |ui| {
                            head_row(ui, &[l.c_name(), l.c_source(), l.c_state(), ""]);
                            for (i, e) in entries.iter().enumerate() {
                                if e.target_exists {
                                    ui.label(trunc(&e.display_name(), 28));
                                } else {
                                    ui.label(
                                        RichText::new(format!("{}  {}", ph::WARNING, trunc(&e.display_name(), 25)))
                                            .color(WARN),
                                    );
                                }
                                ui.label(RichText::new(e.source.id()).weak());
                                if e.enabled {
                                    ui.label(RichText::new(l.enabled()).color(OK_GREEN));
                                } else {
                                    ui.label(RichText::new(l.disabled()).weak());
                                }
                                let btn = if e.enabled { l.disable() } else { l.enable() };
                                if ui
                                    .add_enabled(
                                        !self.busy,
                                        egui::Button::new(btn).min_size(egui::vec2(108.0, 0.0)),
                                    )
                                    .clicked()
                                {
                                    toggle = Some((i, !e.enabled));
                                }
                                ui.end_row();
                            }
                        },
                    );
                });
            });
        } else {
            empty_state(ui, ph::ROCKET_LAUNCH, l.hint_startup());
        }

        if let Some((idx, want)) = toggle {
            if let Some(entries) = &mut self.startup {
                if let Some(e) = entries.get(idx) {
                    let (src, name, label) = (e.source, e.name.clone(), e.display_name());
                    let tx = self.tx.clone();
                    let ctx2 = ctx.clone();
                    std::thread::spawn(move || {
                        let msg = match set_enabled(src, &name, want) {
                            Ok(()) => Msg::Applied(l.toggle_done(&label, want)),
                            Err(e) => Msg::Error(l.toggle_err(&label, &e.to_string())),
                        };
                        let _ = tx.send(msg);
                        ctx2.request_repaint();
                    });
                    entries[idx].enabled = want; // optimistic
                }
            }
        }
    }

    fn ui_privacy(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        let l = self.lang;
        section_header(ui, View::Privacy.icon(), l.h_privacy(), View::Privacy.color());
        ui.add_space(8.0);
        ui.horizontal(|ui| {
            if primary(ui, &format!("{}  {}", ph::MAGNIFYING_GLASS, l.scan()), !self.busy) {
                let what = l.w_scan_privacy();
                self.spawn(ctx, what, || match scan_privacy(&[]) {
                    Ok(p) => Msg::Privacy(p),
                    Err(e) => Msg::Error(e.to_string()),
                });
            }
            let can = self.privacy.as_ref().map_or(false, |p| !p.is_empty());
            if ui.add_enabled(!self.busy && can, egui::Button::new(format!("{}  {}", ph::ERASER, l.erase()))).clicked() {
                if let Some(p) = &self.privacy {
                    self.pending = Some(Pending::PrivacyApply(p.clone()));
                }
            }
        });
        ui.add_space(12.0);

        if let Some(p) = &self.privacy {
            use std::collections::BTreeMap;
            let mut by_cat: BTreeMap<&str, (usize, u64)> = BTreeMap::new();
            for it in p {
                let e = by_cat.entry(it.category()).or_insert((0, 0));
                e.0 += 1;
                e.1 += it.size();
            }
            card(ui, |ui| {
                egui::ScrollArea::both().show(ui, |ui| {
                    egui::Grid::new("priv").striped(true).num_columns(3).spacing([28.0, 6.0]).show(ui, |ui| {
                        head_row(ui, &[l.c_category(), l.c_items(), l.c_size()]);
                        for (cat, (n, b)) in by_cat {
                            ui.label(cat);
                            ui.label(n.to_string());
                            ui.label(if b > 0 { fmt_bytes(b) } else { "-".into() });
                            ui.end_row();
                        }
                    });
                });
            });
            ui.add_space(6.0);
            ui.label(RichText::new(l.privacy_note()).small().weak());
        } else {
            empty_state(ui, ph::EYE_SLASH, l.hint_privacy());
        }
    }

    fn ui_uninstall(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        let l = self.lang;
        section_header(ui, View::Uninstall.icon(), l.h_uninstall(), View::Uninstall.color());
        ui.add_space(8.0);
        ui.horizontal(|ui| {
            if primary(ui, &format!("{}  {}", ph::ARROWS_CLOCKWISE, l.refresh()), !self.busy) {
                let what = l.w_read_installed();
                self.spawn(ctx, what, || match list_installed() {
                    Ok(a) => Msg::Uninstall(a),
                    Err(e) => Msg::Error(e.to_string()),
                });
            }
            ui.label(l.filter());
            ui.text_edit_singleline(&mut self.uninstall_filter);
        });
        ui.add_space(12.0);

        let mut launch: Option<(String, String)> = None;
        if let Some(apps) = &self.uninstall {
            let needle = self.uninstall_filter.to_ascii_lowercase();
            card(ui, |ui| {
                egui::ScrollArea::both().show(ui, |ui| {
                    egui::Grid::new("apps").striped(true).num_columns(4).spacing([18.0, 6.0]).show(
                        ui,
                        |ui| {
                            head_row(ui, &[l.c_name(), l.c_version(), l.c_size(), ""]);
                            for a in apps {
                                if !needle.is_empty() && !a.name.to_ascii_lowercase().contains(&needle) {
                                    continue;
                                }
                                ui.label(trunc(&a.name, 36));
                                ui.label(RichText::new(trunc(a.version.as_deref().unwrap_or("-"), 16)).weak());
                                ui.label(a.size_kb.map(|k| fmt_bytes(k * 1024)).unwrap_or_else(|| "-".into()));
                                let has = a.uninstall_command(false).is_some();
                                if ui.add_enabled(!self.busy && has, egui::Button::new(l.uninstall_btn())).clicked() {
                                    if let Some(c) = a.uninstall_command(false) {
                                        launch = Some((a.name.clone(), c.to_string()));
                                    }
                                }
                                ui.end_row();
                            }
                        },
                    );
                });
            });
        } else {
            empty_state(ui, ph::PACKAGE, l.hint_uninstall());
        }

        if let Some((name, command)) = launch {
            self.pending = Some(Pending::UninstallLaunch { name, command });
        }
    }

    fn show_confirm(&mut self, ctx: &egui::Context) {
        let l = self.lang;
        let Some(pending) = &self.pending else {
            return;
        };
        let prompt = pending.prompt(l);
        let mut decision: Option<bool> = None;
        egui::Window::new(RichText::new(format!("{}  {}", ph::WARNING, l.confirm())).strong())
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
            .show(ctx, |ui| {
                ui.add_space(4.0);
                ui.label(prompt);
                ui.add_space(14.0);
                ui.horizontal(|ui| {
                    if primary(ui, l.confirm(), true) {
                        decision = Some(true);
                    }
                    if ui.button(l.cancel()).clicked() {
                        decision = Some(false);
                    }
                });
            });

        match decision {
            Some(true) => {
                let pending = self.pending.take().unwrap();
                self.run_pending(ctx, pending);
            }
            Some(false) => {
                self.pending = None;
                self.status = l.cancelled().to_string();
            }
            None => {}
        }
    }

    fn run_pending(&mut self, ctx: &egui::Context, pending: Pending) {
        let l = self.lang;
        self.busy = true;
        let tx = self.tx.clone();
        let ctx2 = ctx.clone();
        self.status = l.working().to_string();
        std::thread::spawn(move || {
            let msg = match pending {
                Pending::DiskApply(items) => {
                    let (mut ok, mut freed) = (0usize, 0u64);
                    for it in &items {
                        if trash::delete(&it.path).is_ok() {
                            ok += 1;
                            freed += it.size_bytes;
                        }
                    }
                    Msg::Applied(l.applied_disk(ok, &fmt_bytes(freed)))
                }
                Pending::RegistryApply(findings) => {
                    backup_reg_keys(findings.iter().map(|f| f.full_key()));
                    let (mut ok, mut fail) = (0usize, 0usize);
                    for f in &findings {
                        match sweepr_core::apply_finding(f) {
                            Ok(()) => ok += 1,
                            Err(_) => fail += 1,
                        }
                    }
                    Msg::Applied(l.applied_registry(ok, fail))
                }
                Pending::PrivacyApply(items) => {
                    backup_reg_keys(items.iter().filter_map(|i| match i {
                        PrivacyItem::RegValue { hive, key, .. } => Some(format!("{hive}\\{key}")),
                        PrivacyItem::File { .. } => None,
                    }));
                    let (mut ok, mut freed) = (0usize, 0u64);
                    for it in &items {
                        let done = match it {
                            PrivacyItem::File { path, size, .. } => {
                                if trash::delete(path).is_ok() {
                                    freed += *size;
                                    true
                                } else {
                                    false
                                }
                            }
                            PrivacyItem::RegValue { key, value, .. } => delete_reg_value(key, value).is_ok(),
                        };
                        if done {
                            ok += 1;
                        }
                    }
                    Msg::Applied(l.applied_privacy(ok, &fmt_bytes(freed)))
                }
                Pending::UninstallLaunch { name, command } => {
                    match std::process::Command::new("cmd").args(["/C", &command]).spawn() {
                        Ok(_) => Msg::Applied(l.applied_launch(&name)),
                        Err(e) => Msg::Error(l.err_launch(&name, &e.to_string())),
                    }
                }
                Pending::OneClickApply(items, findings) => {
                    // disk → Recycle Bin
                    let (mut dok, mut freed) = (0usize, 0u64);
                    for it in &items {
                        if trash::delete(&it.path).is_ok() {
                            dok += 1;
                            freed += it.size_bytes;
                        }
                    }
                    // registry → backup, then remove
                    backup_reg_keys(findings.iter().map(|f| f.full_key()));
                    let (mut rok, mut rfail) = (0usize, 0usize);
                    for f in &findings {
                        match sweepr_core::apply_finding(f) {
                            Ok(()) => rok += 1,
                            Err(_) => rfail += 1,
                        }
                    }
                    Msg::Applied(l.applied_oneclick(dok, &fmt_bytes(freed), rok, rfail))
                }
            };
            let _ = tx.send(msg);
            ctx2.request_repaint();
        });
    }
}

// ---- small UI helpers ---------------------------------------------------

/// A sidebar navigation row: coloured icon, pill highlight + left accent bar.
fn nav_item(ui: &mut egui::Ui, selected: bool, icon: &str, label: &str, color: Color32) -> bool {
    let h = 38.0;
    let (rect, resp) =
        ui.allocate_exact_size(egui::vec2(ui.available_width(), h), egui::Sense::click());
    let rounding = Rounding::same(8.0);
    if selected {
        ui.painter().rect_filled(rect, rounding, color.gamma_multiply(0.18));
        let bar = egui::Rect::from_min_max(
            rect.left_top() + egui::vec2(0.0, 7.0),
            rect.left_bottom() + egui::vec2(3.0, -7.0),
        );
        ui.painter().rect_filled(bar, Rounding::same(2.0), color);
    } else if resp.hovered() {
        ui.painter().rect_filled(rect, rounding, ui.visuals().widgets.hovered.weak_bg_fill);
    }
    // coloured icon
    ui.painter().text(
        rect.left_center() + egui::vec2(16.0, 0.0),
        egui::Align2::LEFT_CENTER,
        icon,
        FontId::new(17.0, FontFamily::Proportional),
        color,
    );
    // label
    let label_color = if selected { ui.visuals().strong_text_color() } else { ui.visuals().text_color() };
    ui.painter().text(
        rect.left_center() + egui::vec2(44.0, 0.0),
        egui::Align2::LEFT_CENTER,
        label,
        FontId::new(15.0, FontFamily::Proportional),
        label_color,
    );
    resp.clicked()
}

/// Decode a bundled PNG into a GPU texture; returns it with its pixel size.
fn load_logo(ctx: &egui::Context, bytes: &[u8], name: &str) -> (egui::TextureHandle, egui::Vec2) {
    let img = image::load_from_memory(bytes).expect("decode logo").to_rgba8();
    let (w, h) = img.dimensions();
    let color = egui::ColorImage::from_rgba_unmultiplied([w as usize, h as usize], img.as_raw());
    let tex = ctx.load_texture(name, color, egui::TextureOptions::LINEAR);
    (tex, egui::vec2(w as f32, h as f32))
}

/// A coloured section header: module icon + title in the module's colour.
fn section_header(ui: &mut egui::Ui, icon: &str, title: &str, color: Color32) {
    ui.horizontal(|ui| {
        ui.label(RichText::new(icon).size(24.0).color(color));
        ui.add_space(3.0);
        ui.label(RichText::new(title).size(23.0).strong().color(color));
    });
}

/// Accent-filled primary button. Returns true when clicked.
fn primary(ui: &mut egui::Ui, text: &str, enabled: bool) -> bool {
    ui.add_enabled(
        enabled,
        egui::Button::new(RichText::new(text).color(ACCENT_TEXT)).fill(ACCENT),
    )
    .clicked()
}

/// A rounded, bordered content card.
fn card<R>(ui: &mut egui::Ui, add: impl FnOnce(&mut egui::Ui) -> R) {
    Frame::none()
        .fill(ui.visuals().window_fill)
        .rounding(Rounding::same(10.0))
        .inner_margin(Margin::same(14.0))
        .stroke(Stroke::new(1.0_f32, ui.visuals().widgets.noninteractive.bg_stroke.color))
        .show(ui, add);
}

/// A dashboard KPI tile with icon, value and a health meter.
fn tile(ui: &mut egui::Ui, icon: &str, title: &str, value: &str, sub: &str, value_color: Color32, health: f32) {
    Frame::none()
        .fill(ui.visuals().window_fill)
        .rounding(Rounding::same(10.0))
        .inner_margin(Margin::same(14.0))
        .stroke(Stroke::new(1.0_f32, ui.visuals().widgets.noninteractive.bg_stroke.color))
        .show(ui, |ui| {
            ui.set_min_height(104.0);
            ui.horizontal(|ui| {
                ui.label(RichText::new(icon).size(18.0).color(value_color));
                ui.label(RichText::new(title).weak());
            });
            ui.add_space(2.0);
            ui.label(RichText::new(value).size(26.0).strong().color(value_color));
            ui.label(RichText::new(sub).small().weak());
            ui.add_space(8.0);
            bar(ui, health, frac_color(health), ui.available_width());
        });
}

/// A thin rounded progress/health bar drawn with the painter.
fn bar(ui: &mut egui::Ui, frac: f32, color: Color32, width: f32) {
    let h = 7.0;
    let (rect, _) = ui.allocate_exact_size(egui::vec2(width, h), egui::Sense::hover());
    let rounding = Rounding::same(4.0);
    ui.painter().rect_filled(rect, rounding, ui.visuals().extreme_bg_color);
    let mut fill = rect;
    fill.set_width(rect.width() * frac.clamp(0.0, 1.0));
    ui.painter().rect_filled(fill, rounding, color);
}

/// A centered empty-state: big icon + hint text.
fn empty_state(ui: &mut egui::Ui, icon: &str, text: &str) {
    ui.add_space(28.0);
    ui.vertical_centered(|ui| {
        ui.label(RichText::new(icon).size(52.0).color(ui.visuals().weak_text_color()));
        ui.add_space(8.0);
        ui.label(RichText::new(text).weak());
    });
}

fn head_row(ui: &mut egui::Ui, cols: &[&str]) {
    for c in cols {
        ui.label(RichText::new(*c).strong().weak());
    }
    ui.end_row();
}

fn score_color(s: f32) -> Color32 {
    if s >= 80.0 {
        OK_GREEN
    } else if s >= 50.0 {
        WARN
    } else {
        BAD
    }
}

fn frac_color(f: f32) -> Color32 {
    if f >= 0.8 {
        OK_GREEN
    } else if f >= 0.5 {
        WARN
    } else {
        BAD
    }
}

fn backup_reg_keys(keys: impl Iterator<Item = String>) {
    use std::collections::BTreeSet;
    let set: BTreeSet<String> = keys.collect();
    if set.is_empty() {
        return;
    }
    let dir = std::env::temp_dir().join("sweepr-backups").join(timestamp());
    let _ = std::fs::create_dir_all(&dir);
    for key in set {
        let file = dir.join(format!("{}.reg", sanitize(&key)));
        let _ = std::process::Command::new("reg")
            .args(["export", &key, &file.to_string_lossy(), "/y"])
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .status();
    }
}

fn sanitize(s: &str) -> String {
    s.chars().map(|c| if c.is_ascii_alphanumeric() { c } else { '_' }).collect()
}

fn timestamp() -> String {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
        .to_string()
}

fn fmt_bytes(b: u64) -> String {
    const U: [&str; 5] = ["B", "KB", "MB", "GB", "TB"];
    let mut v = b as f64;
    let mut i = 0;
    while v >= 1024.0 && i < U.len() - 1 {
        v /= 1024.0;
        i += 1;
    }
    if i == 0 {
        format!("{b} B")
    } else {
        format!("{v:.1} {}", U[i])
    }
}

fn trunc(s: &str, max: usize) -> String {
    if s.chars().count() <= max {
        s.to_string()
    } else {
        let t: String = s.chars().take(max.saturating_sub(1)).collect();
        format!("{t}…")
    }
}

/// Build a 64×64 app icon: an accent rounded square with a white check mark.
fn app_icon() -> egui::IconData {
    let s: i32 = 64;
    let sf = s as f32;
    let rad = 13.0_f32;
    let half = 3.4_f32;
    // check-mark segments (in the 64² space)
    let seg = [((14.0, 34.0), (27.0, 47.0)), ((27.0, 47.0), (51.0, 19.0))];
    let mut rgba = vec![0u8; (s * s * 4) as usize];

    let lerp = |a: f32, b: f32, t: f32| a + (b - a) * t;
    for y in 0..s {
        for x in 0..s {
            let (fx, fy) = (x as f32 + 0.5, y as f32 + 0.5);
            // rounded-rect signed distance → coverage
            let hx = sf / 2.0;
            let qx = (fx - hx).abs() - (hx - rad);
            let qy = (fy - hx).abs() - (hx - rad);
            let outside = (qx.max(0.0).powi(2) + qy.max(0.0).powi(2)).sqrt();
            let d = outside + qx.max(qy).min(0.0) - rad;
            let cov = (0.5 - d).clamp(0.0, 1.0);
            if cov <= 0.0 {
                continue;
            }
            // vertical accent gradient
            let t = fy / sf;
            let (mut r, mut g, mut b) =
                (lerp(104.0, 58.0, t), lerp(154.0, 104.0, t), lerp(250.0, 200.0, t));
            // check mark (min distance to the two segments)
            let mut dist = f32::MAX;
            for ((ax, ay), (bx, by)) in seg {
                dist = dist.min(dist_seg(fx, fy, ax, ay, bx, by));
            }
            let mark = (1.0 - (dist - half) / 1.5).clamp(0.0, 1.0);
            if mark > 0.0 {
                r = lerp(r, 255.0, mark);
                g = lerp(g, 255.0, mark);
                b = lerp(b, 255.0, mark);
            }
            let idx = ((y * s + x) * 4) as usize;
            rgba[idx] = r as u8;
            rgba[idx + 1] = g as u8;
            rgba[idx + 2] = b as u8;
            rgba[idx + 3] = (cov * 255.0) as u8;
        }
    }
    egui::IconData { rgba, width: s as u32, height: s as u32 }
}

fn dist_seg(px: f32, py: f32, ax: f32, ay: f32, bx: f32, by: f32) -> f32 {
    let (dx, dy) = (bx - ax, by - ay);
    let len2 = dx * dx + dy * dy;
    let t = if len2 > 0.0 { (((px - ax) * dx + (py - ay) * dy) / len2).clamp(0.0, 1.0) } else { 0.0 };
    let (cx, cy) = (ax + t * dx, ay + t * dy);
    ((px - cx).powi(2) + (py - cy).powi(2)).sqrt()
}
