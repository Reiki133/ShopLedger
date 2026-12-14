use crate::{data::*, ops::*, pdf, runtime};
use crate::date_picker::{date_edit, date_field};
#[path = "table_export.rs"]
mod spreadsheet;
use spreadsheet::{decimal, headers, table_export};
#[path = "insights_ui.rs"]
mod insights_ui;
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
#[path = "shortcuts.rs"]
pub(crate) mod shortcuts;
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
    vehicle: Option<usize>,
    service_package: Option<ServicePackageRef>,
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
            vehicle: None,
            billed_hours_override: false,
            service_package: None,
        }
    }
}
fn labour_total_text(line: &EditLine) -> String {
    match cents(&line.hours) {
        Ok(per_unit) => decimal(per_unit.saturating_mul(line.qty.max(0))),
        Err(_) => line.hours.clone(),
    }
}

fn append_invoice_message(note: &mut String, message: &str) {
    if message.is_empty() || format!("\n\n{}\n\n", note.trim()).contains(&format!("\n\n{message}\n\n")) {
        return;
    }
    note.truncate(note.trim_end().len());
    if !note.is_empty() {
        note.push_str("\n\n");
    }
    note.push_str(message);
}

fn set_labour_total(line: &mut EditLine, total_cents: i64) {
    if total_cents < 0 {
        return;
    }
    if line.qty <= 0 {
        line.hours = decimal(total_cents);
    } else {
        let per_unit = (total_cents as f64 / line.qty as f64).round() as i64;
        line.hours = decimal(per_unit);
    }
    line.billed_hours_override = true;
}

fn has_arithmetic(text: &str) -> bool {
    let trimmed = text.trim();
    if trimmed.chars().any(|c| matches!(c, '+' | '*' | '/' | 'x' | 'X' | '×' | '(' | '^')) {
        return true;
    }
    trimmed.chars().skip(1).any(|c| c == '-')
}

fn apply_expr(text: &mut String) {
    if has_arithmetic(text) {
        if let Some(value) = eval_amount(text) {
            *text = decimal(value);
        }
    }
}

fn money_edit_full(ui: &mut Ui, text: &mut String, width: f32, hint: &str, id: Option<Id>) -> Response {
    let mut edit = TextEdit::singleline(text).desired_width(width);
    if !hint.is_empty() {
        edit = edit.hint_text(hint);
    }
    if let Some(id) = id {
        edit = edit.id(id);
    }
    let response = ui.add(edit);
    if response.lost_focus() {
        apply_expr(text);
    }
    response
}

fn money_edit(ui: &mut Ui, text: &mut String, width: f32) -> Response {
    money_edit_full(ui, text, width, "", None)
}

fn money_edit_hint(ui: &mut Ui, text: &mut String, width: f32, hint: &str) -> Response {
    money_edit_full(ui, text, width, hint, None)
}

fn money_field(ui: &mut Ui, label: &str, text: &mut String) {
    ui.label(RichText::new(label).size(12.).color(muted_color()));
    money_edit(ui, text, f32::INFINITY);
}

#[derive(Clone, Default)]
struct CatalogPackageDraft {
    id: Option<u64>,
    name: String,
    lines: Vec<EditLine>,
    error: String,
}

fn package_edit_line(line: &Line) -> EditLine {
    EditLine {
        desc: line.description.clone(),
        category: line.category.clone(),
        qty: line.qty,
        price: decimal(line.price),
        taxable: line.taxable,
        hours: decimal(line.hours),
        employee: line.employee.clone(),
        vehicle: None,
        billed_hours_override: true,
        service_package: None,
    }
}

fn parse_catalog_package_line(line: &EditLine) -> Option<Line> {
    let price = cents(&line.price).ok()?;
    let hours = cents(&line.hours).ok()?;
    let description = line.desc.trim();
    if description.is_empty() || !(1..=10000).contains(&line.qty) || price < 0 || hours < 0 {
        return None;
    }
    Some(Line {
        description: description.into(),
        category: line.category.clone(),
        qty: line.qty,
        price,
        taxable: line.taxable,
        hours,
        employee: line.employee.clone(),
        vehicle: None,
        service_package: None,
    })
}

#[path = "desktop_host_ui.rs"]
mod desktop_host_ui;

pub struct ShopApp {
    desktop_host: desktop_host_ui::HostControls,
    next_books_refresh: std::time::Instant,
    last_backup: std::time::Instant,
    invoice_duplicate_confirmed: bool,
    close_backup_done: bool,
    nav: navigation_ui::Navigation,
    search_groups: navigation_ui::SearchGroups,
    popup_fullscreen: bool,
    workspace_tab: usize,
    customer_tab: usize,
    settings_tab: usize,
    shortcut_capture: Option<shortcuts::Action>,
    pending_workspace_close: bool,
    pending_workspace_close_dialog: String,
    brand_preview: branding_ui::PreviewState,
    global_query: String,
    page_queries: [String; 14],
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
                    if let Err(error) = s
                        .checked_backup_in(
                            &s.path.parent().unwrap_or(std::path::Path::new(".")).join("backups"),
                            crate::remote_backup::verify_snapshot,
                        )
                    {
                        eprintln!("Opening backup validation failed: {error}");
                    }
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
            desktop_host: Default::default(),
            next_books_refresh: std::time::Instant::now(),
            last_backup: std::time::Instant::now(),
            invoice_duplicate_confirmed: false,
            close_backup_done: false,
            nav: Default::default(),
            search_groups: Default::default(),
            popup_fullscreen: false,
            workspace_tab: 0,
            customer_tab: 0,
            settings_tab: 0,
            shortcut_capture: None,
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
                category: "Parts".into(),
                date: today(),
                due: today(),
                net: 0,
                hst: 0,
                claimable: 100,
                paid: true,
                memo: String::new(),
                voided: false, customer: None, vehicle: None, invoice: None,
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
    fn can_refresh_books(&self) -> bool {
        self.dialog.is_empty() && !self.pending_workspace_close && !self.has_other_open_editors()
    }

    fn refresh_saved_books(&mut self) -> Result<bool, String> {
        if !self.can_refresh_books() { return Ok(false); }
        let Some(store) = &self.store else { return Ok(false) };
        let Some(mut data) = store.load_if_changed()? else { return Ok(false) };
        data.normalize();
        self.settings = data.settings.clone();
        self.settings_invoice_start = data.ops.invoice_start;
        self.d = data;
        self.invalidate_record_search();
        Ok(true)
    }

