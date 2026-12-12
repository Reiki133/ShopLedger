use crate::{data::*, ops::*, pdf, runtime};
#[path = "operations_ui.rs"]
mod operations_ui;
use chrono::{Datelike, Local, NaiveDate};
use eframe::egui::*;
use operations_ui::WorkState;
#[path = "reporting_ui.rs"]
pub(crate) mod reporting_ui;
use reporting_ui::{margin_text, Matrix, Period};
#[path = "invoice_ui.rs"]
mod invoice_ui;
use invoice_ui::WorkflowState;
#[path = "branding_ui.rs"]
mod branding_ui;
#[path = "navigation_ui.rs"]
mod navigation_ui;
#[path = "popup_ui.rs"]
mod popup_ui;
use std::path::PathBuf;
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Palette {
    ink: Color32,
    muted: Color32,
    accent: Color32,
    accent_fill: Color32,
    bg: Color32,
    card: Color32,
    inset: Color32,
    border: Color32,
    pale: Color32,
    orange: Color32,
    warning_fill: Color32,
    avatar_fill: Color32,
}
fn blend_rgb(a: [u8; 3], b: Color32, t: f32) -> Color32 {
    let t = t.clamp(0., 1.);
    Color32::from_rgb(
        (a[0] as f32 * t + b.r() as f32 * (1. - t)).round() as u8,
        (a[1] as f32 * t + b.g() as f32 * (1. - t)).round() as u8,
        (a[2] as f32 * t + b.b() as f32 * (1. - t)).round() as u8,
    )
}
fn luminance(c: Color32) -> f32 {
    (0.2126 * c.r() as f32 + 0.7152 * c.g() as f32 + 0.0722 * c.b() as f32) / 255.
}
fn on_primary(c: Color32) -> Color32 {
    if luminance(c) > 0.62 {
        Color32::from_rgb(27, 34, 31)
    } else {
        Color32::WHITE
    }
}
impl Palette {
    fn light() -> Self {
        Self {
            ink: Color32::from_rgb(30, 51, 47),
            muted: Color32::from_rgb(114, 128, 121),
            accent: Color32::from_rgb(35, 104, 79),
            accent_fill: Color32::from_rgb(35, 104, 79),
            bg: Color32::from_rgb(246, 247, 243),
            card: Color32::WHITE,
            inset: Color32::WHITE,
            border: Color32::from_rgb(227, 232, 224),
            pale: Color32::from_rgb(233, 241, 232),
            orange: Color32::from_rgb(174, 104, 48),
            warning_fill: Color32::from_rgb(251, 239, 222),
            avatar_fill: Color32::from_rgb(230, 237, 222),
        }
    }
    fn dark() -> Self {
        Self {
            ink: Color32::from_rgb(230, 237, 232),
            muted: Color32::from_rgb(154, 168, 160),
            accent: Color32::from_rgb(110, 210, 160),
            accent_fill: Color32::from_rgb(35, 104, 79),
            bg: Color32::from_rgb(18, 22, 20),
            card: Color32::from_rgb(27, 34, 31),
            inset: Color32::from_rgb(18, 22, 20),
            border: Color32::from_rgb(55, 70, 62),
            pale: Color32::from_rgb(30, 50, 42),
            orange: Color32::from_rgb(232, 164, 96),
            warning_fill: Color32::from_rgb(62, 48, 32),
            avatar_fill: Color32::from_rgb(36, 56, 44),
        }
    }
    fn custom(c: &runtime::CustomColors) -> Self {
        let card = Color32::from_rgb(c.card[0], c.card[1], c.card[2]);
        let accent = Color32::from_rgb(c.accent[0], c.accent[1], c.accent[2]);
        Self {
            ink: Color32::from_rgb(c.text[0], c.text[1], c.text[2]),
            muted: Color32::from_rgb(c.muted[0], c.muted[1], c.muted[2]),
            accent,
            accent_fill: accent,
            bg: Color32::from_rgb(c.background[0], c.background[1], c.background[2]),
            card,
            inset: card,
            border: Color32::from_rgb(c.border[0], c.border[1], c.border[2]),
            pale: Color32::from_rgb(c.selection[0], c.selection[1], c.selection[2]),
            orange: Color32::from_rgb(c.warning[0], c.warning[1], c.warning[2]),
            warning_fill: blend_rgb(c.warning, card, 0.28),
            avatar_fill: blend_rgb(c.accent, card, 0.22),
        }
    }
    fn from_appearance(a: &runtime::Appearance) -> Self {
        match a.mode.as_str() {
            "dark" => Self::dark(),
            "custom" => Self::custom(&a.custom),
            _ => Self::light(),
        }
    }
}
static PALETTE: std::sync::OnceLock<std::sync::Mutex<Palette>> = std::sync::OnceLock::new();
pub(crate) fn current_palette() -> Palette {
    *PALETTE
        .get_or_init(|| std::sync::Mutex::new(Palette::light()))
        .lock()
        .unwrap()
}
fn set_palette(p: Palette) {
    let lock = PALETTE.get_or_init(|| std::sync::Mutex::new(Palette::light()));
    *lock.lock().unwrap() = p;
}
fn ink() -> Color32 { current_palette().ink }
fn muted_color() -> Color32 { current_palette().muted }
fn accent() -> Color32 { current_palette().accent }
fn accent_fill() -> Color32 { current_palette().accent_fill }
fn bg_color() -> Color32 { current_palette().bg }
fn card_color() -> Color32 { current_palette().card }
fn border_color() -> Color32 { current_palette().border }
fn pale_color() -> Color32 { current_palette().pale }
fn orange_color() -> Color32 { current_palette().orange }
fn error_color() -> Color32 {
    if luminance(current_palette().bg) > 0.35 {
        Color32::from_rgb(175, 65, 42)
    } else {
        Color32::from_rgb(240, 120, 100)
    }
}
fn warning_fill_color() -> Color32 { current_palette().warning_fill }
fn avatar_fill_color() -> Color32 { current_palette().avatar_fill }
fn apply_appearance(ctx: &Context, appearance: &runtime::Appearance) {
    let p = Palette::from_appearance(appearance);
    set_palette(p);
    let mut style = (*ctx.style()).clone();
    style.visuals = if luminance(p.bg) < 0.35 { Visuals::dark() } else { Visuals::light() };
    style.visuals.override_text_color = Some(p.ink);
    style.visuals.hyperlink_color = p.accent;
    style.visuals.panel_fill = p.bg;
    style.visuals.window_fill = p.card;
    style.visuals.extreme_bg_color = p.inset;
    style.visuals.faint_bg_color = p.bg;
    style.visuals.code_bg_color = p.inset;
    style.visuals.warn_fg_color = p.orange;
    style.visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, p.border);
    style.visuals.widgets.noninteractive.bg_fill = p.bg;
    style.visuals.widgets.inactive.bg_fill = p.card;
    style.visuals.widgets.inactive.bg_stroke = Stroke::new(1.0_f32, p.border);
    style.visuals.widgets.hovered.bg_fill = p.pale;
    style.visuals.widgets.hovered.bg_stroke = Stroke::new(1.0_f32, p.accent_fill);
    style.visuals.widgets.active.bg_fill = p.pale;
    style.visuals.widgets.active.bg_stroke = Stroke::new(1.0_f32, p.accent_fill);
    style.visuals.widgets.open.bg_fill = p.pale;
    style.visuals.widgets.open.bg_stroke = Stroke::new(1.0_f32, p.accent_fill);
    style.visuals.selection.bg_fill = p.pale;
    style.visuals.selection.stroke = Stroke::new(1.0_f32, p.accent_fill);
    ctx.set_style(style);
}
fn appearance_color_row(ui: &mut Ui, label: &str, rgb: &mut [u8; 3]) -> bool {
    ui.horizontal(|ui| {
        ui.label(label);
        ui.color_edit_button_srgb(rgb)
    })
    .inner
    .changed()
}
#[derive(Clone)]
struct EditLine {
    desc: String,
    category: String,
    qty: i64,
    price: String,
    taxable: bool,
    hours: String,
    employee: String,
    billed_hours_override: bool,
}
impl Default for EditLine {
    fn default() -> Self {
        Self {
            desc: String::new(),
            category: "Labour".into(),
            qty: 1,
            price: String::new(),
            taxable: true,
            hours: "1.00".into(),
            employee: String::new(),
            billed_hours_override: false,
        }
    }
}
pub struct ShopApp {
    nav: navigation_ui::Navigation,
    search_groups: navigation_ui::SearchGroups,
    popup_fullscreen: bool,
    workspace_tab: usize,
    customer_tab: usize,
    settings_tab: usize,
    pending_workspace_close: bool,
    pending_workspace_close_dialog: String,
    brand_preview: branding_ui::PreviewState,
    global_query: String,
    page_queries: [String; 13],
    record: Option<crate::records::Target>,
    search_kind: String,
    brand: crate::branding::DocumentStyle,
    brand_logo_path: String,
    flow: WorkflowState,
    work: WorkState,
    d: Data,
    store: Option<Store>,
    page: usize,
    search: String,
    filter: String,
    dialog: String,
    selected: u64,
    notice: String,
    error: String,
    shot: Option<String>,
    frames: u32,
    from: String,
    to: String,
    period: usize,
    report: usize,
    journal: usize,
    customer: Customer,
    lines: Vec<EditLine>,
    invoice_customer: u64,
    invoice_vehicle: usize,
    invoice_date: String,
    due: String,
    mileage: String,
    note: String,
    discount: String,
    total_target: String,
    estimate: bool,
    method: String,
    payment: String,
    payment_date: String,
    reference: String,
    reason: String,
    expense: Expense,
    settings: Settings,
    settings_invoice_start: u64,
    item: Item,
    item_price: String,
    item_cost: String,
    jmemo: String,
    unlock: bool,
    appearance_custom: runtime::CustomColors,
}
impl ShopApp {
    pub fn new(cc: &eframe::CreationContext<'_>, shot: Option<String>) -> Self {
        Self::from_context(&cc.egui_ctx, shot)
    }
    fn from_context(ctx: &Context, shot: Option<String>) -> Self {
        let mut style = (*ctx.style()).clone();
        style.visuals = Visuals::light();
        style.visuals.override_text_color = Some(ink());
        style.visuals.panel_fill = bg_color();
        style.visuals.window_fill = card_color();
        style.visuals.extreme_bg_color = card_color();
        style.visuals.faint_bg_color = bg_color();
        style.visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, border_color());
        style.visuals.widgets.inactive.bg_fill = card_color();
        style.visuals.widgets.inactive.bg_stroke = Stroke::new(1.0_f32, border_color());
        style.visuals.widgets.hovered.bg_fill = pale_color();
        style.visuals.widgets.hovered.bg_stroke = Stroke::new(1.0_f32, accent_fill());
        style.visuals.selection.bg_fill = pale_color();
        style.visuals.selection.stroke = Stroke::new(1.0_f32, accent_fill());
        style.spacing.item_spacing = vec2(10., 10.);
        style.spacing.button_padding = vec2(14., 9.);
        style.spacing.interact_size.y = 36.;
        style
            .text_styles
            .insert(TextStyle::Body, FontId::proportional(14.));
        style
            .text_styles
            .insert(TextStyle::Button, FontId::proportional(14.));
        style
            .text_styles
            .insert(TextStyle::Heading, FontId::proportional(25.));
        ctx.set_style(style);
        let mut fonts = FontDefinitions::default();
        fonts.font_data.insert(
            "symbols".into(),
            FontData::from_static(include_bytes!("../assets/DejaVuSans.ttf")).into(),
        );
        fonts.font_data.insert(
            "document-mono".into(),
            FontData::from_static(include_bytes!("../assets/DejaVuSansMono.ttf")).into(),
        );
        fonts.families.insert(
            FontFamily::Name("document".into()),
            vec!["document-mono".into()],
        );
        fonts
            .families
            .get_mut(&FontFamily::Proportional)
            .unwrap()
            .push("symbols".into());
        ctx.set_fonts(fonts);
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
        #[cfg(test)]
        static TEST_APP_ID: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
        #[cfg(test)]
        let company_root = root.join(format!(
            "test-output/ui-{}-{}-{}",
            std::process::id(),
            Local::now().timestamp_nanos_opt().unwrap(),
            TEST_APP_ID.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
        ));
        #[cfg(not(test))]
        let company_root = root.join("data");
        let mut error = String::new();
        let companies = match runtime::Companies::load(company_root.clone()) {
            Ok(r) => r,
            Err(e) => {
                error = e;
                runtime::Companies {
                    root: company_root.clone(),
                    ..Default::default()
                }
            }
        };
        apply_appearance(ctx, &companies.appearance);
        let appearance_custom = companies.appearance.custom.clone();
        let path = companies
            .current()
            .map(|c| c.file.clone())
            .unwrap_or(company_root.join("unavailable.sqlite"));
        let (store, mut d) = match if error.is_empty() {
            Store::open(path)
        } else {
            Err(error.clone())
        } {
            Ok(s) => match s.load() {
                Ok(Some(d)) => {
                    let _ = s.backup();
                    (Some(s), d)
                }
                Ok(None) => {
                    let d = Data::demo();
                    if let Err(e) = s.save(&d) {
                        error = e
                    }
                    (Some(s), d)
                }
                Err(e) => {
                    error = e;
                    (None, Data::default())
                }
            },
            Err(e) => {
                error = e;
                (None, Data::default())
            }
        };
        #[cfg(test)]
        assert!(
            error.is_empty(),
            "UI fixture failed at {}: {}",
            company_root.display(),
            error
        );
        d.normalize();
        let settings = d.settings.clone();
        let settings_invoice_start = d.ops.invoice_start;
        let mut work = WorkState::default();
        work.companies = companies;
        work.account = d.ops.bank.clone();
        work.invoice_number = String::new();
        Self {
            nav: Default::default(),
            search_groups: Default::default(),
            popup_fullscreen: false,
            workspace_tab: 0,
            customer_tab: 0,
            settings_tab: 0,
            pending_workspace_close: false,
            pending_workspace_close_dialog: String::new(),
            brand_preview: Default::default(),
            global_query: String::new(),
            page_queries: Default::default(),
            record: None,
            search_kind: "All types".into(),
            brand: d.ops.document_style.clone(),
            brand_logo_path: String::new(),
            flow: WorkflowState::default(),
            work,
            d,
            store,
            page: 0,
            search: String::new(),
            filter: "All invoices".into(),
            dialog: String::new(),
            selected: 0,
            notice: String::new(),
            error,
            shot,
            frames: 0,
            from: format!("{}-01", Local::now().format("%Y-%m")),
            to: today(),
            period: 0,
            report: 0,
            journal: 0,
            customer: Customer::default(),
            lines: vec![EditLine::default()],
            invoice_customer: 0,
            invoice_vehicle: 0,
            invoice_date: today(),
            due: today(),
            mileage: String::new(),
            note: String::new(),
            discount: "0.00".into(),
            total_target: String::new(),
            estimate: false,
            method: "Debit".into(),
            payment: String::new(),
            payment_date: today(),
            reference: String::new(),
            reason: String::new(),
            expense: Expense {
                id: 0,
                vendor: String::new(),
                category: "Parts & supplies".into(),
                date: today(),
                due: today(),
                net: 0,
                hst: 0,
                claimable: 100,
                paid: true,
                memo: String::new(),
                voided: false,
            },
            settings,
            settings_invoice_start,
            item: Item {
                cost: 0,
                name: String::new(),
                category: "Parts".into(),
                price: 0,
                hours: 0,
                taxable: true,
            },
            item_price: String::new(),
            item_cost: String::new(),
            jmemo: String::new(),
            unlock: false,
            appearance_custom,
        }
    }
    fn commit(&mut self, action: impl FnOnce(&mut Data) -> Result<(), String>) {
        if self
            .work
            .companies
            .current()
            .map(|c| c.archived)
            .unwrap_or(false)
        {
            self.error="This company is archived and read-only. Reopen it from Companies to enter transactions.".into();
            return;
        }
        let old = self.d.clone();
        self.d.ops.allow_locked = self.unlock;
        if self.unlock {
            self.d.log("Closed-period override confirmed");
        }
        let changed = action(&mut self.d);
        self.d.ops.allow_locked = false;
        self.unlock = false;
        let result = changed.and_then(|_| {
            self.store
                .as_ref()
                .ok_or("Database unavailable".to_string())?
                .save(&self.d)
        });
        match result {
            Ok(()) => {
                self.invalidate_record_search();
                if let Some(c) = self
                    .work
                    .companies
                    .companies
                    .iter_mut()
                    .find(|c| c.id == self.work.companies.active)
                {
                    c.name = self.d.settings.shop.clone();
                    c.entity = self.d.ops.entity.clone();
                }
                if let Err(e) = self.work.companies.save() {
                    self.error = e;
                    return;
                }
                self.notice = "Saved to this computer".into();
                self.error.clear()
            }
            Err(e) => {
                self.d = old;
                self.error = e;
            }
        }
    }
    fn protect(&self, date: &str) -> bool {
        !self.d.settings.lock_date.is_empty()
            && date <= self.d.settings.lock_date.as_str()
            && !self.unlock
    }
    fn new_invoice(&mut self) {
        self.work.action.clear();
        self.work.edit_invoice = 0;
        self.work.invoice_number = String::new();
        self.work.save_draft = false;
        self.pending_workspace_close = false;
        self.pending_workspace_close_dialog.clear();
        self.invoice_customer = 0;
        self.invoice_vehicle = 0;
        self.mileage = String::new();
        self.lines = vec![EditLine::default()];
        self.invoice_date = today();
        self.due = self.d.customer_due_date(0, &self.invoice_date);
        self.note.clear();
        self.discount = "0.00".into();
        self.total_target.clear();
        self.estimate = false;
        self.error.clear();
        self.unlock = false;
        self.reset_invoice_flow();
        self.dialog = "invoice".into();
    }
    fn new_customer(&mut self) {
        self.pending_workspace_close = false;
        self.pending_workspace_close_dialog.clear();
        self.customer_tab = 0;
        self.customer = Customer::default();
        self.customer.vehicles.push(Vehicle::default());
        self.dialog = "customer".into();
        self.error.clear();
    }
    fn new_expense(&mut self) {
        self.pending_workspace_close = false;
        self.pending_workspace_close_dialog.clear();
        self.expense = Expense {
            id: 0,
            vendor: String::new(),
            category: "Parts & supplies".into(),
            date: today(),
            due: self.d.vendor_due_date("", &today()),
            net: 0,
            hst: 0,
            claimable: 100,
            paid: true,
            memo: String::new(),
            voided: false,
        };
        self.work.purchase_lines = vec![operations_ui::PurchaseEdit::default()];
        self.error.clear();
        self.unlock = false;
        self.dialog = "expense".into();
    }
    fn output(&self) -> PathBuf {
        self.store
            .as_ref()
            .map(|s| s.path.parent().unwrap().join("exports"))
            .unwrap_or(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("exports"))
    }
    fn export(&mut self) {
        let Some(dir) = self.choose_export_folder("Choose where to export records", "records") else {
            return;
        };
        match export(&self.d, &dir) {
            Ok(()) => {
                self.notice = format!(
                    "Exported CSV files and complete data to {}",
                    dir.display()
                )
            }
            Err(e) => self.error = e,
        }
    }
    fn choose_export_folder(&mut self, title: &str, prefix: &str) -> Option<PathBuf> {
        match runtime::folder_picker(title) {
            Ok(Some(folder)) => {
                self.error.clear();
                Some(folder.join(format!("shopledger-{prefix}-{}", Local::now().format("%Y-%m-%d-%H%M%S-%f"))))
            }
            Ok(None) => None,
            Err(error) => { self.error = error; None }
        }
    }
    fn save_local_backup(&mut self) {
        let Some(store) = &self.store else {
            self.error = "Database unavailable for backup".into();
            return;
        };
        match runtime::folder_picker("Choose where to save the backup") {
            Ok(Some(folder)) => match store.backup_in(&folder) {
                Ok(path) => {
                    self.error.clear();
                    self.notice = format!("Backup saved: {}", path.display());
                }
                Err(error) => self.error = error,
            },
            Ok(None) => {}
            Err(error) => self.error = error,
        }
    }
    fn export_reports(&mut self) {
        if !date_valid(&self.from) || !date_valid(&self.to) || self.from > self.to {
            self.error = "Choose valid report dates first".into();
            return;
        }
        let Some(dir) = self.choose_export_folder("Choose where to export reports", "reports") else {
            return;
        };
        match self.export_reports_to(&dir) {
            Ok(()) => self.notice = format!("Report CSVs and full records exported to {}", dir.display()),
            Err(error) => self.error = error,
        }
    }
    fn export_reports_to(&self, dir: &std::path::Path) -> Result<(), String> {
            let r = self.d.tax_summary(&self.from, &self.to);
            let (_, _, manual) = self.d.hst_activity(&self.from, &self.to);
            let instalments = cents(&self.work.instalments)?;
            let rebates = cents(&self.work.rebates)?;
            if instalments < 0 || rebates < 0 {
                return Err("Instalments and rebates cannot be negative".into());
            }
            let mut rows =
                String::from("Period start,Period end,CRA line,Description,Amount cents\r\n");
            for (line, label, amount) in [
                ("101", "Sales and other revenue", r.revenue),
                ("103", "HST collected or collectible", r.hst),
                ("104", "Adjustments added", r.added),
                ("105", "HST and adjustments", r.hst + r.added),
                ("106", "Input tax credits", r.itc),
                ("107", "Adjustments deducted", r.deducted),
                ("108", "ITCs and adjustments", r.itc + r.deducted),
                ("109", "Net before other credits", r.net),
                ("110", "Instalments", instalments),
                ("111", "Other eligible rebates", rebates),
                (
                    "NET",
                    "Net after other credits",
                    r.net - instalments - rebates,
                ),
                ("REVIEW", "Unclassified manual HST postings", manual as i64),
            ] {
                rows.push_str(&format!(
                    "{},{},{line},{label},{amount}\r\n",
                    self.from, self.to
                ));
            }
            export(&self.d, dir)?;
            std::fs::write(dir.join("hst-working-paper.csv"), rows)
                .map_err(|e| e.to_string())?;
            let text = self.monthly_kpis_csv();
            std::fs::write(dir.join("monthly-kpis.csv"), text)
                .map_err(|e| e.to_string())?;
            Ok(())
    }
    fn view_invoice(&mut self, id: u64) {
        self.workspace_tab = 0;
        self.work.account = if self.method == "Cash" {
            "Cash on hand".into()
        } else {
            self.d.ops.bank.clone()
        };
        self.selected = id;
        self.payment = self
            .d
            .invoices
            .iter()
            .find(|i| i.id == id)
            .map(|i| format!("{:.2}", self.d.balance(i) as f64 / 100.))
            .unwrap_or_default();
        self.payment_date = today();
        self.reason.clear();
        self.reference.clear();
        self.error.clear();
        self.unlock = false;
        self.dialog = "detail".into();
    }
    fn header(&mut self, ui: &mut Ui, title: &str, sub: &str, action: &str) {
        ui.horizontal(|ui| {
            ui.vertical(|ui| {
                ui.label(RichText::new(title).size(29.).strong());
                ui.add_space(2.);
                ui.label(RichText::new(sub).color(muted_color()));
            });
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if !action.is_empty() && primary(ui, action).clicked() {
                    match self.page {
                        0 | 1 => self.new_invoice(),
                        2 => self.new_customer(),
                        3 => {
                            self.item = Item {
                                cost: 0,
                                name: String::new(),
                                category: "Parts".into(),
                                price: 0,
                                hours: 0,
                                taxable: true,
                            };
                            self.item_price.clear();
                            self.item_cost.clear();
                            self.dialog = "item".into()
                        }
                        4 => self.new_expense(),
                        6 => self.export_reports(),
                        _ => self.export(),
                    }
                }
                if self.page == 0 && ui.button("+ New estimate").clicked() {
                    self.new_invoice();
                    self.estimate = true;
                }
            });
        });
        ui.add_space(22.);
    }
    fn dashboard(&mut self, ui: &mut Ui) {
        self.header(
            ui,
            "Your shop, at a glance",
            "A little clarity for a busy day.",
            "+  New invoice",
        );
        self.dashboard_quote_shortcuts(ui);
        let to = today();
        let from = format!("{}-01", &to[..7]);
        let month = Period::new("Month to date", &from, &to);
        let profit = Matrix::new(&self.d, &[month], false).totals[0];
        let outstanding = self
            .d
            .invoices
            .iter()
            .map(|i| self.d.balance(i))
            .sum::<i64>();
        let overdue = self
            .d
            .invoices
            .iter()
            .filter(|i| self.d.status(i) == "Overdue")
            .map(|i| self.d.balance(i))
            .sum::<i64>();
        let unpaid = self
            .d
            .invoices
            .iter()
            .filter(|i| self.d.balance(i) > 0)
            .count();
        ui.columns(3, |cols| {
            metric(
                &mut cols[0],
                "OUTSTANDING",
                &money(outstanding),
                &format!("{unpaid} invoices awaiting payment"),
                "↗",
                accent(),
            );
            metric(
                &mut cols[1],
                "REVENUE THIS MONTH",
                &money(profit.revenue()),
                "All posted revenue before HST",
                "↗",
                accent(),
            );
            metric(
                &mut cols[2],
                "COSTS THIS MONTH",
                &money(profit.costs()),
                "COGS and expenses, net of recoverable HST",
                "↘",
                orange_color(),
            );
        });
        ui.add_space(10.);
        ui.columns(3, |cols| {
            for (col, (label, amount, margin)) in cols.iter_mut().zip([
                ("GROSS MARGIN", profit.gross(), profit.gross_margin()),
                ("OPERATING MARGIN", profit.operating(), profit.operating_margin()),
                ("NET MARGIN", profit.net(), profit.net_margin()),
            ]) {
                metric(
                    col,
                    label,
                    &margin_text(margin),
                    &format!("{} profit", money(amount)),
                    "%",
                    if amount < 0 { orange_color() } else { accent() },
                );
            }
        });
        if ui.link("Analyze this month's margins in Profit & Loss  →").clicked() {
            self.open_pnl_period(from, to, 0);
        }
        ui.add_space(22.);
        let width = ui.available_width();
        ui.horizontal_top(|ui| {
            ui.allocate_ui_with_layout(
                vec2(width * 0.65, 290.),
                Layout::top_down(Align::Min),
                |ui| {
                    card().show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.spacing_mut().interact_size.y = 20.;
                        ui.spacing_mut().item_spacing.y = 6.;
                        ui.horizontal(|ui| {
                            ui.spacing_mut().interact_size.y = 20.;
                            ui.label(RichText::new("Revenue & costs").size(18.).strong());
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                ui.label(RichText::new("Last 6 months").color(muted_color()).size(12.));
                            });
                        });
                        ui.add_space(9.);
                        ui.horizontal(|ui| {
                            legend(ui, accent(), "Revenue");
                            legend(ui, muted_color(), "Costs");
                        });
                        self.chart(ui);
                    });
                },
            );
            ui.allocate_ui_with_layout(
                vec2(width * 0.35 - 12., 290.),
                Layout::top_down(Align::Min),
                |ui| {
                    card().show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.spacing_mut().interact_size.y = 20.;
                        ui.spacing_mut().item_spacing.y = 6.;
                        ui.spacing_mut().interact_size.y = 20.;
                        ui.label(RichText::new("Needs your attention").size(18.).strong());
                        attention(
                            ui,
                            "!",
                            &money(overdue),
                            "overdue · time for a friendly reminder",
                            orange_color(),
                        );
                        ui.separator();
                        let debtors: Vec<_> = self
                            .d
                            .customers
                            .iter()
                            .filter_map(|c| {
                                let b = self
                                    .d
                                    .invoices
                                    .iter()
                                    .filter(|i| i.customer == c.id)
                                    .map(|i| self.d.balance(i))
                                    .sum::<i64>();
                                if b > 0 {
                                    Some((c.name.clone(), b, c.id))
                                } else {
                                    None
                                }
                            })
                            .collect();
                        for (n, b, id) in debtors.iter().take(3) {
                            ui.horizontal(|ui| {
                                avatar(ui, n, 30.);
                                if ui.link(n).clicked() {
                                    self.customer = self
                                        .d
                                        .customers
                                        .iter()
                                        .find(|c| c.id == *id)
                                        .unwrap()
                                        .clone();
                                    self.customer_tab = 0;
                                    self.dialog = "customer".into()
                                }
                                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                    ui.label(RichText::new(money(*b)).strong().size(13.));
                                });
                            });
                        }
                        if ui.link("View all outstanding invoices  →").clicked() {
                            self.page = 1;
                            self.flow.list_mode = 0;
                            self.flow.document_customer = None;
                            self.flow.customer_filter.clear();
                            self.search.clear();
                            self.page_queries[1].clear();
                            self.filter = "Unpaid".into()
                        }
                    });
                },
            );
        });
        ui.add_space(20.);
        card().show(ui, |ui| {
            ui.spacing_mut().interact_size.y = 20.;
            ui.spacing_mut().item_spacing.y = 6.;
            ui.horizontal_wrapped(|ui| {
                ui.label(RichText::new("Recent invoices").size(18.).strong());
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if ui.link("View all invoices  →").clicked() {
                        self.page = 1;
                        self.flow.list_mode = 0;
                        self.flow.document_customer = None;
                        self.flow.customer_filter.clear();
                        self.search.clear();
                        self.page_queries[1].clear();
                        self.filter = "All invoices".into();
                    }
                });
            });
            ui.add_space(12.);
            self.invoice_table(ui, true);
        });
        ui.add_space(16.);
        ui.horizontal(|ui| {
            ui.label(
                RichText::new("✓  Your books stay on this computer")
                    .color(muted_color())
                    .size(12.),
            );
            ui.label(RichText::new("•").color(muted_color()));
            ui.label(
                RichText::new("CAD  ·  Ontario  ·  Regular HST method")
                    .color(muted_color())
                    .size(12.),
            );
        });
    }
    fn cost(&self, f: &str, t: &str) -> i64 {
        self.d.costs(f, t)
    }
    fn chart(&self, ui: &mut Ui) {
        let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 170.), Sense::hover());
        let p = ui.painter();
        let plot = Rect::from_min_max(r.min + vec2(58., 12.), r.max - vec2(10., 27.));
        let now = Local::now().date_naive();
        let first = now.with_day(1).unwrap().checked_sub_months(chrono::Months::new(5)).unwrap();
        let months = Period::new("", &first.to_string(), &now.to_string()).months();
        let values = Matrix::new(&self.d, &months, false).totals;
        let high = values
            .iter()
            .map(|v| v.revenue().max(v.costs()))
            .max()
            .unwrap_or_default()
            .max(10_000) as f32 * 1.25;
        let low = values.iter().map(|v| v.revenue().min(v.costs())).min().unwrap_or_default().min(0) as f32 * 1.25;
        let y_for = |amount: f32| plot.bottom() - plot.height() * (amount - low) / (high - low);
        for n in 0..4 {
            let amount = low + (high - low) * n as f32 / 3.;
            let y = y_for(amount);
            p.line_segment(
                [pos2(plot.left(), y), pos2(plot.right(), y)],
                Stroke::new(1.0_f32, border_color()),
            );
            p.text(
                pos2(plot.left() - 10., y),
                Align2::RIGHT_CENTER,
                format!("${:.1}k", amount / 100_000.),
                FontId::proportional(11.),
                muted_color(),
            );
        }
        let group = plot.width() / 6.;
        for (k, (month, value)) in months.iter().zip(values).enumerate() {
            let x = plot.left() + group * (k as f32 + 0.5);
            let bw = (group * 0.24).min(21.);
            for (dx, n, color) in [
                (-bw - 2., value.revenue(), accent()),
                (2., value.costs(), muted_color()),
            ] {
                let (zero, value) = (y_for(0.), y_for(n as f32));
                p.rect_filled(
                    Rect::from_min_max(
                        pos2(x + dx, value.min(zero)),
                        pos2(x + dx + bw, value.max(zero)),
                    ),
                    3.,
                    color,
                );
            }
            p.text(
                pos2(x, plot.bottom() + 18.),
                Align2::CENTER_CENTER,
                month.label.split_whitespace().next().unwrap_or(&month.label),
                FontId::proportional(12.),
                muted_color(),
            );
        }
    }
    fn invoice_table(&mut self, ui: &mut Ui, recent: bool) {
        let mut selected = None;
        let mut selected_record = None;
        let mut invoices = self
            .d
            .invoices
            .iter()
            .filter(|i| {
                if recent {
                    !self.d.is_estimate(i)
                } else {
                    self.matches_invoice(i)
                }
            })
            .collect::<Vec<_>>();
        invoices.sort_by(|a, b| match self.flow.invoice_sort {
            1 => a.date.cmp(&b.date).then(a.id.cmp(&b.id)),
            2 => self.d.balance(b).cmp(&self.d.balance(a)).then(b.date.cmp(&a.date)),
            3 => self.d.customer(a.customer).cmp(&self.d.customer(b.customer)).then(b.date.cmp(&a.date)),
            _ => b.date.cmp(&a.date).then(b.id.cmp(&a.id)),
        });
        if recent {
            invoices.truncate(5)
        }
        let width = ui.available_width();
        let col = [
            width * 0.12,
            width * 0.22,
            width * 0.25,
            width * 0.13,
            width * 0.13,
            width * 0.12,
        ];
        ui.horizontal(|ui| {
            for (text, w) in [
                "DOCUMENT",
                "CUSTOMER",
                "VEHICLE",
                if !recent && self.flow.list_mode == 1 {
                    "VALID THROUGH"
                } else {
                    "DATE"
                },
                "AMOUNT",
                "STATUS",
            ]
            .iter()
            .zip(col)
            {
                ui.allocate_ui(vec2(w - 10., 24.), |ui| {
                    ui.set_min_width(w - 10.);
                    ui.label(RichText::new(*text).size(10.).color(muted_color()).strong());
                });
            }
        });
        ui.separator();
        let row_height = if self.flow.invoice_compact { 30. } else { 42. };
        for i in invoices {
            ui.push_id(i.id, |ui| {
                ui.horizontal(|ui| {
                    ui.allocate_ui(vec2(col[0] - 10., row_height), |ui| {
                        ui.set_min_width(col[0] - 10.);
                        ui.set_min_height(row_height);
                        if ui
                            .link(RichText::new(&i.number).color(accent()).strong())
                            .clicked()
                        {
                            selected = Some(i.id)
                        }
                    });
                    ui.allocate_ui(vec2(col[1] - 10., row_height), |ui| {
                        ui.set_min_width(col[1] - 10.);
                        ui.set_min_height(row_height);
                        if customer_link(ui, &self.d.customer(i.customer), 14.).clicked()
                        {
                            selected_record = Some(crate::records::Target::Customer(i.customer));
                        }
                    });
                    ui.allocate_ui(vec2(col[2] - 10., row_height), |ui| {
                        ui.set_min_width(col[2] - 10.);
                        ui.set_min_height(row_height);
                        if ui.link(RichText::new(self.d.vehicle_name(i)).color(muted_color()).size(13.)).clicked() {
                            selected_record = Some(crate::records::Target::Vehicle(i.customer, i.vehicle));
                        }
                    });
                    ui.allocate_ui(vec2(col[3] - 10., row_height), |ui| {
                        ui.set_min_width(col[3] - 10.);
                        ui.set_min_height(row_height);
                        let date = if !recent && self.flow.list_mode == 1 {
                            self.d.estimate_expiry(i)
                        } else {
                            i.date.clone()
                        };
                        ui.label(RichText::new(short_date(&date)).color(muted_color()).size(12.));
                    });
                    ui.allocate_ui(vec2(col[4] - 10., row_height), |ui| {
                        ui.set_min_width(col[4] - 10.);
                        ui.set_min_height(row_height);
                        ui.label(RichText::new(money(i.total())).strong());
                    });
                    ui.allocate_ui(vec2(col[5] - 10., row_height), |ui| {
                        ui.set_min_width(col[5] - 10.);
                        ui.set_min_height(row_height);
                        badge(ui, &self.d.status(i));
                        if let Some(link) = self.d.linked_invoice(i.id) {
                            if let Some(invoice) = self.d.invoices.iter().find(|x| x.id == link) {
                                if ui
                                    .link(RichText::new(format!("{} →", invoice.number)).size(11.))
                                    .clicked()
                                {
                                    selected = Some(link);
                                }
                            }
                        }
                    });
                });
            });
            ui.separator();
        }
        if self.d.invoices.is_empty() {
            ui.label("Create your first invoice to start the books.");
        }
        if let Some(target) = selected_record {
            self.open_record(target, false);
        } else if let Some(id) = selected {
            self.view_invoice(id)
        }
    }
    fn matches_invoice(&self, i: &Invoice) -> bool {
        self.document_visible(i)
            && wild_match(
                &self.search,
                &format!(
                    "{} {} {} {} {} {} {}",
                    i.number,
                    self.d.customer(i.customer),
                    self.d.vehicle_name(i),
                    i.mileage,
                    i.note,
                    money(i.total()),
                    self.d
                        .customers
                        .iter()
                        .find(|c| c.id == i.customer)
                        .and_then(|c| c.vehicles.get(i.vehicle))
                        .map(|v| format!("{} {}", v.vin, v.plate))
                        .unwrap_or_default()
                ),
            )
    }
    fn invoices(&mut self, ui: &mut Ui) {
        self.documents_workspace(ui);
    }
    fn customers(&mut self, ui: &mut Ui) {
        self.header(
            ui,
            "Customers & vehicles",
            "Every customer. Every vehicle. The whole service story.",
            "+  New customer",
        );
        ui.horizontal_wrapped(|ui| {
            ui.label("Show");
            for (index, label) in ["All customers", "Open balances", "With vehicles"]
                .iter()
                .enumerate()
            {
                ui.selectable_value(&mut self.flow.customer_filter_mode, index, *label);
            }
            ui.separator();
            ui.label("Sort");
            ComboBox::from_id_salt("customer_sort")
                .selected_text(["Name A–Z", "Balance high", "Recent activity"][self.flow.customer_sort.min(2)])
                .show_ui(ui, |ui| {
                    for (index, label) in ["Name A–Z", "Balance high", "Recent activity"].iter().enumerate() {
                        ui.selectable_value(&mut self.flow.customer_sort, index, *label);
                    }
                });
            ui.checkbox(&mut self.flow.customer_compact, "Compact cards");
        });
        let mut list = self
            .d
            .customers
            .iter()
            .filter(|c| {
                (self.flow.customer_filter_mode != 1 || self.d.customer_due(c.id) > 0)
                    && (self.flow.customer_filter_mode != 2 || !c.vehicles.is_empty())
                    && wild_match(
                        &self.search,
                        &format!(
                            "{} {} {} {:?}",
                            c.name,
                            c.phone,
                            c.email,
                            c.vehicles
                                .iter()
                                .map(|v| format!("{} {} {}", v.name, v.vin, v.plate))
                                .collect::<Vec<_>>()
                        ),
                    )
            })
            .cloned()
            .collect::<Vec<_>>();
        list.sort_by(|a, b| match self.flow.customer_sort {
            1 => self.d.customer_due(b.id).cmp(&self.d.customer_due(a.id)).then(a.name.cmp(&b.name)),
            2 => {
                let last_date = |id| self.d.invoices.iter().filter(|invoice| invoice.customer == id)
                    .map(|invoice| invoice.date.as_str()).max().unwrap_or("");
                last_date(b.id).cmp(last_date(a.id)).then(a.name.cmp(&b.name))
            }
            _ => a.name.to_lowercase().cmp(&b.name.to_lowercase()),
        });
        for chunk in list.chunks(2) {
            ui.columns(2, |cols| {
                for (ui, c) in cols.iter_mut().zip(chunk) {
                    card().inner_margin(if self.flow.customer_compact { 9 } else { 16 }).show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.horizontal(|ui| {
                            avatar(ui, &c.name, 42.);
                            ui.vertical(|ui| {
                                if ui.link(RichText::new(&c.name).size(18.).strong()).clicked() {
                                    self.customer = c.clone();
                                    self.customer_tab = 0;
                                    self.dialog = "customer".into();
                                }
                                ui.label(RichText::new(&c.phone).color(muted_color()));
                                if let Some(terms) = self.d.payment_terms(
                                    c.payment_terms_id.or(self.d.ops.default_customer_terms_id),
                                ) {
                                    ui.label(
                                        RichText::new(format!("Terms: {}", terms.name))
                                            .color(muted_color())
                                            .size(12.),
                                    );
                                }
                            });
                        });
                        ui.add_space(10.);
                        let vehicle_limit = if self.flow.customer_compact { 2 } else { c.vehicles.len() };
                        for (vehicle_index, v) in c.vehicles.iter().take(vehicle_limit).enumerate() {
                            if ui.link(format!("◇  {}", v.name)).clicked() {
                                self.open_record(
                                    crate::records::Target::Vehicle(c.id, vehicle_index),
                                    false,
                                );
                            }
                            if c.vehicles.len() > vehicle_limit {
                                muted(ui, &format!("+ {} more vehicles", c.vehicles.len() - vehicle_limit));
                            }
                            ui.label(
                                RichText::new(format!("     {}  ·  {} km", v.plate, v.mileage))
                                    .color(muted_color())
                                    .size(12.),
                            );
                        }
                        self.customer_document_actions(ui, c.id);
                        let b = self
                            .d
                            .invoices
                            .iter()
                            .filter(|i| i.customer == c.id)
                            .map(|i| self.d.balance(i))
                            .sum::<i64>();
                        ui.add_space(6.);
                        ui.horizontal(|ui| {
                            badge(ui, if b > 0 { "Outstanding" } else { "Up to date" });
                            ui.label(RichText::new(money(b)).strong());
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                if ui.link("History  →").clicked() {
                                    self.customer = c.clone();
                                    self.dialog = "history".into()
                                }
                            });
                        });
                    });
                }
            });
            ui.add_space(12.);
        }
    }
    fn catalog(&mut self, ui: &mut Ui) {
        self.header(
            ui,
            "Items & service packages",
            "Common jobs, consistent prices, and a watch on rising costs.",
            "+  New item",
        );
        card().show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new("SERVICE PACKAGES")
                        .size(11.)
                        .strong()
                        .color(muted_color()),
                );
                ui.label("Tax included · editable on each invoice");
            });
            CollapsingHeader::new("+ New service package").show(ui, |ui| {
                self.catalog_package_form(ui);
            });
            ui.add_space(10.);
            ui.horizontal_wrapped(|ui| {
                for package in self.d.ops.packages.clone() {
                    let target = money(package.target);
                    if !crate::records::matches(
                        &self.search,
                        &format!("{} {}", package.name, target),
                    ) {
                        continue;
                    }
                    Frame::new()
                        .fill(bg_color())
                        .corner_radius(6.)
                        .inner_margin(16)
                        .show(ui, |ui| {
                            ui.label(RichText::new(&package.name).strong());
                            ui.label(RichText::new(target).size(22.).color(accent()));
                            ui.horizontal(|ui| {
                                if ui.small_button("Use on invoice  →").clicked() {
                                    self.new_invoice();
                                    self.package(&package.name);
                                }
                                if ui.small_button("Delete").clicked() {
                                    let name = package.name.clone();
                                    self.commit(|d| {
                                        d.ops.packages.retain(|p| p.name != name);
                                        d.log(format!("Service package deleted · {name}"));
                                        Ok(())
                                    });
                                }
                            });
                        });
                }
                if self.d.ops.packages.is_empty() {
                    muted(ui, "No service packages yet.");
                }
            });
        });
        ui.add_space(18.);
        card().show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(RichText::new("Item catalog").size(18.).strong());
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if ui.link("Price history  →").clicked() {
                        self.dialog = "prices".into()
                    }
                });
            });
            ui.add_space(12.);
            Grid::new("items")
                .num_columns(6)
                .spacing([24., 14.])
                .min_col_width(110.)
                .striped(true)
                .show(ui, |ui| {
                    for h in [
                        "ITEM",
                        "CATEGORY",
                        "SELLING PRICE",
                        "LAST COST",
                        "HIDDEN HOURS",
                        "",
                    ] {
                        muted(ui, h);
                    }
                    ui.end_row();
                    for item in self.d.catalog.clone().into_iter().filter(|i| {
                        crate::records::matches(
                            &self.search,
                            &format!(
                                "{} {} {} {}",
                                i.name,
                                i.category,
                                money(i.price),
                                money(i.cost)
                            ),
                        )
                    }) {
                        ui.label(&item.name);
                        ui.label(&item.category);
                        ui.label(money(item.price));
                        ui.label(money(item.cost));
                        ui.label(format!("{:.2} h", item.hours as f64 / 100.));
                        if ui.small_button("Edit price").clicked() {
                            self.item = item.clone();
                            self.item_price = format!("{:.2}", item.price as f64 / 100.);
                            self.item_cost = format!("{:.2}", item.cost as f64 / 100.);
                            self.dialog = "item".into();
                        }
                        ui.end_row();
                    }
                });
        });
        ui.add_space(14.);
        muted(ui,"Costs and selling prices are tracked when changed. Parts are bought per job; no stock counts are kept.");
    }
    fn catalog_package_form(&mut self, ui: &mut Ui) {
        let key = Id::new((
            "catalog_package_draft",
            &self.work.companies.active,
            self.active_tab_id(),
        ));
        let (mut name, mut lines): (String, Vec<EditLine>) =
            ui.data_mut(|data| data.get_temp(key)).unwrap_or_default();
        ui.label("Package name");
        ui.add(TextEdit::singleline(&mut name).desired_width(300.));
        ComboBox::from_id_salt("package_catalog_items")
            .selected_text("Add catalog item")
            .show_ui(ui, |ui| {
                for item in &self.d.catalog {
                    if ui
                        .selectable_label(false, format!("{} · {}", item.name, money(item.price)))
                        .clicked()
                    {
                        lines.push(EditLine {
                            desc: item.name.clone(),
                            category: item.category.clone(),
                            qty: 1,
                            price: format!("{:.2}", item.price as f64 / 100.),
                            taxable: item.taxable,
                            hours: format!("{:.2}", item.hours as f64 / 100.),
                            employee: String::new(),
                            billed_hours_override: true,
                        });
                    }
                }
            });
        let mut remove = None;
        for (index, line) in lines.iter_mut().enumerate() {
            ui.push_id(index, |ui| {
                ui.horizontal_wrapped(|ui| {
                    ui.add(
                        TextEdit::singleline(&mut line.desc)
                            .hint_text("Description")
                            .desired_width(210.),
                    );
                    ComboBox::from_id_salt("package_line_category")
                        .selected_text(&line.category)
                        .show_ui(ui, |ui| {
                            for category in ["Labour", "Parts", "Fees"] {
                                ui.selectable_value(&mut line.category, category.into(), category);
                            }
                        });
                    ui.add(DragValue::new(&mut line.qty).range(1..=10000).prefix("Qty "));
                    ui.label("Unit price $");
                    ui.add(TextEdit::singleline(&mut line.price).desired_width(75.));
                    ui.checkbox(&mut line.taxable, "HST");
                    if line.category == "Labour" {
                        ui.label("Hours / unit");
                        ui.add(TextEdit::singleline(&mut line.hours).desired_width(60.));
                    }
                    if ui.small_button("Remove").clicked() {
                        remove = Some(index);
                    }
                });
            });
        }
        if let Some(index) = remove {
            lines.remove(index);
        }
        if ui.button("+ Add custom line").clicked() {
            lines.push(EditLine {
                hours: "0".into(),
                ..EditLine::default()
            });
        }
        let parsed = lines
            .iter()
            .map(|line| {
                let price = cents(&line.price).ok()?;
                let hours = if line.category == "Labour" {
                    cents(&line.hours).ok()?
                } else {
                    0
                };
                if price < 0 || hours < 0 || line.desc.trim().is_empty() {
                    return None;
                }
                Some(Line {
                    description: line.desc.trim().into(),
                    category: line.category.clone(),
                    qty: line.qty,
                    price,
                    taxable: line.taxable,
                    hours,
                    employee: String::new(),
                })
            })
            .collect::<Option<Vec<_>>>();
        let priced_lines = parsed.as_deref().unwrap_or_default();
        let subtotal = priced_lines
            .iter()
            .fold(0_i64, |sum, line| sum.saturating_add(line.net()));
        let taxable = priced_lines
            .iter()
            .filter(|line| line.taxable)
            .fold(0_i64, |sum, line| sum.saturating_add(line.net()));
        let target = subtotal.saturating_add(tax(taxable, self.d.tax_rate(&today())));
        if parsed.is_some() {
            ui.label(format!("Current total with tax: {}", money(target)));
        } else {
            muted(ui, "Enter a description, valid price and any labour hours for each line.");
        }
        if ui
            .add_enabled(
                !name.trim().is_empty() && !priced_lines.is_empty(),
                Button::new("Save service package"),
            )
            .clicked()
        {
            let package_name = name.trim().to_string();
            self.commit(|d| {
                if d.ops
                    .packages
                    .iter()
                    .any(|p| p.name.eq_ignore_ascii_case(&package_name))
                {
                    return Err("A package with that name already exists".into());
                }
                let id = d.id();
                d.ops.packages.push(crate::ops::Package {
                    id,
                    name: package_name.clone(),
                    lines: priced_lines.to_vec(),
                    target,
                });
                d.log(format!("Service package created · {package_name}"));
                Ok(())
            });
            if self.error.is_empty() {
                name.clear();
                lines.clear();
                self.notice = format!("Service package saved: {package_name}");
            }
        }
        ui.data_mut(|data| data.insert_temp(key, (name, lines)));
    }
    fn package(&mut self, n: &str) {
        if let Some(package) = self.d.ops.packages.iter().find(|p| p.name == n).cloned() {
            if self.lines.len() == 1 && self.lines[0].desc.is_empty() {
                self.lines.clear();
            }
            self.lines
                .extend(package.lines.into_iter().map(|l| EditLine {
                    desc: l.description,
                    category: l.category,
                    qty: l.qty,
                    price: format!("{:.2}", l.price as f64 / 100.),
                    taxable: l.taxable,
                    hours: format!("{:.2}", l.hours as f64 / 100.),
                    employee: l.employee,
                    billed_hours_override: true,
                }));
            return;
        }
        if self.lines.len() == 1 && self.lines[0].desc.trim().is_empty() {
            self.lines.clear();
        }
        match n {
            "Conventional oil change" | "Synthetic oil change" => {
                self.lines.push(EditLine {
                    desc: "Oil change labour".into(),
                    category: "Labour".into(),
                    qty: 1,
                    price: "13.28".into(),
                    hours: "0.50".into(),
                    employee: String::new(),
                    taxable: true,
                    billed_hours_override: true,
                });
                self.lines.push(EditLine {
                    desc: if n.starts_with("Conventional") {
                        "Conventional oil & filter"
                    } else {
                        "Synthetic oil & filter"
                    }
                    .into(),
                    category: "Parts".into(),
                    qty: 1,
                    price: if n.starts_with("Conventional") {
                        "39.82"
                    } else {
                        "70.79"
                    }
                    .into(),
                    hours: "0".into(),
                    employee: String::new(),
                    taxable: true,
                    billed_hours_override: false,
                });
            }
            _ => self.lines.push(EditLine {
                desc: "Tire mount & balance".into(),
                category: "Labour".into(),
                qty: 1,
                price: "80.00".into(),
                hours: "1.00".into(),
                employee: String::new(),
                taxable: true,
                billed_hours_override: true,
            }),
        }
    }
    fn expenses(&mut self, ui: &mut Ui) {
        self.purchase_toolbar(ui);
        self.header(
            ui,
            "Purchases & expenses",
            "Supplier bills, everyday costs, and eligible input tax credits.",
            "+  Record expense",
        );
        let net = self.cost(&self.from, &self.to);
        let itc = self.d.account("HST recoverable", &self.from, &self.to);
        ui.columns(3, |c| {
            metric(
                &mut c[0],
                "MONTH-TO-DATE COSTS",
                &money(net),
                "Business expenses, net of eligible ITCs",
                "↘",
                orange_color(),
            );
            metric(
                &mut c[1],
                "INPUT TAX CREDITS",
                &money(itc),
                "Claimable HST in selected period",
                "%",
                accent(),
            );
            metric(
                &mut c[2],
                "UNPAID BILLS",
                &money(-self.d.account("Accounts payable", "0000", &today())),
                "Outstanding supplier balances",
                "≡",
                accent(),
            );
        });
        ui.add_space(18.);
        card().show(ui, |ui| {
            ui.label(RichText::new("Purchase journal").size(18.).strong());
            ui.horizontal_wrapped(|ui| {
                ComboBox::from_id_salt("purchase_filter")
                    .selected_text(&self.work.purchase_filter)
                    .show_ui(ui, |ui| {
                        for filter in ["All bills", "Open bills", "Overdue", "Paid"] {
                            ui.selectable_value(
                                &mut self.work.purchase_filter,
                                filter.into(),
                                filter,
                            );
                        }
                    });
                ComboBox::from_id_salt("purchase_sort")
                    .selected_text(
                        ["Newest", "Oldest", "Due date", "Supplier", "Amount"]
                            .get(self.work.purchase_sort)
                            .copied()
                            .unwrap_or("Newest"),
                    )
                    .show_ui(ui, |ui| {
                        for (index, sort) in
                            ["Newest", "Oldest", "Due date", "Supplier", "Amount"]
                                .iter()
                                .enumerate()
                        {
                            ui.selectable_value(&mut self.work.purchase_sort, index, *sort);
                        }
                    });
            });
            ui.add_space(12.);
            let today = today();
            let mut expenses = self
                .d
                .expenses
                .clone()
                .into_iter()
                .filter(|expense| {
                    if expense.voided {
                        return false;
                    }
                    let balance = self.d.bill_balance(expense);
                    let matches_filter = match self.work.purchase_filter.as_str() {
                        "Open bills" => balance > 0,
                        "Overdue" => balance > 0 && expense.due < today,
                        "Paid" => balance == 0,
                        _ => true,
                    };
                    matches_filter
                        && wild_match(
                            &self.search,
                            &format!(
                                "EXP-{} {} {} {} {} {}",
                                expense.id,
                                expense.vendor,
                                expense.category,
                                expense.memo,
                                expense.date,
                                money(expense.net + expense.hst)
                            ),
                        )
                })
                .collect::<Vec<_>>();
            match self.work.purchase_sort {
                1 => expenses.sort_by(|a, b| a.date.cmp(&b.date)),
                2 => expenses.sort_by(|a, b| a.due.cmp(&b.due)),
                3 => expenses.sort_by(|a, b| {
                    a.vendor.to_lowercase().cmp(&b.vendor.to_lowercase())
                }),
                4 => expenses.sort_by(|a, b| (a.net + a.hst).cmp(&(b.net + b.hst))),
                _ => expenses.sort_by(|a, b| b.date.cmp(&a.date)),
            }
            Grid::new("expenses")
                .num_columns(10)
                .min_col_width(100.)
                .spacing([16., 18.])
                .striped(true)
                .show(ui, |ui| {
                    for h in [
                        "DATE",
                        "VENDOR",
                        "CATEGORY",
                        "DUE",
                        "NET",
                        "HST / ITC",
                        "TOTAL",
                        "BALANCE",
                        "RECEIPT",
                        "ACTIONS",
                    ] {
                        muted(ui, h);
                    }
                    ui.end_row();
                    for e in expenses {
                        let balance = self.d.bill_balance(&e);
                        let receipt_count = self
                            .d
                            .ops
                            .attachments
                            .iter()
                            .filter(|attachment| attachment.expense == e.id)
                            .count();
                        ui.label(short_date(&e.date));
                        if ui.link(&e.vendor).clicked() {
                            if let Some(vendor) = self
                                .d
                                .ops
                                .vendors
                                .iter()
                                .find(|vendor| vendor.name == e.vendor)
                                .cloned()
                            {
                                self.work.vendor = vendor;
                                self.page = 9;
                                self.work.tab = 1;
                                self.dialog = "vendor".into();
                            } else {
                                self.work.target = e.id;
                                self.dialog = "purchase_detail".into();
                            }
                        }
                        ui.label(&e.category);
                        ui.horizontal(|ui| {
                            ui.label(short_date(&e.due));
                            if balance > 0 && e.due < today {
                                badge(ui, "Overdue");
                            }
                        });
                        ui.label(money(e.net));
                        ui.label(format!(
                            "{} / {}",
                            money(e.hst),
                            money(e.hst * e.claimable / 100)
                        ));
                        ui.label(RichText::new(money(e.net + e.hst)).strong());
                        ui.label(money(balance));
                        if receipt_count > 0 {
                            badge(ui, &format!("{} attached", receipt_count));
                        } else {
                            muted(ui, "—");
                        }
                        ui.horizontal(|ui| {
                            if ui.small_button("Details").clicked() {
                                self.work.target = e.id;
                                self.dialog = "purchase_detail".into();
                            }
                            if balance > 0 && ui.small_button("Pay").clicked() {
                                self.work.target = e.id;
                                self.work.amount = format!("{:.2}", balance as f64 / 100.);
                                self.work.date = today.clone();
                                self.work.action = "Pay bill".into();
                                self.dialog = "money".into();
                            }
                            if balance == 0 {
                                badge(ui, "Paid");
                            }
                        });
                        ui.end_row();
                    }
                });
        });
        ui.add_space(14.);
        muted(ui,"Select a purchase below for receipts, supplier returns, and payment history. Manage renewal alerts and recurring bills in Daily operations.");
    }
    fn period_picker(&mut self, ui: &mut Ui) {
        self.period_controls(ui);
        ui.add_space(18.);
    }
    fn period_controls(&mut self, ui: &mut Ui) {
        ui.horizontal(|ui| {
            muted(ui, "REPORTING PERIOD");
            ComboBox::from_id_salt("period")
                .selected_text(["This month", "This year", "All dates", "Custom"][self.period])
                .show_ui(ui, |ui| {
                    for (k, n) in ["This month", "This year", "All dates", "Custom"]
                        .iter()
                        .enumerate()
                    {
                        if ui.selectable_value(&mut self.period, k, *n).changed() {
                            match k {
                                0 => {
                                    self.from = format!("{}-01", Local::now().format("%Y-%m"));
                                    self.to = today()
                                }
                                1 => {
                                    self.from = format!("{}-01-01", Local::now().year());
                                    self.to = today()
                                }
                                2 => {
                                    self.from = "2000-01-01".into();
                                    self.to = today()
                                }
                                _ => {}
                            }
                        }
                    }
                });
            ui.add(TextEdit::singleline(&mut self.from).desired_width(100.));
            muted(ui, "to");
            ui.add(TextEdit::singleline(&mut self.to).desired_width(100.));
            ui.label(RichText::new("CAD · accrual basis").size(12.).color(muted_color()));
        });
    }
    fn reports(&mut self, ui: &mut Ui) {
        self.header(
            ui,
            "Reports & Ontario HST",
            "Understand your shop. Trace every number back to the books.",
            "↓  Export reports",
        );
        self.period_picker(ui);
        if self.extra_reports(ui) {
            return;
        }
        if !date_valid(&self.from) || !date_valid(&self.to) || self.from > self.to {
            ui.colored_label(orange_color(), "Choose a valid start and end date (YYYY-MM-DD).");
            return;
        }
        ui.horizontal_wrapped(|ui| {
            for (k, n) in [
                "Profit & loss",
                "HST return",
                "Aging",
                "Payments",
                "Billed hours",
                "Balance sheet",
                "Monthly KPIs",
            ]
            .iter()
            .enumerate()
            {
                ui.selectable_value(&mut self.report, k, *n);
            }
        });
        ui.add_space(15.);
        match self.report {
            0 => self.profit_and_loss(ui),
            1 => {
                self.hst_report(ui);
            }
            2 => {
                card().show(ui, |ui| {
                    ui.label(
                        RichText::new("Accounts receivable aging")
                            .size(20.)
                            .strong(),
                    );
                    muted(ui, &format!("As of {} · all unpaid invoices", today()));
                    ui.add_space(15.);
                    let mut customer_to_open = None;
                    Grid::new("aging")
                        .num_columns(6)
                        .min_col_width(125.)
                        .spacing([18., 18.])
                        .striped(true)
                        .show(ui, |ui| {
                            for h in [
                                "CUSTOMER",
                                "CURRENT",
                                "1–30 DAYS",
                                "31–60 DAYS",
                                "61–90 DAYS",
                                "90+ DAYS",
                            ] {
                                muted(ui, h);
                            }
                            ui.end_row();
                            for c in &self.d.customers.clone() {
                                let mut b = [0; 5];
                                for i in self
                                    .d
                                    .invoices
                                    .iter()
                                    .filter(|i| i.customer == c.id && self.d.balance(i) > 0)
                                {
                                    let days = NaiveDate::parse_from_str(&i.due, "%Y-%m-%d")
                                        .map(|due| (Local::now().date_naive() - due).num_days())
                                        .unwrap_or(0);
                                    let k = if days <= 0 {
                                        0
                                    } else if days <= 30 {
                                        1
                                    } else if days <= 60 {
                                        2
                                    } else if days <= 90 {
                                        3
                                    } else {
                                        4
                                    };
                                    b[k] += self.d.balance(i);
                                }
                                if b.iter().sum::<i64>() > 0 {
                                    if ui.link(&c.name).clicked() {
                                        customer_to_open = Some(c.id);
                                    }
                                    for n in b {
                                        ui.label(money(n));
                                    }
                                    ui.end_row();
                                }
                            }
                        });
                    if let Some(id) = customer_to_open {
                        self.open_record(crate::records::Target::Customer(id), false);
                    }
                    for customer in self.d.customers.clone() {
                        let open_invoices = self.d.invoices.iter()
                            .filter(|invoice| invoice.customer == customer.id && self.d.balance(invoice) > 0)
                            .cloned()
                            .collect::<Vec<_>>();
                        if open_invoices.is_empty() {
                            continue;
                        }
                        CollapsingHeader::new(format!(
                            "{} · {} open invoice{}",
                            customer.name,
                            open_invoices.len(),
                            if open_invoices.len() == 1 { "" } else { "s" }
                        ))
                        .show(ui, |ui| {
                            for invoice in &open_invoices {
                                ui.horizontal(|ui| {
                                    if ui.link(&invoice.number).clicked() {
                                        self.view_invoice(invoice.id);
                                        self.workspace_tab = 1;
                                    }
                                    muted(ui, &format!("Due {}", short_date(&invoice.due)));
                                    badge(ui, &self.d.status(invoice));
                                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                        ui.label(RichText::new(money(self.d.balance(invoice))).strong());
                                    });
                                });
                            }
                        });
                    }
                });
            }
            3 => {
                self.receipts_report(ui);
            }
            4 => {
                self.billed_hours_report(ui);
            }
            6 => self.monthly_margin_kpis(ui),
            _ => {
                self.balance_sheet(ui);
            }
        }
    }
    fn journals(&mut self, ui: &mut Ui) {
        ui.horizontal_wrapped(|ui| {
            ui.label(RichText::new("Journals & general ledger").size(22.).strong());
            if primary(ui, "Export books").clicked() {
                self.export();
            }
            if ui.button("+ Manual entry").clicked() {
                self.dialog = "journal".into();
                self.unlock = false;
            }
        });
        ui.horizontal_wrapped(|ui| {
            for (k, name) in [
                "Sales journal",
                "Purchase journal",
                "Cash receipts",
                "General ledger",
                "Audit trail",
                "Cash payments",
            ]
            .into_iter()
            .enumerate()
            {
                ui.selectable_value(&mut self.journal, k, name);
            }
        });
        if self.journal == 4 {
            self.journal_audit(ui);
            return;
        }
        self.period_controls(ui);
        if !date_valid(&self.from) || !date_valid(&self.to) || self.from > self.to {
            ui.colored_label(orange_color(), "Choose a valid start and end date (YYYY-MM-DD).");
            return;
        }

        let entries: Vec<_> = self.d.journal.iter().enumerate().rev().filter(|(_, entry)| {
            entry.date >= self.from
                && entry.date <= self.to
                && match self.journal {
                    0 => entry.journal == "Sales",
                    1 => entry.journal == "Purchases",
                    2 => entry.journal == "Cash receipts",
                    5 => entry.journal == "Cash payments",
                    _ => true,
                }
                && journal_matches(entry, &self.search)
        }).collect();
        muted(ui, &format!("{} matching entries", entries.len()));
        if entries.is_empty() {
            return;
        }

        let id = ui.make_persistent_id(("journal_splits", self.active_tab_id(), self.journal));
        let mut expanded = ui.data(|data| data.get_temp::<usize>(id));
        let mut source_to_open = None;
        let mut entry_to_open = None;
        ui.add_space(4.);
        journal_table_frame().show(ui, |ui| {
            let mut widths = [22., 82., 112., 100., 126., 96., 96., 42.];
            let spacing = 6.;
            widths[4] += (ui.available_width() - widths.iter().sum::<f32>() - spacing * 7.).max(0.);
            ScrollArea::horizontal().id_salt("journal_table_scroll").show(ui, |ui| {
                Grid::new("journal_table").min_col_width(0.).striped(true).spacing([spacing, 1.]).show(ui, |ui| {
                    let headers = ["", "Date", "Reference", "Journal", "Memo / account", "Debit", "Credit", ""];
                    for (col, label) in headers.into_iter().enumerate() {
                        journal_cell(ui, widths[col], col == 5 || col == 6, |ui| {
                            ui.label(RichText::new(label).small().strong());
                        });
                    }
                    ui.end_row();
                    for (index, entry) in entries {
                        let open = expanded == Some(index);
                        journal_cell(ui, widths[0], false, |ui| {
                            if ui.small_button(if open { "-" } else { "+" })
                                .on_hover_text(if open { "Hide account splits" } else { "Show account splits" })
                                .clicked()
                            {
                                expanded = if open { None } else { Some(index) };
                            }
                        });
                        journal_text(ui, widths[1], &entry.date);
                        journal_cell(ui, widths[2], false, |ui| {
                            let reference = if entry.reference.is_empty() { "Unreferenced" } else { &entry.reference };
                            if journal_link(ui, reference).on_hover_text(format!(
                                "{reference}\nOpen source, or the journal entry if no source is linked"
                            )).clicked() {
                                source_to_open = Some(index);
                            }
                        });
                        if let Some(kind) = journal_correction_kind(entry) {
                            journal_text(ui, widths[3], &format!("{kind} · {}", entry.journal));
                        } else {
                            journal_text(ui, widths[3], &entry.journal);
                        }
                        journal_text(ui, widths[4], &entry.memo);
                        let (debit, credit) = entry.splits.iter().fold((0, 0), |(dr, cr), (_, n)| {
                            (dr + (*n).max(0), cr - (*n).min(0))
                        });
                        journal_amount(ui, widths[5], Some(debit));
                        journal_amount(ui, widths[6], Some(credit));
                        journal_cell(ui, widths[7], false, |ui| {
                            if journal_link(ui, "Entry").on_hover_text("Open the posted journal entry").clicked() {
                                entry_to_open = Some(index);
                            }
                        });
                        ui.end_row();
                        if expanded == Some(index) {
                            for (account, amount) in &entry.splits {
                                for width in &widths[..4] {
                                    journal_cell(ui, *width, false, |_| {});
                                }
                                journal_text(ui, widths[4], account);
                                journal_amount(ui, widths[5], (*amount >= 0).then_some(*amount));
                                journal_amount(ui, widths[6], (*amount < 0).then(|| -*amount));
                                journal_cell(ui, widths[7], false, |_| {});
                                ui.end_row();
                            }
                        }
                    }
                });
            });
        });
        ui.data_mut(|data| match expanded {
            Some(index) => data.insert_temp(id, index),
            None => data.remove::<usize>(id),
        });
        if let Some(index) = source_to_open {
            self.open_journal_source(index);
        } else if let Some(index) = entry_to_open {
            self.open_record(crate::records::Target::Journal(index), false);
        }
    }
    fn journal_audit(&mut self, ui: &mut Ui) {
        let mut audit_to_open = None;
        let mut count = 0;
        ui.add_space(4.);
        journal_table_frame().show(ui, |ui| {
            let action_width = (ui.available_width() - 162.).max(120.);
            Grid::new("audit_table").striped(true).spacing([6., 1.]).show(ui, |ui| {
                journal_text(ui, 156., "Timestamp");
                journal_text(ui, action_width, "Action");
                ui.end_row();
                for (index, audit) in self.d.audit.iter().enumerate().rev() {
                    if !crate::records::matches(&self.search, &format!("{} {}", audit.time, audit.action)) {
                        continue;
                    }
                    count += 1;
                    journal_text(ui, 156., &audit.time);
                    journal_cell(ui, action_width, false, |ui| {
                        if journal_link(ui, &audit.action).on_hover_text(&audit.action).clicked() {
                            audit_to_open = Some(index);
                        }
                    });
                    ui.end_row();
                }
            });
        });
        if count == 0 {
            muted(ui, "No matching audit events.");
        }
        if let Some(index) = audit_to_open {
            self.open_record(crate::records::Target::Stored("audit".into(), format!("index:{index}")), false);
        }
    }
    fn settings(&mut self, ui: &mut Ui) {
        self.header(
            ui,
            "Shop settings & data",
            "Your business details, printing text, and local data safeguards.",
            "",
        );
        self.branding_entry(ui);
        ui.add_space(12.);
        {
            let ctx = ui.ctx().clone();
            card().show(ui, |ui| {
                ui.label(RichText::new("Appearance").size(18.).strong());
                muted(ui, "Desktop window colors only. Invoice and PDF branding is unchanged.");
                ui.add_space(6.);
                ui.horizontal_wrapped(|ui| {
                    for (mode, label) in [("light", "Light"), ("dark", "Dark"), ("custom", "Custom colors")] {
                        if ui
                            .selectable_label(self.work.companies.appearance.mode == mode, label)
                            .clicked()
                        {
                            self.work.companies.appearance.mode = mode.into();
                            if mode == "custom" {
                                self.work.companies.appearance.custom =
                                    self.appearance_custom.clone();
                            }
                            apply_appearance(&ctx, &self.work.companies.appearance);
                            if let Err(e) = self.work.companies.save() {
                                self.error = e;
                            }
                        }
                    }
                });
                if self.work.companies.appearance.mode == "custom" {
                    ui.add_space(8.);
                    let mut changed = false;
                    changed |= appearance_color_row(ui, "Background", &mut self.appearance_custom.background);
                    changed |= appearance_color_row(ui, "Card / panel", &mut self.appearance_custom.card);
                    changed |= appearance_color_row(ui, "Text", &mut self.appearance_custom.text);
                    changed |= appearance_color_row(ui, "Muted text", &mut self.appearance_custom.muted);
                    changed |= appearance_color_row(ui, "Accent", &mut self.appearance_custom.accent);
                    changed |= appearance_color_row(ui, "Selection", &mut self.appearance_custom.selection);
                    changed |= appearance_color_row(ui, "Border", &mut self.appearance_custom.border);
                    changed |= appearance_color_row(ui, "Warning", &mut self.appearance_custom.warning);
                    if changed {
                        self.work.companies.appearance.custom = self.appearance_custom.clone();
                        apply_appearance(&ctx, &self.work.companies.appearance);
                        if let Err(e) = self.work.companies.save() {
                            self.error = e;
                        }
                    }
                    if ui.button("Reset custom colors").clicked() {
                        self.appearance_custom = runtime::CustomColors::default();
                        self.work.companies.appearance.custom = self.appearance_custom.clone();
                        apply_appearance(&ctx, &self.work.companies.appearance);
                        if let Err(e) = self.work.companies.save() {
                            self.error = e;
                        }
                    }
                }
            });
        }
        ui.add_space(12.);
        card().show(ui, |ui| {
            ui.label(RichText::new("Remote access").size(18.).strong());
            muted(ui, "Connect to a hosted company in a separate window. The local company stays open.");
            if ui.button("Connect to ShopLedger Server").clicked() {
                if let Err(error) = std::env::current_exe().and_then(|exe| {
                    std::process::Command::new(exe).arg("--remote").spawn()
                }) {
                    self.error = format!("Could not open remote sign-in: {error}");
                }
            }
        });
        ui.add_space(12.);
        card().show(ui,|ui|{ui.label(RichText::new("Business information").size(18.).strong());field(ui,"Shop name",&mut self.settings.shop);field(ui,"Address",&mut self.settings.address);field(ui,"Phone",&mut self.settings.phone);field(ui,"Email",&mut self.settings.email);field(ui,"HST registration number",&mut self.settings.hst_number);ui.add_space(8.);ui.label(RichText::new(format!("Ontario HST · {:.2}% current rate (regular method)",self.d.tax_rate(&today()) as f64/100.)).strong());muted(ui,"The tax rate is stored on each invoice. Effective-dated rates are managed below and frozen on posted invoices.");ui.add_space(12.);ui.label("Lawyer-reviewed footer wording (prints verbatim)");ui.add(TextEdit::multiline(&mut self.settings.legal).desired_rows(4).desired_width(f32::INFINITY));ui.add_space(10.);field(ui,"Soft lock through (YYYY-MM-DD, or blank)",&mut self.settings.lock_date);if primary(ui,"Save settings").clicked(){if !self.settings.lock_date.is_empty()&&!date_valid(&self.settings.lock_date){self.error="Enter a valid lock date".into()}else{let s=self.settings.clone();self.commit(|d|{d.settings=s;d.log("Business settings updated");Ok(())});}}});
        ui.add_space(18.);
        card().show(ui, |ui| {
            ui.label(RichText::new("Backups & exports").size(18.).strong());
            muted(ui, "A dated local backup is created when an existing business file opens. Back up to a second device regularly.");
            ui.add_space(10.);
            ui.horizontal_wrapped(|ui| {
                if ui.button("Create backup now").clicked() { self.save_local_backup(); }
                if ui.button("Export all records").clicked() { self.export(); }
                if ui.button("Create / open another company").clicked() { self.dialog = "companies".into(); }
            });
            if let Some(store) = &self.store {
                muted(ui, &format!("Business file: {}", store.path.display()));
            }
            muted(ui, "Exports include CSV tables plus a complete JSON copy. Encrypted backups, restore, and Gmail delivery are available in Daily operations.");
        });
        ui.add_space(18.);
        card().show(ui,|ui|{ui.label(RichText::new("Operational workspace").size(18.).strong());ui.label("Available: customers, linked vehicles, invoice and estimate entry, packages, hidden hours, payments, bills, separate journals, Ontario HST working paper, KPI dashboard, price history, PDF invoices, audit log, local backups, and exports.");ui.add_space(8.);ui.label("Use Daily operations for credits, deposits, suppliers, renewals, assets, interest, imports, recovery and company files. Configure your printer and Gmail credentials before using those services. HST return snapshots support review and record keeping; filing is through CRA.");});
    }

    fn chart_of_accounts_workspace(&mut self, ui: &mut Ui) {
        self.header(
            ui,
            "Chart of accounts",
            "Create accounts, set reporting classes, and route invoice revenue by line category.",
            "",
        );
        self.chart_of_accounts_editor(ui);
    }

    fn settings_workspace(&mut self, ui: &mut Ui) {
        ui.horizontal(|ui| {
            for (index, label) in ["Business & data", "Billing & operations"]
                .iter()
                .enumerate()
            {
                if ui
                    .selectable_label(self.settings_tab == index, *label)
                    .clicked()
                {
                    self.settings_tab = index;
                }
            }
        });
        ui.add_space(12.);
        if self.settings_tab == 0 {
            self.settings(ui);
        } else {
            self.header(
                ui,
                "Billing & operations",
                "Document defaults, payment terms, tax, payroll and workflow settings.",
                "",
            );
            self.operational_settings(ui);
        }
    }
    fn draft(&self) -> Result<Invoice, String> {
        let mut lines = vec![];
        for l in &self.lines {
            if l.desc.trim().is_empty() {
                return Err("Each line needs a description".into());
            }
            let price = cents(&l.price)?;
            let hours = cents(&l.hours)?;
            if hours < 0 {
                return Err("Hours cannot be negative".into());
            }
            lines.push(Line {
                description: l.desc.clone(),
                category: l.category.clone(),
                qty: l.qty,
                price,
                taxable: l.taxable,
                hours,
                employee: l.employee.clone(),
            })
        }
        Ok(Invoice {
            id: self.work.edit_invoice,
            number: format!(
                "{}-{:04}",
                if self.estimate { "EST" } else { "INV" },
                self.d
                    .invoices
                    .iter()
                    .filter_map(|i| i.number.rsplit('-').next()?.parse::<usize>().ok())
                    .max()
                    .unwrap_or(self.d.ops.invoice_start.saturating_sub(1) as usize)
                    + 1
            ),
            customer: self.invoice_customer,
            vehicle: self.invoice_vehicle,
            mileage: self.mileage.clone(),
            date: self.invoice_date.clone(),
            due: self.due.clone(),
            lines,
            discount: if self.discount.trim().is_empty() {
                0
            } else {
                cents(&self.discount)?
            },
            rate: self.d.tax_rate(&self.invoice_date),
            note: self.note.clone(),
            status: if self.work.save_draft {
                "Draft"
            } else if self.estimate {
                "Estimate"
            } else {
                "Posted"
            }
            .into(),
            imported: false,
            tax_override: None,
        })
    }
    fn fill_blank(&mut self) {
        let blank = self
            .lines
            .iter()
            .enumerate()
            .filter(|(_, l)| l.price.trim().is_empty())
            .map(|(k, _)| k)
            .collect::<Vec<_>>();
        if blank.len() != 1 {
            self.error = "Leave exactly one taxable line price blank".into();
            return;
        }
        let k = blank[0];
        if !self.lines[k].taxable || self.lines[k].qty != 1 {
            self.error = "The blank line must be taxable with quantity 1".into();
            return;
        }
        let target = match cents(&self.total_target) {
            Ok(n) if n >= 0 => n,
            _ => {
                self.error = "Enter a positive customer total".into();
                return;
            }
        };
        self.lines[k].price = "0.00".into();
        let base = match self.draft() {
            Ok(i) => i,
            Err(e) => {
                self.error = e;
                self.lines[k].price.clear();
                return;
            }
        };
        let remaining = target - base.total();
        if remaining < 0 {
            self.error = "The target is less than the existing lines".into();
            self.lines[k].price.clear();
            return;
        }
        let center = remaining * 10000 / (10000 + base.rate);
        let mut found = None;
        for p in (center - 30).max(0)..=center + 30 {
            let mut i = base.clone();
            i.lines[k].price = p;
            if i.total() == target {
                found = Some(p);
                break;
            }
        }
        if let Some(p) = found {
            self.lines[k].price = format!("{:.2}", p as f64 / 100.);
            self.error.clear();
        } else {
            self.lines[k].price.clear();
            self.error="That exact total cannot be reached with whole-cent prices and normal HST rounding. Try a nearby cent; custom tax adjustments need accountant approval.".into()
        }
    }
    fn invoice_editor(&mut self, ui: &mut Ui) {
        let correction = self.work.action == "correct_invoice";
        self.popup_width(ui, 940.);
        ui.horizontal(|ui| {
            if self.work.edit_invoice == 0 {
                if ui
                    .selectable_value(&mut self.estimate, false, "Invoice")
                    .changed()
                {
                    self.work.save_draft = false;
                }
                if ui
                    .selectable_value(&mut self.estimate, true, "Estimate")
                    .changed()
                {
                    self.work.save_draft = false;
                }
            } else {
                ui.label(
                    RichText::new(if correction {
                        "Correct posted invoice"
                    } else if self.estimate {
                        "Edit estimate"
                    } else {
                        "Edit invoice draft"
                    })
                    .size(20.)
                    .strong(),
                );
            }
            if !correction {
                ui.checkbox(&mut self.work.save_draft, "Keep as draft");
            }
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                badge(
                    ui,
                    &format!(
                        "CAD · HST {:.2}%",
                        self.d.tax_rate(&self.invoice_date) as f64 / 100.
                    ),
                );
            });
        });
        ui.add_space(10.);
        if correction {
            ui.colored_label(orange_color(), "The invoice keeps its number. Saving posts a linked correction credit memo and replacement under separate journal references. Existing payments stay on the invoice.");
            ui.horizontal_wrapped(|ui| {
                ui.label("Correction date");
                ui.add(TextEdit::singleline(&mut self.work.date).desired_width(110.));
                ui.label("Correction reason (optional)");
                ui.add(TextEdit::singleline(&mut self.reason).desired_width(420.));
            });
            ui.add_space(8.);
        }
        self.invoice_party_picker(ui);
        ui.add_space(10.);
        self.document_dates(ui);
        ui.add_space(12.);
        ui.separator();
        ui.horizontal(|ui| {
            ui.label(
                RichText::new(if self.estimate {
                    "Estimate lines"
                } else {
                    "Invoice lines"
                })
                .size(18.)
                .strong(),
            );
            ComboBox::from_id_salt("add_catalog")
                .selected_text("+ Add from catalog")
                .show_ui(ui, |ui| {
                    ui.add(
                        TextEdit::singleline(&mut self.flow.item_query)
                            .hint_text("Search service or part…"),
                    );
                    for item in self
                        .d
                        .catalog
                        .clone()
                        .into_iter()
                        .filter(|item| {
                            crate::estimates::text_matches(
                                &self.flow.item_query,
                                &format!("{} {}", item.name, item.category),
                            )
                        })
                        .collect::<Vec<_>>()
                    {
                        if ui
                            .selectable_label(
                                false,
                                format!(
                                    "{} · {} · sell {} · cost {} · {:.2} h · HST {}",
                                    item.name,
                                    item.category,
                                    money(item.price),
                                    money(item.cost),
                                    item.hours as f64 / 100.,
                                    if item.taxable { "yes" } else { "no" }
                                ),
                            )
                            .clicked()
                        {
                            let line = EditLine {
                                billed_hours_override: item.category == "Labour" && item.hours > 0,
                                desc: item.name,
                                category: item.category,
                                qty: 1,
                                price: format!("{:.2}", item.price as f64 / 100.),
                                taxable: item.taxable,
                                hours: format!("{:.2}", item.hours as f64 / 100.),
                                employee: String::new(),
                            };
                            if self.lines.len() == 1 && self.lines[0].desc.is_empty() {
                                self.lines[0] = line
                            } else {
                                self.lines.push(line)
                            }
                        }
                    }
                });
            ComboBox::from_id_salt("package")
                .selected_text("+ Service package")
                .show_ui(ui, |ui| {
                    let names = self
                        .d
                        .ops
                        .packages
                        .iter()
                        .map(|p| p.name.clone())
                        .collect::<Vec<_>>();
                    for n in names {
                        if ui.selectable_label(false, &n).clicked() {
                            self.package(&n)
                        }
                    }
                });
        });
        ui.add_space(6.);
        let mut employees = self.d.ops.employees.clone();
        employees.sort_by_key(|name| name.to_lowercase());
        let mut remove = None;
        for (k, line) in self.lines.iter_mut().enumerate() {
            ui.push_id(k, |ui| {
                Frame::new()
                    .fill(bg_color())
                    .corner_radius(5.)
                    .inner_margin(12)
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.add(
                                TextEdit::singleline(&mut line.desc)
                                    .hint_text("Service or part description")
                                    .desired_width(330.),
                            );
                            ComboBox::from_id_salt("cat")
                                .width(80.)
                                .selected_text(&line.category)
                                .show_ui(ui, |ui| {
                                    for n in ["Labour", "Parts", "Fees"] {
                                        ui.selectable_value(&mut line.category, n.into(), n);
                                    }
                                });
                            ui.label("Qty");
                            ui.add(DragValue::new(&mut line.qty).range(1..=10000));
                            if line.category == "Labour" && !line.billed_hours_override {
                                line.hours = format!("{:.2}", line.qty as f64);
                            }
                            ui.label("$");
                            ui.add(
                                TextEdit::singleline(&mut line.price)
                                    .hint_text("Price")
                                    .desired_width(85.),
                            );
                            ui.checkbox(&mut line.taxable, "HST");
                            if ui.small_button("×").clicked() {
                                remove = Some(k)
                            }
                        });
                        if line.category == "Labour" {
                            CollapsingHeader::new("Internal hours & employee (optional)").show(
                                ui,
                                |ui| {
                                    ui.horizontal(|ui| {
                                        muted(ui, "INTERNAL ONLY");
                                        ui.label("Billed hours");
                                        ui.add(
                                            TextEdit::singleline(&mut line.hours)
                                                .desired_width(65.),
                                        );
                                        ui.label("Employee");
                                        let selected = if line.employee.is_empty() {
                                            "Unassigned".to_string()
                                        } else {
                                            line.employee.clone()
                                        };
                                        ComboBox::from_id_salt(("invoice_employee", k))
                                            .width(180.)
                                            .selected_text(selected)
                                            .show_ui(ui, |ui| {
                                                ui.selectable_value(
                                                    &mut line.employee,
                                                    String::new(),
                                                    "Unassigned",
                                                );
                                                for employee in &employees {
                                                    ui.selectable_value(
                                                        &mut line.employee,
                                                        employee.clone(),
                                                        employee,
                                                    );
                                                }
                                                let current = line.employee.clone();
                                                if !current.is_empty()
                                                    && !employees.iter().any(|name| name == &current)
                                                {
                                                    ui.selectable_value(
                                                        &mut line.employee,
                                                        current.clone(),
                                                        format!("{current} · legacy assignment"),
                                                    );
                                                }
                                            });
                                    });
                                },
                            );
                        }
                    });
            });
        }
        if let Some(k) = remove {
            self.lines.remove(k);
        }
        if ui.button("+ Add a line").clicked() {
            self.lines.push(EditLine::default())
        }
        ui.add_space(10.);
        ui.horizontal(|ui| {
            ui.label("Customer total, including HST  $");
            ui.add(TextEdit::singleline(&mut self.total_target).desired_width(100.));
            if ui.button("Fill the blank price").clicked() {
                self.fill_blank()
            }
        });
        self.invoice_package_tools(ui);
        ui.add_space(5.);
        ui.columns(2, |c| {
            c[0].label("Customer note");
            c[0].add(
                TextEdit::multiline(&mut self.note)
                    .desired_width(380.)
                    .desired_rows(3),
            );
            muted(&mut c[1], "Discount before tax ($) · blank means zero");
            c[1].add(
                TextEdit::singleline(&mut self.discount)
                    .id(Id::new("invoice_discount"))
                    .desired_width(f32::INFINITY),
            );
            if let Ok(i) = self.draft() {
                report_row(&mut c[1], "Subtotal", i.subtotal(), false);
                report_row(&mut c[1], "HST", i.hst(), false);
                report_row(&mut c[1], "Total", i.total(), true);
            }
        });
        ui.add_space(12.);
        let protected_date = if correction {
            &self.work.date
        } else {
            &self.invoice_date
        };
        if self.protect(protected_date) {
            ui.checkbox(
                &mut self.unlock,
                "This period is locked. Confirm entry into the closed period (logged).",
            );
        }
        let ready = self.invoice_customer != 0
            && self
                .d
                .customers
                .iter()
                .find(|c| c.id == self.invoice_customer)
                .and_then(|c| c.vehicles.get(self.invoice_vehicle))
                .is_some()
            && self.draft().is_ok();
        if !ready {
            muted(
                ui,
                "Choose a customer and vehicle, then add at least one priced line to save.",
            );
        }
        let label = if correction {
            "Save corrected invoice"
        } else if self.work.save_draft {
            "Save draft"
        } else if self.estimate {
            "Save estimate"
        } else {
            "Create invoice"
        };
        if ui
            .add_enabled(
                ready,
                Button::new(RichText::new(label).color(on_primary(accent_fill())).strong())
                    .fill(accent_fill())
                    .min_size(vec2(180., 38.)),
            )
            .clicked()
        {
            if self.protect(protected_date) {
                self.error = "Confirm the closed-period entry first".into();
            } else {
                match self.draft() {
                    Ok(i) => {
                        let expiry = self.flow.valid_until.clone();
                        let estimate = self.estimate;
                        let draft = self.work.save_draft;
                        let correction_date = self.work.date.clone();
                        let correction_reason = self.reason.clone();
                        let mut saved = None;
                        self.commit(|d| {
                            let id = if correction {
                                let id = i.id;
                                d.correct_invoice(id, i, &correction_date, &correction_reason)?;
                                id
                            } else if i.id > 0 {
                                let id = i.id;
                                if i.status == "Posted" && !d.is_estimate(&i) {
                                    d.publish_draft(id, i)?
                                } else {
                                    d.save_estimate(i)?;
                                    id
                                }
                            } else {
                                d.issue(i)?;
                                d.invoices.last().unwrap().id
                            };
                            if estimate {
                                d.set_estimate_expiry(id, &expiry)?;
                                d.expire_estimates(&today())?;
                            }
                            saved = Some(id);
                            Ok(())
                        });
                        if self.error.is_empty() {
                            self.work.action.clear();
                            self.page = 1;
                            self.page_queries[1].clear();
                            self.flow.list_mode = if estimate { 1 } else { 0 };
                            self.filter = if estimate {
                                "All estimates"
                            } else {
                                "All invoices"
                            }
                            .into();
                            if let Some(id) = saved {
                                self.view_invoice(id);
                            }
                            self.notice = if correction {
                                "Invoice corrected. The journal links to the credit memo and replacement; both versions remain in the invoice history."
                            } else if draft {
                                "Draft saved — continue when you're ready"
                            } else if estimate {
                                "Estimate saved. Accept, renew, or convert it from here."
                            } else {
                                "Invoice posted. Record a payment or print it here."
                            }
                            .into();
                        }
                    }
                    Err(e) => self.error = e,
                }
            }
        }
    }
    fn detail(&mut self, ui: &mut Ui) {
        let Some(i) = self
            .d
            .invoices
            .iter()
            .find(|i| i.id == self.selected)
            .cloned()
        else {
            return;
        };
        let mut related_record = None;
        ui.horizontal(|ui| {
            ui.label(RichText::new(&i.number).size(26.).strong());
            badge(ui, &self.d.status(&i));
        });
        ui.horizontal_wrapped(|ui| {
            if customer_link(ui, &self.d.customer(i.customer), 16.).clicked()
            {
                related_record = Some(crate::records::Target::Customer(i.customer));
            }
            if ui.link(self.d.vehicle_name(&i)).clicked() {
                related_record = Some(crate::records::Target::Vehicle(i.customer, i.vehicle));
            }
        });
        if let Some(target) = related_record {
            self.open_record(target, false);
            return;
        }
        self.invoice_actions(ui, &i);
        ui.add_space(8.);
        ui.horizontal(|ui| {
            for (index, label) in ["Details", "Payments", "Activity"].iter().enumerate() {
                if ui
                    .selectable_label(self.workspace_tab == index, *label)
                    .clicked()
                {
                    self.workspace_tab = index;
                }
            }
        });
        ui.separator();
        match self.workspace_tab {
            1 => self.invoice_payments_tab(ui, &i),
            2 => self.invoice_activity_tab(ui, &i),
            _ => self.invoice_detail_tab(ui, &i),
        }
    }
    fn invoice_detail_tab(&mut self, ui: &mut Ui, i: &Invoice) {
        ui.label(self.d.vehicle_name(i));
        muted(
            ui,
            &format!("{} km  ·  Issued {}  ·  Due {}", i.mileage, i.date, i.due),
        );
        ui.add_space(14.);
        card().show(ui, |ui| {
            ui.label(RichText::new("Line items").strong());
            ui.separator();
            for line in &i.lines {
                report_row(
                    ui,
                    &format!("{} × {}", line.qty, line.description),
                    line.net(),
                    false,
                );
            }
        });
        ui.add_space(10.);
        report_row(ui, "Subtotal", i.subtotal(), false);
        report_row(ui, "HST", i.hst(), false);
        report_row(
            ui,
            if self.d.is_estimate(i) {
                "Estimated total"
            } else {
                "Total"
            },
            i.total(),
            true,
        );
        if self.d.is_estimate(i) {
            muted(
                ui,
                "Estimate only — no receivable or payment is posted until it becomes an invoice.",
            );
        } else {
            report_row(ui, "Paid", self.d.paid(i.id), false);
            report_row(ui, "Balance due", self.d.balance(i), true);
        }
        if !i.note.is_empty() {
            ui.add_space(10.);
            ui.label(RichText::new("Notes").strong());
            ui.label(&i.note);
        }
        self.invoice_labour_attribution(ui, i);
        self.estimate_detail(ui, i);
    }
    fn invoice_payments_tab(&mut self, ui: &mut Ui, i: &Invoice) {
        if self.d.is_estimate(i) {
            muted(
                ui,
                "Payments become available after this estimate is converted to an invoice.",
            );
            return;
        }
        report_row(ui, "Invoice total", i.total(), false);
        report_row(ui, "Balance due", self.d.balance(i), true);
        if self.d.balance(i) > 0 {
            card().fill(bg_color()).show(ui, |ui| {
                ui.label(RichText::new("Record a payment").size(17.).strong());
                ui.horizontal_wrapped(|ui| {
                    ui.label("Amount $");
                    ui.add(TextEdit::singleline(&mut self.payment).desired_width(100.));
                    ComboBox::from_id_salt("payment_method")
                        .selected_text(&self.method)
                        .show_ui(ui, |ui| {
                            for method in ["Cash", "Cheque", "Credit card", "Debit", "E-transfer"] {
                                ui.selectable_value(&mut self.method, method.into(), method);
                            }
                        });
                    ui.label("Date");
                    ui.add(TextEdit::singleline(&mut self.payment_date).desired_width(110.));
                });
                self.payment_account(ui);
                field(ui, "Reference (optional)", &mut self.reference);
                if self.protect(&self.payment_date) {
                    ui.checkbox(&mut self.unlock, "Confirm entry in closed period (logged)");
                }
                if primary(ui, "Record payment").clicked() {
                    if self.protect(&self.payment_date) {
                        self.error = "Confirm the closed-period payment first".into();
                    } else {
                        match cents(&self.payment) {
                            Ok(amount) => {
                                let method = self.method.clone();
                                let date = self.payment_date.clone();
                                let reference = self.reference.clone();
                                let unlock = self.unlock;
                                let bank = if method == "Cash" {
                                    "Cash on hand".into()
                                } else {
                                    self.work.account.clone()
                                };
                                self.commit(|d| {
                                    if unlock {
                                        d.log("Closed-period payment confirmed")
                                    }
                                    d.receive(i.id, amount, &method, &bank, &date, &reference)
                                });
                                self.payment = format!("{:.2}", self.d.balance(i) as f64 / 100.);
                            }
                            Err(error) => self.error = error,
                        }
                    }
                }
            });
        }
        self.available_funds(ui, i);
        ui.add_space(12.);
        ui.label(RichText::new("Payment history").strong());
        let payments = self
            .d
            .payments
            .iter()
            .filter(|payment| payment.invoice == i.id)
            .collect::<Vec<_>>();
        if payments.is_empty() {
            muted(ui, "No payments recorded yet.");
        }
        for payment in payments {
            card().inner_margin(10).show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label(RichText::new(money(payment.amount)).strong());
                    ui.label(&payment.method);
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        muted(ui, &payment.date)
                    });
                });
                if !payment.reference.is_empty() {
                    muted(ui, &payment.reference);
                }
            });
        }
    }
    fn invoice_activity_tab(&mut self, ui: &mut Ui, i: &Invoice) {
        let events = self
            .d
            .ops
            .invoice_events
            .iter()
            .filter(|event| event.invoice == i.id)
            .cloned()
            .collect::<Vec<_>>();
        if events.is_empty() {
            muted(
                ui,
                "This document predates detailed history. Its current version is retained.",
            );
        }
        for event in events.iter().rev() {
            card().inner_margin(12).show(ui, |ui| {
                ui.label(RichText::new(&event.action).strong());
                muted(ui, &event.time);
                if !event.reason.is_empty() {
                    ui.label(&event.reason);
                }
                if let Some(correction) = event.correction.and_then(|id| {
                    self.d.ops.invoice_corrections.iter().find(|correction| correction.id == id)
                }) {
                    muted(ui, &format!("Credit memo {} · replacement {}", correction.credit_memo, correction.replacement));
                }
                CollapsingHeader::new(format!("Saved version · {}", money(event.snapshot.total())))
                    .show(ui, |ui| {
                        ui.label(format!("{} · {}", event.customer_name, event.vehicle_name));
                        ui.label(format!(
                            "Invoice date {} · due {}",
                            event.snapshot.date, event.snapshot.due
                        ));
                        for line in &event.snapshot.lines {
                            report_row(ui, &line.description, line.net(), false);
                        }
                    });
            });
            ui.add_space(8.);
        }
        self.invoice_interest_policy(ui, i);
        if i.status != "Voided" {
            ui.add_space(10.);
            CollapsingHeader::new("Void document").show(ui, |ui| {
                ui.label("Posted invoices are reversed. Documents with payments cannot be voided.");
                field(ui, "Reason (required)", &mut self.reason);
                if ui.button("Void with reversing entry").clicked() {
                    let reason = self.reason.clone();
                    self.commit(|d| d.void(i.id, &reason));
                }
            });
        }
    }
    fn customer_editor(&mut self, ui: &mut Ui) {
        let existing = self.customer.id != 0 && self.work.return_to != "invoice";
        if existing {
            let documents = self
                .d
                .invoices
                .iter()
                .filter(|invoice| invoice.customer == self.customer.id)
                .count();
            let open_balance = self
                .d
                .invoices
                .iter()
                .filter(|invoice| invoice.customer == self.customer.id)
                .map(|invoice| self.d.balance(invoice))
                .sum::<i64>();
            ui.label(RichText::new(&self.customer.name).size(24.).strong());
            ui.horizontal_wrapped(|ui| {
                customer_metric(ui, "OPEN BALANCE", &money(open_balance));
                customer_metric(ui, "DOCUMENTS", &documents.to_string());
                customer_metric(ui, "VEHICLES", &self.customer.vehicles.len().to_string());
                let terms = self
                    .d
                    .payment_terms(
                        self.customer
                            .payment_terms_id
                            .or(self.d.ops.default_customer_terms_id),
                    )
                    .map(|terms| terms.name.clone())
                    .unwrap_or_else(|| "Company default".into());
                customer_metric(ui, "PAYMENT TERMS", &terms);
            });
            ui.horizontal(|ui| {
                for (index, label) in ["Overview", "Vehicles", "Documents", "Activity"]
                    .iter()
                    .enumerate()
                {
                    if ui
                        .selectable_label(self.customer_tab == index, *label)
                        .clicked()
                    {
                        self.customer_tab = index;
                    }
                }
            });
            ui.separator();
            match self.customer_tab {
                1 => self.customer_vehicle_fields(ui),
                2 => self.customer_documents_tab(ui),
                3 => self.customer_activity_tab(ui),
                _ => self.customer_overview_fields(ui),
            }
            if self.customer_tab <= 1 {
                self.save_customer_button(ui);
            }
            return;
        }
        self.customer_overview_fields(ui);
        self.customer_vehicle_fields(ui);
        self.save_customer_button(ui);
    }
    fn customer_overview_fields(&mut self, ui: &mut Ui) {
        ui.scope(|ui| {
            ui.set_max_width(620.);
            ui.label(RichText::new("Contact and invoicing").size(17.).strong());
            field(ui, "Customer name *", &mut self.customer.name);
            field(ui, "Email", &mut self.customer.email);
            field(ui, "Phone", &mut self.customer.phone);
            field(ui, "Billing address", &mut self.customer.address);
            let terms = self
                .d
                .ops
                .payment_terms
                .iter()
                .filter(|terms| terms.active)
                .cloned()
                .collect::<Vec<_>>();
            ComboBox::from_label("Payment terms")
                .selected_text(
                    self.d
                        .payment_terms(self.customer.payment_terms_id)
                        .map(|terms| terms.name.clone())
                        .unwrap_or_else(|| "Use customer default".into()),
                )
                .show_ui(ui, |ui| {
                    ui.selectable_value(
                        &mut self.customer.payment_terms_id,
                        None,
                        "Use customer default",
                    );
                    for terms in &terms {
                        ui.selectable_value(
                            &mut self.customer.payment_terms_id,
                            Some(terms.id),
                            format!("{} · {} days", terms.name, terms.net_days),
                        );
                    }
                });
        });
    }
    fn customer_vehicle_fields(&mut self, ui: &mut Ui) {
        ui.separator();
        ui.label(RichText::new("Linked vehicles").size(18.).strong());
        for (k, v) in self.customer.vehicles.iter_mut().enumerate() {
            ui.push_id(k, |ui| {
                card().fill(bg_color()).show(ui, |ui| {
                    field(ui, "Year, make & model *", &mut v.name);
                    ui.horizontal(|ui| {
                        ui.label("Plate");
                        ui.add(TextEdit::singleline(&mut v.plate).desired_width(150.));
                        ui.label("VIN");
                        ui.add(TextEdit::singleline(&mut v.vin).desired_width(240.));
                    });
                    field(ui, "Last odometer (km)", &mut v.mileage);
                });
            });
        }
        if ui.button("+ Add vehicle").clicked() {
            self.customer.vehicles.push(Vehicle::default())
        }
    }
    fn save_customer_button(&mut self, ui: &mut Ui) {
        ui.add_space(12.);
        if primary(ui, "Save customer").clicked() {
            if self.customer.name.trim().is_empty()
                || self
                    .customer
                    .vehicles
                    .iter()
                    .any(|v| v.name.trim().is_empty())
            {
                self.error = "Enter a customer name and a name for each vehicle".into()
            } else {
                let mut c = self.customer.clone();
                let mut saved_customer = c.id;
                self.commit(|d| {
                    if c.id == 0 {
                        c.id = d.id();
                        d.customers.push(c.clone())
                    } else if let Some(existing) = d.customers.iter_mut().find(|x| x.id == c.id) {
                        *existing = c.clone()
                    }
                    saved_customer = c.id;
                    d.log(format!("Customer saved · {}", c.name));
                    Ok(())
                });
                if self.error.is_empty() {
                    if self.work.return_to == "invoice" {
                        self.select_invoice_customer(saved_customer);
                        self.dialog = "invoice".into();
                        self.work.return_to.clear();
                    } else {
                        self.dialog.clear()
                    }
                }
            }
        }
    }
    fn customer_documents_tab(&mut self, ui: &mut Ui) {
        ui.horizontal(|ui| {
            if primary(ui, "+ New invoice").clicked() {
                self.start_customer_document(self.customer.id, false);
            }
            if ui.button("New estimate").clicked() {
                self.start_customer_document(self.customer.id, true);
            }
            if ui.button("Statement").clicked() {
                self.work.party = self.customer.id;
                self.work.statement_vehicle = None;
                self.dialog = "statement".into();
            }
        });
        let documents = self
            .d
            .invoices
            .iter()
            .filter(|invoice| invoice.customer == self.customer.id)
            .cloned()
            .collect::<Vec<_>>();
        if documents.is_empty() {
            muted(ui, "No invoices or estimates for this customer yet.");
        }
        for document in documents.iter().rev() {
            card().inner_margin(12).show(ui, |ui| {
                ui.horizontal(|ui| {
                    if ui.link(RichText::new(&document.number).strong()).clicked() {
                        self.view_invoice(document.id);
                    }
                    badge(ui, &self.d.status(document));
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.label(RichText::new(money(document.total())).strong())
                    });
                });
                muted(
                    ui,
                    &format!(
                        "{} · {} · {}",
                        document.date,
                        self.d.vehicle_name(document),
                        document
                            .lines
                            .iter()
                            .map(|line| line.description.clone())
                            .collect::<Vec<_>>()
                            .join(", ")
                    ),
                );
            });
            ui.add_space(7.);
        }
    }
    fn customer_activity_tab(&mut self, ui: &mut Ui) {
        let customer_id = self.customer.id;
        let mut activity = Vec::<(String, String, String, Option<u64>)>::new();
        for event in self
            .d
            .ops
            .invoice_events
            .iter()
            .filter(|event| event.snapshot.customer == customer_id)
        {
            if ![
                "Payment received",
                "Credit issued",
                "Deposit applied",
                "Credit applied",
            ]
            .contains(&event.action.as_str())
            {
                activity.push((
                    event.time.clone(),
                    event.action.clone(),
                    event.reason.clone(),
                    Some(event.invoice),
                ));
            }
        }
        for payment in &self.d.payments {
            let Some(invoice) = self.d.invoices.iter().find(|invoice| invoice.id == payment.invoice)
            else {
                continue;
            };
            if invoice.customer == customer_id {
                activity.push((
                    payment.date.clone(),
                    format!("Payment · {}", money(self.d.received(payment))),
                    format!("{} · {}", payment.method, payment.reference),
                    Some(invoice.id),
                ));
            }
        }
        for credit in self
            .d
            .ops
            .credits
            .iter()
            .filter(|credit| credit.customer == customer_id)
        {
            activity.push((
                credit.date.clone(),
                format!("Credit note CR-{} · {}", credit.id, money(credit.net + credit.hst)),
                credit.reason.clone(),
                Some(credit.invoice),
            ));
        }
        for deposit in self
            .d
            .ops
            .deposits
            .iter()
            .filter(|deposit| deposit.customer == customer_id)
        {
            activity.push((
                deposit.date.clone(),
                format!(
                    "{} DEP-{} received · {}",
                    if deposit.kind == "Correction credit" {
                        "Correction credit"
                    } else {
                        "Deposit"
                    },
                    deposit.id,
                    money(deposit.amount)
                ),
                format!("{} · {}", deposit.method, deposit.reference),
                deposit.correction_invoice,
            ));
        }
        for (kind, allocations) in [
            ("Deposit", &self.d.ops.deposit_allocations),
            ("Credit", &self.d.ops.credit_allocations),
        ] {
            for allocation in allocations.iter().filter(|allocation| {
                self.d
                    .invoices
                    .iter()
                    .any(|invoice| invoice.id == allocation.invoice && invoice.customer == customer_id)
            }) {
                activity.push((
                    allocation.date.clone(),
                    format!(
                        "{} {} · {} INV-{}",
                        if allocation.amount < 0 {
                            "Released"
                        } else {
                            "Applied"
                        },
                        kind,
                        money(allocation.amount.abs()),
                        self.d
                            .invoices
                            .iter()
                            .find(|invoice| invoice.id == allocation.invoice)
                            .map(|invoice| invoice.number.as_str())
                            .unwrap_or("unknown")
                    ),
                    format!("{kind} {}", allocation.source),
                    Some(allocation.invoice),
                ));
            }
        }
        for refund in &self.d.ops.refunds {
            let refund_customer = match refund.kind.as_str() {
                "Credit" => self
                    .d
                    .ops
                    .credits
                    .iter()
                    .find(|credit| credit.id == refund.source)
                    .map(|credit| credit.customer),
                "Deposit" => self
                    .d
                    .ops
                    .deposits
                    .iter()
                    .find(|deposit| deposit.id == refund.source)
                    .map(|deposit| deposit.customer),
                _ => None,
            };
            if refund_customer == Some(customer_id) {
                activity.push((
                    refund.date.clone(),
                    format!("{} refund · {}", refund.kind, money(refund.amount)),
                    refund.reason.clone(),
                    None,
                ));
            }
        }
        activity.sort_by(|left, right| right.0.cmp(&left.0));
        if activity.is_empty() {
            muted(
                ui,
                "Customer activity will appear here as documents and account transactions are recorded.",
            );
        }
        let mut open_invoice = None;
        for (date, title, detail, invoice) in activity {
            ui.horizontal(|ui| {
                muted(ui, &date);
                ui.label(RichText::new(title).strong());
                if let Some(invoice_id) = invoice {
                    if let Some(number) = self
                        .d
                        .invoices
                        .iter()
                        .find(|document| document.id == invoice_id)
                        .map(|document| document.number.clone())
                    {
                        if ui.link(number).clicked() {
                            open_invoice = Some(invoice_id);
                        }
                    }
                }
            });
            if !detail.trim().is_empty() {
                muted(ui, &detail);
            }
            ui.separator();
        }
        if let Some(invoice_id) = open_invoice {
            self.view_invoice(invoice_id);
        }
    }
    fn history(&mut self, ui: &mut Ui) {
        self.popup_width(ui, 780.);
        ui.label(RichText::new(&self.customer.name).size(23.).strong());
        if ui.button("Statement / reminder letter").clicked() {
            self.work.party = self.customer.id;
            self.work.statement_vehicle = None;
            self.dialog = "statement".into();
        }
        let customer = self.customer.id;
        ui.horizontal(|ui| {
            if ui.button("View estimates").clicked() {
                self.show_customer_documents(customer, true)
            }
            if ui.button("+ New invoice").clicked() {
                self.start_customer_document(customer, false)
            }
        });
        let vehicles = self.customer.vehicles.clone();
        for (k, v) in vehicles.iter().enumerate() {
            ui.add_space(12.);
            ui.label(RichText::new(&v.name).size(18.).strong());
            muted(
                ui,
                &format!("Plate {} · VIN {} · Last {} km", v.plate, v.vin, v.mileage),
            );
            for i in self
                .d
                .invoices
                .clone()
                .into_iter()
                .filter(|i| i.customer == self.customer.id && i.vehicle == k)
                .collect::<Vec<_>>()
            {
                ui.horizontal(|ui| {
                    if ui.link(&i.number).clicked() {
                        self.view_invoice(i.id)
                    }
                    muted(ui, &i.date);
                    ui.label(
                        i.lines
                            .iter()
                            .map(|l| l.description.clone())
                            .collect::<Vec<_>>()
                            .join(", "),
                    );
                    ui.label(money(i.total()));
                    badge(ui, &self.d.status(&i));
                });
            }
        }
    }
    pub(super) fn full_page_dialog_active(&self) -> bool {
        matches!(
            self.dialog.as_str(),
            "invoice" | "detail" | "customer" | "expense" | "history"
                | "item" | "prices" | "journal" | "branding" | "empty" | "vendor"
                | "purchase_detail" | "companies" | "print" | "email" | "statement"
                | "money" | "recurring" | "asset" | "transfer" | "bank_match"
                | "interest_edit" | "tax_adjust" | "convert_estimate" | "renew_estimate"
        )
    }
    pub(super) fn full_page_dialog(&mut self, ui: &mut Ui) {
        let mode = self.dialog.clone();
        if self.pending_workspace_close && self.pending_workspace_close_dialog != mode {
            self.pending_workspace_close = false;
            self.pending_workspace_close_dialog.clear();
        }
        let title = match mode.as_str() {
            "invoice" => if self.estimate {
                if self.work.edit_invoice > 0 { "Edit estimate" } else { "New estimate" }
            } else if self.work.edit_invoice > 0 { "Edit invoice draft" } else { "New invoice" },
            "branding" => "Invoice & estimate design",
            "detail" => "Invoice details",
            "customer" => "Customer & vehicles",
            "vendor" => "Supplier",
            "expense" => "Record a purchase",
            "history" => "Vehicle service history",
            "item" => "Catalog item",
            "prices" => "Cost & price history",
            "journal" => "Advanced · Manual journal entry",
            "empty" => "Start an empty business",
            "purchase_detail" => "Purchase details",
            "companies" => "Companies",
            "print" => "Print & PDF",
            "email" => "Email document",
            "statement" => "Customer statement",
            "money" => "Record transaction",
            "recurring" => "Recurring expense",
            "asset" => "Fixed asset",
            "transfer" => "Transfer",
            "bank_match" => "Match bank transaction",
            "interest_edit" => "Interest change",
            "tax_adjust" => "HST adjustment",
            "convert_estimate" => "Create invoice from estimate",
            "renew_estimate" => "Renew estimate",
            _ => "Details",
        };
        ui.horizontal(|ui| {
            ui.label(RichText::new(title).size(24.).strong());
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if ui.button("Close  ×").clicked() {
                    if matches!(
                        mode.as_str(),
                        "invoice" | "customer" | "vendor" | "expense" | "item"
                            | "journal" | "branding" | "money" | "recurring" | "asset"
                            | "transfer" | "bank_match" | "interest_edit" | "tax_adjust"
                            | "email" | "companies" | "convert_estimate" | "renew_estimate"
                    ) {
                        self.pending_workspace_close = true;
                        self.pending_workspace_close_dialog = mode.clone();
                    } else if matches!(mode.as_str(), "convert_estimate" | "renew_estimate") {
                        self.dialog = "detail".into();
                    } else if self.work.return_to == "invoice" {
                        self.dialog = "invoice".into();
                        self.work.return_to.clear();
                    } else {
                        self.dialog.clear();
                    }
                    self.error.clear();
                }
            });
        });
        if self.pending_workspace_close {
            Frame::new()
                .fill(warning_fill_color())
                .corner_radius(6.)
                .inner_margin(10)
                .show(ui, |ui| {
                    ui.horizontal_wrapped(|ui| {
                        ui.label(
                            RichText::new("Discard unsaved changes?")
                                .strong()
                                .color(orange_color()),
                        );
                        if ui.button("Keep editing").clicked() {
                            self.pending_workspace_close = false;
                            self.pending_workspace_close_dialog.clear();
                        }
                        if ui.button("Discard changes").clicked() {
                            self.pending_workspace_close = false;
                            self.pending_workspace_close_dialog.clear();
                            if matches!(mode.as_str(), "convert_estimate" | "renew_estimate") {
                                self.dialog = "detail".into();
                            } else if mode == "companies" {
                                self.work.company_name.clear();
                                self.work.copy_contacts = false;
                                self.dialog.clear();
                            } else if self.work.return_to == "invoice" {
                                self.dialog = "invoice".into();
                                self.work.return_to.clear();
                            } else {
                                self.dialog.clear();
                            }
                            self.error.clear();
                            self.notice.clear();
                        }
                    });
                });
        }
        ui.separator();
        ScrollArea::both()
            .id_salt(("full_page_dialog", self.active_tab_id(), mode.clone()))
            .auto_shrink([false, false])
            .show(ui, |ui| {
                match mode.as_str() {
                    "branding" => self.branding_editor(ui),
                    "invoice" => self.invoice_editor(ui),
                    "detail" => self.detail(ui),
                    "customer" => self.customer_editor(ui),
                    "vendor" => self.vendor_form(ui),
                    "expense" => self.purchase_editor(ui),
                    "purchase_detail" => self.purchase_detail(ui),
                    "history" => self.history(ui),
                    "item" => self.item_editor(ui),
                    "journal" => self.journal_editor(ui),
                    "companies" | "print" | "email" | "statement" | "money"
                    | "recurring" | "asset" | "transfer" | "bank_match"
                    | "interest_edit" | "tax_adjust" => self.operation_full_page(ui),
                    "convert_estimate" | "renew_estimate" => self.estimate_workflow_page(ui),
                    "prices" => {
                        ui.label("Every saved change to a common item's supplier cost and selling price.");
                        for price in self.d.prices.iter().rev() {
                            ui.add_space(8.);
                            ui.label(RichText::new(format!("{} · {}", price.date, price.item)).strong());
                            ui.label(format!(
                                "Cost {} → {} ({:+.1}%)   |   Selling price {} → {}",
                                money(price.old_cost),
                                money(price.new_cost),
                                if price.old_cost > 0 {
                                    (price.new_cost - price.old_cost) as f64 / price.old_cost as f64 * 100.
                                } else { 0. },
                                money(price.old_price),
                                money(price.new_price)
                            ));
                            ui.separator();
                        }
                        if self.d.prices.is_empty() {
                            muted(ui, "No changes yet. Edit a catalog item to start tracking.");
                        }
                    },
                    "empty" => {
                        ui.label("This clears the active sample books and starts with no customers or transactions. A dated backup is saved first. Use this only when you are ready to enter your own records.");
                        if primary(ui, "Back up & start empty").clicked() {
                            let backup = self.store.as_ref()
                                .ok_or("Database unavailable".to_string())
                                .and_then(|store| store.backup());
                            match backup {
                                Ok(_) => {
                                    self.commit(|data| {
                                        let settings = data.settings.clone();
                                        let catalog = data.catalog.clone();
                                        *data = Data::default();
                                        data.settings = settings;
                                        data.catalog = catalog;
                                        data.log("Empty business started after local backup");
                                        Ok(())
                                    });
                                    if self.error.is_empty() {
                                        self.dialog.clear();
                                        self.selected = 0;
                                        self.record = None;
                                        self.flow = Default::default();
                                        self.brand = self.d.ops.document_style.clone();
                                        self.brand_logo_path.clear();
                                        self.settings_invoice_start = self.d.ops.invoice_start;
                                        self.work.account = self.d.ops.bank.clone();
                                        self.work.category = "Parts & supplies".into();
                                        self.work.share = None;
                                        self.work.policy_loaded = false;
                                        self.work.reconciliation_entries.clear();
                                        self.work.preview = None;
                                        self.work.confirmed_import = false;
                                        self.work.tax_amends = None;
                                        self.work.tax_amendment_reason.clear();
                                        self.work.new_employee.clear();
                                    }
                                },
                                Err(error) => self.error = error,
                            }
                        }
                    },
                    _ => {},
                }
                if !self.d.settings.lock_date.is_empty() {
                    ui.checkbox(&mut self.unlock, "Allow an entry in a closed period (audited)");
                }
                if !self.error.is_empty() {
                    ui.colored_label(orange_color(), &self.error);
                }
                if !self.notice.is_empty() {
                    ui.label(RichText::new(&self.notice).color(accent()).size(12.));
                }
            });
    }
    fn workspace_breadcrumb(&mut self, ui: &mut Ui) {
        ui.horizontal(|ui| {
            if !self.full_page_dialog_active() && self.can_go_back() {
                if ui.small_button("← Back").clicked() {
                    self.history_step(false);
                }
            }
            ui.label(RichText::new("Workspace").color(muted_color()));
            ui.label(RichText::new("›").color(muted_color()));
            ui.label(RichText::new(self.current_page_label()).strong());
            if self.full_page_dialog_active() {
                let detail = match self.dialog.as_str() {
                    "convert_estimate" => "Create invoice",
                    "renew_estimate" => "Renew estimate",
                    _ => self.dialog.as_str(),
                };
                ui.label(RichText::new("›").color(muted_color()));
                ui.label(RichText::new(detail).color(muted_color()));
            }
        });
        ui.add_space(5.);
    }
    fn item_editor(&mut self, ui: &mut Ui) {
        self.popup_width(ui, 550.);
        let exists = self.d.catalog.iter().any(|i| i.name == self.item.name);
        field(ui, "Item name", &mut self.item.name);
        ui.label("Category");
        ComboBox::from_id_salt("item_type")
            .selected_text(&self.item.category)
            .show_ui(ui, |ui| {
                for c in ["Parts", "Labour", "Fees"] {
                    ui.selectable_value(&mut self.item.category, c.into(), c);
                }
            });
        field(ui, "Selling price before tax ($)", &mut self.item_price);
        field(
            ui,
            "Latest supplier cost before tax ($)",
            &mut self.item_cost,
        );
        ui.horizontal(|ui| {
            ui.label("Billed hours (internal)");
            ui.add(
                DragValue::new(&mut self.item.hours)
                    .range(0..=100000)
                    .speed(5)
                    .custom_formatter(|v, _| format!("{:.2}", v / 100.))
                    .custom_parser(|s| s.parse::<f64>().ok().map(|n| n * 100.)),
            );
        });
        ui.checkbox(&mut self.item.taxable, "Subject to HST");
        muted(
            ui,
            if exists {
                "Saving records both cost and selling-price changes."
            } else {
                "A new item will be added to the common-item catalog."
            },
        );
        ui.horizontal(|ui| {
            if exists && ui.button("Delete item").clicked() {
                let name = self.item.name.clone();
                self.commit(|d| {
                    d.catalog.retain(|i| i.name != name);
                    d.log(format!("Catalog item deleted · {name}"));
                    Ok(())
                });
                if self.error.is_empty() {
                    self.dialog.clear();
                }
            }
        });
        if primary(ui, "Save item & track price").clicked() {
            match (
                cents(&self.item_price),
                cents(if self.item_cost.is_empty() {
                    "0"
                } else {
                    &self.item_cost
                }),
            ) {
                (Ok(price), Ok(cost))
                    if price >= 0 && cost >= 0 && !self.item.name.trim().is_empty() =>
                {
                    let mut item = self.item.clone();
                    item.price = price;
                    item.cost = cost;
                    self.commit(|d| {
                        let old = d.catalog.iter().find(|i| i.name == item.name).cloned();
                        d.prices.push(PriceChange {
                            date: today(),
                            item: item.name.clone(),
                            old_cost: old.as_ref().map(|i| i.cost).unwrap_or(0),
                            new_cost: cost,
                            old_price: old.as_ref().map(|i| i.price).unwrap_or(0),
                            new_price: price,
                        });
                        if let Some(i) = d.catalog.iter_mut().find(|i| i.name == item.name) {
                            *i = item.clone()
                        } else {
                            d.catalog.push(item.clone())
                        }
                        d.log(format!("Catalog price updated · {}", item.name));
                        Ok(())
                    });
                    if self.error.is_empty() {
                        self.dialog.clear()
                    }
                }
                _ => self.error = "Enter a name, a positive price, and a valid cost".into(),
            }
        }
    }
    fn modal(&mut self, ctx: &Context) {
        if self.full_page_dialog_active() {
            return;
        }
        if self.dialog.is_empty() {
            return;
        }
        if self.is_record_workspace() {
            return;
        }
        if self.extended_modal(ctx) {
            return;
        }
        let mode = self.dialog.clone();
        let title = match mode.as_str() {
            "invoice" => {
                if self.estimate {
                    if self.work.edit_invoice > 0 {
                        "Edit estimate"
                    } else {
                        "New estimate"
                    }
                } else {
                    if self.work.edit_invoice > 0 {
                        "Edit invoice draft"
                    } else {
                        "New invoice"
                    }
                }
            }
            "branding" => "Invoice & estimate design",
            "detail" => "Invoice details",
            "customer" => "Customer & vehicles",
            "expense" => "Record a purchase",
            "history" => "Vehicle service history",
            "item" => "Catalog item",
            "prices" => "Cost & price history",
            "journal" => "Advanced · Manual journal entry",
            "empty" => "Start an empty business",
            _ => "Details",
        };
        let mut open = true;
        self.popup_window(ctx,title,"modal").open(&mut open).show(ctx,|ui|{self.popup_controls(ui);ScrollArea::both().id_salt(("modal_scroll",self.active_tab_id(),mode.clone(),self.popup_fullscreen)).auto_shrink([false,true]).max_height(ctx.screen_rect().height()-130.).show(ui,|ui|{match mode.as_str(){"branding"=>self.branding_editor(ui),"invoice"=>self.invoice_editor(ui),"detail"=>self.detail(ui),"customer"=>self.customer_editor(ui),"expense"=>self.purchase_editor(ui),"history"=>self.history(ui),"item"=>self.item_editor(ui),"journal"=>self.journal_editor(ui),"prices"=>{self.popup_width(ui,760.);ui.label("Every saved change to a common item's supplier cost and selling price.");for p in self.d.prices.iter().rev(){ui.add_space(8.);ui.label(RichText::new(format!("{} · {}",p.date,p.item)).strong());ui.label(format!("Cost {} → {} ({:+.1}%)   |   Selling price {} → {}",money(p.old_cost),money(p.new_cost),if p.old_cost>0{(p.new_cost-p.old_cost)as f64/p.old_cost as f64*100.}else{0.},money(p.old_price),money(p.new_price)));ui.separator();}if self.d.prices.is_empty(){muted(ui,"No changes yet. Edit a catalog item to start tracking.");}},"empty"=>{self.popup_width(ui,510.);ui.label("This clears the active sample books and starts with no customers or transactions. A dated backup is saved first. Use this only when you are ready to enter your own records.");if primary(ui,"Back up & start empty").clicked(){let b=self.store.as_ref().ok_or("Database unavailable".to_string()).and_then(|s|s.backup());match b{Ok(_)=>{self.commit(|d|{let settings=d.settings.clone();let catalog=d.catalog.clone();*d=Data::default();d.settings=settings;d.catalog=catalog;d.log("Empty business started after local backup");Ok(())});if self.error.is_empty(){self.dialog.clear()}},Err(e)=>self.error=e}}},_=>{}}if !self.d.settings.lock_date.is_empty(){ui.checkbox(&mut self.unlock,"Allow an entry in a closed period (audited)");}if !self.error.is_empty(){ui.add_space(10.);ui.colored_label(error_color(),&self.error);}if !self.notice.is_empty(){ui.add_space(8.);ui.label(RichText::new(&self.notice).color(accent()).size(12.));}});});
        if !open {
            if self.work.return_to == "invoice" {
                self.dialog = "invoice".into();
                self.work.return_to.clear();
            } else {
                self.dialog.clear();
            }
            self.error.clear();
        }
    }
}
impl eframe::App for ShopApp {
    fn update(&mut self, ctx: &Context, _frame: &mut eframe::Frame) {
        self.poll_jobs(ctx);
        self.periodic_work(ctx);
        self.frames += 1;
        if let Some(path) = &self.shot {
            let captured = ctx.input(|i| {
                i.events.iter().find_map(|e| {
                    if let Event::Screenshot { image, .. } = e {
                        Some(image.clone())
                    } else {
                        None
                    }
                })
            });
            if let Some(img) = captured {
                let bytes: Vec<u8> = img.pixels.iter().flat_map(|c| c.to_array()).collect();
                if let Some(p) = std::path::Path::new(path).parent() {
                    let _ = std::fs::create_dir_all(p);
                }
                match image::save_buffer(
                    path,
                    &bytes,
                    img.size[0] as u32,
                    img.size[1] as u32,
                    image::ColorType::Rgba8,
                ) {
                    Ok(()) => ctx.send_viewport_cmd(ViewportCommand::Close),
                    Err(e) => {
                        eprintln!("Screenshot failed: {e}");
                        ctx.send_viewport_cmd(ViewportCommand::Close)
                    }
                }
            }
            if self.frames == 120 {
                ctx.send_viewport_cmd(ViewportCommand::Screenshot(Default::default()));
            }
            ctx.request_repaint();
        }
        self.ensure_navigation();
        self.navigation_shortcuts(ctx);
        SidePanel::left("sidebar")
            .exact_width(224.)
            .resizable(false)
            .frame(
                Frame::new()
                    .fill(Color32::from_rgb(25, 48, 42))
                    .inner_margin(18),
            )
            .show(ctx, |ui| {
                ui.add_space(16.);
                ui.horizontal(|ui| {
                    let (r, _) = ui.allocate_exact_size(vec2(32., 32.), Sense::hover());
                    ui.painter()
                        .rect_filled(r, 9., Color32::from_rgb(197, 221, 161));
                    ui.painter().text(
                        r.center(),
                        Align2::CENTER_CENTER,
                        "S",
                        FontId::proportional(24.),
                        Color32::from_rgb(30, 51, 47),
                    );
                    ui.label(
                        RichText::new("shopledger")
                            .size(23.)
                            .strong()
                            .color(Color32::WHITE),
                    );
                });
                ui.add_space(13.);
                ui.label(
                    RichText::new("AUTO SHOP ACCOUNTING")
                        .size(9.)
                        .color(Color32::from_rgb(154, 179, 162)),
                );
                ui.add_space(31.);
                nav_group_label(ui, "WORK");
                for (page, icon, name) in [(0, "▦", "Overview"), (9, "+", "Daily operations")] {
                    if nav(ui, icon, name, self.page == page) {
                        self.navigate_page(page);
                    }
                }
                nav_group_label(ui, "SALES");
                for (page, icon, name) in [
                    (1, "▤", "Invoices & estimates"),
                    (2, "♧", "Customers & vehicles"),
                    (3, "◇", "Items & packages"),
                ] {
                    if nav(ui, icon, name, self.page == page) {
                        self.navigate_page(page);
                    }
                }
                nav_group_label(ui, "PURCHASES");
                if nav(ui, "↘", "Purchases & expenses", self.page == 4) {
                    self.navigate_page(4);
                }
                nav_group_label(ui, "ACCOUNTING");
                for (page, icon, name) in [
                    (5, "▥", "Banking"),
                    (6, "▧", "Reports & HST"),
                    (7, "≡", "Journals & ledger"),
                    (12, "⊞", "Chart of accounts"),
                ] {
                    if nav(ui, icon, name, self.page == page) {
                        self.navigate_page(page);
                    }
                }
                nav_group_label(ui, "MANAGE");
                if nav(ui, "⚙", "Settings & data", self.page == 8) {
                    self.navigate_page(8);
                }
                ui.with_layout(Layout::bottom_up(Align::Min), |ui| {
                    ui.add_space(18.);
                    ui.horizontal(|ui| {
                        avatar(ui, "Maple Street", 30.);
                        ui.vertical(|ui| {
                            ui.label(
                                RichText::new(&self.d.settings.shop)
                                    .color(Color32::WHITE)
                                    .size(12.)
                                    .strong(),
                            );
                            ui.label(
                                RichText::new("Sole proprietor · Ontario")
                                    .size(10.)
                                    .color(Color32::from_rgb(151, 178, 159)),
                            );
                        });
                    });
                    ui.add_space(20.);
                    Frame::new()
                        .fill(Color32::from_rgb(40, 65, 52))
                        .corner_radius(8.)
                        .inner_margin(13)
                        .show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            ui.label(
                                RichText::new("Built for your shop.")
                                    .color(Color32::from_rgb(205, 224, 177))
                                    .strong()
                                    .size(13.),
                            );
                            ui.label(
                                RichText::new("Local books. A clearer picture.")
                                    .color(Color32::from_rgb(163, 187, 167))
                                    .size(11.),
                            );
                        });
                });
            });
        TopBottomPanel::top("topbar")
            .exact_height(72.)
            .frame(
                Frame::new()
                    .fill(card_color())
                    .inner_margin(Margin::symmetric(30, 16)),
            )
            .show(ctx, |ui| {
                let wide = ui.available_width() > 1000.;
                ui.horizontal(|ui| {
                    let (search_icon, _) = ui.allocate_exact_size(vec2(20., 20.), Sense::hover());
                    ui.painter().circle_stroke(
                        search_icon.min + vec2(8., 8.),
                        6.,
                        Stroke::new(1.5_f32, muted_color()),
                    );
                    ui.painter().line_segment(
                        [
                            search_icon.min + vec2(12.5, 12.5),
                            search_icon.min + vec2(18., 18.),
                        ],
                        Stroke::new(1.5_f32, muted_color()),
                    );
                    let response = ui.add(
                        TextEdit::singleline(&mut self.global_query)
                            .id(Id::new("global_search"))
                            .hint_text("Search all records…")
                            .desired_width((ui.available_width() - 400.).clamp(130., 300.))
                            .frame(false),
                    );
                    if response.changed() && !self.global_query.trim().is_empty() {
                        self.open_global_search();
                    }
                    if ui.button("Search all").clicked() {
                        self.open_global_search();
                    }
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        avatar(ui, "Shop Owner", 30.);
                        if ui.button(format!("{}  ▾", self.d.settings.shop)).clicked() {
                            self.dialog = "companies".into();
                        }
                        if wide {
                            ui.label(
                                RichText::new(Local::now().format("%a, %b %-d, %Y").to_string())
                                    .color(muted_color())
                                    .size(12.),
                            );
                        }
                        if self.d.demo && wide {
                            badge(ui, "Sample business");
                        }
                        ui.menu_button(RichText::new("+  New").color(accent()).strong(), |ui| {
                            if ui.button("Invoice").clicked() {
                                self.new_invoice();
                                ui.close_menu();
                            }
                            if ui.button("Estimate").clicked() {
                                self.new_invoice();
                                self.estimate = true;
                                ui.close_menu();
                            }
                            if ui.button("Purchase").clicked() {
                                self.new_expense();
                                ui.close_menu();
                            }
                            if ui.button("Customer").clicked() {
                                self.new_customer();
                                ui.close_menu();
                            }
                            if ui.button("Supplier").clicked() {
                                self.work.vendor = Vendor::default();
                                self.workspace_tab = 0;
                                self.dialog = "vendor".into();
                                ui.close_menu();
                            }
                        });
                    });
                });
            });
        self.navigation_bar(ctx);
        self.record_workspace(ctx);
        TopBottomPanel::bottom("status")
            .exact_height(31.)
            .frame(Frame::new().fill(bg_color()).inner_margin(Margin::symmetric(28, 5)))
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    if self.error.is_empty() {
                        ui.label(
                            RichText::new(if self.notice.is_empty() {
                                "●  Local database ready"
                            } else {
                                &self.notice
                            })
                            .color(accent())
                            .size(11.),
                        );
                    } else {
                        ui.label(RichText::new(&self.error).color(orange_color()).size(11.));
                    }
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.label(
                            RichText::new("ShopLedger  /  Desktop accounting")
                                .color(muted_color())
                                .size(10.),
                        );
                    });
                });
            });
        CentralPanel::default()
            .frame(
                Frame::new()
                    .fill(bg_color())
                    .inner_margin(Margin::symmetric(30, 26)),
            )
            .show(ctx, |ui| {
                self.workspace_breadcrumb(ui);
                if !self.full_page_dialog_active() {
                    self.page_search_bar(ui);
                }
                ScrollArea::vertical()
                    .id_salt((
                        "main_scroll",
                        self.active_tab_id(),
                        self.page,
                        self.record.clone().map(|r| format!("{r:?}")),
                    ))
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        if self.full_page_dialog_active() {
                            self.full_page_dialog(ui);
                            return;
                        }
                        if self.local_results_page() {
                            self.record_search_results(ui, false);
                            return;
                        }
                        match self.page {
                            10 => self.record_search_results(ui, true),
                            11 => self.record_detail(ui),
                            0 => self.dashboard(ui),
                            1 => self.invoices(ui),
                            2 => self.customers(ui),
                            3 => self.catalog(ui),
                            4 => self.expenses(ui),
                            5 => self.banking_full(ui),
                            6 => self.reports(ui),
                            7 => self.journals(ui),
                            9 => self.operations(ui),
                            12 => self.chart_of_accounts_workspace(ui),
                            _ => {
                                self.settings_workspace(ui);
                            }
                        }
                    });
            });
        self.modal(ctx);
        self.navigation_confirmations(ctx);
        self.sync_navigation();
    }
}
fn card() -> Frame {
    Frame::new()
        .fill(card_color())
        .stroke(Stroke::new(1.0_f32, border_color()))
        .corner_radius(10.)
        .inner_margin(20)
}
fn journal_table_frame() -> Frame {
    card().inner_margin(6).corner_radius(6.)
}