    fn poll_saved_books(&mut self, ctx: &Context) {
        // Only poll on browsing pages without inline editors.
        if self.store.is_none() || !matches!(self.page, 0 | 1) || !self.can_refresh_books() { return; }
        let now = std::time::Instant::now();
        let interval = std::time::Duration::from_secs(2);
        if now >= self.next_books_refresh {
            self.next_books_refresh = now + interval;
            if let Ok(true) = self.refresh_saved_books() {
                self.notice = "Loaded new records from the saved company".into();
            }
        }
        ctx.request_repaint_after(self.next_books_refresh.saturating_duration_since(now));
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
        self.invoice_duplicate_confirmed = false;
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
        self.work.purchase_duplicate_confirmed = false;
        self.expense = Expense {
            id: 0,
            vendor: String::new(),
            category: "Parts".into(),
            date: today(),
            due: self.d.vendor_due_date("", &today()),
            net: 0,
            hst: 0,
            claimable: 100,
            paid: true,
            memo: String::new(),
            voided: false, customer: None, vehicle: None, invoice: None,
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
            Ok(Some(folder)) => match store.checked_backup_in(&folder, crate::remote_backup::verify_snapshot) {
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
    fn backup_now(&mut self, notify: bool) -> Result<(), String> {
        let store = self.store.as_ref().ok_or("Database unavailable for backup")?;
        let folder = store.path.parent().unwrap_or(std::path::Path::new(".")).join("backups");
        let path = store.checked_backup_in(&folder, crate::remote_backup::verify_snapshot)?;
        self.last_backup = std::time::Instant::now();
        if notify {
            self.notice = format!("Validated backup created: {}", path.display());
        }
        Ok(())
    }
    fn poll_backups(&mut self) {
        if !self.settings.backup_enabled {
            return;
        }
        let interval = self.settings.backup_interval_hours.clamp(1, 24);
        if self.last_backup.elapsed() >= std::time::Duration::from_secs(u64::from(interval) * 3600) {
            if let Err(error) = self.backup_now(false) {
                eprintln!("Scheduled backup failed: {error}");
            }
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
                        4 if self.work.purchase_tab == 1 => self.new_supplier(),
                        4 => self.new_expense(),
                        6 => self.export_reports(),
                        _ => self.export(),
                    }
                }
                if matches!(self.page, 0 | 1) && ui.button("+ New estimate").clicked() {
                    let customer = if self.page == 1 { self.flow.document_customer } else { None };
                    self.new_invoice();
                    self.estimate = true;
                    if let Some(id) = customer {
                        self.select_invoice_customer(id);
                    }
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
        let tiles = self.overview_layout(ui);
        if tiles.contains(&"quotes".into()) {
            self.dashboard_quote_shortcuts(ui);
        }
        let to = today();
        let from = format!("{}-01", &to[..7]);
        let month = Period::new("Month to date", &from, &to);
        let profit = Matrix::new(&self.d, &[month], false).totals[0];
        let outstanding = self
            .d
            .invoices
            .iter()
            .map(|i| self.d.balance(i))
            .filter(|&balance| balance > 0)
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
        if tiles.contains(&"kpis".into()) {
        ui.columns(3, |cols| {
            if overview_click(metric(
                &mut cols[0],
                "OUTSTANDING",
                &money(outstanding),
                &format!("{unpaid} invoices awaiting payment"),
                "↗",
                accent(),
            ), "View unpaid invoices") {
                self.overview_documents("Unpaid", None);
            }
            if overview_click(metric(
                &mut cols[1],
                "REVENUE THIS MONTH",
                &money(profit.revenue()),
                "All posted revenue before HST",
                "↗",
                accent(),
            ), "View posted invoices and revenue adjustments") {
                self.overview_documents(invoice_ui::MONTH_REVENUE, None);
            }
            if overview_click(metric(
                &mut cols[2],
                "COSTS THIS MONTH",
                &money(profit.costs()),
                "COGS and expenses, net of recoverable HST",
                "↘",
                orange_color(),
            ), "View costs in Profit & Loss") {
                self.open_pnl_period(from.clone(), to.clone(), 0);
            }
        });
        ui.add_space(10.);
        ui.columns(3, |cols| {
            for (col, (label, amount, margin)) in cols.iter_mut().zip([
                ("GROSS MARGIN", profit.gross(), profit.gross_margin()),
                ("OPERATING MARGIN", profit.operating(), profit.operating_margin()),
                ("NET MARGIN", profit.net(), profit.net_margin()),
            ]) {
                if overview_click(metric(
                    col,
                    label,
                    &margin_text(margin),
                    &format!("{} profit", money(amount)),
                    "%",
                    if amount < 0 { orange_color() } else { accent() },
                ), "View margins in Profit & Loss") {
                    self.open_pnl_period(from.clone(), to.clone(), 0);
                }
            }
        });
        if ui.link("Analyze this month's margins in Profit & Loss  →").clicked() {
            self.open_pnl_period(from, to, 0);
        }
        }
        ui.add_space(22.);
        for tile in &tiles {
            match tile.as_str() {
                "trend" => {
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
                }
                "attention" => {
                    card().show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.spacing_mut().interact_size.y = 20.;
                        ui.spacing_mut().item_spacing.y = 6.;
                        ui.spacing_mut().interact_size.y = 20.;
                        ui.label(RichText::new("Needs your attention").size(18.).strong());
                        if overview_click(attention(
                            ui,
                            "!",
                            &money(overdue),
                            "overdue · time for a friendly reminder",
                            orange_color(),
                        ), "View overdue invoices") {
                            self.overview_documents("Overdue", None);
                        }
                        ui.separator();
                        let mut debtors: Vec<_> = self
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
                                    .filter(|&balance| balance > 0)
                                    .sum::<i64>();
                                if b > 0 {
                                    Some((c.name.clone(), b, c.id))
                                } else {
                                    None
                                }
                            })
                            .collect();
                        debtors.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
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
                                    if ui.link(RichText::new(money(*b)).strong().size(13.))
                                        .on_hover_text(format!("View unpaid invoices for {n}"))
                                        .clicked()
                                    {
                                        self.overview_documents("Unpaid", Some(*id));
                                    }
                                });
                            });
                        }
                        if ui.link("View all outstanding invoices  →").clicked() {
                            self.overview_documents("Unpaid", None);
                        }
                    });
                }
                "recent" => {
                    card().show(ui, |ui| {
                        ui.spacing_mut().interact_size.y = 20.;
                        ui.spacing_mut().item_spacing.y = 6.;
                        ui.horizontal_wrapped(|ui| {
                            ui.label(RichText::new("Recent invoices").size(18.).strong());
                            if ui.link("View all invoices  →").clicked() {
                                self.overview_documents("All invoices", None);
                            }
                        });
                        ui.add_space(12.);
                        self.invoice_table(ui, true);
                    });
                }
                key => {
                    if self.overview_insight(ui, key) { ui.add_space(12.); }
                    continue;
                }
            }
            ui.add_space(12.);
        }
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
                FontId::proportional(13.),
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
                    if n != 0 {
                        p.text(
                            pos2(x + dx + bw / 2., if n > 0 { value - 4. } else { value + 4. }),
                            if n > 0 { Align2::CENTER_BOTTOM } else { Align2::CENTER_TOP },
                            format!("${:.1}k", n as f32 / 100_000.),
                            FontId::proportional(12.),
                            color,
                        );
                    }
                }
                p.text(
                    pos2(x, plot.bottom() + 18.),
                    Align2::CENTER_CENTER,
                    month.label.split_whitespace().next().unwrap_or(&month.label),
                    FontId::proportional(13.),
                    muted_color(),
                );
        }
    }
    fn export_documents<'a>(&self, ui: &mut Ui, documents: impl Iterator<Item = &'a Invoice>) {
        table_export(ui, "documents", || {
            let mut rows = vec![headers(["Document", "Customer", "Vehicle", "Date", "Due / valid through", "Subtotal", "HST", "Total", "Balance", "Status"])];
            rows.extend(documents.map(|i| {
                let estimate = self.d.is_estimate(i);
                vec![i.number.clone(), self.d.customer(i.customer), self.d.document_vehicles(i, false), i.date.clone(),
                    if estimate { self.d.estimate_expiry(i) } else { i.due.clone() },
                    decimal(i.subtotal()), decimal(i.hst()), decimal(i.total()),
                    if estimate { String::new() } else { decimal(self.d.balance(i)) }, self.d.status(i)]
            }));
            rows
        });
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
        self.export_documents(ui, invoices.iter().copied());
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
                    "{} {} {} {} {} {}",
                    i.number,
                    self.d.customer(i.customer),
                    self.d.document_vehicles(i, true),
                    i.mileage,
                    i.note,
                    money(i.total()),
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
            "Find customers, their vehicles, and what they owe.",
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
        table_export(ui, "customers", || {
            let mut rows = vec![headers(["Customer", "Phone", "Email", "Vehicles", "Outstanding"])];
            rows.extend(list.iter().map(|c| vec![c.name.clone(), c.phone.clone(), c.email.clone(),
                c.vehicles.iter().map(|v| format!("{} ({})", v.name, v.plate)).collect::<Vec<_>>().join("; "),
                decimal(self.d.customer_due(c.id))]));
            rows
        });
        directory_count(ui, list.len(), self.d.customers.len(), "customers");
        let columns = if ui.available_width() >= 700. { 2 } else { 1 };
        for chunk in list.chunks(columns) {
            ui.columns(columns, |cols| {
                for (ui, c) in cols.iter_mut().zip(chunk) {
                    let terms = self.d.payment_terms(c.payment_terms_id.or(self.d.ops.default_customer_terms_id))
                        .map(|terms| terms.name.clone());
                    directory_card(ui, &c.name, &c.phone, &c.email, terms.as_deref(), |ui, open| {
                        if open {
                            self.customer = c.clone();
                            self.customer_tab = 0;
                            self.work.return_to.clear();
                            self.dialog = "customer".into();
                        }
                        let b = self.d.customer_due(c.id);
                        ui.horizontal_wrapped(|ui| {
                            directory_balance(ui, "Customer owes", b);
                            muted(ui, &format!("{} {}", c.vehicles.len(), if c.vehicles.len() == 1 { "vehicle" } else { "vehicles" }));
                        });
                        let vehicle_limit = if self.flow.customer_compact { 0 } else { 2 };
                        if vehicle_limit > 0 && !c.vehicles.is_empty() {
                            ui.horizontal_wrapped(|ui| {
                                for (vehicle_index, v) in c.vehicles.iter().take(vehicle_limit).enumerate() {
                                    if ui.link(&v.name).on_hover_text(format!("{} · {} km", v.plate, v.mileage)).clicked() {
                                        self.open_record(crate::records::Target::Vehicle(c.id, vehicle_index), false);
                                    }
                                }
                                if c.vehicles.len() > vehicle_limit && ui.link(format!("+ {} more", c.vehicles.len() - vehicle_limit)).clicked() {
                                    self.customer = c.clone();
                                    self.work.return_to.clear();
                                    self.customer_tab = 1;
                                    self.dialog = "customer".into();
                                }
                            });
                        }
                        self.customer_document_actions(ui, c.id);
                        ui.horizontal_wrapped(|ui| {
                            if !c.vehicles.is_empty() && ui.link("Service history").clicked() {
                                self.customer = c.clone();
                                self.dialog = "history".into();
                            }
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
            "",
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
            if primary(ui, "+ New Package").clicked() {
                let key = self.catalog_package_key();
                ui.data_mut(|data| data.remove::<CatalogPackageDraft>(key));
                self.dialog = "new_package".into();
            }
            ui.add_space(10.);
            let packages = self.d.ops.packages.iter().filter(|p| {
                crate::records::matches(&self.search, &format!("{} {}", p.name, money(p.target)))
            }).cloned().collect::<Vec<_>>();
            table_export(ui, "service-packages", || {
                let mut rows = vec![headers(["Package", "Target including tax"])];
                rows.extend(packages.iter().map(|p| vec![p.name.clone(), decimal(p.target)]));
                rows
            });
            ui.horizontal_wrapped(|ui| {
                for package in packages {
                    let target = money(package.target);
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
                                if ui.small_button("Edit").clicked() {
                                    self.start_catalog_package_edit(ui, &package);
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
            self.catalog_package_editor(ui);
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
            if primary(ui, "+ New Item").clicked() {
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
                self.dialog = "item".into();
            }
            ui.add_space(12.);
            let items = self.d.catalog.iter().filter(|i| {
                crate::records::matches(&self.search, &format!("{} {} {} {}", i.name, i.category, money(i.price), money(i.cost)))
            }).collect::<Vec<_>>();
            table_export(ui, "items", || {
                let mut rows = vec![headers(["Item", "Category", "Selling price", "Last cost", "Hidden hours"])];
                rows.extend(items.iter().map(|i| vec![i.name.clone(), i.category.clone(), decimal(i.price), decimal(i.cost), decimal(i.hours)]));
                rows
            });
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
                    for item in items {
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
    fn catalog_package_key(&self) -> Id {
        Id::new((
            "catalog_package_draft",
            &self.work.companies.active,
            self.active_tab_id(),
        ))
    }

    fn new_catalog_package_form(&mut self, ui: &mut Ui) {
        let key = self.catalog_package_key();
        let mut draft = ui.data_mut(|data| data.get_temp(key)).unwrap_or_default();
        if self.catalog_package_form(ui, &mut draft, None) {
            ui.data_mut(|data| data.remove::<CatalogPackageDraft>(key));
            self.dialog.clear();
        } else {
            ui.data_mut(|data| data.insert_temp(key, draft));
        }
    }

    fn start_catalog_package_edit(&self, ui: &Ui, package: &Package) {
        ui.data_mut(|data| {
            data.insert_temp(
                self.catalog_package_key().with("edit"),
                CatalogPackageDraft {
                    id: Some(package.id),
                    name: package.name.clone(),
                    lines: package.lines.iter().map(package_edit_line).collect(),
                    error: String::new(),
                },
            );
        });
    }

    fn catalog_package_editor(&mut self, ui: &Ui) {
        let key = self.catalog_package_key().with("edit");
        let Some(mut draft) = ui.data_mut(|data| data.get_temp::<CatalogPackageDraft>(key)) else {
            return;
        };
        let response = Modal::new(key).show(ui.ctx(), |ui| {
            let screen = ui.ctx().screen_rect().size();
            ui.set_width((screen.x - 40.).clamp(0., 720.));
            ui.heading("Edit service package");
            self.catalog_package_form(ui, &mut draft, Some((screen.y - 200.).max(0.)))
        });
        if response.inner || response.should_close() {
            ui.data_mut(|data| data.remove::<CatalogPackageDraft>(key));
        } else {
            ui.data_mut(|data| data.insert_temp(key, draft));
        }
    }

    fn catalog_package_fields(&self, ui: &mut Ui, name: &mut String, lines: &mut Vec<EditLine>) {
        ui.label("Package name");
        ui.add(TextEdit::singleline(name).desired_width(300.));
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
                            price: decimal(item.price),
                            taxable: item.taxable,
                            hours: decimal(item.hours),
                            employee: String::new(),
                            vehicle: None,
                            service_package: None,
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
                    money_edit(ui, &mut line.price, 75.);
                    ui.checkbox(&mut line.taxable, "HST");
                    ui.label("Hours / unit");
                    ui.add(TextEdit::singleline(&mut line.hours).desired_width(60.));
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
    }

    fn catalog_package_form(
        &mut self,
        ui: &mut Ui,
        draft: &mut CatalogPackageDraft,
        max_fields_height: Option<f32>,
    ) -> bool {
        let CatalogPackageDraft {
            id,
            name,
            lines,
            error,
        } = draft;
        if let Some(height) = max_fields_height {
            ScrollArea::vertical()
                .max_height(height)
                .show(ui, |ui| self.catalog_package_fields(ui, name, lines));
        } else {
            self.catalog_package_fields(ui, name, lines);
        }
        let parsed = lines
            .iter()
            .map(parse_catalog_package_line)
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
            muted(ui, "Enter a description, valid quantity, price and hours for each line.");
        }
        let (save, cancel) = ui
            .horizontal(|ui| {
                let label = if id.is_some() {
                    "Save changes"
                } else {
                    "Save service package"
                };
                let save = ui
                    .add_enabled(
                        !name.trim().is_empty() && !priced_lines.is_empty(),
                        Button::new(label),
                    )
                    .clicked();
                (save, ui.button("Cancel").clicked())
            })
            .inner;
        if save {
            let name = name.trim();
            let normalized = name.to_lowercase();
            self.commit(|d| {
                if d.ops.packages.iter().any(|package| {
                    Some(package.id) != *id && package.name.trim().to_lowercase() == normalized
                }) {
                    return Err("A package with that name already exists".into());
                }
                let action = if let Some(id) = *id {
                    let package = d
                        .ops
                        .packages
                        .iter_mut()
                        .find(|package| package.id == id)
                        .ok_or("This service package no longer exists")?;
                    package.name = name.into();
                    package.lines = priced_lines.to_vec();
                    package.target = target;
                    "updated"
                } else {
                    let id = d.id();
                    d.ops.packages.push(Package {
                        id,
                        name: name.into(),
                        lines: priced_lines.to_vec(),
                        target,
                    });
                    "created"
                };
                d.log(format!("Service package {action} · {name}"));
                Ok(())
            });
            if self.error.is_empty() {
                self.notice = format!("Service package saved: {name}");
                return true;
            }
            *error = std::mem::take(&mut self.error);
        }
        if !error.is_empty() {
            ui.colored_label(orange_color(), error.as_str());
        }
        cancel
    }
    fn package(&mut self, n: &str) {
        if let Some(package) = self.d.ops.packages.iter().find(|p| p.name == n).cloned() {
            if self.lines.len() == 1 && self.lines[0].desc.is_empty() {
                self.lines.clear();
            }
            self.lines
                .extend(package.lines.iter().map(|line| EditLine {
                    service_package: Some(ServicePackageRef { id: Some(package.id), name: package.name.clone() }),
                    ..package_edit_line(line)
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
                    vehicle: None,
                    taxable: true,
                    billed_hours_override: true,
                    service_package: Some(ServicePackageRef { id: None, name: n.into() }),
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
                    vehicle: None,
                    taxable: true,
                    billed_hours_override: false,
                    service_package: Some(ServicePackageRef { id: None, name: n.into() }),
                });
            }
            _ => self.lines.push(EditLine {
                desc: "Tire mount & balance".into(),
                category: "Labour".into(),
                qty: 1,
                price: "80.00".into(),
                hours: "1.00".into(),
                employee: String::new(),
                vehicle: None,
                taxable: true,
                billed_hours_override: true,
                service_package: Some(ServicePackageRef { id: None, name: n.into() }),
            }),
        }
    }
    fn expenses(&mut self, ui: &mut Ui) {
        self.header(
            ui,
            "Suppliers & bills",
            "Find suppliers, track what you owe, and manage bills.",
            if self.work.purchase_tab == 1 { "+  New supplier" } else { "+  Record expense" },
        );
        self.purchase_toolbar(ui);
        match self.work.purchase_tab {
            1 => return self.vendor_panel(ui),
            2 => return self.recurring_panel(ui),
            _ => {}
        }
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
                                "EXP-{} {} {} {} {} {} {} {}",
                                expense.id,
                                expense.vendor,
                                expense.category,
                                expense.memo,
                                expense.date,
                                money(expense.net + expense.hst),
                                self.d.linked_customer_name(expense.customer),
                                self.d.linked_vehicle_name(expense.customer, expense.vehicle)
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
            table_export(ui, "purchases", || {
                let mut rows = vec![headers(["Reference", "Date", "Vendor", "Customer", "Vehicle", "Invoice", "Category", "Memo", "Due", "Net", "HST", "ITC", "Total", "Balance", "Receipts"])];
                rows.extend(expenses.iter().map(|e| vec![format!("EXP-{}", e.id), e.date.clone(), e.vendor.clone(),
                    self.d.linked_customer_name(e.customer), self.d.linked_vehicle_name(e.customer, e.vehicle),
                    self.d.linked_invoice_number(e.invoice),
                    e.category.clone(), e.memo.clone(), e.due.clone(), decimal(e.net), decimal(e.hst),
                    decimal(e.hst * e.claimable / 100), decimal(e.net + e.hst), decimal(self.d.bill_balance(e)),
                    self.d.ops.attachments.iter().filter(|a| a.expense == e.id).count().to_string()]));
                rows
            });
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
                        let linked_customer = self.d.linked_customer_name(e.customer);
                        let linked_vehicle = self.d.linked_vehicle_name(e.customer, e.vehicle);
                        let vendor_label = {
                            let mut label = if linked_customer.is_empty() {
                                e.vendor.clone()
                            } else if linked_vehicle.is_empty() {
                                format!("{} · {}", e.vendor, linked_customer)
                            } else {
                                format!("{} · {} · {}", e.vendor, linked_customer, linked_vehicle)
                            };
                            let linked_invoice = self.d.linked_invoice_number(e.invoice);
                            if !linked_invoice.is_empty() {
                                label.push_str(&format!(" · {linked_invoice}"));
                            }
                            label
                        };
                        if ui.link(&vendor_label).clicked() {
                            if let Some(vendor) = self
                                .d
                                .ops
                                .vendors
                                .iter()
                                .find(|vendor| vendor.name == e.vendor)
                                .cloned()
                            {
                                self.work.vendor = vendor;
                                self.workspace_tab = 0;
                                self.page = 4;
                                self.work.purchase_tab = 1;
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
        muted(ui,"Select a purchase below for receipts, supplier returns, and payment history. Suppliers and recurring bills live here too — use the tabs above.");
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
            date_edit(ui, &mut self.from, 100.);
            muted(ui, "to");
            date_edit(ui, &mut self.to, 100.);
            ui.label(RichText::new("CAD · accrual basis").size(12.).color(muted_color()));
        });
    }
    fn reports(&mut self, ui: &mut Ui) {
        self.header(
            ui,
            "Reports",
            "Choose a report, then select a linked amount to see the records behind it.",
            "↓  Export reports",
        );
        card().fill(pale_color()).show(ui, |ui| ui.horizontal_wrapped(|ui| {
            ui.label(RichText::new("REPORT LIBRARY").size(12.).strong());
            let groups: &[(&str, &[(usize, usize, &str)])] = &[
                ("Performance", &[(0, 7, "Business Insights"), (0, 0, "Profit & Loss"), (0, 6, "Monthly KPIs"), (0, 8, "Service Package Revenue"), (0, 9, "Item Revenue"), (4, 0, "Sales Analysis"), (5, 0, "Expense Analysis")]),
                ("Cash & balances", &[(0, 2, "Receivables Aging"), (0, 3, "Payments"), (2, 0, "Cash Flow"), (0, 5, "Balance Sheet"), (1, 0, "Trial Balance")]),
                ("Tax & tools", &[(0, 1, "HST Return"), (7, 0, "HST Filing & Payments"), (6, 0, "Accountant Package"), (8, 0, "Saved Reports")]),
            ];
            let current = (self.work.extra_report, self.report);
            let active = |extra, report| current.0 == extra && (extra != 0 || current.1 == report);
            let title = groups.iter().flat_map(|(_, entries)| *entries)
                .find(|&&(extra, report, _)| active(extra, report)).map(|entry| entry.2).unwrap_or("Balance Sheet");
            for (group, entries) in groups {
                ui.menu_button(RichText::new(*group).strong(), |ui| {
                    for &(extra, report, label) in *entries {
                        if ui.selectable_label(active(extra, report), label).clicked() {
                            self.work.extra_report = extra;
                            self.report = report;
                            ui.close_menu();
                        }
                    }
                });
            }
            ui.separator();
            ui.label(RichText::new(title).color(accent()).strong());
        }));
        ui.add_space(8.);
        if self.work.extra_report == 0 && self.report == 2 {
            muted(ui, "Aging uses today's unpaid balances rather than a reporting date range.");
        } else {
            self.period_picker(ui);
        }
        if self.extra_reports(ui) {
            return;
        }
        ui.add_space(15.);
        match self.report {
            7 => self.business_insights(ui),
            0 => self.profit_and_loss(ui),
            1 => {
                self.export_hst_report(ui);
                self.hst_report(ui);
            }
            2 => {
                card().show(ui, |ui| {
                    ui.label(
                        RichText::new("Accounts receivable aging")
                            .size(20.)
                            .strong(),
                    );
                    let as_of = Local::now().date_naive();
                    muted(ui, &format!("As of {as_of} · all unpaid invoices"));
                    let bucket = |i: &Invoice| match NaiveDate::parse_from_str(&i.due, "%Y-%m-%d")
                        .map(|due| (as_of - due).num_days()).unwrap_or(0) {
                        ..=0 => 0, 1..=30 => 1, 31..=60 => 2, 61..=90 => 3, _ => 4,
                    };
                    let totals = self.d.invoices.iter().fold([0_i64; 5], |mut totals, i| {
                        let n = self.d.balance(i);
                        if n > 0 { totals[bucket(i)] += n; }
                        totals
                    });
                    ui.horizontal_wrapped(|ui| {
                        customer_metric(ui, "TOTAL OUTSTANDING", &money(totals.iter().sum()));
                        customer_metric(ui, "PAST DUE", &money(totals[1..].iter().sum()));
                        customer_metric(ui, "OVER 90 DAYS", &money(totals[4]));
                    });
                    let key = Id::new(("aging_drill", self.active_tab_id(), &self.work.companies.active));
                    let mut selected = ui.data(|d| d.get_temp::<(u64, usize)>(key));
                    let labels = ["Current", "1–30 days", "31–60 days", "61–90 days", "Over 90 days"];
                    if let Some(index) = report_bars(ui, &labels, &totals) {
                        let next = (0, index);
                        selected = (selected != Some(next)).then_some(next);
                    }
                    muted(ui, "Select an amount to see its invoices, or a customer name to open their card.");
                    let mut aging = Vec::new();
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
                            for c in &self.d.customers {
                                let mut b = [0; 5];
                                for i in self
                                    .d
                                    .invoices
                                    .iter()
                                    .filter(|i| i.customer == c.id && self.d.balance(i) > 0)
                                {
                                    b[bucket(i)] += self.d.balance(i);
                                }
                                if b.iter().sum::<i64>() > 0 {
                                    aging.push((&c.name, b));
                                    if customer_link(ui, &c.name, 14.).on_hover_text("Open customer card").clicked() {
                                        customer_to_open = Some(c.id);
                                    }
                                    for (index, n) in b.into_iter().enumerate() {
                                        if n == 0 { muted(ui, "—"); }
                                        else if ui.link(money(n)).clicked() {
                                            let next = (c.id, index);
                                            selected = (selected != Some(next)).then_some(next);
                                        }
                                    }
                                    ui.end_row();
                                }
                            }
                        });
                    table_export(ui, "receivables-aging", || {
                        let mut rows = vec![["As of", "Customer", "Current", "1-30 days", "31-60 days",
                            "61-90 days", "Over 90 days"].map(str::to_owned).to_vec()];
                        for (name, buckets) in &aging {
                            let mut row = vec![as_of.to_string(), name.to_string()];
                            row.extend(buckets.map(decimal));
                            rows.push(row);
                        }
                        rows
                    });
                    if let Some(id) = customer_to_open {
                        self.open_report_customer(id);
                    }
                    ui.data_mut(|d| if let Some(selection) = selected {
                        d.insert_temp(key, selection);
                    } else { d.remove::<(u64, usize)>(key); });
                    if let Some((id, index)) = selected {
                        let name = if id == 0 { "All customers".into() } else { self.d.customer(id) };
                        ui.label(RichText::new(format!("{name} · {}", labels[index])).strong());
                        if ui.small_button("Clear invoice filter").clicked() {
                            ui.data_mut(|d| d.remove::<(u64, usize)>(key));
                            selected = None;
                        }
                    }
                    for customer in self.d.customers.clone() {
                        if selected.is_some_and(|(id, _)| id != 0 && id != customer.id) { continue; }
                        let open_invoices = self.d.invoices.iter()
                            .filter(|invoice| invoice.customer == customer.id && self.d.balance(invoice) > 0)
                            .filter(|invoice| selected.is_none_or(|(_, index)| bucket(invoice) == index))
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
                        .open(selected.map(|_| true)).show(ui, |ui| {
                            ScrollArea::horizontal().id_salt(("aging_invoices", customer.id)).show(ui, |ui| {
                                let widths = [108., 140., 90., 105.];
                                operations_ui::chart_table_row(ui, &widths, &[3], Some(pale_color()), |col, ui| {
                                    ui.label(RichText::new(["Invoice", "Due date", "Status", "Balance due"][col]).size(12.).strong());
                                });
                                for invoice in &open_invoices {
                                    ui.push_id(invoice.id, |ui| {
                                        operations_ui::chart_table_row(ui, &widths, &[3], None, |col, ui| match col {
                                            0 => {
                                                if ui.link(&invoice.number).clicked() {
                                                    self.open_account_invoice(invoice.id, true);
                                                }
                                            }
                                            1 => muted(ui, &short_date(&invoice.due)),
                                            2 => {
                                                ui.spacing_mut().interact_size.y = 14.;
                                                badge(ui, &self.d.status(invoice));
                                            }
                                            3 => { ui.label(RichText::new(money(self.d.balance(invoice))).strong()); }
                                            _ => unreachable!(),
                                        });
                                    });
                                }
                            });
                        });
                    }
                });
            }
            3 => {
                self.export_receipts_report(ui);
                self.receipts_report(ui);
            }
            6 => self.monthly_margin_kpis(ui),
            8 | 9 => self.monthly_line_revenue(ui, self.report == 8),
            _ => {
                self.export_balance_sheet(ui);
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
        ScrollArea::horizontal().id_salt("journal_period").show(ui, |ui| self.period_controls(ui));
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
        ui.horizontal_wrapped(|ui| {
            muted(ui, &format!("{} matching entries", entries.len()));
            if !entries.is_empty() {
                table_export(ui, "journal", || journal_export_rows(&entries));
            }
        });
        if entries.is_empty() {
            return;
        }

        let id = ui.make_persistent_id(("journal_splits", self.active_tab_id(), self.journal));
        let mut expanded = ui.data(|data| data.get_temp::<usize>(id));
        let mut source_to_open = None;
        let mut entry_to_open = None;
        ui.add_space(4.);
        journal_table_frame().show(ui, |ui| {
            let largest = entries.iter().map(|(_, entry)| {
                let (dr, cr) = journal_totals(entry);
                dr.max(cr)
            }).max().unwrap_or_default();
            let font = TextStyle::Monospace.resolve(ui.style());
            let amount = (ui.painter().layout_no_wrap(money(largest), font, ink()).size().x.ceil() + 4.).max(80.);
            let width = ui.available_width().floor().max(2. * amount + 112.).max(342.);
            let compact = width < 2. * amount + 520.;
            let mut widths = [24., 84., 120., 106., 0., amount, amount, 48.];
            if compact {
                widths[2] = width - widths[0] - widths[1] - widths[3] - widths[7] - 24.;
                widths[4] = width - 2. * amount - 12.;
            } else {
                widths[4] = width - widths.iter().sum::<f32>() - 42.;
            }
            ScrollArea::horizontal().id_salt("journal_table_scroll").show(ui, |ui| {
                ui.spacing_mut().item_spacing = vec2(6., 1.);
                ui.spacing_mut().button_padding = vec2(4., 1.);
                ui.spacing_mut().interact_size.y = 20.;
                ui.horizontal(|ui| {
                    let headers = ["", "Date", "Reference", "Journal", "Memo / account", "Debit", "Credit", ""];
                    for (col, label) in headers.into_iter().enumerate() {
                        if compact && !(4..=6).contains(&col) { continue; }
                        journal_cell(ui, widths[col], col == 5 || col == 6, |ui| {
                            ui.add(Label::new(RichText::new(label).small().strong()).truncate());
                        });
                    }
                });
                for (row, (index, entry)) in entries.into_iter().enumerate() {
                    let stripe = ui.painter().add(Shape::Noop);
                    let top = ui.next_widget_position();
                    let details = |ui: &mut Ui| {
                        journal_text(ui, widths[4], &entry.memo);
                        let (debit, credit) = journal_totals(entry);
                        journal_amount(ui, widths[5], Some(debit));
                        journal_amount(ui, widths[6], Some(credit));
                    };
                    ui.horizontal(|ui| {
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
                        journal_text(ui, widths[3], &journal_name(entry));
                        if !compact {
                            details(ui);
                        }
                        journal_cell(ui, widths[7], false, |ui| {
                            if journal_link(ui, "Entry").on_hover_text("Open the posted journal entry").clicked() {
                                entry_to_open = Some(index);
                            }
                        });
                    });
                    if compact {
                        ui.horizontal(details);
                    }
                    if expanded == Some(index) {
                        for (account, amount) in &entry.splits {
                            ui.horizontal(|ui| {
                                let label_width = if compact { widths[4] } else { widths[..5].iter().sum::<f32>() + 24. };
                                ui.add_space(24.);
                                journal_text(ui, label_width - 24., account);
                                journal_amount(ui, widths[5], (*amount >= 0).then_some(*amount));
                                journal_amount(ui, widths[6], (*amount < 0).then(|| -*amount));
                            });
                        }
                    }
                    if row % 2 == 1 {
                        let rect = Rect::from_min_size(top, vec2(width, ui.min_rect().bottom() - top.y));
                        ui.painter().set(stripe, Shape::rect_filled(rect, 0., ui.visuals().faint_bg_color));
                    }
                }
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
        let entries = self.d.audit.iter().enumerate().rev().filter(|(_, a)| {
            crate::records::matches(&self.search, &format!("{} {}", a.time, a.action))
        }).collect::<Vec<_>>();
        let count = entries.len();
        table_export(ui, "audit-log", || {
            let mut rows = vec![headers(["Timestamp", "Action"])];
            rows.extend(entries.iter().map(|(_, a)| vec![a.time.clone(), a.action.clone()]));
            rows
        });
        ui.add_space(4.);
        journal_table_frame().show(ui, |ui| {
            let action_width = (ui.available_width() - 162.).max(120.);
            Grid::new("audit_table").striped(true).spacing([6., 1.]).show(ui, |ui| {
                journal_text(ui, 156., "Timestamp");
                journal_text(ui, action_width, "Action");
                ui.end_row();
                for (index, audit) in entries {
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
        card().show(ui,|ui|{ui.label(RichText::new("Business information").size(18.).strong());field(ui,"Shop name",&mut self.settings.shop);field(ui,"Address",&mut self.settings.address);field(ui,"Phone",&mut self.settings.phone);field(ui,"Email",&mut self.settings.email);field(ui,"HST registration number",&mut self.settings.hst_number);ui.add_space(8.);ui.label(RichText::new(format!("Ontario HST · {:.2}% current rate (regular method)",self.d.tax_rate(&today()) as f64/100.)).strong());muted(ui,"The tax rate is stored on each invoice. Effective-dated rates are managed below and frozen on posted invoices.");ui.add_space(12.);ui.label("Lawyer-reviewed footer wording (prints verbatim)");ui.add(TextEdit::multiline(&mut self.settings.legal).desired_rows(4).desired_width(f32::INFINITY));ui.add_space(10.);date_field(ui,"Soft lock through (YYYY-MM-DD, or blank)",&mut self.settings.lock_date);if primary(ui,"Save settings").clicked(){if !self.settings.lock_date.is_empty()&&!date_valid(&self.settings.lock_date){self.error="Enter a valid lock date".into()}else{let s=self.settings.clone();self.commit(|d|{d.settings=s;d.log("Business settings updated");Ok(())});}}});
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
            ui.add_space(8.);
            ui.checkbox(&mut self.settings.backup_enabled, "Create validated backups while ShopLedger is open");
            ui.horizontal(|ui| {
                ui.label("Backup every");
                ui.add(DragValue::new(&mut self.settings.backup_interval_hours).range(1..=24).suffix(" hour(s)"));
            });
            ui.checkbox(&mut self.settings.backup_on_close, "Create a validated backup when closing");
            if primary(ui, "Save backup settings").clicked() {
                let settings = self.settings.clone();
                self.commit(|d| {
                    d.settings = settings;
                    d.log("Backup settings updated");
                    Ok(())
                });
            }
            if let Some(store) = &self.store {
                muted(ui, &format!("Business file: {}", store.path.display()));
            }
            muted(ui, "Exports include CSV tables plus a complete JSON copy. Encrypted backups, restore, and Gmail delivery are available in Daily operations.");
        });
        ui.add_space(18.);
        card().show(ui,|ui|{ui.label(RichText::new("Operational workspace").size(18.).strong());ui.label("Available: customers, linked vehicles, invoice and estimate entry, packages, hidden hours, payments, bills, separate journals, Ontario HST working paper, KPI dashboard, price history, PDF invoices, audit log, local backups, and exports.");ui.add_space(8.);ui.label("Use Suppliers & bills for suppliers, bills, supplier credits, and recurring bills. Use Daily operations for customer funds, assets, interest, imports, and company files. Configure your printer and Gmail credentials before using those services. HST return snapshots support review and record keeping; filing is through CRA.");});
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
        ui.horizontal_wrapped(|ui| {
            for (index, label) in ["Business & data", "Billing & operations", "Remote access", "Keyboard shortcuts"]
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
        } else if self.settings_tab == 3 {
            self.shortcut_settings(ui);
        } else if self.settings_tab == 2 {
            let archived = self.work.companies.current().is_some_and(|company| company.archived);
            self.desktop_host.show(ui, self.store.as_ref(), archived);
            if self.store.is_some() && ui.add_enabled(self.can_refresh_books(), Button::new("Reload saved company records")).clicked() {
                match self.refresh_saved_books() {
                    Ok(changed) => {
                        self.notice = if changed { "Loaded the latest saved records" } else { "Company records are already up to date" }.into();
                        self.error.clear();
                    }
                    Err(error) => self.error = error,
                }
            }
            ui.add_space(12.);
            card().show(ui, |ui| {
                ui.heading("Connect to another host");
                muted(ui, "Open a remote company in a separate window without closing your local company.");
                if ui.button("Connect to ShopLedger Server").clicked() {
                    if let Err(error) = std::env::current_exe().and_then(|exe| {
                        std::process::Command::new(exe).arg("--remote").spawn()
                    }) {
                        self.error = format!("Could not open remote sign-in: {error}");
                    }
                }
            });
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
                vehicle: l.vehicle,
                service_package: l.service_package.clone(),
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
                 date_edit(ui, &mut self.work.date, 110.);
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
                                vehicle: None,
                                service_package: None,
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
        let vehicles = self.d.customers.iter().find(|c| c.id == self.invoice_customer)
            .map(|c| c.vehicles.as_slice()).unwrap_or_default();
        let default_vehicle = self.invoice_vehicle;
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
                                line.hours = "1.00".into();
                            }
                            ui.label("$");
                            money_edit_hint(ui, &mut line.price, 85., "Price");
                            ui.checkbox(&mut line.taxable, "HST");
                            if ui.small_button("×").clicked() {
                                remove = Some(k)
                            }
                        });
                        if vehicles.len() > 1 {
                            ui.horizontal_wrapped(|ui| {
                                ui.label("Vehicle");
                                let label = |index| vehicles.get(index).map(|v: &Vehicle| {
                                    if v.plate.is_empty() { v.name.clone() } else { format!("{} · {}", v.name, v.plate) }
                                }).unwrap_or_else(|| "Choose vehicle above".into());
                                let default = format!("Invoice default: {}", label(default_vehicle));
                                let selected = line.vehicle.map_or_else(|| default.clone(), label);
                                ComboBox::from_id_salt("line_vehicle").selected_text(selected).show_ui(ui, |ui| {
                                    ui.selectable_value(&mut line.vehicle, None, default);
                                    for index in 0..vehicles.len() {
                                        ui.selectable_value(&mut line.vehicle, Some(index), label(index));
                                    }
                                });
                            });
                        }
                        if line.category == "Labour" {
                            CollapsingHeader::new("Internal hours & employee (optional)").show(
                                ui,
                                |ui| {
                                    ui.horizontal(|ui| {
                                        muted(ui, "INTERNAL ONLY");
                                        ui.label("Billed hours");
                                        let hours_key = Id::new(("labour_hours_total", k));
                                        let mut total_text = ui
                                            .data(|d| d.get_temp::<String>(hours_key))
                                            .unwrap_or_else(|| labour_total_text(line));
                                        let hours_resp = ui.add(
                                            TextEdit::singleline(&mut total_text)
                                                .desired_width(65.),
                                        );
                                        if hours_resp.lost_focus() {
                                            ui.data_mut(|d| d.remove::<String>(hours_key));
                                            if let Some(total) = eval_amount(&total_text) {
                                                set_labour_total(line, total);
                                            }
                                        } else if hours_resp.has_focus() {
                                            ui.data_mut(|d| d.insert_temp(hours_key, total_text.clone()));
                                        }
                                        if line.qty != 1 {
                                            if let Ok(per_unit) = cents(&line.hours) {
                                                muted(ui, &format!("{} h per unit", decimal(per_unit)));
                                            }
                                        }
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
            money_edit(ui, &mut self.total_target, 100.);
            if ui.button("Fill the blank price").clicked() {
                self.fill_blank()
            }
        });
        self.invoice_package_tools(ui);
        ui.add_space(5.);
        ui.columns(2, |c| {
            c[0].horizontal_wrapped(|ui| {
                ui.label("Customer note");
                if !self.estimate {
                    match self.d.ops.invoice_messages.as_slice() {
                        [] => {}
                        [message] => {
                            if ui.small_button(format!("+ {}", message.label)).clicked() {
                                append_invoice_message(&mut self.note, &message.text);
                            }
                        }
                        messages => {
                            ui.menu_button("+ Add message", |ui| {
                                for message in messages {
                                    if ui.button(&message.label).clicked() {
                                        append_invoice_message(&mut self.note, &message.text);
                                        ui.close_menu();
                                    }
                                }
                            });
                        }
                    }
                }
            });
            c[0].add(
                TextEdit::multiline(&mut self.note)
                    .desired_width(380.)
                    .desired_rows(3),
            );
            muted(&mut c[1], "Discount before tax ($) · blank means zero");
            money_edit_full(&mut c[1], &mut self.discount, f32::INFINITY, "", Some(Id::new("invoice_discount")));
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
        let mut duplicate_warning = Vec::new();
        if let Ok(draft) = self.draft() {
            duplicate_warning = self
                .d
                .invoices
                .iter()
                .filter(|existing| existing.id != draft.id)
                .filter(|existing| existing.status != "Voided")
                .filter(|existing| existing.customer == draft.customer)
                .filter(|existing| existing.total() == draft.total())
                .filter(|existing| {
                    let existing_date = NaiveDate::parse_from_str(&existing.date, "%Y-%m-%d");
                    let draft_date = NaiveDate::parse_from_str(&draft.date, "%Y-%m-%d");
                    matches!((existing_date, draft_date), (Ok(a), Ok(b)) if (a - b).num_days().abs() <= 7)
                })
                .take(5)
                .cloned()
                .collect::<Vec<_>>();
        }
        if !duplicate_warning.is_empty() {
            let labels = duplicate_warning
                .iter()
                .map(|invoice| invoice.number.as_str())
                .collect::<Vec<_>>()
                .join(", ");
            ui.colored_label(orange_color(), format!(
                "Possible duplicate: {labels} has the same customer, total, and a nearby date."
            ));
            ui.checkbox(
                &mut self.invoice_duplicate_confirmed,
                "Post this invoice anyway",
            );
        } else {
            self.invoice_duplicate_confirmed = false;
        }
        let duplicate_ready = duplicate_warning.is_empty() || self.invoice_duplicate_confirmed;
        let missing = self.draft().err();
        if let Some(error) = missing {
            ui.colored_label(error_color(), format!("Finalize before posting: {error}"));
        }
        let label = if correction {
            "Save invoice changes"
        } else if self.work.save_draft {
            "Save draft"
        } else if self.estimate {
            "Save estimate"
        } else {
            "Create invoice"
        };
        if ui
            .add_enabled(
                ready && duplicate_ready,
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
            for vehicle in i.vehicle_indexes() {
                let name = self.d.linked_vehicle_name(Some(i.customer), Some(vehicle));
                if !name.is_empty() && ui.link(name).clicked() {
                    related_record = Some(crate::records::Target::Vehicle(i.customer, vehicle));
                }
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
            table_export(ui, "document-lines", || {
                let mut rows = vec![headers(["Document", "Description", "Category", "Quantity", "Unit price", "Net", "Vehicle"])];
                rows.extend(i.lines.iter().map(|l| vec![i.number.clone(), l.description.clone(), l.category.clone(),
                    l.qty.to_string(), decimal(l.price), decimal(l.net()), self.d.linked_vehicle_name(Some(i.customer), Some(i.effective_vehicle(l)))]));
                rows
            });
            ui.separator();
            for line in &i.lines {
                report_row(
                    ui,
                    &format!("{} × {}", line.qty, self.d.line_description(i, line)),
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
        self.available_funds(ui, i);
        if self.d.balance(i) > 0 {
            card().fill(bg_color()).show(ui, |ui| {
                ui.label(RichText::new("Record a payment").size(17.).strong());
                ui.horizontal_wrapped(|ui| {
                    ui.label("Amount $");
                    money_edit(ui, &mut self.payment, 100.);
                    ComboBox::from_id_salt("payment_method")
                        .selected_text(&self.method)
                        .show_ui(ui, |ui| {
                            for method in ["Cash", "Cheque", "Credit card", "Debit", "E-transfer"] {
                                ui.selectable_value(&mut self.method, method.into(), method);
                            }
                        });
                    ui.label("Date");
                     date_edit(ui, &mut self.payment_date, 110.);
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
        table_export(ui, "invoice-payments", || {
            let mut rows = vec![headers(["Document", "Date", "Method", "Reference", "Amount"])];
            rows.extend(payments.iter().map(|p| vec![i.number.clone(), p.date.clone(), p.method.clone(), p.reference.clone(), decimal(p.amount)]));
            rows
        });
        let mut payment_entry = None;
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
                if payment.amount > 0 && ui.small_button("Open payment entry").clicked() {
                    payment_entry = self.d.payment_journal(JournalPayment::Customer(payment.id));
                    if payment_entry.is_none() { self.error = "No unique journal entry was found for this payment.".into(); }
                }
            });
        }
        if let Some(index) = payment_entry { self.open_record(crate::records::Target::Journal(index), false); }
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
        table_export(ui, "document-activity", || {
            let mut rows = vec![headers(["Document", "Time", "Action", "Reason", "Version total"])];
            rows.extend(events.iter().rev().map(|e| vec![i.number.clone(), e.time.clone(), e.action.clone(), e.reason.clone(), decimal(e.snapshot.total())]));
            rows
        });
        for (index, event) in events.iter().enumerate().rev() {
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
                    .id_salt(("invoice_activity_version", i.id, index))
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
            let id = self.customer.id;
            let open_balance = self.d.customer_due(id);
            let deposits = self.d.customer_deposit(id);
            let credits = self.d.customer_credit(id);
            let unpaid_filter = self.customer_unpaid_filter_id();
            ui.label(RichText::new(&self.customer.name).size(24.).strong());
            ui.horizontal_wrapped(|ui| {
                if overview_click(customer_metric(ui, "CUSTOMER OWES", &money(open_balance)), "Show unpaid invoices") {
                    ui.data_mut(|data| data.insert_temp(unpaid_filter, true));
                    self.customer_tab = 2;
                }
                customer_metric(ui, "DEPOSITS AVAILABLE", &money(deposits));
                customer_metric(ui, "CREDITS AVAILABLE", &money(credits));
            });
            let can_apply = deposits + credits > 0 && self.d.invoices.iter()
                .any(|i| i.customer == id && !self.d.is_estimate(i) && self.d.balance(i) > 0);
            if deposits + credits > 0 {
                if account_next_step(ui,
                    if can_apply { "Use money already on this account to reduce an unpaid invoice." }
                    else { "Money is available on this account. It can be applied once there is an unpaid invoice." },
                    can_apply.then_some("Apply deposit or credit"),
                ) { self.apply_customer_balance(id); }
            }
            ui.horizontal_wrapped(|ui| {
                if primary(ui, "+ New invoice").clicked() { self.start_customer_document(id, false); }
                if ui.button("New estimate").clicked() { self.start_customer_document(id, true); }
                if ui.button("Receive deposit").clicked() { self.open_money("Customer deposit", 0, id, 0); }
                if ui.button("Statement").clicked() {
                    self.work.party = id;
                    self.work.statement_vehicle = None;
                    self.dialog = "statement".into();
                }
            });
            ui.horizontal_wrapped(|ui| {
                for (index, label) in ["Overview", "Vehicles", "Invoices & estimates", "Activity"]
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
                _ => {
                    ui.label(RichText::new("Unpaid invoices").size(17.).strong());
                    let mut unpaid = self.d.invoices.iter().filter(|i| i.customer == id && !self.d.is_estimate(i) && self.d.balance(i) > 0)
                        .map(|i| (i.id, i.number.clone(), i.due.clone(), self.d.balance(i))).collect::<Vec<_>>();
                    unpaid.sort_by(|a, b| a.2.cmp(&b.2));
                    if unpaid.is_empty() { muted(ui, "No unpaid invoices."); }
                    for (id, number, due, balance) in unpaid.iter().take(5) {
                        ui.horizontal_wrapped(|ui| {
                            if customer_link(ui, number, 14.).clicked() { self.open_account_invoice(*id, false); }
                            ui.label(format!("{} owing", money(*balance)));
                            muted(ui, &format!("{} {due}", if *due < today() { "Overdue since" } else { "Due" }));
                            if ui.button("Record payment").clicked() {
                                self.open_account_invoice(*id, true);
                            }
                        });
                    }
                    if unpaid.len() > 5 && ui.button("View all unpaid invoices").clicked() {
                        ui.data_mut(|data| data.insert_temp(unpaid_filter, true));
                        self.customer_tab = 2;
                    }
                    ui.separator();
                    self.customer_overview_fields(ui);
                }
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
    fn vehicle_history_entries(
        &self,
        customer_id: u64,
        vehicle_index: usize,
    ) -> Vec<VehicleHistoryEntry> {
        if customer_id == 0 {
            return Vec::new();
        }
        let mut documents = self
            .d
            .invoices
            .iter()
            .filter(|i| i.customer == customer_id && (i.lines.iter().any(|l| i.effective_vehicle(l) == vehicle_index)
                || (i.lines.is_empty() && i.vehicle == vehicle_index)))
            .collect::<Vec<_>>();
        documents.sort_by(|a, b| {
            b.date
                .cmp(&a.date)
                .then_with(|| b.number.cmp(&a.number))
                .then_with(|| b.id.cmp(&a.id))
        });
        documents
            .into_iter()
            .map(|invoice| vehicle_history_entry(invoice, self.d.status(invoice), vehicle_index))
            .collect()
    }

    fn vehicle_card(&mut self, ui: &mut Ui) {
        let Some(crate::records::Target::Vehicle(customer_id, index)) = self.record else { return };
        let Some((owner, vehicle)) = self.d.customers.iter().find(|c| c.id == customer_id)
            .and_then(|c| c.vehicles.get(index).map(|v| (c.clone(), v.clone()))) else {
            muted(ui, "This vehicle is no longer available.");
            return;
        };
        ui.heading(&vehicle.name);
        ui.horizontal_wrapped(|ui| {
            ui.label("Customer:");
            if customer_link(ui, &owner.name, 14.).clicked() {
                self.open_report_customer(customer_id);
            }
        });
        ui.horizontal_wrapped(|ui| {
            customer_metric(ui, "PLATE", if vehicle.plate.is_empty() { "Not entered" } else { &vehicle.plate });
            customer_metric(ui, "VIN", if vehicle.vin.is_empty() { "Not entered" } else { &vehicle.vin });
            let mileage = if vehicle.mileage.is_empty() { "Not entered".into() } else { format!("{} km", vehicle.mileage) };
            customer_metric(ui, "LAST ODOMETER", &mileage);
        });
        ui.horizontal_wrapped(|ui| {
            if ui.button("Vehicle statement").clicked() {
                self.sync_navigation();
                self.work.party = customer_id;
                self.work.statement_vehicle = Some(index);
                self.dialog = "statement".into();
            }
            if ui.button("Edit vehicle details").clicked() {
                self.open_report_customer(customer_id);
                self.customer_tab = 1;
                ui.data_mut(|data| data.insert_temp(vehicle_details_id(customer_id, index), true));
            }
        });
        ui.separator();
        let entries = self.vehicle_history_entries(customer_id, index);
        match vehicle_history_section(ui, index, &entries, true) {
            Some(VehicleHistoryAction::OpenInvoice(id)) => self.open_account_invoice(id, false),
            Some(VehicleHistoryAction::NewDocument { vehicle, estimate }) => {
                self.start_customer_vehicle_document(customer_id, vehicle, estimate);
            }
            None => {}
        }
    }

    fn customer_vehicle_fields(&mut self, ui: &mut Ui) {
        ui.separator();
        ui.label(RichText::new("Linked vehicles").size(18.).strong());
        table_export(ui, "vehicles", || {
            let mut rows = vec![headers(["Customer", "Vehicle", "Plate", "VIN", "Mileage"])];
            rows.extend(self.customer.vehicles.iter().map(|v| vec![self.customer.name.clone(), v.name.clone(), v.plate.clone(), v.vin.clone(), v.mileage.clone()]));
            rows
        });
        let customer_id = self.customer.id;
        let can_start_document = self
            .customer
            .vehicles
            .iter()
            .enumerate()
            .map(|(index, _)| {
                customer_id != 0
                    && self
                        .d
                        .customers
                        .iter()
                        .find(|customer| customer.id == customer_id)
                        .is_some_and(|customer| index < customer.vehicles.len())
            })
            .collect::<Vec<_>>();
        let mut open_vehicle = None;
        for (k, v) in self.customer.vehicles.iter_mut().enumerate() {
            ui.push_id(k, |ui| {
                card().fill(bg_color()).show(ui, |ui| {
                    if can_start_document[k] {
                        let name = if v.name.is_empty() { "Vehicle" } else { &v.name };
                        ui.horizontal_wrapped(|ui| {
                            if customer_link(ui, name, 16.).clicked() || ui.button("Service history").clicked() {
                                open_vehicle = Some(k);
                            }
                            if !v.plate.is_empty() { muted(ui, &v.plate); }
                        });
                        let id = vehicle_details_id(customer_id, k);
                        let mut show = ui.data(|data| data.get_temp::<bool>(id)).unwrap_or(false);
                        if ui.small_button(if show { "Hide vehicle details" } else { "Edit vehicle details" }).clicked() {
                            show = !show;
                            ui.data_mut(|data| data.insert_temp(id, show));
                        }
                        if !show { return; }
                    }
                    field(ui, "Year, make & model *", &mut v.name);
                    field(ui, "Plate", &mut v.plate);
                    field(ui, "VIN", &mut v.vin);
                    field(ui, "Last odometer (km)", &mut v.mileage);
                });
            });
        }
        if ui.button("+ Add vehicle").clicked() {
            self.customer.vehicles.push(Vehicle::default())
        }
        if let Some(index) = open_vehicle {
            self.open_record(crate::records::Target::Vehicle(customer_id, index), false);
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
                    } else if self.account_back_label() == Some("Back to vehicle") {
                        self.history_step(false);
                    } else {
                        self.dialog.clear()
                    }
                }
            }
        }
    }
    fn open_report_customer(&mut self, id: u64) {
        if let Some(customer) = self.d.customers.iter().find(|c| c.id == id).cloned() {
            self.sync_navigation();
            self.customer = customer;
            self.customer_tab = 0;
            self.work.return_to.clear();
            self.dialog = "customer".into();
        }
    }

    fn customer_unpaid_filter_id(&self) -> Id {
        Id::new(("customer_unpaid", self.active_tab_id(), &self.work.companies.active, self.customer.id))
    }

    fn open_account_invoice(&mut self, id: u64, payments: bool) {
        self.sync_navigation();
        self.view_invoice(id);
        if payments { self.workspace_tab = 1; }
    }

    fn customer_documents_tab(&mut self, ui: &mut Ui) {
        let unpaid = account_unpaid_filter(ui, self.customer_unpaid_filter_id(), "All invoices & estimates");
        let mut documents = self
            .d
            .invoices
            .iter()
            .filter(|invoice| invoice.customer == self.customer.id)
            .filter(|i| !unpaid || (!self.d.is_estimate(i) && self.d.balance(i) > 0))
            .cloned()
            .collect::<Vec<_>>();
        if documents.is_empty() {
            muted(ui, if unpaid { "No unpaid invoices." } else { "No invoices or estimates for this customer yet." });
            return;
        }
        documents.sort_by(|a, b| b.date.cmp(&a.date).then(b.id.cmp(&a.id)));
        self.export_documents(ui, documents.iter());
        let mut selected = None;
        ScrollArea::horizontal().id_salt("customer_transactions").show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = 3.;
            transaction_columns(ui, "Invoice / estimate", true);
            for i in &documents {
                ui.push_id(i.id, |ui| {
                    let balance = (i.status == "Posted" && !self.d.is_estimate(i)).then(|| self.d.balance(i));
                    if let Some(action) = transaction_row(ui, &i.date, &i.number, &self.d.status(i), i.total(), Some(balance)) {
                        selected = Some((i.id, action == TransactionAction::Payment));
                    }
                    let mut detail = vec![self.d.document_vehicles(i, false)];
                    if balance.is_some_and(|n| n > 0) { detail.push(format!("Due {}", i.due)); }
                    detail.extend(i.lines.iter().map(|line| line.description.clone()));
                    transaction_detail(ui, detail.join(" · "), true);
                });
            }
        });
        if let Some((id, payments)) = selected { self.open_account_invoice(id, payments); }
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
        table_export(ui, "customer-activity", || {
            let mut rows = vec![headers(["Date", "Activity", "Detail", "Document"])];
            rows.extend(activity.iter().map(|(date, title, detail, invoice)| vec![date.clone(), title.clone(), detail.clone(),
                invoice.and_then(|id| self.d.invoices.iter().find(|i| i.id == id)).map(|i| i.number.clone()).unwrap_or_default()]));
            rows
        });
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
            self.open_account_invoice(invoice_id, false);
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
            if ui.button("New estimate").clicked() {
                self.start_customer_document(customer, true)
            }
        });
        let vehicles = self.customer.vehicles.clone();
        self.export_documents(ui, self.d.invoices.iter().filter(|i| i.customer == customer && i.vehicle < vehicles.len()));
        let histories = vehicles
            .iter()
            .enumerate()
            .map(|(index, _)| self.vehicle_history_entries(customer, index))
            .collect::<Vec<_>>();
        let saved_vehicle_count = self
            .d
            .customers
            .iter()
            .find(|saved| saved.id == customer)
            .map(|saved| saved.vehicles.len());
        let mut history_action: Option<VehicleHistoryAction> = None;
        for (k, v) in vehicles.iter().enumerate() {
            ui.add_space(12.);
            let can_start_document = customer != 0
                && vehicles.len() == self.customer.vehicles.len()
                && saved_vehicle_count.is_some_and(|count| k < count);
            card().inner_margin(12).show(ui, |ui| {
                if can_start_document {
                    if customer_link(ui, &v.name, 18.).clicked() {
                        self.open_record(crate::records::Target::Vehicle(customer, k), false);
                    }
                } else {
                    ui.label(RichText::new(&v.name).size(18.).strong());
                }
                muted(
                    ui,
                    &format!("Plate {} · VIN {} · Last {} km", v.plate, v.vin, v.mileage),
                );
                ui.add_space(6.);
                ui.separator();
                let action =
                    vehicle_history_section(ui, k, &histories[k], can_start_document);
                if action.is_some() {
                    history_action = action;
                }
            });
        }
        match history_action {
            Some(VehicleHistoryAction::OpenInvoice(id)) => self.open_account_invoice(id, false),
            Some(VehicleHistoryAction::NewDocument {
                vehicle,
                estimate,
            }) => self.start_customer_vehicle_document(customer, vehicle, estimate),
            None => {}
        }
    }
    pub(super) fn full_page_dialog_active(&self) -> bool {
        matches!(
            self.dialog.as_str(),
            "invoice" | "detail" | "customer" | "expense" | "history" | "vehicle_card" | "employee_card"
                | "item" | "new_package" | "prices" | "journal" | "branding" | "empty" | "vendor"
                | "purchase_detail" | "companies" | "print" | "email" | "statement"
                | "money" | "recurring" | "asset" | "transfer" | "bank_match"
                | "interest_edit" | "tax_adjust" | "convert_estimate" | "renew_estimate" | "wages"
        )
    }
    pub(super) fn full_page_dialog(&mut self, ui: &mut Ui) {
        let mode = self.dialog.clone();
        if self.pending_workspace_close && self.pending_workspace_close_dialog != mode {
            self.pending_workspace_close = false;
            self.pending_workspace_close_dialog.clear();
        }
        let title = match mode.as_str() {
            "invoice" if self.work.action == "correct_invoice" => "Edit Invoice",
            "invoice" => if self.estimate {
                if self.work.edit_invoice > 0 { "Edit estimate" } else { "New estimate" }
            } else if self.work.edit_invoice > 0 { "Edit invoice draft" } else { "New invoice" },
            "branding" => "Invoice & estimate design",
            "detail" => "Invoice details",
            "customer" => "Customer & vehicles",
            "vendor" => "Supplier",
            "expense" => "Record a purchase",
            "wages" => "Record employee wages",
            "history" => "Vehicle service history",
            "vehicle_card" => "Vehicle card",
            "employee_card" => "Employee card",
            "item" => "Catalog item",
            "new_package" => "New Package",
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
            let back = self.account_back_label();
            if let Some(label) = back {
                if ui.small_button(label).clicked() {
                    self.history_step(false);
                }
            }
            ui.label(RichText::new(title).size(24.).strong());
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if ui.button("Close  ×").clicked() {
                    if matches!(mode.as_str(), "vehicle_card" | "employee_card") && back.is_some() {
                        self.history_step(false);
                    } else if matches!(
                        mode.as_str(),
                        "invoice" | "customer" | "vendor" | "expense" | "item" | "new_package"
                            | "journal" | "branding" | "money" | "recurring" | "asset"
                            | "transfer" | "bank_match" | "interest_edit" | "tax_adjust"
                            | "email" | "companies" | "convert_estimate" | "renew_estimate" | "wages"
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
        if self.dialog != mode { return; }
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
                            if mode == "money" && self.finish_funds_application() {
                                // Return to the account or document that launched the form.
                            } else if matches!(mode.as_str(), "convert_estimate" | "renew_estimate") {
                                self.dialog = "detail".into();
                            } else if mode == "companies" {
                                self.work.company_name.clear();
                                self.work.copy_contacts = false;
                                self.dialog.clear();
                            } else if mode == "new_package" {
                                let key = self.catalog_package_key();
                                ui.data_mut(|data| data.remove::<CatalogPackageDraft>(key));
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
        if mode == "branding" {
            self.branding_editor(ui);
            return;
        }
        ScrollArea::both()
            .id_salt(("full_page_dialog", self.active_tab_id(), mode.clone()))
            .auto_shrink([false, false])
            .show(ui, |ui| {
                match mode.as_str() {
                    "invoice" => self.invoice_editor(ui),
                    "detail" => self.detail(ui),
                    "customer" => self.customer_editor(ui),
                    "vehicle_card" => self.vehicle_card(ui),
                    "employee_card" => self.employee_card(ui),
                    "vendor" => self.vendor_form(ui),
                    "expense" => self.purchase_editor(ui),
                    "wages" => self.wage_editor(ui),
                    "purchase_detail" => self.purchase_detail(ui),
                    "history" => self.history(ui),
                    "item" => self.item_editor(ui),
                    "new_package" => self.new_catalog_package_form(ui),
                    "journal" => self.journal_editor(ui),
                    "companies" | "print" | "email" | "statement" | "money"
                    | "recurring" | "asset" | "transfer" | "bank_match"
                    | "interest_edit" | "tax_adjust" => self.operation_full_page(ui),
                    "convert_estimate" | "renew_estimate" => self.estimate_workflow_page(ui),
                    "prices" => {
                        ui.label("Every saved change to a common item's supplier cost and selling price.");
                        table_export(ui, "price-history", || {
                            let mut rows = vec![headers(["Date", "Item", "Old cost", "New cost", "Old price", "New price"])];
                            rows.extend(self.d.prices.iter().rev().map(|p| vec![p.date.clone(), p.item.clone(),
                                decimal(p.old_cost), decimal(p.new_cost), decimal(p.old_price), decimal(p.new_price)]));
                            rows
                        });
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
                                        self.work.category = "Parts".into();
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
        money_field(ui, "Selling price before tax ($)", &mut self.item_price);
        money_field(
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
        let close_requested = ctx.input(|input| input.viewport().close_requested());
        if close_requested && self.settings.backup_on_close && !self.close_backup_done {
            self.close_backup_done = true;
            if let Err(error) = self.backup_now(false) {
                eprintln!("Close backup failed: {error}");
            }
        }
        self.poll_jobs(ctx);
        self.poll_saved_books(ctx);
        self.periodic_work(ctx);
        self.poll_backups();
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
        self.sidebar(ctx);
        self.workspace(ctx);
    }
}

impl ShopApp {
    fn sidebar(&mut self, ctx: &Context) {
        SidePanel::left("sidebar")
            .exact_width(224.)
            .resizable(false)
            .frame(
                Frame::new()
                    .fill(Color32::from_rgb(25, 48, 42))
                    .inner_margin(18),
            )
            .show(ctx, |ui| self.scrollable_sidebar(ui));
    }

    fn scrollable_sidebar(&mut self, ui: &mut Ui) {
        ScrollArea::vertical()
            .id_salt("sidebar_navigation")
            .auto_shrink([false, false])
            .show(ui, |ui| {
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
                for (page, icon, name) in [(0, "▦", "Overview"), (9, "+", "Daily operations"), (13, "♧", "Employees")] {
                    if nav(ui, icon, name, self.page == page) {
                        self.navigate_sidebar(page);
                    }
                }
                nav_group_label(ui, "SALES");
                for (page, icon, name) in [
                    (1, "▤", "Invoices & estimates"),
                    (2, "♧", "Customers & vehicles"),
                    (3, "◇", "Items & packages"),
                ] {
                    if nav(ui, icon, name, self.page == page) {
                        self.navigate_sidebar(page);
                    }
                }
                nav_group_label(ui, "PURCHASES");
                if nav(ui, "↘", "Suppliers & bills", self.page == 4) {
                    self.navigate_sidebar(4);
                }
                nav_group_label(ui, "ACCOUNTING");
                for (page, icon, name) in [
                    (5, "▥", "Banking"),
                    (6, "▧", "Reports & HST"),
                    (7, "≡", "Journals & ledger"),
                    (12, "⊞", "Chart of accounts"),
                ] {
                    if nav(ui, icon, name, self.page == page) {
                        self.navigate_sidebar(page);
                    }
                }
                nav_group_label(ui, "MANAGE");
                if nav(ui, "⚙", "Settings & data", self.page == 8) {
                    self.navigate_sidebar(8);
                }
                ui.vertical(|ui| {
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
    }

    fn workspace(&mut self, ctx: &Context) {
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
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        avatar(ui, "Shop Owner", 30.);
                        if ui.button(format!("{}  ▾", self.d.settings.shop)).clicked() {
                            self.preserve_document_editor();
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
                            if ui.button("Record wages").clicked() {
                                self.start_wages("");
                                ui.close_menu();
                            }
                            use shortcuts::Action;
                            for (label, action) in [("Invoice", Action::Invoice), ("Estimate", Action::Estimate),
                                ("Purchase", Action::Purchase), ("Customer", Action::Customer), ("Supplier", Action::Supplier)]
                            {
                                let mut button = Button::new(label);
                                if let Some(chord) = action.binding(&self.work.companies.shortcuts) {
                                    button = button.shortcut_text(chord.label());
                                }
                                if ui.add(button).clicked() {
                                    self.start_shortcut_record(action);
                                    ui.close_menu();
                                }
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
                            13 => self.employees_workspace(ui),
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
fn journal_totals(entry: &Entry) -> (i64, i64) {
    entry.splits.iter().fold((0, 0), |(dr, cr), (_, n)| {
        (dr + (*n).max(0), cr - (*n).min(0))
    })
}

fn journal_name(entry: &Entry) -> String {
    match journal_correction_kind(entry) {
        Some(kind) => format!("{kind} · {}", entry.journal),
        None => entry.journal.clone(),
    }
}

fn journal_export_rows(entries: &[(usize, &Entry)]) -> Vec<Vec<String>> {
    let mut rows = vec![["Date", "Reference", "Journal", "Memo", "Debit", "Credit", "Account splits"]
        .map(String::from).to_vec()];
    for (_, entry) in entries {
        let (dr, cr) = journal_totals(entry);
        let splits = entry.splits.iter().map(|(account, n)| {
            format!("{account}: {} {}", if *n < 0 { "Cr" } else { "Dr" }, decimal(n.abs()))
        }).collect::<Vec<_>>().join("; ");
        rows.push(vec![entry.date.clone(), entry.reference.clone(), journal_name(entry),
            entry.memo.clone(), decimal(dr), decimal(cr), splits]);
    }
    rows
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
    ui.add(Label::new(RichText::new(text).color(accent()).underline()).truncate().sense(Sense::click()))
        .on_hover_cursor(CursorIcon::PointingHand)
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
fn overview_click(response: Response, hint: &str) -> bool {
    response.interact(Sense::click())
        .on_hover_cursor(CursorIcon::PointingHand)
        .on_hover_text(hint)
        .clicked()
}
fn metric(ui: &mut Ui, label: &str, value: &str, sub: &str, icon: &str, color: Color32) -> Response {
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
    }).response
}
fn directory_count(ui: &mut Ui, shown: usize, total: usize, label: &str) {
    if shown == 0 {
        muted(ui, &format!("No {label} match this view."));
    } else {
        muted(ui, &format!("Showing {shown} of {total} {label}"));
    }
}

fn directory_card(ui: &mut Ui, name: &str, phone: &str, email: &str, terms: Option<&str>, body: impl FnOnce(&mut Ui, bool)) {
    card().inner_margin(12).show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.spacing_mut().item_spacing.y = 5.;
        let open = ui.horizontal(|ui| {
            avatar(ui, name, 28.);
            customer_link(ui, name, 16.).clicked()
        }).inner;
        ui.horizontal_wrapped(|ui| {
            if !phone.is_empty() { muted(ui, phone); }
            if !email.is_empty() { muted(ui, email); }
            if let Some(terms) = terms { muted(ui, &format!("Terms: {terms}")); }
        });
        body(ui, open);
    });
}

fn directory_balance(ui: &mut Ui, label: &str, amount: i64) {
    let color = if amount > 0 { ink() } else { muted_color() };
    ui.label(RichText::new(format!("{label}: {}", money(amount))).color(color).strong());
}

fn account_next_step(ui: &mut Ui, message: &str, action: Option<&str>) -> bool {
    card().fill(pale_color()).show(ui, |ui| {
        ui.label(RichText::new(message).strong());
        action.is_some_and(|label| primary(ui, label).clicked())
    }).inner
}

fn customer_metric(ui: &mut Ui, label: &str, value: &str) -> Response {
    Frame::new()
        .fill(bg_color())
        .stroke(Stroke::new(1.0_f32, border_color()))
        .corner_radius(7.)
        .inner_margin(10)
        .show(ui, |ui| {
            ui.set_min_width(115.);
            ui.label(RichText::new(label).size(10.).color(muted_color()).strong());
            ui.label(RichText::new(value).size(15.).strong());
        }).response
}

const ACCOUNT_TRANSACTION_WIDTHS: [f32; 5] = [92., 128., 110., 112., 112.];

#[derive(PartialEq, Eq)]
enum TransactionAction { Open, Payment }

fn transaction_columns(ui: &mut Ui, document: &str, with_balance: bool) {
    let columns = ["Date", document, "Status", "Total", "Balance due"];
    let count = if with_balance { 5 } else { 4 };
    operations_ui::chart_table_row(ui, &ACCOUNT_TRANSACTION_WIDTHS[..count], &[3, 4], Some(pale_color()), |col, ui| {
        ui.label(RichText::new(columns[col]).size(12.).strong());
    });
}

fn transaction_row(
    ui: &mut Ui, date: &str, reference: &str, status: &str, total: i64, balance: Option<Option<i64>>,
) -> Option<TransactionAction> {
    let count = if balance.is_some() { 5 } else { 4 };
    let mut action = None;
    operations_ui::chart_table_row(ui, &ACCOUNT_TRANSACTION_WIDTHS[..count], &[3, 4], None, |col, ui| {
        match col {
            0 => muted(ui, date),
            1 => if ui.link(RichText::new(reference).size(13.).strong().color(accent()))
                .on_hover_text(format!("Open {reference}")).clicked() {
                action = Some(TransactionAction::Open);
            },
            2 => {
                ui.spacing_mut().interact_size.y = 14.;
                badge(ui, status);
            }
            3 => { ui.label(RichText::new(money(total)).size(13.).strong()); }
            4 => match balance.flatten() {
                Some(n) if n > 0 => if ui.link(RichText::new(money(n)).size(13.).strong().color(accent()))
                    .on_hover_text(format!("Payment options for {reference}")).clicked() {
                    action = Some(TransactionAction::Payment);
                },
                Some(n) => muted(ui, &money(n)),
                None => muted(ui, "—"),
            },
            _ => unreachable!(),
        }
    });
    action
}

fn transaction_detail(ui: &mut Ui, text: String, with_balance: bool) {
    let width = ACCOUNT_TRANSACTION_WIDTHS[..if with_balance { 5 } else { 4 }].iter().sum();
    ui.add_sized([width, 18.], Label::new(RichText::new(&text).color(muted_color()).size(12.)).truncate())
        .on_hover_text(text);
}

fn account_unpaid_filter(ui: &mut Ui, id: Id, all_label: &str) -> bool {
    let mut unpaid = ui.data(|data| data.get_temp::<bool>(id)).unwrap_or(false);
    ui.horizontal_wrapped(|ui| {
        ui.selectable_value(&mut unpaid, false, all_label);
        ui.selectable_value(&mut unpaid, true, "Unpaid only");
    });
    ui.data_mut(|data| data.insert_temp(id, unpaid));
    unpaid
}
fn vehicle_details_id(customer: u64, vehicle: usize) -> Id {
    Id::new(("customer_vehicle_details", customer, vehicle))
}

#[derive(Clone)]
struct VehicleHistoryEntry {
    id: u64,
    number: String,
    date: String,
    total: i64,
    status: String,
    labour: Vec<String>,
    other: Vec<String>,
}
enum VehicleHistoryAction {
    OpenInvoice(u64),
    NewDocument { vehicle: usize, estimate: bool },
}
fn vehicle_history_entry(invoice: &Invoice, status: String, vehicle: usize) -> VehicleHistoryEntry {
    let mut labour = Vec::new();
    let mut other = Vec::new();
    for line in invoice.lines.iter().filter(|line| invoice.effective_vehicle(line) == vehicle) {
        let description = line.description.trim();
        if description.is_empty() {
            continue;
        }
        if line.category.eq_ignore_ascii_case("Labour")
            || line.category.eq_ignore_ascii_case("Labor")
        {
            labour.push(description.to_string());
        } else {
            other.push(description.to_string());
        }
    }
    VehicleHistoryEntry {
        id: invoice.id,
        number: invoice.number.clone(),
        date: invoice.date.clone(),
        total: invoice.vehicle_total(vehicle),
        status,
        labour,
        other,
    }
}
fn vehicle_history_section(
    ui: &mut Ui,
    vehicle_index: usize,
    entries: &[VehicleHistoryEntry],
    can_start_document: bool,
) -> Option<VehicleHistoryAction> {
    let mut action: Option<VehicleHistoryAction> = None;
    ui.horizontal_wrapped(|ui| {
        ui.label(RichText::new("Service history").strong());
        if can_start_document {
            if primary(ui, "New invoice").clicked() {
                action = Some(VehicleHistoryAction::NewDocument {
                    vehicle: vehicle_index,
                    estimate: false,
                });
            }
            if ui.button("New estimate").clicked() {
                action = Some(VehicleHistoryAction::NewDocument {
                    vehicle: vehicle_index,
                    estimate: true,
                });
            }
        }
    });
    if !can_start_document {
        muted(
            ui,
            "Save this customer before starting a document for this vehicle.",
        );
    }
    if entries.is_empty() {
        muted(ui, "No invoices or estimates for this vehicle yet.");
        return action;
    }
    ScrollArea::horizontal().id_salt(("vehicle_transactions", vehicle_index)).show(ui, |ui| {
        transaction_columns(ui, "Invoice / estimate", false);
        for entry in entries {
            ui.push_id(("vehicle_history", entry.id), |ui| {
                ui.spacing_mut().item_spacing.y = 1.;
                if transaction_row(ui, &entry.date, &entry.number, &entry.status, entry.total, None).is_some() {
                    action = Some(VehicleHistoryAction::OpenInvoice(entry.id));
                }
                let mut work = vec![];
                if !entry.labour.is_empty() {
                    work.push(format!("Labour: {}", entry.labour.join("; ")));
                }
                if !entry.other.is_empty() {
                    work.push(format!("Parts & other: {}", entry.other.join("; ")));
                }
                let detail = if work.is_empty() { "No line descriptions".to_string() } else { work.join(" · ") };
                transaction_detail(ui, detail, false);
            });
        }
    });
    action
}
fn legend(ui: &mut Ui, c: Color32, t: &str) {
    let (r, _) = ui.allocate_exact_size(vec2(8., 8.), Sense::hover());
    ui.painter().rect_filled(r, 2., c);
    ui.label(RichText::new(t).size(11.).color(muted_color()));
}
fn attention(ui: &mut Ui, icon: &str, v: &str, s: &str, c: Color32) -> Response {
    let row = ui.horizontal(|ui| {
        ui.set_width(ui.available_width());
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
    ui.interact(row.response.rect, row.response.id.with("attention"), Sense::click())
}
fn report_bars(ui: &mut Ui, labels: &[&str], values: &[i64]) -> Option<usize> {
    let maximum = values.iter().copied().max().unwrap_or(0);
    if maximum <= 0 { return None; }
    let width = (ui.available_width() - 250.).clamp(24., 240.);
    let mut selected = None;
    for (index, (&label, &value)) in labels.iter().zip(values).enumerate() {
        ui.horizontal(|ui| {
            ui.add_sized([102., 15.], Label::new(RichText::new(label).size(12.)));
            let (hitbox, response) = ui.allocate_exact_size(vec2(width, 20.), Sense::click());
            let track = Rect::from_center_size(hitbox.center(), vec2(width, 7.));
            ui.painter().rect_filled(track, 3., border_color());
            let fill = width * (value.max(0) as f64 / maximum as f64) as f32;
            if fill > 0. {
                ui.painter().rect_filled(Rect::from_min_size(track.min, vec2(fill, 7.)), 3., accent_fill());
            }
            ui.allocate_ui_with_layout(vec2(110., 20.), Layout::right_to_left(Align::Center), |ui| {
                if value > 0 {
                    if ui.link(RichText::new(money(value)).size(12.).strong()).on_hover_text("View contributing records").clicked() {
                        selected = Some(index);
                    }
                } else { muted(ui, &money(value)); }
            });
            if value > 0 && response.on_hover_cursor(CursorIcon::PointingHand).on_hover_text("View contributing records").clicked() {
                selected = Some(index);
            }
        });
    }
    selected
}

fn report_row(ui: &mut Ui, name: &str, n: i64, strong: bool) {
    let label = RichText::new(name);
    let value = RichText::new(money(n));
    report_amount_row(ui,
        if strong { label.strong().size(16.) } else { label },
        if strong { value.strong().color(accent()).size(19.) } else { value },
    );
}

fn report_amount_row(ui: &mut Ui, label: RichText, value: RichText) {
    report_amount_cells(ui, label, value, false);
}

fn report_amount_link(ui: &mut Ui, label: &str, value: &str) -> bool {
    report_amount_cells(ui, RichText::new(label), RichText::new(value).strong().color(accent()), true)
}

fn report_amount_cells(ui: &mut Ui, label: RichText, value: RichText, link: bool) -> bool {
    let visible_width = (ui.clip_rect().right() - ui.cursor().left() - 14.).max(0.);
    let width = ui.available_width().min(440.).min(visible_width);
    let amount_width = (width * 0.38).min(140.);
    let gap = ui.spacing().item_spacing.x;
    ui.horizontal_top(|ui| {
        ui.allocate_ui_with_layout(vec2((width - amount_width - gap).max(0.), 0.), Layout::top_down(Align::Min), |ui| {
            ui.set_min_width((width - amount_width - gap).max(0.));
            ui.add(Label::new(label).wrap());
        });
        ui.allocate_ui_with_layout(vec2(amount_width, 22.), Layout::right_to_left(Align::Center), |ui| {
            if link { ui.link(value).on_hover_text("View contributing records").clicked() }
            else { ui.add(Label::new(value).extend()); false }
        }).inner
    }).inner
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
    fn invoice_message_appends_once_without_replacing_customer_note() {
        let mut note = "Customer to collect keys".to_owned();
        let message = "Please return for retorque.\n\nContact the shop for timing.";
        append_invoice_message(&mut note, message);
        append_invoice_message(&mut note, "Thank you!");
        append_invoice_message(&mut note, message);
        assert_eq!(note, format!("Customer to collect keys\n\n{message}\n\nThank you!"));
    }
    #[test]
    fn journal_layout_keeps_expanded_amounts_aligned_on_resize() {
        let ctx = Context::default();
        let mut app = ShopApp::from_context(&ctx, None);
        app.journal = 3;
        app.from = "2026-01-01".into();
        app.to = "2026-12-31".into();
        app.d.journal = vec![Entry {
            date: app.from.clone(), journal: "Sales".into(),
            reference: "Long reference ".repeat(20), memo: "Long memo ".repeat(30),
            splits: vec![("Long account ".repeat(20), 123456789000), ("Tax".into(), 12),
                         ("Bank".into(), -123456789012)],
        }];
        for width in [1120., 460., 800.] {
            let out = ctx.run(RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(width, 800.))),
                ..Default::default()
            }, |ctx| {
                CentralPanel::default().show(ctx, |ui| {
                    let id = ui.make_persistent_id(("journal_splits", app.active_tab_id(), app.journal));
                    ui.data_mut(|data| data.insert_temp(id, 0usize));
                    let right = ui.max_rect().right();
                    app.journals(ui);
                    assert!(ui.min_rect().right() <= right + 1.);
                });
            });
            let edges = |value: &str| out.shapes.iter().filter_map(|shape| match &shape.shape {
                Shape::Text(t) if t.galley.job.text == value => {
                    let right = t.galley.rect.translate(t.pos.to_vec2()).right();
                    assert!(!t.galley.elided && right <= shape.clip_rect.right() + 1.,
                        "width {width}, {value} ends at {right}, clip {:?}", shape.clip_rect);
                    Some(right)
                }
                _ => None,
            }).collect::<Vec<_>>();
            let dr = edges("Debit")[0];
            let cr = edges("Credit")[0];
            assert!(cr > dr + 70.);
            let totals = edges(&money(123456789012));
            assert_eq!(totals.len(), 3);
            for (actual, target) in totals.iter().zip([dr, cr, cr]) {
                assert!((actual - target).abs() <= 1., "width {width}: {actual} vs {target}");
            }
            for n in [12, 123456789000] {
                assert!((edges(&money(n))[0] - dr).abs() <= 1.);
            }
        }
    }

    #[test]
    fn journal_export_preserves_filtered_order_and_split_detail() {
        let entry = Entry {
            date: "2026-01-01".into(), reference: "First".into(), journal: "General".into(),
            memo: "Opening".into(), splits: vec![("Bank".into(), 1234), ("Equity".into(), -1234)],
        };
        let later = Entry { reference: "Later".into(), ..entry.clone() };
        let rows = journal_export_rows(&[(7, &later), (2, &entry)]);
        assert_eq!(rows.len(), 3);
        assert_eq!(rows[1][1], "Later");
        assert_eq!(rows[2], ["2026-01-01", "First", "General", "Opening", "12.34", "12.34",
                            "Bank: Dr 12.34; Equity: Cr 12.34"]);
    }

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
    fn invoice_activity_expands_identical_totals_independently() {
        let ctx = Context::default();
        let mut app = ShopApp::from_context(&ctx, None);
        let invoice = app.d.invoices[0].clone();
        app.d.ops.invoice_events = ["Older snapshot", "Newer snapshot"].into_iter().map(|name| {
            InvoiceEvent {
                invoice: invoice.id,
                time: "2026-12-12 13:55:17".into(),
                action: "Deposit applied".into(),
                reason: String::new(),
                correction: None,
                customer_name: name.into(),
                vehicle_name: "Test vehicle".into(),
                snapshot: invoice.clone(),
            }
        }).collect();
        let mut frame = |events| ctx.run(RawInput {
            events,
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(1000., 1200.))),
            ..Default::default()
        }, |ctx| {
            CentralPanel::default().show(ctx, |ui| app.invoice_activity_tab(ui, &invoice));
        });
        let label = format!("Saved version · {}", money(invoice.total()));
        click_catalog_button(&mut frame, &label);
        let output = frame(vec![]);
        let has = |label: &str| output.shapes.iter().any(|shape| {
            matches!(&shape.shape, Shape::Text(text) if text.galley.job.text.contains(label))
        });
        assert!(has("Newer snapshot"));
        assert!(!has("Older snapshot"));
    }

    #[test]
    fn short_sidebar_scrolls_to_settings_without_footer_overlap() {
        let ctx = Context::default();
        let mut app = ShopApp::from_context(&ctx, None);
        let mut frame = |events| ctx.run(RawInput {
            events,
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(1080., 740.))),
            ..Default::default()
        }, |ctx| app.sidebar(ctx));
        let visible_label = |output: &FullOutput, label: &str| {
            output.shapes.iter().find_map(|shape| match &shape.shape {
                Shape::Text(text) if text.galley.job.text == label => {
                    let bounds = text.galley.rect.translate(text.pos.to_vec2());
                    shape.clip_rect.contains_rect(bounds).then_some(bounds)
                }
                _ => None,
            })
        };
        let top = frame(vec![]);
        assert!(visible_label(&top, "Overview").is_some());
        assert!(visible_label(&top, "Settings & data").is_none());

        let pointer = pos2(120., 450.);
        frame(vec![Event::PointerMoved(pointer)]);
        frame(vec![Event::MouseWheel {
            unit: MouseWheelUnit::Point,
            delta: vec2(0., -1800.),
            modifiers: Modifiers::NONE,
        }]);
        let bottom = frame(vec![]);
        let settings = visible_label(&bottom, "Settings & data").expect("scrolled to Settings");
        let footer = visible_label(&bottom, "Built for your shop.").expect("scrolled to footer");
        assert!(settings.bottom() < footer.top());

        click_catalog_button(&mut frame, "Settings & data");
        assert_eq!(app.page, 8);
    }

    #[test]
    fn invoice_calendar_selects_leap_day_and_updates_automatic_due_date() {
        let ctx = Context::default();
        let mut app = ShopApp::from_context(&ctx, None);
        app.estimate = false;
        app.invoice_customer = app.d.customers[0].id;
        app.invoice_date = "2024-01-15".into();
        app.due = app.d.customer_due_date(app.invoice_customer, &app.invoice_date);
        app.flow.due_custom = false;
        let mut frame = |events| ctx.run(RawInput {
            events,
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(900., 600.))),
            ..Default::default()
        }, |ctx| {
            CentralPanel::default().show(ctx, |ui| app.document_dates(ui));
        });
        click_catalog_button(&mut frame, "2024-01-15");
        click_catalog_button(&mut frame, ">");
        click_catalog_button(&mut frame, "29");
        assert_eq!(app.invoice_date, "2024-02-29");
        assert_eq!(app.due, app.d.customer_due_date(app.invoice_customer, &app.invoice_date));
        assert!(!app.flow.due_custom);
    }

    fn click_catalog_button(frame: &mut impl FnMut(Vec<Event>) -> FullOutput, label: &str) {
        frame(vec![]);
        let out = frame(vec![]);
        let pos = out
            .shapes
            .iter()
            .find_map(|shape| match &shape.shape {
                Shape::Text(text) if text.galley.job.text == label => {
                    Some(text.pos + text.galley.rect.center().to_vec2())
                }
                _ => None,
            })
            .unwrap_or_else(|| panic!("Missing button: {label}"));
        for pressed in [true, false] {
            frame(vec![
                Event::PointerMoved(pos),
                Event::PointerButton {
                    pos,
                    button: PointerButton::Primary,
                    pressed,
                    modifiers: Modifiers::NONE,
                },
            ]);
        }
    }

    #[test]
    fn labour_total_multiplies_per_unit_hours_by_quantity() {
        let mut line = EditLine {
            qty: 2,
            hours: "0.50".into(),
            ..Default::default()
        };
        assert_eq!(labour_total_text(&line), "1.00");
        set_labour_total(&mut line, 100);
        assert_eq!(line.hours, "0.50");
        assert!(line.billed_hours_override);
        set_labour_total(&mut line, 150);
        assert_eq!(line.hours, "0.75");
        assert_eq!(labour_total_text(&line), "1.50");
        let mut single = EditLine {
            qty: 3,
            hours: "0.33".into(),
            ..Default::default()
        };
        set_labour_total(&mut single, 100);
        assert_eq!(single.hours, "0.33");
        assert_eq!(labour_total_text(&single), "0.99");
    }

    #[test]
    fn catalog_can_save_package_without_an_invoice() {
        let ctx = Context::default();
        let mut app = ShopApp::from_context(&ctx, None);
        let key = app.catalog_package_key();
        let line = EditLine {
            desc: "Test service".into(),
            category: "Labour".into(),
            qty: 2,
            price: "50.00".into(),
            taxable: false,
            hours: "0.25".into(),
            ..Default::default()
        };
        ctx.data_mut(|data| {
            data.insert_temp(
                key,
                CatalogPackageDraft {
                    name: "Test package".into(),
                    lines: vec![line],
                    ..Default::default()
                },
            );
        });
        let mut frame = |events| {
            ctx.run(
                RawInput {
                    screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(800., 600.))),
                    events,
                    ..Default::default()
                },
                |ctx| {
                    CentralPanel::default().show(ctx, |ui| app.new_catalog_package_form(ui));
                },
            )
        };
        click_catalog_button(&mut frame, "Save service package");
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
    fn catalog_edits_saved_package_in_place_and_cancel_discards_changes() {
        let ctx = Context::default();
        let mut app = ShopApp::from_context(&ctx, None);
        let original = app.d.ops.packages[0].clone();
        let other = app.d.ops.packages[1].clone();
        let count = app.d.ops.packages.len();
        let next = app.d.next;
        app.search = original.name.clone();
        let key = app.catalog_package_key().with("edit");
        let frame = |app: &mut ShopApp, events| {
            ctx.run(
                RawInput {
                    screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(1200., 800.))),
                    events,
                    ..Default::default()
                },
                |ctx| {
                    CentralPanel::default().show(ctx, |ui| app.catalog(ui));
                },
            )
        };
        let draft = || ctx.data_mut(|data| data.get_temp::<CatalogPackageDraft>(key));
        let set_draft = |draft| ctx.data_mut(|data| data.insert_temp(key, draft));
        click_catalog_button(&mut |events| frame(&mut app, events), "Edit");
        let mut edit = draft().unwrap();
        assert_eq!(edit.id, Some(original.id));
        assert_eq!(edit.name, original.name);
        assert_eq!(edit.lines.len(), original.lines.len());
        assert_eq!(
            serde_json::to_value(parse_catalog_package_line(&edit.lines[0]).unwrap()).unwrap(),
            serde_json::to_value(&original.lines[0]).unwrap()
        );

        edit.lines[0].price = "invalid".into();
        set_draft(edit.clone());
        click_catalog_button(&mut |events| frame(&mut app, events), "Save changes");
        assert!(draft().is_some());
        assert_eq!(app.d.ops.packages[0].lines[0].price, original.lines[0].price);

        edit.name = format!(" {} ", other.name.to_uppercase());
        edit.lines[0].price = "42.50".into();
        set_draft(edit);
        click_catalog_button(&mut |events| frame(&mut app, events), "Save changes");
        let rejected = draft().unwrap();
        assert!(rejected.error.contains("already exists"));
        assert_eq!(rejected.lines[0].price, "42.50");
        assert_eq!(app.d.ops.packages[0].name, original.name);
        click_catalog_button(&mut |events| frame(&mut app, events), "Cancel");
        assert!(draft().is_none());
        assert_eq!(app.d.ops.packages[0].lines[0].price, original.lines[0].price);

        click_catalog_button(&mut |events| frame(&mut app, events), "Edit");
        let mut edit = draft().unwrap();
        let new_name = original.name.to_uppercase();
        edit.name = format!(" {new_name} ");
        edit.lines.truncate(1);
        edit.lines[0].qty = 2;
        edit.lines[0].price = "42.50".into();
        edit.lines[0].taxable = true;
        set_draft(edit);
        click_catalog_button(&mut |events| frame(&mut app, events), "Save changes");
        assert!(draft().is_none());
        assert_eq!(app.d.next, next);
        let saved = app.store.as_ref().unwrap().load().unwrap().unwrap();
        for data in [&app.d, &saved] {
            assert_eq!(data.ops.packages.len(), count);
            let package = &data.ops.packages[0];
            assert_eq!(package.id, original.id);
            assert_eq!(package.name, new_name);
            assert_eq!(package.lines.len(), 1);
            assert_eq!(package.lines[0].price, 4250);
            assert_eq!(package.lines[0].qty, 2);
            assert_eq!(package.target, 8500 + tax(8500, data.tax_rate(&today())));
            assert_eq!(data.ops.packages[1].id, other.id);
        }
    }
    #[test]
    fn every_workspace_and_editor_renders() {
        let ctx = Context::default();
        let mut app = ShopApp::from_context(&ctx, None);
        for page in (0..=8).chain([13]) {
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
                            13 => app.employees_workspace(ui),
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

    #[test]
    fn employee_card_shows_only_selected_employees_work() {
        let ctx = Context::default();
        let mut app = ShopApp::from_context(&ctx, None);
        app.page = 13;
        app.period = 3;
        app.from = "2026-01-01".into();
        app.to = "2026-02-28".into();
        app.d.ops.employees = vec!["Alex Test".into(), "Sam Test".into()];
        let mut invoice = app.d.invoices[0].clone();
        invoice.status = "Posted".into();
        invoice.date = "2026-01-15".into();
        invoice.number = "INV-ALEX".into();
        invoice.lines[0].category = "Labour".into();
        invoice.lines[0].employee = "Alex Test".into();
        invoice.lines[0].hours = 125;
        invoice.lines[0].qty = 2;
        invoice.lines.truncate(1);
        let mut other = invoice.clone();
        other.id += 1;
        other.number = "INV-SAM".into();
        other.lines[0].employee = "Sam Test".into();
        app.d.invoices = vec![invoice, other];

        let frame = |app: &mut ShopApp, events| ctx.run(RawInput {
            events, screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(1100., 1100.))),
            ..Default::default()
        }, |ctx| {
            CentralPanel::default().show(ctx, |ui| {
                if app.dialog == "employee_card" { app.full_page_dialog(ui); }
                else { app.employees_workspace(ui); }
            });
            app.sync_navigation();
        });
        click_catalog_button(&mut |events| frame(&mut app, events), "Alex Test");
        assert_eq!(app.dialog, "employee_card");
        let output = frame(&mut app, vec![]);
        let has = |text: &str| output.shapes.iter().any(|shape| {
            matches!(&shape.shape, Shape::Text(t) if t.galley.job.text.contains(text))
        });
        assert!(has("2.50 h") && has("INV-ALEX"));
        assert!(has("Monthly billed hours") && has("Jan 2026") && has("Feb 2026"));
        assert!(!has("Sam Test") && !has("INV-SAM"));
        click_catalog_button(&mut |events| frame(&mut app, events), "Employment");
        let output = frame(&mut app, vec![]);
        assert!(output.shapes.iter().any(|shape| {
            matches!(&shape.shape, Shape::Text(t) if t.galley.job.text == "Start date (YYYY-MM-DD)")
        }));
        click_catalog_button(&mut |events| frame(&mut app, events), "Back to employees");
        assert!(app.dialog.is_empty());
        assert_eq!(app.page, 13);
        click_catalog_button(&mut |events| frame(&mut app, events), "Alex Test");
        let output = frame(&mut app, vec![]);
        assert!(output.shapes.iter().any(|shape| {
            matches!(&shape.shape, Shape::Text(t) if t.galley.job.text.contains("Monthly billed hours"))
        }));
    }

    #[test]
    fn vehicle_link_opens_only_its_history_and_returns_to_the_customer() {
        let ctx = Context::default();
        let mut app = ShopApp::from_context(&ctx, None);
        let invoice = app.d.invoices[0].clone();
        let owner = app.d.customers.iter_mut().find(|c| c.id == invoice.customer).unwrap();
        let name = owner.vehicles[invoice.vehicle].name.clone();
        let other_index = owner.vehicles.len();
        owner.vehicles.push(Vehicle { name: "Other test vehicle".into(), ..Default::default() });
        app.customer = owner.clone();
        let mut other = invoice.clone();
        other.id = 9908;
        other.number = "INV-OTHER-VEHICLE".into();
        other.vehicle = other_index;
        for line in &mut other.lines { line.vehicle = None; }
        app.d.invoices.push(other);
        app.page = 2;
        app.dialog = "customer".into();
        app.customer_tab = 1;
        let frame = |app: &mut ShopApp, events| ctx.run(RawInput {
            events, screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(1440., 950.))),
            ..Default::default()
        }, |ctx| {
            CentralPanel::default().show(ctx, |ui| app.full_page_dialog(ui));
            app.sync_navigation();
        });
        click_catalog_button(&mut |events| frame(&mut app, events), &name);
        assert_eq!(app.dialog, "vehicle_card");
        assert_eq!(app.record, Some(crate::records::Target::Vehicle(invoice.customer, invoice.vehicle)));
        let output = frame(&mut app, vec![]);
        let has = |label: &str| output.shapes.iter().any(|shape| {
            matches!(&shape.shape, Shape::Text(t) if t.galley.job.text == label)
        });
        assert!(has("Service history") && has(&invoice.number));
        assert!(!has("INV-OTHER-VEHICLE"));
        click_catalog_button(&mut |events| frame(&mut app, events), "Back to customer");
        assert_eq!(app.dialog, "customer");
        assert_eq!(app.customer_tab, 1);
    }

    #[test]
    fn aging_customer_name_opens_card_and_preserves_report() {
        let ctx = Context::default();
        let mut app = ShopApp::from_context(&ctx, None);
        app.page = 6;
        app.report = 2;
        app.from = "2026-01-01".into();
        app.to = "2026-12-31".into();
        let invoice = app.d.invoices.iter().find(|i| app.d.balance(i) > 0).unwrap();
        let id = invoice.customer;
        let name = app.d.customer(id);
        let mut frame = |events| ctx.run(RawInput {
            events, screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(1450., 920.))),
            ..Default::default()
        }, |ctx| {
            CentralPanel::default().show(ctx, |ui| {
                if app.dialog == "customer" { app.full_page_dialog(ui); } else { app.reports(ui); }
            });
            app.sync_navigation();
        });
        click_catalog_button(&mut frame, &name);
        click_catalog_button(&mut frame, "Back to report");
        assert!(app.dialog.is_empty());
        assert_eq!((app.page, app.report), (6, 2));
        assert_eq!(app.from, "2026-01-01");
        assert_eq!(app.to, "2026-12-31");
    }

    #[test]
    fn suppliers_landing_shows_directory_before_bill_metrics() {
        let ctx = Context::default();
        let mut app = ShopApp::from_context(&ctx, None);
        assert_eq!(app.work.purchase_tab, 1);
        app.work.purchase_tab = 0;
        app.navigate_page(4);
        assert_eq!(app.current_page_label(), "Suppliers & bills");
        assert_eq!(app.work.purchase_tab, 1);
        let render = |app: &mut ShopApp| {
            let output = ctx.run(RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(1440., 1000.))),
                ..Default::default()
            }, |ctx| { CentralPanel::default().show(ctx, |ui| app.expenses(ui)); });
            output.shapes.into_iter().filter_map(|shape| match shape.shape {
                Shape::Text(text) => Some(text.galley.job.text.clone()),
                _ => None,
            }).collect::<Vec<_>>()
        };
        let suppliers = render(&mut app);
        assert!(suppliers.iter().any(|text| text == "All suppliers"));
        assert!(suppliers.iter().any(|text| text == "+  New supplier"));
        assert!(!suppliers.iter().any(|text| text == "MONTH-TO-DATE COSTS"));
        app.work.purchase_tab = 0;
        let bills = render(&mut app);
        assert!(bills.iter().any(|text| text == "Purchase journal"));
        assert!(bills.iter().any(|text| text == "MONTH-TO-DATE COSTS"));
    }

    #[test]
    fn banking_matches_then_reconciles_without_losing_filtered_selection() {
        let ctx = Context::default();
        let mut app = ShopApp::from_context(&ctx, None);
        app.work.account = "Bank account".into();
        app.work.reconc_date = "2027-01-31".into();
        app.work.reconciliation_opening = "0".into();
        app.work.reconciliation_closing = "37.21".into();
        app.d.ops.bank_rows.clear();
        app.d.ops.reconciliations.clear();
        app.d.journal.clear();
        app.d.source_post("General", "2027-01-10", "BANK-TEST", "Test deposit",
            vec![("Bank account".into(), 3721), ("Other revenue".into(), -3721)]).unwrap();
        app.d.import_bank(vec![crate::ops::BankRow {
            id: 0, account: "Bank account".into(), date: "2027-01-10".into(),
            description: "Statement deposit".into(), amount: 3721,
            fingerprint: "bank-test-deposit".into(), matched: None,
        }]).unwrap();
        let frame = |app: &mut ShopApp, events| ctx.run(RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(1400., 1100.))),
            events, ..Default::default()
        }, |ctx| {
            CentralPanel::default().show(ctx, |ui| app.banking_full(ui));
        });
        assert_eq!(app.work.bank_tab, 1);
        click_catalog_button(&mut |events| frame(&mut app, events), "Review / match");
        assert!(app.d.ops.bank_rows[0].matched.is_none());
        click_catalog_button(&mut |events| frame(&mut app, events), "Match selected entry");
        assert_eq!(app.d.ops.bank_rows[0].matched, Some(0));
        click_catalog_button(&mut |events| frame(&mut app, events), "Continue to reconciliation");
        click_catalog_button(&mut |events| frame(&mut app, events), "Select matched entries");
        app.search = "does not match any ledger row".into();
        frame(&mut app, vec![]);
        assert!(app.work.reconciliation_entries.contains(&0));
        click_catalog_button(&mut |events| frame(&mut app, events), "Finish reconciliation");
        assert!(app.error.is_empty(), "{}", app.error);
        assert_eq!(app.work.bank_tab, 3);
        assert_eq!(app.d.ops.reconciliations[0].closing, 3721);
        assert_eq!(app.d.journal.len(), 1);
    }

    #[test]
    fn payments_report_keeps_amounts_aligned_close_to_labels() {
        let ctx = Context::default();
        let mut app = ShopApp::from_context(&ctx, None);
        app.from = "2026-01-01".into();
        app.to = "2026-01-31".into();
        app.d.ops.deposits.clear();
        app.d.payments.clear();
        let invoice = app.d.invoices[0].id;
        for (id, (method, amount)) in [("Debit", 1234), ("Cheque", 98765)].into_iter().enumerate() {
            app.d.payments.push(Payment {
                id: id as u64,
                invoice,
                date: "2026-01-15".into(),
                method: method.into(),
                amount,
                reference: String::new(),
            });
        }
        for width in [420., 1800.] {
            let output = ctx.run(RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(width, 650.))),
                ..Default::default()
            }, |ctx| {
                CentralPanel::default().show(ctx, |ui| app.receipts_report(ui));
            });
            let right = |label: &str| output.shapes.iter().rev().find_map(|shape| match &shape.shape {
                Shape::Text(text) if text.galley.job.text == label => Some(text.pos.x + text.galley.rect.right()),
                _ => None,
            }).unwrap_or_else(|| panic!("Missing {label}"));
            let amount_edge = right("$987.65");
            assert!((right("$12.34") - amount_edge).abs() < 1., "width {width}: {} vs {amount_edge}", right("$12.34"));
            assert!(amount_edge < width.min(510.));
        }
        let source = format!("{} · {}", app.d.invoices[0].number, app.d.customer(app.d.invoices[0].customer));
        let mut frame = |events| ctx.run(RawInput {
            events,
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(1000., 850.))),
            ..Default::default()
        }, |ctx| {
            CentralPanel::default().show(ctx, |ui| app.receipts_report(ui));
        });
        click_catalog_button(&mut frame, "$987.65");
        click_catalog_button(&mut frame, &source);
        assert_eq!(app.dialog, "detail");
        assert_eq!(app.selected, invoice);
        assert_eq!(app.workspace_tab, 1);
    }

    #[test]
    fn transaction_totals_align_without_following_the_window_edge() {
        for width in [470., 1800.] {
            let ctx = Context::default();
            let frame = |ctx: &Context| {
                CentralPanel::default().show(ctx, |ui| {
                    ScrollArea::horizontal().show(ui, |ui| {
                        transaction_columns(ui, "Invoice / estimate", false);
                        transaction_row(ui, "2026-12-12", "INV-1", "Open", 7501, None);
                        transaction_row(ui, "2026-12-11", "INV-1234", "Overdue", 43505, None);
                    });
                });
            };
            let input = || RawInput { screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(width, 300.))), ..Default::default() };
            let _ = ctx.run(input(), frame);
            let output = ctx.run(input(), frame);
            let right = |label: &str| output.shapes.iter().find_map(|shape| match &shape.shape {
                Shape::Text(text) if text.galley.job.text == label => Some(text.pos.x + text.galley.rect.right()),
                _ => None,
            }).unwrap_or_else(|| panic!("Missing {label}"));
            assert!((right("$75.01") - right("$435.05")).abs() < 1., "amount edges at {} and {} for width {width}", right("$75.01"), right("$435.05"));
            assert!(right("$435.05") < 460.);
        }
    }

    #[test]
    fn account_invoice_back_restores_customer_tab() {
        let ctx = Context::default();
        let mut app = ShopApp::from_context(&ctx, None);
        let invoice = app.d.invoices[0].clone();
        app.customer = app.d.customers.iter().find(|c| c.id == invoice.customer).unwrap().clone();
        app.dialog = "customer".into();
        app.customer_tab = 2;
        app.open_account_invoice(invoice.id, true);
        app.sync_navigation();
        assert_eq!(app.workspace_tab, 1);
        assert_eq!(app.account_back_label(), Some("Back to customer"));
        app.history_step(false);
        assert_eq!(app.dialog, "customer");
        assert_eq!(app.customer_tab, 2);
    }

    #[test]
    fn customer_card_applies_a_deposit_only_after_confirmation() {
        let ctx = Context::default();
        let mut app = ShopApp::from_context(&ctx, None);
        let invoice = app.d.invoices.iter().find(|i| app.d.balance(i) > 200).unwrap().clone();
        let due = app.d.balance(&invoice);
        let bank = app.d.ops.bank.clone();
        let deposit = app.d.take_deposit(invoice.customer, 200, "E-transfer", &bank, &today(), "Test deposit").unwrap();
        app.customer = app.d.customers.iter().find(|c| c.id == invoice.customer).unwrap().clone();
        app.dialog = "customer".into();
        let frame = |app: &mut ShopApp, events| {
            ctx.run(RawInput { screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(1200., 1100.))),
                events, ..Default::default() }, |ctx| {
                CentralPanel::default().show(ctx, |ui| {
                    if app.dialog == "money" { app.money_form(ui); } else { app.customer_editor(ui); }
                });
            })
        };
        click_catalog_button(&mut |events| frame(&mut app, events), "Apply deposit or credit");
        assert_eq!(app.dialog, "money");
        assert_eq!(app.d.deposit_available(deposit), 200);
        click_catalog_button(&mut |events| frame(&mut app, events), "Cancel");
        assert_eq!(app.dialog, "customer");
        assert_eq!(app.d.balance(&invoice), due);

        // With the invoice already selected, the only available deposit is preselected.
        app.view_invoice(invoice.id);
        let invoice_frame = |app: &mut ShopApp, events| {
            ctx.run(RawInput { screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(1200., 1100.))),
                events, ..Default::default() }, |ctx| {
                CentralPanel::default().show(ctx, |ui| {
                    if app.dialog == "money" { app.money_form(ui); } else { app.available_funds(ui, &invoice); }
                });
            })
        };
        click_catalog_button(&mut |events| invoice_frame(&mut app, events), "Apply deposit or credit");
        invoice_frame(&mut app, vec![]);
        app.work.amount = "1.25".into();
        click_catalog_button(&mut |events| invoice_frame(&mut app, events), "Confirm and apply");
        assert_eq!(app.dialog, "detail", "{}", app.error);
        assert_eq!(app.d.balance(&invoice), due - 125);
        assert_eq!(app.d.deposit_available(deposit), 75);
    }

    #[test]
    fn vehicle_history_and_customer_vehicle_document_prefill() {
        let ctx = Context::default();
        let mut app = ShopApp::from_context(&ctx, None);
        let customer_id = app.d.customers[0].id;
        app.d.customers[0].vehicles.push(Vehicle {
            name: "2024 Test Truck".into(),
            plate: "TEST 123".into(),
            vin: "VIN123".into(),
            mileage: "10,000".into(),
        });
        let line = |description: &str, category: &str, price: i64| Line {
            description: description.into(),
            category: category.into(),
            qty: 1,
            price,
            taxable: false,
            hours: 0,
            employee: String::new(),
            vehicle: None,
            service_package: None,
        };
        let invoice = |id, number: &str, date: &str, lines: Vec<Line>| Invoice {
            id,
            number: number.into(),
            customer: customer_id,
            vehicle: 1,
            mileage: "10,000".into(),
            date: date.into(),
            due: "2099-01-01".into(),
            lines,
            discount: 0,
            rate: 0,
            note: String::new(),
            status: "Posted".into(),
            imported: false,
            tax_override: Some(0),
        };
        let newer = invoice(
            9901,
            "INV-9901",
            "2026-01-15",
            vec![
                line("Brake labour", "Labour", 10_000),
                line("Brake pads", "Parts", 5_000),
                line("Disposal fee", "Fees", 500),
            ],
        );
        let older = invoice(
            9900,
            "INV-9900",
            "2025-12-01",
            vec![line("Oil labour", "Labour", 4_000)],
        );
        app.d.invoices.push(older);
        app.d.invoices.push(newer.clone());

        let entries = app.vehicle_history_entries(customer_id, 1);
        assert_eq!(
            entries.iter().map(|entry| entry.number.as_str()).collect::<Vec<_>>(),
            ["INV-9901", "INV-9900"]
        );
        assert_eq!(entries[0].labour, ["Brake labour"]);
        assert_eq!(entries[0].other, ["Brake pads", "Disposal fee"]);
        assert_eq!(entries[0].date, "2026-01-15");
        assert_eq!(entries[0].total, newer.total());
        assert_eq!(entries[0].status, app.d.status(&newer));
        assert!(
            app.vehicle_history_entries(customer_id, 0)
                .iter()
                .all(|entry| entry.id != 9901)
        );

        app.start_customer_vehicle_document(customer_id, 1, true);
        assert_eq!(app.invoice_customer, customer_id);
        assert_eq!(app.invoice_vehicle, 1);
        assert!(app.flow.vehicle_query.is_empty());
        assert!(app.estimate);
        assert_eq!(app.dialog, "invoice");

        let mut split = newer.clone();
        split.id = 9902;
        split.number = "INV-9902".into();
        split.lines[0].vehicle = Some(0);
        split.lines[0].taxable = true;
        split.lines[1].taxable = true;
        split.tax_override = None;
        split.rate = 1300;
        split.discount = 101;
        let total = split.total();
        app.d.invoices.push(split.clone());
        let a = vehicle_history_entry(&split, "Open".into(), 0);
        let b = vehicle_history_entry(&split, "Open".into(), 1);
        assert_eq!(a.labour, ["Brake labour"]);
        assert!(b.labour.is_empty());
        assert_eq!(a.total + b.total, total);
        assert!(app.vehicle_history_entries(customer_id, 0).iter().any(|entry| entry.id == split.id));
        assert!(app.d.line_description(&split, &split.lines[0]).contains(&app.d.customers[0].vehicles[0].name));
        app.d.invoices.pop();

        app.customer = app.d.customers[0].clone();
        app.dialog.clear();
        app.invoice_customer = 0;
        app.invoice_vehicle = usize::MAX;
        app.estimate = false;
        let frame = |app: &mut ShopApp, events: Vec<Event>| {
            ctx.run(
                RawInput {
                    screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(1000., 1800.))),
                    events,
                    ..Default::default()
                },
                |ctx| {
                    CentralPanel::default().show(ctx, |ui| {
                        ScrollArea::vertical().show(ui, |ui| app.vehicle_card(ui));
                    });
                },
            )
        };
        app.open_record(crate::records::Target::Vehicle(customer_id, 1), false);
        let out = frame(&mut app, vec![]);
        let texts = out
            .shapes
            .iter()
            .filter_map(|shape| match &shape.shape {
                Shape::Text(text) => Some(text.galley.job.text.clone()),
                _ => None,
            })
            .collect::<Vec<_>>();
        for expected in [
            "INV-9901",
            "2026-01-15",
            "Brake labour",
            "Brake pads",
            "Disposal fee",
            "Labour:",
            "Parts & other:",
            "New invoice",
            "New estimate",
            money(newer.total()).as_str(),
            entries[0].status.as_str(),
        ] {
            assert!(texts.iter().any(|text| text.contains(expected)), "missing {expected}");
        }
        click_catalog_button(&mut |events| frame(&mut app, events), "New invoice");
        assert_eq!(app.invoice_customer, customer_id);
        assert_eq!(app.invoice_vehicle, 1);
        assert!(!app.estimate);
        assert_eq!(app.dialog, "invoice");

        app.invoice_customer = 0;
        app.invoice_vehicle = usize::MAX;
        app.estimate = false;
        app.dialog.clear();
        click_catalog_button(&mut |events| frame(&mut app, events), "New estimate");
        assert_eq!(app.invoice_customer, customer_id);
        assert_eq!(app.invoice_vehicle, 1);
        assert!(app.estimate);
        assert_eq!(app.dialog, "invoice");
    }
}