fn journal_cell(ui: &mut Ui, width: f32, right_align: bool, content: impl FnOnce(&mut Ui)) {
    let layout = if right_align {
        Layout::right_to_left(Align::Center)
    } else {
        Layout::left_to_right(Align::Center)
    };
    ui.allocate_ui_with_layout(vec2(width, 18.), layout, |ui| {
        ui.set_width(width);
        content(ui);
    });
}

fn journal_text(ui: &mut Ui, width: f32, text: &str) {
    journal_cell(ui, width, false, |ui| {
        ui.add(Label::new(text).truncate()).on_hover_text(text);
    });
}

fn journal_link(ui: &mut Ui, text: &str) -> Response {
    ui.add(Button::new(RichText::new(text).color(accent()).underline()).frame(false).truncate())
}

fn journal_amount(ui: &mut Ui, width: f32, amount: Option<i64>) {
    journal_cell(ui, width, true, |ui| {
        if let Some(amount) = amount {
            let text = money(amount);
            ui.add(Label::new(RichText::new(&text).monospace()).truncate())
                .on_hover_text(&text);
        }
    });
}

fn journal_correction_kind(entry: &Entry) -> Option<&'static str> {
    if entry.journal != "Sales" {
        return None;
    }
    if entry.memo.starts_with("Invoice correction reversal") {
        Some("Reversal")
    } else if entry.memo.starts_with("Correction credit memo ·") {
        Some("Credit memo")
    } else if entry.memo.starts_with("Corrected invoice") {
        Some("Replacement")
    } else {
        None
    }
}

fn journal_matches(entry: &Entry, query: &str) -> bool {
    if query.trim().is_empty() {
        return true;
    }
    let mut text = format!("{} {} {} {}", entry.date, entry.reference, entry.memo, entry.journal);
    for (account, amount) in &entry.splits {
        text.push_str(&format!(" {account} {}", money(*amount)));
    }
    crate::records::matches(query, &text)
}

fn primary(ui: &mut Ui, s: &str) -> Response {
    ui.add(
        Button::new(RichText::new(s).color(on_primary(accent_fill())).strong())
            .fill(accent_fill())
            .stroke(Stroke::NONE)
            .corner_radius(6.),
    )
}
fn muted(ui: &mut Ui, s: &str) {
    ui.label(RichText::new(s).color(muted_color()).size(12.));
}
fn customer_link(ui: &mut Ui, name: &str, size: f32) -> Response {
    ui.scope(|ui| {
        ui.visuals_mut().hyperlink_color = ink();
        ui.link(RichText::new(name).size(size).underline().strong())
    })
    .inner
}

fn field(ui: &mut Ui, label: &str, text: &mut String) {
    ui.label(RichText::new(label).size(12.).color(muted_color()));
    ui.add(TextEdit::singleline(text).desired_width(f32::INFINITY));
}
fn badge(ui: &mut Ui, s: &str) {
    let (color, fill) = if ["Overdue", "Outstanding"].contains(&s) {
        (orange_color(), warning_fill_color())
    } else if [
        "Estimate",
        "Converted",
        "Voided",
        "Declined",
        "Expired",
        "Draft",
    ]
    .contains(&s)
    {
        (muted_color(), bg_color())
    } else {
        (accent(), pale_color())
    };
    Frame::new()
        .fill(fill)
        .corner_radius(5.)
        .inner_margin(Margin::symmetric(9, 4))
        .show(ui, |ui| {
            ui.label(RichText::new(s).size(11.).color(color));
        });
}
fn avatar(ui: &mut Ui, name: &str, size: f32) {
    let (r, _) = ui.allocate_exact_size(vec2(size, size), Sense::hover());
    ui.painter()
        .circle_filled(r.center(), size / 2., avatar_fill_color());
    let s = name
        .split_whitespace()
        .take(2)
        .filter_map(|s| s.chars().next())
        .collect::<String>();
    ui.painter().text(
        r.center(),
        Align2::CENTER_CENTER,
        s,
        FontId::proportional(size * 0.33),
        accent(),
    );
}
fn metric(ui: &mut Ui, label: &str, value: &str, sub: &str, icon: &str, color: Color32) {
    card().inner_margin(16).show(ui, |ui| {
        ui.spacing_mut().interact_size.y = 20.;
        ui.spacing_mut().item_spacing.y = 6.;
        ui.set_width(ui.available_width());
        ui.horizontal(|ui| {
            ui.label(RichText::new(label).color(muted_color()).size(10.).strong());
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.label(RichText::new(icon).size(18.).color(color));
            });
        });
        ui.add_space(13.);
        ui.label(RichText::new(value).size(30.).strong().color(ink()));
        ui.add_space(8.);
        ui.label(RichText::new(sub).size(11.).color(muted_color()));
    });
}
fn customer_metric(ui: &mut Ui, label: &str, value: &str) {
    Frame::new()
        .fill(bg_color())
        .stroke(Stroke::new(1.0_f32, border_color()))
        .corner_radius(7.)
        .inner_margin(10)
        .show(ui, |ui| {
            ui.set_min_width(115.);
            ui.label(RichText::new(label).size(10.).color(muted_color()).strong());
            ui.label(RichText::new(value).size(15.).strong());
        });
}
fn legend(ui: &mut Ui, c: Color32, t: &str) {
    let (r, _) = ui.allocate_exact_size(vec2(8., 8.), Sense::hover());
    ui.painter().rect_filled(r, 2., c);
    ui.label(RichText::new(t).size(11.).color(muted_color()));
}
fn attention(ui: &mut Ui, icon: &str, v: &str, s: &str, c: Color32) {
    ui.horizontal(|ui| {
        let (r, _) = ui.allocate_exact_size(vec2(34., 34.), Sense::hover());
        ui.painter()
            .circle_filled(r.center(), 17., warning_fill_color());
        ui.painter().text(
            r.center(),
            Align2::CENTER_CENTER,
            icon,
            FontId::proportional(19.),
            c,
        );
        ui.vertical(|ui| {
            ui.label(RichText::new(v).size(23.).strong().color(c));
            ui.label(RichText::new(s).size(11.).color(muted_color()));
        });
    });
}
fn report_row(ui: &mut Ui, name: &str, n: i64, strong: bool) {
    ui.horizontal(|ui| {
        let t = RichText::new(name);
        ui.label(if strong { t.strong().size(16.) } else { t });
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            let t = RichText::new(money(n));
            ui.label(if strong {
                t.strong().color(accent()).size(19.)
            } else {
                t
            });
        });
    });
}
fn nav(ui: &mut Ui, icon: &str, text: &str, active: bool) -> bool {
    let (r, response) = ui.allocate_exact_size(vec2(ui.available_width(), 44.), Sense::click());
    if active || response.hovered() {
        ui.painter().rect_filled(
            r,
            6.,
            if active {
                Color32::from_rgb(58, 84, 58)
            } else {
                Color32::from_rgb(35, 61, 50)
            },
        );
    }
    let c = if active {
        Color32::from_rgb(220, 237, 184)
    } else {
        Color32::from_rgb(183, 201, 186)
    };
    ui.painter().text(
        r.left_center() + vec2(13., 0.),
        Align2::LEFT_CENTER,
        icon,
        FontId::proportional(19.),
        c,
    );
    ui.painter().text(
        r.left_center() + vec2(42., 0.),
        Align2::LEFT_CENTER,
        text,
        FontId::proportional(13.),
        c,
    );
    response.clicked()
}
fn nav_group_label(ui: &mut Ui, label: &str) {
    ui.add_space(9.);
    ui.label(
        RichText::new(label)
            .size(9.)
            .strong()
            .color(Color32::from_rgb(137, 160, 145)),
    );
    ui.add_space(2.);
}
fn short_date(s: &str) -> String {
    NaiveDate::parse_from_str(s, "%Y-%m-%d")
        .map(|d| d.format("%b %-d, %Y").to_string())
        .unwrap_or(s.into())
}
fn wild_match(pattern: &str, s: &str) -> bool {
    if pattern.trim().is_empty() {
        return true;
    }
    let p = pattern.to_lowercase();
    let s = s.to_lowercase();
    if !p.contains(['*', '?']) {
        return s.contains(&p);
    }
    let p = format!("*{p}*").chars().collect::<Vec<_>>();
    let t = s.chars().collect::<Vec<_>>();
    let mut row = vec![false; t.len() + 1];
    row[0] = true;
    for ch in p {
        let mut next = vec![false; t.len() + 1];
        if ch == '*' {
            next[0] = row[0]
        }
        for j in 1..=t.len() {
            next[j] = if ch == '*' {
                row[j] || next[j - 1]
            } else {
                row[j - 1] && (ch == '?' || ch == t[j - 1])
            }
        }
        row = next;
    }
    row[t.len()]
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn appearance_dark_and_custom_palettes_persist() {
        let ctx = Context::default();
        let mut app = ShopApp::from_context(&ctx, None);
        assert_eq!(app.work.companies.appearance.mode, "light");
        app.work.companies.appearance.mode = "dark".into();
        app.work.companies.save().unwrap();
        apply_appearance(&ctx, &app.work.companies.appearance);
        assert_eq!(ctx.style().visuals.panel_fill, Palette::dark().bg);
        assert_eq!(ink(), Palette::dark().ink);
        let reloaded = runtime::Companies::load(app.work.companies.root.clone()).unwrap();
        assert_eq!(reloaded.appearance.mode, "dark");
        let _ = ctx.run(
            RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(1100., 800.))),
                ..Default::default()
            },
            |ctx| {
                CentralPanel::default().show(ctx, |ui| {
                    ScrollArea::vertical().show(ui, |ui| app.settings(ui));
                });
            },
        );
        app.work.companies.appearance.mode = "custom".into();
        app.work.companies.appearance.custom.background = [12, 14, 16];
        app.work.companies.appearance.custom.text = [240, 244, 240];
        app.appearance_custom = app.work.companies.appearance.custom.clone();
        apply_appearance(&ctx, &app.work.companies.appearance);
        assert_eq!(ctx.style().visuals.panel_fill, Color32::from_rgb(12, 14, 16));
        assert_eq!(ink(), Color32::from_rgb(240, 244, 240));
        app.work.companies.appearance = runtime::Appearance::default();
        apply_appearance(&ctx, &app.work.companies.appearance);
    }
    #[test]
    fn catalog_can_save_package_without_an_invoice() {
        let ctx = Context::default();
        let mut app = ShopApp::from_context(&ctx, None);
        let key = Id::new((
            "catalog_package_draft",
            &app.work.companies.active,
            app.active_tab_id(),
        ));
        let line = EditLine {
            desc: "Test service".into(),
            category: "Labour".into(),
            qty: 2,
            price: "50.00".into(),
            taxable: false,
            hours: "0.25".into(),
            ..Default::default()
        };
        ctx.data_mut(|data| data.insert_temp(key, ("Test package".to_string(), vec![line])));
        let frame = |app: &mut ShopApp, events| {
            ctx.run(
                RawInput {
                    screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(800., 600.))),
                    events,
                    ..Default::default()
                },
                |ctx| {
                    CentralPanel::default().show(ctx, |ui| app.catalog_package_form(ui));
                },
            )
        };
        let out = frame(&mut app, vec![]);
        let pos = out
            .shapes
            .iter()
            .find_map(|shape| match &shape.shape {
                Shape::Text(text) if text.galley.job.text == "Save service package" => {
                    Some(text.pos + text.galley.size() * 0.5)
                }
                _ => None,
            })
            .unwrap();
        for pressed in [true, false] {
            frame(
                &mut app,
                vec![
                    Event::PointerMoved(pos),
                    Event::PointerButton {
                        pos,
                        button: PointerButton::Primary,
                        pressed,
                        modifiers: Modifiers::NONE,
                    },
                ],
            );
        }
        assert!(app.error.is_empty(), "{}", app.error);
        let package = app
            .d
            .ops
            .packages
            .iter()
            .find(|p| p.name == "Test package")
            .unwrap();
        assert_eq!(package.target, 10000);
        assert_eq!(package.lines[0].qty, 2);
        assert_eq!(app.invoice_customer, 0);
        let saved = app.store.as_ref().unwrap().load().unwrap().unwrap();
        assert!(saved.ops.packages.iter().any(|p| p.name == "Test package"));
    }
    #[test]
    fn every_workspace_and_editor_renders() {
        let ctx = Context::default();
        let mut app = ShopApp::from_context(&ctx, None);
        for page in 0..=8 {
            app.page = page;
            let _ = ctx.run(
                RawInput {
                    screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(1440., 940.))),
                    ..Default::default()
                },
                |ctx| {
                    CentralPanel::default().show(ctx, |ui| {
                        ScrollArea::both().show(ui, |ui| match page {
                            0 => app.dashboard(ui),
                            1 => app.invoices(ui),
                            2 => app.customers(ui),
                            3 => app.catalog(ui),
                            4 => app.expenses(ui),
                            5 => app.banking_full(ui),
                            6 => app.reports(ui),
                            7 => app.journals(ui),
                            _ => app.settings(ui),
                        });
                    });
                },
            );
        }
        for report in 0..=6 {
            app.report = report;
            let _ = ctx.run(RawInput::default(), |ctx| {
                CentralPanel::default().show(ctx, |ui| {
                    app.reports(ui);
                });
            });
        }
        app.invoice_customer = app.d.customers[0].id;
        app.selected = app.d.invoices[0].id;
        app.customer = app.d.customers[0].clone();
        for mode in [
            "invoice", "detail", "customer", "expense", "history", "item", "prices", "journal",
            "empty", "branding",
        ] {
            app.dialog = mode.into();
            let _ = ctx.run(RawInput::default(), |ctx| app.modal(ctx));
        }
    }
}
