use super::*;

#[derive(Clone, Default)]
struct WageDraft {
    date: String,
    reference: String,
    rows: Vec<(String, [String; 9])>,
    add_employee: String,
    mark_paid: bool,
    bank: String,
    correction: Option<(String, bool)>,
    reviewed_breakdown: bool,
    confirm_same_date: bool,
    reason: String,
}

#[derive(Clone)]
struct PayrollRemittanceDraft {
    date: String,
    bank: String,
    confirmation: String,
    other: bool,
    amounts: [String; 4],
}

#[derive(Clone, Copy, Default, PartialEq)]
enum EmployeeTab {
    #[default]
    Roster,
    UnassignedLabour,
    BilledHours,
    Wages,
}
use crate::{import as importer, runtime::*};
use std::{
    collections::{BTreeMap, BTreeSet},
    path::PathBuf,
    sync::mpsc::{self, Receiver},
};

#[derive(Clone, PartialEq)]
enum ChartForm {
    New,
    Edit(String),
}

#[derive(Clone)]
pub(super) struct PurchaseEdit {
    pub description: String,
    pub category: String,
    pub net: String,
    pub hst: String,
    hst_manual: bool,
    pub claimable: i64,
}
impl Default for PurchaseEdit {
    fn default() -> Self {
        Self {
            description: String::new(),
            category: "Parts".into(),
            net: String::new(),
            hst: "0.00".into(),
            hst_manual: false,
            claimable: 100,
        }
    }
}
#[derive(Clone)]
pub(super) struct JournalEdit {
    account: String,
    debit: String,
    credit: String,
}
impl Default for JournalEdit {
    fn default() -> Self {
        Self {
            account: "Bank account".into(),
            debit: String::new(),
            credit: String::new(),
        }
    }
}
pub(super) enum JobDone {
    Message(String),
    BackupSent(String),
}
pub(super) struct WorkState {
    pub companies: Companies,
    pub tab: usize,
    pub company_name: String,
    pub entity: String,
    pub copy_contacts: bool,
    pub edit_invoice: u64,
    pub invoice_number: String,
    pub save_draft: bool,
    pub return_to: String,
    pub party: u64,
    pub target: u64,
    pub action: String,
    allocation: Option<FundsApplication>,
    employee_card_name: String,
    employee_card_tab: usize,
    pub amount: String,
    pub net: String,
    pub tax: String,
    pub memo: String,
    pub date: String,
    pub account: String,
    pub other_account: String,
    pub printers: Printers,
    pub printer: String,
    pub copies: u32,
    pub document: Option<PathBuf>,
    pub document_title: String,
    pub document_text: Vec<String>,
    pub email_to: String,
    pub email_subject: String,
    pub email_body: String,
    pub smtp_password: String,
    pub backup_password: String,
    pub job: Option<Receiver<Result<JobDone, String>>>,
    pub busy: String,
    pub automation_ran: bool,
    pub automation_date: String,
    pub statement_vehicle: Option<usize>,
    pub reminder: bool,
    pub vendor: Vendor,
    pub recurring: Recurring,
    recurring_hst_manual: bool,
    pub asset: Asset,
    pub purchase_lines: Vec<PurchaseEdit>,
    pub bank_tab: usize,
    pub bank_unmatched_only: bool,
    pub bank_row: u64,
    pub ledger_entry: usize,
    pub category: String,
    pub reconciliation_opening: String,
    pub reconciliation_closing: String,
    pub reconciliation_entries: BTreeSet<usize>,
    pub reconc_date: String,
    pub import_path: String,
    pub import_kind: String,
    pub import_cutoff: String,
    pub date_format: String,
    pub table: Option<importer::CsvTable>,
    pub mapping: importer::Mapping,
    pub preview: Option<importer::ImportResult>,
    pub confirmed_import: bool,
    pub purchase_duplicate_confirmed: bool,
    pub purchase_filter: String,
    pub purchase_sort: usize,
    pub purchase_tab: usize,
    pub purchase_compact: bool,
    pub restore_path: String,
    pub restore_confirm: bool,
    pub journal_lines: Vec<JournalEdit>,
    pub journal_date: String,
    wages: WageDraft,
    pub extra_report: usize,
    pub report_name: String,
    pub new_account: String,
    pub new_account_kind: String,
    pub new_account_cash: bool,
    pub new_account_category: String,
    chart_drafts: BTreeMap<String, Account>,
    chart_form: Option<ChartForm>,
    chart_ledger: Option<String>,
    chart_ledger_through: bool,
    chart_split: Option<(usize, usize)>,
    pub rate_date: String,
    pub rate: String,
    pub tax_line: String,
    pub instalments: String,
    pub rebates: String,
    pub tax_amends: Option<u64>,
    pub tax_amendment_reason: String,
    pub grace: i64,
    pub rule_mode: String,
    pub(super) policy_loaded: bool,
    policy_enabled: bool,
    policy_auto: bool,
    policy_approved: bool,
    pub new_terms_name: String,
    pub new_terms_days: i64,
    pub new_employee: String,
    pub share: Option<SharedViewer>,
    pub share_port: u16,
}
#[derive(Clone)]
pub(super) struct WorkView {
    tab: usize,
    company_name: String,
    entity: String,
    copy_contacts: bool,
    edit_invoice: u64,
    invoice_number: String,
    save_draft: bool,
    return_to: String,
    party: u64,
    target: u64,
    action: String,
    allocation: Option<FundsApplication>,
    employee_card_name: String,
    employee_card_tab: usize,
    amount: String,
    net: String,
    tax: String,
    memo: String,
    date: String,
    account: String,
    other_account: String,
    printers: Printers,
    printer: String,
    copies: u32,
    document: Option<PathBuf>,
    document_title: String,
    document_text: Vec<String>,
    email_to: String,
    email_subject: String,
    email_body: String,
    statement_vehicle: Option<usize>,
    reminder: bool,
    vendor: Vendor,
    recurring: Recurring,
    recurring_hst_manual: bool,
    asset: Asset,
    purchase_lines: Vec<PurchaseEdit>,
    bank_tab: usize,
    bank_unmatched_only: bool,
    bank_row: u64,
    ledger_entry: usize,
    category: String,
    reconciliation_opening: String,
    reconciliation_closing: String,
    reconciliation_entries: BTreeSet<usize>,
    reconc_date: String,
    import_path: String,
    import_kind: String,
    import_cutoff: String,
    date_format: String,
    table: Option<importer::CsvTable>,
    mapping: importer::Mapping,
    preview: Option<importer::ImportResult>,
    confirmed_import: bool,
    purchase_filter: String,
    purchase_sort: usize,
    purchase_tab: usize,
    purchase_compact: bool,
    restore_path: String,
    restore_confirm: bool,
    journal_lines: Vec<JournalEdit>,
    journal_date: String,
    wages: WageDraft,
    extra_report: usize,
    report_name: String,
    new_account: String,
    new_account_kind: String,
    new_account_cash: bool,
    new_account_category: String,
    chart_drafts: BTreeMap<String, Account>,
    chart_form: Option<ChartForm>,
    chart_ledger: Option<String>,
    chart_ledger_through: bool,
    chart_split: Option<(usize, usize)>,
    rate_date: String,
    rate: String,
    tax_line: String,
    instalments: String,
    rebates: String,
    tax_amends: Option<u64>,
    tax_amendment_reason: String,
    grace: i64,
    rule_mode: String,
    policy_loaded: bool,
    policy_enabled: bool,
    policy_auto: bool,
    policy_approved: bool,
}
#[derive(Clone)]
enum FundsParty {
    Customer(u64),
    Supplier(String),
}

#[derive(Clone)]
struct FundsApplication {
    party: FundsParty,
    source: Option<(&'static str, u64)>,
    document: Option<u64>,
    fixed_document: bool,
    back: String,
}

impl WorkState {
    pub(super) fn view(&self) -> WorkView {
        WorkView {
            tab: self.tab.clone(),
            company_name: self.company_name.clone(),
            entity: self.entity.clone(),
            copy_contacts: self.copy_contacts.clone(),
            edit_invoice: self.edit_invoice.clone(),
            invoice_number: self.invoice_number.clone(),
            save_draft: self.save_draft.clone(),
            return_to: self.return_to.clone(),
            party: self.party.clone(),
            target: self.target.clone(),
            action: self.action.clone(),
            allocation: self.allocation.clone(),
            employee_card_name: self.employee_card_name.clone(),
            employee_card_tab: self.employee_card_tab,
            amount: self.amount.clone(),
            net: self.net.clone(),
            tax: self.tax.clone(),
            memo: self.memo.clone(),
            date: self.date.clone(),
            account: self.account.clone(),
            other_account: self.other_account.clone(),
            printers: self.printers.clone(),
            printer: self.printer.clone(),
            copies: self.copies.clone(),
            document: self.document.clone(),
            document_title: self.document_title.clone(),
            document_text: self.document_text.clone(),
            email_to: self.email_to.clone(),
            email_subject: self.email_subject.clone(),
            email_body: self.email_body.clone(),
            statement_vehicle: self.statement_vehicle.clone(),
            reminder: self.reminder.clone(),
            vendor: self.vendor.clone(),
            recurring: self.recurring.clone(),
            recurring_hst_manual: self.recurring_hst_manual,
            asset: self.asset.clone(),
            purchase_lines: self.purchase_lines.clone(),
            bank_tab: self.bank_tab.clone(),
            bank_unmatched_only: self.bank_unmatched_only.clone(),
            bank_row: self.bank_row.clone(),
            ledger_entry: self.ledger_entry.clone(),
            category: self.category.clone(),
            reconciliation_opening: self.reconciliation_opening.clone(),
            reconciliation_closing: self.reconciliation_closing.clone(),
            reconciliation_entries: self.reconciliation_entries.clone(),
            reconc_date: self.reconc_date.clone(),
            import_path: self.import_path.clone(),
            import_kind: self.import_kind.clone(),
            import_cutoff: self.import_cutoff.clone(),
            date_format: self.date_format.clone(),
            table: self.table.clone(),
            mapping: self.mapping.clone(),
            preview: self.preview.clone(),
            confirmed_import: self.confirmed_import.clone(),
            purchase_filter: self.purchase_filter.clone(),
            purchase_sort: self.purchase_sort.clone(),
            purchase_tab: self.purchase_tab.clone(),
            purchase_compact: self.purchase_compact.clone(),
            restore_path: self.restore_path.clone(),
            restore_confirm: self.restore_confirm.clone(),
            journal_lines: self.journal_lines.clone(),
            journal_date: self.journal_date.clone(),
            wages: self.wages.clone(),
            extra_report: self.extra_report.clone(),
            report_name: self.report_name.clone(),
            new_account: self.new_account.clone(),
            new_account_kind: self.new_account_kind.clone(),
            new_account_cash: self.new_account_cash.clone(),
            new_account_category: self.new_account_category.clone(),
            chart_drafts: self.chart_drafts.clone(),
            chart_form: self.chart_form.clone(),
            chart_ledger: self.chart_ledger.clone(),
            chart_ledger_through: self.chart_ledger_through,
            chart_split: self.chart_split,
            rate_date: self.rate_date.clone(),
            rate: self.rate.clone(),
            tax_line: self.tax_line.clone(),
            instalments: self.instalments.clone(),
            rebates: self.rebates.clone(),
            tax_amends: self.tax_amends.clone(),
            tax_amendment_reason: self.tax_amendment_reason.clone(),
            grace: self.grace.clone(),
            rule_mode: self.rule_mode.clone(),
            policy_loaded: self.policy_loaded.clone(),
            policy_enabled: self.policy_enabled.clone(),
            policy_auto: self.policy_auto.clone(),
            policy_approved: self.policy_approved.clone(),
        }
    }
    pub(super) fn restore_view(&mut self, view: &WorkView) {
        self.tab = view.tab.clone();
        self.company_name = view.company_name.clone();
        self.entity = view.entity.clone();
        self.copy_contacts = view.copy_contacts.clone();
        self.edit_invoice = view.edit_invoice.clone();
        self.invoice_number = view.invoice_number.clone();
        self.save_draft = view.save_draft.clone();
        self.return_to = view.return_to.clone();
        self.party = view.party.clone();
        self.target = view.target.clone();
        self.action = view.action.clone();
        self.allocation = view.allocation.clone();
        self.employee_card_name = view.employee_card_name.clone();
        self.employee_card_tab = view.employee_card_tab;
        self.amount = view.amount.clone();
        self.net = view.net.clone();
        self.tax = view.tax.clone();
        self.memo = view.memo.clone();
        self.date = view.date.clone();
        self.account = view.account.clone();
        self.other_account = view.other_account.clone();
        self.printers = view.printers.clone();
        self.printer = view.printer.clone();
        self.copies = view.copies.clone();
        self.document = view.document.clone();
        self.document_title = view.document_title.clone();
        self.document_text = view.document_text.clone();
        self.email_to = view.email_to.clone();
        self.email_subject = view.email_subject.clone();
        self.email_body = view.email_body.clone();
        self.statement_vehicle = view.statement_vehicle.clone();
        self.reminder = view.reminder.clone();
        self.vendor = view.vendor.clone();
        self.recurring = view.recurring.clone();
        self.recurring_hst_manual = view.recurring_hst_manual;
        self.asset = view.asset.clone();
        self.purchase_lines = view.purchase_lines.clone();
        self.bank_tab = view.bank_tab.clone();
        self.bank_unmatched_only = view.bank_unmatched_only.clone();
        self.bank_row = view.bank_row.clone();
        self.ledger_entry = view.ledger_entry.clone();
        self.category = view.category.clone();
        self.reconciliation_opening = view.reconciliation_opening.clone();
        self.reconciliation_closing = view.reconciliation_closing.clone();
        self.reconciliation_entries = view.reconciliation_entries.clone();
        self.reconc_date = view.reconc_date.clone();
        self.import_path = view.import_path.clone();
        self.import_kind = view.import_kind.clone();
        self.import_cutoff = view.import_cutoff.clone();
        self.date_format = view.date_format.clone();
        self.table = view.table.clone();
        self.mapping = view.mapping.clone();
        self.preview = view.preview.clone();
        self.confirmed_import = view.confirmed_import.clone();
        self.purchase_filter = view.purchase_filter.clone();
        self.purchase_sort = view.purchase_sort.clone();
        self.purchase_tab = view.purchase_tab.clone();
        self.purchase_compact = view.purchase_compact.clone();
        self.restore_path = view.restore_path.clone();
        self.restore_confirm = view.restore_confirm.clone();
        self.journal_lines = view.journal_lines.clone();
        self.journal_date = view.journal_date.clone();
        self.wages = view.wages.clone();
        self.extra_report = view.extra_report.clone();
        self.report_name = view.report_name.clone();
        self.new_account = view.new_account.clone();
        self.new_account_kind = view.new_account_kind.clone();
        self.new_account_cash = view.new_account_cash.clone();
        self.new_account_category = view.new_account_category.clone();
        self.chart_drafts = view.chart_drafts.clone();
        self.chart_form = view.chart_form.clone();
        self.chart_ledger = view.chart_ledger.clone();
        self.chart_ledger_through = view.chart_ledger_through;
        self.chart_split = view.chart_split;
        self.rate_date = view.rate_date.clone();
        self.rate = view.rate.clone();
        self.tax_line = view.tax_line.clone();
        self.instalments = view.instalments.clone();
        self.rebates = view.rebates.clone();
        self.tax_amends = view.tax_amends.clone();
        self.tax_amendment_reason = view.tax_amendment_reason.clone();
        self.grace = view.grace.clone();
        self.rule_mode = view.rule_mode.clone();
        self.policy_loaded = view.policy_loaded.clone();
        self.policy_enabled = view.policy_enabled.clone();
        self.policy_auto = view.policy_auto.clone();
        self.policy_approved = view.policy_approved.clone();
    }
}
impl Default for WorkState {
    fn default() -> Self {
        Self {
            companies: Companies::default(),
            tab: 0,
            company_name: String::new(),
            entity: "Sole proprietor".into(),
            copy_contacts: false,
            edit_invoice: 0,
            invoice_number: String::new(),
            save_draft: false,
            return_to: String::new(),
            party: 0,
            target: 0,
            action: String::new(),
            allocation: None,
            employee_card_name: String::new(),
            employee_card_tab: 0,
            amount: String::new(),
            net: String::new(),
            tax: String::new(),
            memo: String::new(),
            date: today(),
            account: "Bank account".into(),
            other_account: "Cash on hand".into(),
            printers: Printers::default(),
            printer: String::new(),
            copies: 1,
            document: None,
            document_title: String::new(),
            document_text: vec![],
            email_to: String::new(),
            email_subject: String::new(),
            email_body: "Please find the attached document. Thank you for your business.".into(),
            smtp_password: String::new(),
            backup_password: String::new(),
            job: None,
            busy: String::new(),
            automation_ran: false,
            automation_date: String::new(),
            statement_vehicle: None,
            reminder: false,
            vendor: Vendor::default(),
            recurring: Recurring {
                next_date: today(),
                months: 1,
                claimable: 100,
                alert_days: 30,
                enabled: true,
                ..Default::default()
            },
            recurring_hst_manual: false,
            asset: Asset {
                date: today(),
                months: 60,
                ..Default::default()
            },
            purchase_lines: vec![PurchaseEdit::default()],
            bank_tab: 1,
            bank_unmatched_only: true,
            bank_row: 0,
            ledger_entry: 0,
            category: "Parts".into(),
            reconciliation_opening: "0.00".into(),
            reconciliation_closing: String::new(),
            reconciliation_entries: BTreeSet::new(),
            reconc_date: today(),
            import_path: String::new(),
            import_kind: "Customers".into(),
            import_cutoff: today(),
            date_format: "%Y-%m-%d".into(),
            table: None,
            mapping: importer::Mapping::new(),
            preview: None,
            confirmed_import: false,
            purchase_duplicate_confirmed: false,
            purchase_filter: "All bills".into(),
            purchase_sort: 0,
            purchase_tab: 1,
            purchase_compact: false,
            restore_path: String::new(),
            restore_confirm: false,
            journal_lines: vec![
                JournalEdit::default(),
                JournalEdit {
                    account: "Owner contributions".into(),
                    ..Default::default()
                },
            ],
            journal_date: today(),
            wages: WageDraft::default(),
            extra_report: 0,
            report_name: String::new(),
            new_account: String::new(),
            new_account_kind: "Expense".into(),
            new_account_cash: false,
            new_account_category: String::new(),
            chart_drafts: BTreeMap::new(),
            chart_form: None,
            chart_ledger: None,
            chart_ledger_through: false,
            chart_split: None,
            rate_date: today(),
            rate: "13.00".into(),
            tax_line: "104".into(),
            instalments: "0.00".into(),
            rebates: "0.00".into(),
            tax_amends: None,
            tax_amendment_reason: String::new(),
            grace: 30,
            rule_mode: "Default".into(),
            policy_loaded: false,
            policy_enabled: false,
            policy_auto: false,
            policy_approved: false,
            new_terms_name: String::new(),
            new_terms_days: 30,
            new_employee: String::new(),
            share: None,
            share_port: 8765,
        }
    }
}
impl ShopApp {
    pub(super) fn poll_jobs(&mut self, ctx: &Context) {
        let result = self.work.job.as_ref().and_then(|r| r.try_recv().ok());
        if let Some(result) = result {
            self.work.job = None;
            self.work.busy.clear();
            match result {
                Ok(JobDone::Message(s)) => {
                    self.commit(|d| {
                        d.log(s.clone());
                        Ok(())
                    });
                    if self.error.is_empty() {
                        self.notice = s;
                    }
                }
                Ok(JobDone::BackupSent(month)) => {
                    self.commit(|d| {
                        d.ops.backup_last_sent = month;
                        d.log("Encrypted monthly backup accepted by Gmail");
                        Ok(())
                    });
                    self.notice = "Encrypted backup accepted by Gmail".into()
                }
                Err(e) => self.error = e,
            }
        }
        if self.work.job.is_some() {
            ctx.request_repaint_after(std::time::Duration::from_millis(150));
        }
        if let Some(share) = &self.work.share {
            if let Ok(mut d) = share.data.lock() {
                *d = self.d.clone();
            }
        }
    }
    fn run_job(
        &mut self,
        label: &str,
        work: impl FnOnce() -> Result<JobDone, String> + Send + 'static,
    ) {
        if self.work.job.is_some() {
            self.error = "Wait for the current print or email operation to finish".into();
            return;
        }
        let (tx, rx) = mpsc::channel();
        self.work.job = Some(rx);
        self.work.busy = label.into();
        std::thread::spawn(move || {
            let _ = tx.send(work());
        });
    }
    pub(super) fn periodic_work(&mut self, ctx: &Context) {
        ctx.request_repaint_after(std::time::Duration::from_secs(1));
        if self.work.automation_date != today() {
            self.work.automation_date = today();
            self.work.automation_ran = false;
        }
        if self.work.automation_ran
            || self.store.is_none()
            || self
                .work
                .companies
                .current()
                .map(|c| c.archived)
                .unwrap_or(true)
        {
            return;
        }
        self.work.automation_ran = true;
        if self.d.invoices.iter().any(|i| {
            self.d.is_estimate(i)
                && (self.d.estimate_meta(i.id).is_none()
                    || i.status == "Estimate" && self.d.estimate_expiry(i) < today())
        }) {
            self.commit(|d| {
                d.expire_estimates(&today())?;
                Ok(())
            });
        }
        if self.d.ops.interest_enabled && self.d.ops.interest_approved {
            let date = today();
            self.commit(|d| {
                d.propose_interest(&date)?;
                Ok(())
            });
        }
        let due = self
            .d
            .ops
            .recurring
            .iter()
            .filter(|r| r.enabled && r.automatic && r.next_date <= today())
            .map(|r| r.id)
            .collect::<Vec<_>>();
        for id in due {
            self.commit(|d| {
                for _ in 0..120 {
                    if d.ops
                        .recurring
                        .iter()
                        .find(|r| r.id == id)
                        .map(|r| r.next_date <= today())
                        .unwrap_or(false)
                    {
                        d.generate_recurring(id, &today())?;
                    } else {
                        break;
                    }
                }
                Ok(())
            });
        }
        let due = monthly_backup_due(
            &self.d.ops.backup_last_sent,
            &today(),
            self.d.ops.backup_day,
        );
        if self.d.ops.backup_enabled && due.is_some() {
            let id = self.work.companies.active.clone();
            if let (Ok(smtp), Ok(secret)) =
                (keyring(&id, "gmail", None), keyring(&id, "backup", None))
            {
                self.work.smtp_password = smtp;
                self.work.backup_password = secret;
                self.email_backup(due);
            } else {
                self.notice="Monthly backup is due. Unlock the system keyring or enter credentials in Imports & recovery.".into()
            }
        }
    }
    pub(super) fn switch_company(&mut self, id: &str) {
        if self.work.job.is_some() {
            self.error = "Wait for the current print/email job before switching companies".into();
            return;
        }
        self.pending_workspace_close = false;
        self.pending_workspace_close_dialog.clear();
        let previous_company = self.work.companies.active.clone();
        match self.work.companies.set_active(id) {
            Ok((s, d)) => {
                self.stash_company_tabs(&previous_company);
                self.desktop_host = Default::default();
                self.work.share = None;
                self.store = Some(s);
                self.d = d;
                self.settings = self.d.settings.clone();
                self.settings_invoice_start = self.d.ops.invoice_start;
                self.brand = self.d.ops.document_style.clone();
                self.brand_logo_path.clear();
                self.work.automation_ran = false;
                self.work.policy_loaded = false;
                self.work.smtp_password.clear();
                self.work.backup_password.clear();
                self.work.new_employee.clear();
                self.work.account = self.d.ops.bank.clone();
                self.work.edit_invoice = 0;
                self.flow = Default::default();
                self.method = "Debit".into();
                self.selected = 0;
                self.search.clear();
                self.dialog.clear();
                self.page = 0;
                self.notice = format!("Opened {}", self.d.settings.shop);
                self.error.clear();
                self.invalidate_record_search();
                self.resume_company_tabs(id);
            }
            Err(e) => self.error = e,
        }
    }
    pub(super) fn company_controls(&mut self, ui: &mut Ui) {
        self.popup_width(ui, 840.);
        ui.label(RichText::new("Company files").size(24.).strong());
        muted(
            ui,
            "Each business has its own ledger, customers, settings, attachments, and backups.",
        );
        table_export(ui, "companies", || {
            let mut rows = export_header(&["Company", "Entity", "Archived"]);
            for c in &self.work.companies.companies {
                rows.push(vec![c.name.clone(), c.entity.clone(), c.archived.to_string()]);
            }
            rows
        });
        for c in self.work.companies.companies.clone() {
            card().show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.vertical(|ui| {
                        ui.label(RichText::new(&c.name).strong().size(17.));
                        muted(
                            ui,
                            &format!(
                                "{} · {}",
                                c.entity,
                                if c.archived {
                                    "Read-only archive"
                                } else {
                                    "Active books"
                                }
                            ),
                        );
                    });
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if c.id != self.work.companies.active {
                            if primary(
                                ui,
                                if c.archived {
                                    "Search archive"
                                } else {
                                    "Open company"
                                },
                            )
                            .clicked()
                            {
                                self.switch_company(&c.id)
                            }
                        } else {
                            badge(ui, "Currently open");
                            if ui
                                .button(if c.archived {
                                    "Reopen for entry"
                                } else {
                                    "Archive company"
                                })
                                .clicked()
                            {
                                if !c.archived {
                                    if let Some(s) = &self.store {
                                        if let Err(e) = s.backup() {
                                            self.error = e;
                                            return;
                                        }
                                    }
                                    self.commit(|d| {
                                        d.log("Company archived after backup");
                                        Ok(())
                                    });
                                    if !self.error.is_empty() {
                                        return;
                                    }
                                }
                                if let Some(old) = self
                                    .work
                                    .companies
                                    .companies
                                    .iter_mut()
                                    .find(|x| x.id == c.id)
                                {
                                    if !c.archived && c.id == self.work.companies.active {
                                        self.desktop_host = Default::default();
                                    }
                                    old.archived = !c.archived;
                                }
                                if let Err(e) = self.work.companies.save() {
                                    self.error = e
                                }
                            }
                        }
                    });
                });
            });
        }
        ui.separator();
        ui.label(RichText::new("Create another company").size(18.).strong());
        field(ui, "Legal business name", &mut self.work.company_name);
        ComboBox::from_id_salt("entity")
            .selected_text(&self.work.entity)
            .show_ui(ui, |ui| {
                for k in ["Sole proprietor", "Corporation", "Partnership"] {
                    ui.selectable_value(&mut self.work.entity, k.into(), k);
                }
            });
        ui.checkbox(
            &mut self.work.copy_contacts,
            "Copy customers, vehicles, and catalog into the new company (no transactions)",
        );
        if primary(ui, "Create fresh company").clicked() {
            let copy = if self.work.copy_contacts {
                Some(&self.d)
            } else {
                None
            };
            match self
                .work
                .companies
                .create(&self.work.company_name, &self.work.entity, copy)
            {
                Ok(id) => {
                    self.work.company_name.clear();
                    self.switch_company(&id)
                }
                Err(e) => self.error = e,
            }
        }
    }
    pub(super) fn prepare_invoice_document(&mut self, id: u64) {
        let Some(i) = self.d.invoices.iter().find(|i| i.id == id).cloned() else {
            return;
        };
        let path = self
            .output()
            .join(format!("{}.pdf", safe_filename(&i.number)));
        match pdf::invoice(&self.d, &i, &path) {
            Ok(()) => {
                self.work.document = Some(path);
                self.work.document_title =
                    format!("{} · {}", i.number, self.d.customer(i.customer));
                self.work.email_to = self
                    .d
                    .customers
                    .iter()
                    .find(|c| c.id == i.customer)
                    .map(|c| c.email.clone())
                    .unwrap_or_default();
                self.work.email_subject = format!("{} · {}", self.d.settings.shop, i.number);
                self.work.printers = printers();
                self.work.printer = self.work.printers.default.clone();
                self.work.document_text = vec![
                    self.d.settings.shop.clone(),
                    i.number.clone(),
                    self.d.customer(i.customer),
                    self.d.vehicle_name(&i),
                    format!(
                        "Total {} · balance {}",
                        money(i.total()),
                        money(self.d.balance(&i))
                    ),
                ];
                self.dialog = "print".into();
                self.error.clear()
            }
            Err(e) => self.error = e,
        }
    }
    pub(super) fn invoice_actions(&mut self, ui: &mut Ui, i: &Invoice) {
        ui.horizontal_wrapped(|ui| {
            if self.d.is_estimate(i)
                && ["Estimate", "Accepted"].contains(&self.d.status(i).as_str())
                && primary(ui, "Convert to invoice →").clicked()
            {
                self.open_estimate_conversion(i);
            }
            if ["Estimate", "Accepted", "Declined", "Expired", "Draft"].contains(&i.status.as_str())
                && ui.button("Edit").clicked()
            {
                self.load_edit_invoice(i)
            }
            if i.status == "Draft"
                && !self.d.is_estimate(i)
                && primary(ui, "Post invoice").clicked()
            {
                let id = i.id;
                let draft = i.clone();
                let mut posted = None;
                self.commit(|d| {
                    posted = Some(d.publish_draft(id, draft)?);
                    Ok(())
                });
                if self.error.is_empty() {
                    if let Some(id) = posted {
                        self.view_invoice(id);
                    }
                }
            }
            if i.status == "Posted" && primary(ui, "Edit Invoice").clicked() {
                self.load_edit_invoice(i);
                self.work.action = "correct_invoice".into();
                self.work.date = today();
                self.reason.clear();
                self.work.save_draft = false;
            }
            ui.menu_button("Actions  ▾", |ui| {
                if ui.button("Print / preview").clicked() {
                    self.prepare_invoice_document(i.id);
                    ui.close_menu();
                }
                if ui
                    .button(if self.d.is_estimate(i) {
                        "Email estimate"
                    } else {
                        "Email invoice"
                    })
                    .clicked()
                {
                    self.prepare_invoice_document(i.id);
                    if self.error.is_empty() {
                        self.dialog = "email".into();
                    }
                    ui.close_menu();
                }
                if ui.button("Customer statement").clicked() {
                    self.work.party = i.customer;
                    self.work.statement_vehicle = Some(i.vehicle);
                    self.dialog = "statement".into();
                    ui.close_menu();
                }
                if let Some(source) = self.d.source_estimate(i.id) {
                    if ui.button("View source estimate").clicked() {
                        self.view_invoice(source);
                        ui.close_menu();
                    }
                }
                if i.status == "Posted" && ui.button("Credit / refund").clicked() {
                    self.work.target = i.id;
                    self.work.party = i.customer;
                    self.work.net = format!(
                        "{:.2}",
                        (i.subtotal()
                            - self
                                .d
                                .ops
                                .credits
                                .iter()
                                .filter(|credit| credit.invoice == i.id)
                                .map(|credit| credit.net)
                                .sum::<i64>()) as f64
                            / 100.
                    );
                    self.work.tax = format!(
                        "{:.2}",
                        (i.hst()
                            - self
                                .d
                                .ops
                                .credits
                                .iter()
                                .filter(|credit| credit.invoice == i.id)
                                .map(|credit| credit.hst)
                                .sum::<i64>()) as f64
                            / 100.
                    );
                    self.work.action = "Credit invoice".into();
                    self.work.memo.clear();
                    self.work.date = today();
                    self.dialog = "money".into();
                    ui.close_menu();
                }
            });
        });
    }
    pub(super) fn invoice_labour_attribution(&mut self, ui: &mut Ui, invoice: &Invoice) {
        if !self.d.allows_labour_attribution(invoice)
            || !invoice.lines.iter().any(|line| line.category == "Labour")
        {
            return;
        }
        let mut employees = self.d.ops.employees.clone();
        employees.sort_by_key(|name| name.to_lowercase());
        let read_only = self
            .work
            .companies
            .current()
            .is_some_and(|company| company.archived);
        let mut assignment = None;
        ui.add_space(10.);
        card().show(ui, |ui| {
            ui.label(RichText::new("Labour attribution").strong());
            muted(
                ui,
                "Reporting only. Assigning an employee does not change the posted invoice totals or ledger.",
            );
            if employees.is_empty()
                && !read_only
                && invoice.lines.iter().any(Line::is_unassigned_labour)
            {
                muted(
                    ui,
                    "Add employees under Work > Employees > Roster.",
                );
            }
            for (index, line) in invoice.lines.iter().enumerate() {
                if line.category != "Labour" {
                    continue;
                }
                ui.horizontal_wrapped(|ui| {
                    ui.label(format!("Line {}: {}", index + 1, line.description));
                    if !line.is_unassigned_labour() {
                        ui.label(&line.employee);
                    } else if employees.is_empty() || read_only {
                        muted(ui, "Unassigned");
                    } else {
                        let id = ui.make_persistent_id((
                            "labour_assignment",
                            &self.work.companies.active,
                            invoice.id,
                            index,
                            &line.description,
                        ));
                        let mut employee = ui
                            .data(|data| data.get_temp::<String>(id))
                            .filter(|name| employees.contains(name))
                            .unwrap_or_default();
                        ComboBox::from_id_salt(id.with("employee"))
                            .selected_text(if employee.is_empty() {
                                "Choose employee"
                            } else {
                                &employee
                            })
                            .show_ui(ui, |ui| {
                                for name in &employees {
                                    ui.selectable_value(&mut employee, name.clone(), name);
                                }
                            });
                        if ui
                            .add_enabled(!employee.is_empty(), Button::new("Assign"))
                            .clicked()
                        {
                            assignment = Some((index, employee, id));
                        } else if !employee.is_empty() {
                            ui.data_mut(|data| data.insert_temp(id, employee));
                        }
                    }
                });
            }
        });
        if let Some((index, employee, id)) = assignment {
            // Attribution does not use a pending accounting-period override.
            let unlock = std::mem::take(&mut self.unlock);
            self.commit(|d| d.assign_invoice_labour(invoice.id, index, &employee));
            self.unlock = unlock;
            if self.error.is_empty() {
                ui.data_mut(|data| data.remove::<String>(id));
                self.notice = format!("Labour assigned to {employee}. Ledger unchanged.");
            }
        }
    }

    pub(super) fn invoice_interest_policy(&mut self, ui: &mut Ui, i: &Invoice) {
        if i.status != "Posted" {
            return;
        }
        let interest = self.d.interest_due(i.id);
        if interest > 0 {
            ui.colored_label(
                orange_color(),
                format!("Linked interest outstanding: {}", money(interest)),
            );
        }
        CollapsingHeader::new("Interest policy").show(ui, |ui| {
            let current = self
                .d
                .ops
                .interest_rules
                .iter()
                .find(|rule| rule.invoice == i.id);
            ui.label(format!(
                "Current: {} · grace {} days",
                current.map(|rule| rule.mode.as_str()).unwrap_or("Default"),
                current
                    .map(|rule| rule.grace)
                    .unwrap_or(self.d.settings.grace as i64)
            ));
            ComboBox::from_id_salt("interest_rule")
                .selected_text(&self.work.rule_mode)
                .show_ui(ui, |ui| {
                    for mode in ["Default", "Always", "Never"] {
                        ui.selectable_value(&mut self.work.rule_mode, mode.into(), mode);
                    }
                });
            ui.add(
                DragValue::new(&mut self.work.grace)
                    .range(0..=3650)
                    .suffix(" grace days"),
            );
            if ui.button("Save interest policy").clicked() {
                let rule = InterestRule {
                    invoice: i.id,
                    mode: self.work.rule_mode.clone(),
                    grace: self.work.grace,
                };
                self.commit(|d| {
                    if i.imported && rule.mode == "Always" {
                        return Err("Imported QuickBooks history is permanently exempt".into());
                    }
                    d.ops
                        .interest_rules
                        .retain(|existing| existing.invoice != i.id);
                    d.ops.interest_rules.push(rule);
                    d.log(format!("Interest override updated for {}", i.number));
                    Ok(())
                });
            }
        });
    }
    fn load_edit_invoice(&mut self, i: &Invoice) {
        self.work.action.clear();
        self.work.edit_invoice = i.id;
        self.invoice_customer = i.customer;
        self.invoice_vehicle = i.vehicle;
        self.invoice_date = i.date.clone();
        self.due = i.due.clone();
        self.mileage = i.mileage.clone();
        self.note = i.note.clone();
        self.discount = format!("{:.2}", i.discount as f64 / 100.);
        self.estimate = self.d.is_estimate(i);
        self.work.save_draft = i.status == "Draft";
        self.lines = i
            .lines
            .iter()
            .map(|l| EditLine {
                desc: l.description.clone(),
                category: l.category.clone(),
                qty: l.qty,
                price: format!("{:.2}", l.price as f64 / 100.),
                taxable: l.taxable,
                hours: format!("{:.2}", l.hours as f64 / 100.),
                employee: l.employee.clone(),
                vehicle: l.vehicle,
                service_package: l.service_package.clone(),
                billed_hours_override: l.category == "Labour" && l.hours > 0,
            })
            .collect();
        self.sync_invoice_flow();
        self.dialog = "invoice".into()
    }
    pub(super) fn available_funds(&mut self, ui: &mut Ui, i: &Invoice) {
        let available = self.d.customer_deposit(i.customer) + self.d.customer_credit(i.customer);
        if self.d.balance(i) > 0 && available > 0 {
            card().fill(pale_color()).show(ui, |ui| {
                ui.label(RichText::new(format!("{} available to put toward this invoice", money(available))).strong());
                if primary(ui, "Apply deposit or credit").clicked() {
                    self.start_funds_application(FundsParty::Customer(i.customer), Some(i.id));
                }
            });
        }
    }

    pub(super) fn apply_customer_balance(&mut self, customer: u64) {
        self.start_funds_application(FundsParty::Customer(customer), None);
    }

    fn start_funds_application(&mut self, party: FundsParty, document: Option<u64>) {
        let back = self.dialog.clone();
        self.open_money("Apply funds", 0, 0, 0);
        self.work.amount.clear();
        self.work.allocation = Some(FundsApplication {
            party, source: None, document, fixed_document: document.is_some(), back,
        });
    }

    fn apply_funds_form(&mut self, ui: &mut Ui, mut form: FundsApplication) {
        let supplier = matches!(form.party, FundsParty::Supplier(_));
        let document_kind = if supplier { "bill" } else { "invoice" };
        let mut sources = Vec::new();
        let mut documents = Vec::new();
        let name = match &form.party {
            FundsParty::Customer(id) => {
                sources.extend(self.d.ops.deposits.iter().filter(|x| x.customer == *id).map(|x| {
                    (("Deposit", x.id), format!("{} DEP-{}", if x.kind.is_empty() { "Deposit" } else { &x.kind }, x.id), x.date.clone(), self.d.deposit_available(x.id))
                }));
                sources.extend(self.d.ops.credits.iter().filter(|x| x.customer == *id).map(|x| {
                    (("Credit", x.id), format!("Credit CR-{}", x.id), x.date.clone(), self.d.credit_available(x.id))
                }));
                documents.extend(self.d.invoices.iter().filter(|x| x.customer == *id && !self.d.is_estimate(x)).map(|x| {
                    (x.id, x.number.clone(), x.date.clone(), x.due.clone(), self.d.balance(x))
                }));
                self.d.customer(*id)
            }
            FundsParty::Supplier(name) => {
                sources.extend(self.d.ops.vendor_credits.iter().filter(|x| &x.vendor == name).map(|x| {
                    (("Credit", x.id), format!("Credit VCR-{}", x.id), x.date.clone(), self.d.vendor_credit_available(x.id))
                }));
                documents.extend(self.d.expenses.iter().filter(|x| &x.vendor == name).map(|x| {
                    (x.id, format!("EXP-{}", x.id), x.date.clone(), x.due.clone(), self.d.bill_balance(x))
                }));
                name.clone()
            }
        };
        sources.retain(|x| x.3 > 0);
        documents.retain(|x| x.4 > 0);
        documents.sort_by(|a, b| a.3.cmp(&b.3).then(a.0.cmp(&b.0)));
        ui.label(RichText::new(if supplier { "Apply supplier credit" } else { "Apply deposit or credit" }).size(23.).strong());
        ui.label(name);
        muted(ui, &format!("Use money already on this account to reduce a {document_kind} balance. No new payment is recorded."));
        let prior = (form.source, form.document);
        if sources.len() == 1 { form.source = Some(sources[0].0); }
        if !form.fixed_document && documents.len() == 1 { form.document = Some(documents[0].0); }
        let source_label = |x: &(_, String, String, i64)| format!("{} · {} · {} available", x.1, x.2, money(x.3));
        let document_label = |x: &(_, String, String, String, i64)| format!("{} · due {} · {} owing", x.1, x.3, money(x.4));
        ui.label(if supplier { "1. Choose a credit" } else { "1. Choose a deposit or credit" });
        ComboBox::from_id_salt("apply_source")
            .selected_text(sources.iter().find(|x| Some(x.0) == form.source).map(source_label)
                .unwrap_or_else(|| "Select available funds".into()))
            .show_ui(ui, |ui| {
                for x in &sources { ui.selectable_value(&mut form.source, Some(x.0), source_label(x)); }
            });
        ui.label(format!("2. Choose the {document_kind} to pay down"));
        let selected_doc = documents.iter().find(|x| Some(x.0) == form.document).map(document_label);
        if form.fixed_document {
            ui.label(selected_doc.unwrap_or_else(|| format!("This {document_kind} has no balance to pay.")));
        } else {
            ComboBox::from_id_salt("apply_document").selected_text(selected_doc.unwrap_or_else(|| format!("Select an unpaid {document_kind}")))
                .show_ui(ui, |ui| {
                    for x in &documents { ui.selectable_value(&mut form.document, Some(x.0), document_label(x)); }
                });
        }
        let source = sources.iter().find(|x| Some(x.0) == form.source);
        let document = documents.iter().find(|x| Some(x.0) == form.document);
        let maximum = source.zip(document).map_or(0, |(s, d)| s.3.min(d.4));
        if prior != (form.source, form.document) {
            self.work.amount = if maximum > 0 { decimal(maximum) } else { String::new() };
        }
        if sources.is_empty() || documents.is_empty() {
            muted(ui, &format!("You need available funds and an unpaid {document_kind} before you can apply anything."));
        }
        money_field(ui, "3. Amount to apply ($)", &mut self.work.amount);
        date_field(ui, "Application date (YYYY-MM-DD)", &mut self.work.date);
        let amount = cents(&self.work.amount).ok().filter(|n| *n > 0 && *n <= maximum);
        if let Some((source, document)) = source.zip(document) {
            muted(ui, &format!("You can apply up to {}.", money(maximum)));
            if let Some(n) = amount {
                report_row(ui, &format!("{document_kind} balance after applying"), document.4 - n, true);
                report_row(ui, "Available from this deposit or credit afterward", source.3 - n, false);
            }
        }
        if self.protect(&self.work.date) {
            ui.checkbox(&mut self.unlock, "Confirm entry into the locked period (logged)");
        }
        self.work.allocation = Some(form.clone());
        ui.horizontal_wrapped(|ui| {
            if maximum > 0 && primary(ui, "Confirm and apply").clicked() {
                let (Some(n), Some(source), Some(document)) = (amount, source, document) else {
                    self.error = format!("Enter an amount greater than zero and no more than {}.", money(maximum));
                    return;
                };
                let date = self.work.date.clone();
                if !date_valid(&date) || date < source.2 || date < document.2 {
                    self.error = "Enter a valid date on or after both transaction dates.".into();
                    return;
                }
                if self.protect(&date) {
                    self.error = "Confirm the locked-period entry first.".into();
                    return;
                }
                let unlock = self.unlock;
                self.commit(|d| {
                    if unlock { d.log("Locked-period funds application confirmed"); }
                    if supplier { d.apply_vendor_credit(source.0.1, document.0, n, &date) }
                    else { d.apply_customer_funds(source.0.0, source.0.1, document.0, n, &date) }
                });
                if self.error.is_empty() {
                    self.notice = format!("Applied {} to {}.", money(n), document.1);
                    if form.back == "detail" {
                        self.payment = decimal(document.4 - n);
                    }
                    self.finish_funds_application();
                }
            }
            if ui.button("Cancel").clicked() { self.finish_funds_application(); }
        });
    }

    pub(super) fn finish_funds_application(&mut self) -> bool {
        let Some(form) = self.work.allocation.take() else { return false; };
        self.dialog = form.back;
        self.unlock = false;
        self.error.clear();
        true
    }
    pub(super) fn operations(&mut self, ui: &mut Ui) {
        if !self.d.settings.lock_date.is_empty() {
            ui.checkbox(
                &mut self.unlock,
                "Confirm the next entry into a closed period (logged)",
            );
        }
        self.header(
            ui,
            "Daily operations",
            "Complete the paperwork. Keep the books connected.",
            "",
        );
        ui.horizontal_wrapped(|ui| {
            for (k, n) in [
                "Customer funds",
                "Fixed assets",
                "Interest",
                "Imports & recovery",
                "Companies",
            ]
            .iter()
            .enumerate()
            {
                ui.selectable_value(&mut self.work.tab, k, *n);
            }
        });
        ui.add_space(16.);
        match self.work.tab {
            0 => self.customer_funds(ui),
            1 => self.assets_panel(ui),
            2 => self.interest_panel(ui),
            3 => self.import_recovery(ui),
            _ => self.company_controls(ui),
        }
    }
    pub(super) fn open_money(&mut self, action: &str, target: u64, party: u64, amount: i64) {
        self.work.allocation = None;
        self.work.action = action.into();
        self.work.target = target;
        self.work.party = party;
        self.work.amount = format!("{:.2}", amount as f64 / 100.);
        self.work.net = "0.00".into();
        self.work.tax = "0.00".into();
        self.work.date = today();
        self.work.memo.clear();
        self.work.account = self.d.ops.bank.clone();
        self.unlock = false;
        self.dialog = "money".into();
        self.error.clear()
    }
    fn customer_funds(&mut self, ui: &mut Ui) {
        ui.horizontal(|ui| {
            if primary(ui, "+ Receive customer deposit").clicked() {
                self.open_money(
                    "Customer deposit",
                    0,
                    0,
                    0,
                )
            }
            if ui.button("Receive taxable prepayment").clicked() {
                self.open_money(
                    "Taxable prepayment",
                    0,
                    0,
                    0,
                );
            }
            if ui.button("Customer statement / reminder").clicked() {
                self.work.party = 0;
                self.work.statement_vehicle = None;
                self.dialog = "statement".into()
            }
        });
        ui.add_space(12.);
        ui.label("Customer balances");
        table_export(ui, "customer-funds", || {
            let mut rows = export_header(&["Customer", "Owes", "Credit", "Deposits"]);
            for c in &self.d.customers {
                rows.push(vec![c.name.clone(), decimal(self.d.customer_due(c.id)),
                    decimal(self.d.customer_credit(c.id)), decimal(self.d.customer_deposit(c.id))]);
            }
            rows
        });
        ui.label("Available deposits and credit notes");
        table_export(ui, "customer-deposits-and-credits", || {
            let mut rows = export_header(&["Customer", "Reference", "Date", "Available"]);
            for c in &self.d.customers {
                for d in self.d.ops.deposits.iter().filter(|d| d.customer == c.id) {
                    let available = self.d.deposit_available(d.id);
                    if available > 0 {
                        rows.push(vec![c.name.clone(), format!("DEP-{}", d.id), d.date.clone(), decimal(available)]);
                    }
                }
                for cr in self.d.ops.credits.iter().filter(|cr| cr.customer == c.id) {
                    rows.push(vec![c.name.clone(), format!("CR-{}", cr.id), cr.date.clone(), decimal(self.d.credit_available(cr.id))]);
                }
            }
            rows
        });
        for c in self.d.customers.clone() {
            let debt = self.d.customer_due(c.id);
            let credit = self.d.customer_credit(c.id);
            let deposit = self.d.customer_deposit(c.id);
            card().show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label(RichText::new(&c.name).strong().size(17.));
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.label(format!(
                            "Owes {}  ·  credit {}  ·  deposits {}",
                            money(debt),
                            money(credit),
                            money(deposit)
                        ));
                    });
                });
                for d in self
                    .d
                    .ops
                    .deposits
                    .clone()
                    .into_iter()
                    .filter(|x| x.customer == c.id && self.d.deposit_available(x.id) > 0)
                    .collect::<Vec<_>>()
                {
                    ui.horizontal(|ui| {
                        ui.label(format!(
                            "Deposit DEP-{} · {} · available {}",
                            d.id,
                            d.date,
                            money(self.d.deposit_available(d.id))
                        ));
                        if ui.button("Refund deposit").clicked() {
                            self.open_money(
                                "Refund deposit",
                                d.id,
                                c.id,
                                self.d.deposit_available(d.id),
                            )
                        }
                    });
                }
                for cr in self
                    .d
                    .ops
                    .credits
                    .clone()
                    .into_iter()
                    .filter(|x| x.customer == c.id)
                    .collect::<Vec<_>>()
                {
                    ui.horizontal(|ui| {
                        ui.label(format!(
                            "CR-{} · {} · available {}",
                            cr.id,
                            cr.date,
                            money(self.d.credit_available(cr.id))
                        ));
                        if ui.button("Credit note PDF / print").clicked() {
                            let lines = vec![
                                self.d.settings.shop.clone(),
                                format!("CREDIT NOTE CR-{}", cr.id),
                                format!("Customer: {}", c.name),
                                format!("Original invoice ID: {}", cr.invoice),
                                format!("Date: {}", cr.date),
                                format!("Net credit: {}", money(cr.net)),
                                format!("HST credit: {}", money(cr.hst)),
                                format!("Total: {}", money(cr.net + cr.hst)),
                                cr.reason.clone(),
                            ];
                            self.prepare_text_document(
                                &format!("Credit-{}", cr.id),
                                lines,
                                &c.email,
                            );
                        }
                        if self.d.credit_available(cr.id) > 0
                            && ui.button("Refund credit").clicked()
                        {
                            self.open_money(
                                "Refund credit",
                                cr.id,
                                c.id,
                                self.d.credit_available(cr.id),
                            )
                        }
                    });
                }
                if ui.small_button("Statement").clicked() {
                    self.work.party = c.id;
                    self.work.statement_vehicle = None;
                    self.dialog = "statement".into()
                }
            });
            ui.add_space(10.);
        }
    }
    pub(super) fn money_form(&mut self, ui: &mut Ui) {
        self.popup_width(ui, 630.);
        if let Some(form) = self.work.allocation.clone() {
            self.apply_funds_form(ui, form);
            return;
        }
        ui.label(RichText::new(&self.work.action).size(23.).strong());
        if self.work.action == "Customer deposit" || self.work.action == "Taxable prepayment" {
            customer_combo(ui, &self.d, &mut self.work.party, "deposit_customer");
            if self.work.party == 0 {
                muted(ui, "Choose the customer who made this payment before posting.");
            }
        }
        if self.work.action == "Credit invoice" || self.work.action == "Supplier return" {
            money_field(ui, "Credit / return before tax ($)", &mut self.work.net);
            money_field(ui, "HST being credited ($)", &mut self.work.tax);
        } else {
            money_field(ui, "Amount ($)", &mut self.work.amount);
        }
        if self.work.action == "Supplier return" {
            muted(ui,"Aggregate returns are prorated across the purchase's original expense accounts and ITC proportions. Use your accountant's adjustment journal for a different line-specific allocation.");
        }
        if self.work.action == "Taxable prepayment" {
            muted(ui,"Enter the pre-tax advance amount; HST is charged now and offset when applied to the final invoice.");
        } else if self.work.action == "Customer deposit" {
            muted(ui,"A deposit is held as a liability until applied. Use Taxable prepayment for an advance payment for an agreed taxable supply.");
        }
        date_field(ui, "Date (YYYY-MM-DD)", &mut self.work.date);
        if self.work.action != "Credit invoice" && self.work.action != "Supplier return" {
            account_combo(ui, &self.d, &mut self.work.account, "money_account", true);
            ComboBox::from_id_salt("money_method")
                .selected_text(&self.method)
                .show_ui(ui, |ui| {
                    for m in ["Cash", "Cheque", "Credit card", "Debit", "E-transfer"] {
                        ui.selectable_value(&mut self.method, m.into(), m);
                    }
                });
        }
        field(ui, "Reason / reference", &mut self.work.memo);
        if self.protect(&self.work.date) {
            ui.checkbox(
                &mut self.unlock,
                "Confirm entry into the locked period (logged)",
            );
        }
        if primary(ui, "Post transaction").clicked() {
            if self.work.party == 0
                && ["Customer deposit", "Taxable prepayment"]
                    .contains(&self.work.action.as_str())
            {
                self.error = "Choose a customer before posting this transaction".into();
                return;
            }
            if self.protect(&self.work.date) {
                self.error = "Confirm the locked-period entry first".into();
                return;
            }
            let action = self.work.action.clone();
            let target = self.work.target;
            let party = self.work.party;
            let date = self.work.date.clone();
            let account = self.work.account.clone();
            let reason = self.work.memo.clone();
            let method = self.method.clone();
            let n = cents(&self.work.amount);
            let net = cents(&self.work.net);
            let hst = cents(&self.work.tax);
            let unlock = self.unlock;
            self.commit(|d| {
                if unlock {
                    d.log("Locked-period operation confirmed")
                }
                match action.as_str() {
                    "Taxable prepayment" => {
                        d.take_prepayment(party, n?, &method, &account, &date, &reason)?;
                    }
                    "Customer deposit" => {
                        d.take_deposit(party, n?, &method, &account, &date, &reason)?;
                    }
                    "Refund deposit" => {
                        d.refund_customer("Deposit", target, n?, &account, &date, &reason)?
                    }
                    "Refund credit" => {
                        d.refund_customer("Credit", target, n?, &account, &date, &reason)?
                    }
                    "Credit invoice" => {
                        d.credit_invoice(target, net?, hst?, &date, &reason)?;
                    }
                    "Pay bill" => d.pay_bill(target, n?, &account, &date)?,
                    "Supplier return" => d.return_purchase(target, net?, hst?, &date, &reason)?,
                    "Supplier refund" => d.vendor_refund(target, n?, &account, &date)?,
                    "Pay interest" => d.pay_interest(target, n?, &account, &date)?,
                    "HST remittance" => d.tax_remit(n?, &account, &date, false, &reason)?,
                    "HST refund" => d.tax_remit(n?, &account, &date, true, &reason)?,
                    _ => return Err("Choose a transaction type".into()),
                }
                Ok(())
            });
            if self.error.is_empty() {
                self.dialog.clear()
            }
        }
    }
    fn prepare_text_document(&mut self, name: &str, lines: Vec<String>, email: &str) {
        let p = self.output().join(format!("{}.pdf", safe_filename(name)));
        match pdf::write_pages(&p, &lines) {
            Ok(()) => self.prepare_print_dialog(p, name, lines, email),
            Err(e) => self.error = e,
        }
    }
    fn prepare_print_dialog(&mut self, path: PathBuf, name: &str, lines: Vec<String>, email: &str) {
        self.work.document = Some(path);
        self.work.document_text = lines;
        self.work.document_title = name.into();
        self.work.email_subject = format!("{} · {name}", self.d.settings.shop);
        self.work.email_to = email.into();
        self.work.printers = printers();
        self.work.printer = self.work.printers.default.clone();
        self.dialog = "print".into();
    }
    pub(super) fn print_form(&mut self, ui: &mut Ui) {
        self.popup_width(ui, 780.);
        ui.label(RichText::new(&self.work.document_title).size(22.).strong());
        ui.horizontal_wrapped(|ui| {
            if ui.button("Open PDF preview").clicked() {
                if let Some(p) = &self.work.document {
                    if let Err(e) = open_document(p) {
                        self.error = e
                    }
                }
            }
            if ui.button("Save a copy…").clicked() {
                match file_picker(true, "Save printable PDF") {
                    Ok(Some(dest)) => {
                        if let Some(p) = &self.work.document {
                            match std::fs::copy(p, &dest) {
                                Ok(_) => self.notice = format!("Saved {}", dest.display()),
                                Err(e) => self.error = e.to_string(),
                            }
                        }
                    }
                    Ok(None) => {}
                    Err(e) => self.error = e,
                }
            }
            if ui.button("Email this document").clicked() {
                self.dialog = "email".into()
            }
            if ui.button("Refresh printers").clicked() {
                self.work.printers = printers();
            }
        });
        ui.add_space(10.);
        ComboBox::from_id_salt("printer")
            .width(400.)
            .selected_text(if self.work.printer.is_empty() {
                "System default printer"
            } else {
                &self.work.printer
            })
            .show_ui(ui, |ui| {
                ui.selectable_value(
                    &mut self.work.printer,
                    String::new(),
                    "System default printer",
                );
                for p in &self.work.printers.names {
                    ui.selectable_value(&mut self.work.printer, p.clone(), p);
                }
            });
        ui.horizontal(|ui| {
            ui.label("Copies");
            ui.add(DragValue::new(&mut self.work.copies).range(1..=100));
            if primary(ui, "Print document").clicked() {
                if let Some(path) = self.work.document.clone() {
                    let printer = self.work.printer.clone();
                    let copies = self.work.copies;
                    self.run_job("Submitting print job", move || {
                        print_document(&path, &printer, copies)
                            .map(|s| JobDone::Message(format!("Print job accepted: {s}")))
                    });
                }
            }
        });
        if !self.work.printers.issue.is_empty() {
            ui.colored_label(orange_color(), &self.work.printers.issue);
        }
        ui.separator();
        muted(
            ui,
            "Document summary — use Open PDF preview for the exact printed pages.",
        );
        for s in &self.work.document_text {
            ui.label(s);
        }
        if let Some(p) = &self.work.document {
            muted(ui, &format!("PDF ready: {}", p.display()));
        }
    }
    pub(super) fn email_form(&mut self, ui: &mut Ui) {
        self.popup_width(ui, 680.);
        ui.label(
            RichText::new("Email document through Gmail")
                .size(22.)
                .strong(),
        );
        field(ui, "Gmail sender", &mut self.d.ops.smtp_email);
        field(ui, "To", &mut self.work.email_to);
        field(ui, "Subject", &mut self.work.email_subject);
        ui.add(
            TextEdit::multiline(&mut self.work.email_body)
                .desired_rows(4)
                .desired_width(f32::INFINITY),
        );
        ui.label("Google app password");
        ui.add(
            TextEdit::singleline(&mut self.work.smtp_password)
                .password(true)
                .desired_width(400.),
        );
        ui.horizontal(|ui| {
            if ui.button("Load from system keyring").clicked() {
                match keyring(&self.work.companies.active, "gmail", None) {
                    Ok(p) => self.work.smtp_password = p,
                    Err(e) => self.error = e,
                }
            }
            if ui.button("Save password in system keyring").clicked() {
                match keyring(
                    &self.work.companies.active,
                    "gmail",
                    Some(&self.work.smtp_password),
                ) {
                    Ok(_) => {
                        self.notice = "App password saved in the operating-system keyring".into()
                    }
                    Err(e) => self.error = e,
                }
            }
        });
        if let Some(path) = &self.work.document {
            ui.label(format!(
                "Attachment: {}",
                path.file_name().unwrap_or_default().to_string_lossy()
            ));
        }
        if primary(ui, "Send this email").clicked() {
            let from = self.d.ops.smtp_email.clone();
            let to = self.work.email_to.clone();
            let password = self.work.smtp_password.clone();
            let subject = self.work.email_subject.clone();
            let body = self.work.email_body.clone();
            if let Some(file) = self.work.document.clone() {
                let folder = self.output();
                match email_mime(&from, &to, &subject, &body, &file) {
                    Ok(mime) => {
                        self.commit(|d| {
                            d.ops.smtp_email = from.clone();
                            Ok(())
                        });
                        self.run_job("Sending email", move || {
                            send_gmail(&from, &to, &password, &mime, &folder)?;
                            Ok(JobDone::Message(format!(
                                "Email accepted by Gmail for {to}"
                            )))
                        });
                    }
                    Err(e) => self.error = e,
                }
            }
        }
        ui.hyperlink_to(
            "Google · Create an app password",
            "https://support.google.com/accounts/answer/185833",
        );
        muted(ui,"Passwords stay in memory unless you explicitly save them in the operating-system keyring. An app password requires Google 2-Step Verification.");
    }
    pub(super) fn statement_form(&mut self, ui: &mut Ui) {
        self.popup_width(ui, 860.);
        let previous_customer = self.work.party;
        customer_combo(ui, &self.d, &mut self.work.party, "statement_customer");
        if previous_customer != self.work.party {
            self.work.statement_vehicle = None;
        }
        if self.work.party == 0 {
            muted(ui, "Choose a customer to preview their balance and create a statement.");
            return;
        }
        ui.horizontal(|ui| {
            date_edit(ui, &mut self.from, 110.);
            ui.label("to");
            date_edit(ui, &mut self.to, 110.);
            ui.checkbox(&mut self.work.reminder, "Reminder letter");
        });
        let vehicles = self
            .d
            .customers
            .iter()
            .find(|c| c.id == self.work.party)
            .map(|c| c.vehicles.clone())
            .unwrap_or_default();
        ComboBox::from_id_salt("statement_vehicle")
            .selected_text(
                self.work
                    .statement_vehicle
                    .and_then(|n| vehicles.get(n))
                    .map(|v| v.name.clone())
                    .unwrap_or("All vehicles".into()),
            )
            .show_ui(ui, |ui| {
                ui.selectable_value(&mut self.work.statement_vehicle, None, "All vehicles");
                for (k, v) in vehicles.iter().enumerate() {
                    ui.selectable_value(&mut self.work.statement_vehicle, Some(k), &v.name);
                }
            });
        if !date_valid(&self.from) || !date_valid(&self.to) || self.from > self.to {
            ui.colored_label(orange_color(), "Choose valid report dates");
            return;
        }
        let statement = crate::statement::Statement::new(
            &self.d, self.work.party, self.work.statement_vehicle, &self.from, &self.to,
        );
        let customer = self.d.customer(statement.customer);
        table_export(ui, "customer-statement", || {
            let mut out = export_header(&["Customer", "Item reference", "Date", "Detail", "Charge", "Net applied", "Remaining due", "Application amount"]);
            out.push(vec![customer.clone(), String::new(), statement.from.clone(), "Opening balance".into(), String::new(), String::new(), decimal(statement.opening), String::new()]);
            for item in &statement.items {
                out.push(vec![customer.clone(), item.reference.clone(), item.date.clone(), item.kind.into(),
                    decimal(item.charge), decimal(item.applied()), decimal(item.remaining()), String::new()]);
                for a in &item.applications {
                    out.push(vec![customer.clone(), item.reference.clone(), a.date.clone(), a.description.clone(),
                        String::new(), String::new(), String::new(), decimal(a.amount)]);
                }
            }
            out.push(vec![customer.clone(), String::new(), statement.to.clone(), "Closing balance".into(), String::new(), String::new(), decimal(statement.closing), String::new()]);
            out
        });
        report_row(ui, "Opening balance", statement.opening, true);
        if statement.items.is_empty() {
            muted(ui, "No activity or outstanding items for this period.");
        } else {
            ScrollArea::horizontal().id_salt("statement_items").show(ui, |ui| {
                let widths = [104., 269., 131., 148., 129.];
                let amounts = [2, 3, 4];
                chart_table_header(ui, &widths, crate::statement::HEADERS, &amounts);
                let row = |ui: &mut Ui, cells: [String; 5], summary: bool| {
                    chart_table_row(ui, &widths, &amounts, summary.then(chart_section_fill), |col, ui| {
                        if cells[col].is_empty() {
                            return;
                        }
                        if !summary && col < 2 {
                            ui.add_space(8.);
                        }
                        let mut text = RichText::new(&cells[col]).size(13.);
                        if summary {
                            text = text.strong().color(ink());
                        }
                        ui.add(Label::new(text).truncate()).on_hover_text(&cells[col]);
                    });
                };
                for item in &statement.items {
                    row(ui, item.summary_cells(), true);
                    for activity in &item.applications {
                        row(ui, activity.cells(), false);
                    }
                }
            });
        }
        ui.separator();
        report_row(ui, "Closing balance", statement.closing, true);
        for note in crate::statement::ACTIVITY_NOTES {
            muted(ui, note);
        }
        if statement.vehicle.is_some() {
            muted(ui, "Matching invoices show their full balance, including work on other vehicles.");
        }
        let email = self
            .d
            .customers
            .iter()
            .find(|c| c.id == self.work.party)
            .map(|c| c.email.clone())
            .unwrap_or_default();
        if primary(ui, "Create PDF / print / email").clicked() {
            let title = format!(
                "{}-{}",
                if self.work.reminder {
                    "Reminder"
                } else {
                    "Statement"
                },
                self.work.party
            );
            let scope = statement.vehicle.map_or("all".into(), |v| format!("vehicle-{v}"));
            let path = self.output().join(format!("{title}-{}-{}-{scope}.pdf", statement.from, statement.to));
            match pdf::customer_statement(&self.d, &statement, self.work.reminder, &path) {
                Ok(()) => self.prepare_print_dialog(path, &title, vec![customer,
                    format!("Period: {} to {}", statement.from, statement.to),
                    format!("Closing balance: {}", money(statement.closing))], &email),
                Err(e) => self.error = e,
            }
        }
    }
    pub(super) fn purchase_toolbar(&mut self, ui: &mut Ui) {
        ui.horizontal_wrapped(|ui| {
            for (tab, label) in [(1, "Suppliers"), (0, "Bills"), (2, "Recurring bills")] {
                ui.selectable_value(&mut self.work.purchase_tab, tab, label);
            }
            if ui.button("Fixed assets").clicked() {
                self.page = 9;
                self.work.tab = 1;
            }
        });
        ui.add_space(12.);
    }
    pub(super) fn purchase_editor(&mut self, ui: &mut Ui) {
        self.popup_width(ui, 870.);
        field(ui, "Supplier / vendor", &mut self.expense.vendor);
        let selected_supplier = self.d.ops.vendors.iter()
            .find(|vendor| vendor.name.eq_ignore_ascii_case(&self.expense.vendor))
            .cloned();
        ComboBox::from_id_salt("saved_vendor")
            .selected_text(selected_supplier.as_ref().map(|vendor| vendor.name.as_str()).unwrap_or("Choose saved supplier"))
            .show_ui(ui, |ui| {
                for v in &self.d.ops.vendors {
                    let terms = self.d.payment_terms(v.payment_terms_id.or(self.d.ops.default_vendor_terms_id))
                        .map(|terms| terms.name.as_str())
                        .unwrap_or("No terms");
                    let owing = self.d.expenses.iter()
                        .filter(|expense| expense.vendor == v.name)
                        .map(|expense| self.d.bill_balance(expense))
                        .sum::<i64>();
                    if ui.selectable_label(false, format!("{} · {} · owing {}", v.name, terms, money(owing))).clicked() {
                        self.expense.vendor = v.name.clone();
                        self.expense.due = self.d.vendor_due_date(&v.name, &self.expense.date);
                        if let Some(l) = self.work.purchase_lines.first_mut() {
                            l.category = v.category.clone();
                        }
                    }
                }
            });
        if let Some(vendor) = selected_supplier {
            let terms = self.d.payment_terms(vendor.payment_terms_id.or(self.d.ops.default_vendor_terms_id))
                .map(|terms| terms.name.clone())
                .unwrap_or_else(|| "No payment terms".into());
            let owing = self.d.expenses.iter()
                .filter(|expense| expense.vendor == vendor.name)
                .map(|expense| self.d.bill_balance(expense))
                .sum::<i64>();
            let contact = [vendor.phone.as_str(), vendor.email.as_str()]
                .into_iter()
                .filter(|value| !value.is_empty())
                .collect::<Vec<_>>()
                .join(" · ");
            let detail = if contact.is_empty() {
                format!("{} · default account: {} · bills owing {}", terms, vendor.category, money(owing))
            } else {
                format!("{} · {} · default account: {} · bills owing {}", contact, terms, vendor.category, money(owing))
            };
            muted(ui, &detail);
        }
        ui.horizontal_wrapped(|ui| {
            ui.label("Date");
            let previous_date = self.expense.date.clone();
            let automatic_due = self.d.vendor_due_date(&self.expense.vendor, &previous_date);
            if date_edit(ui, &mut self.expense.date, 115.)
                && self.expense.due == automatic_due
            {
                self.expense.due = self
                    .d
                    .vendor_due_date(&self.expense.vendor, &self.expense.date);
            }
            ui.label("Due");
            date_edit(ui, &mut self.expense.due, 115.);
            ui.checkbox(&mut self.expense.paid, "Paid now");
        });
        if self.expense.paid {
            account_combo(ui, &self.d, &mut self.work.account, "purchase_bank", true);
        }
        expense_customer_vehicle_combos(
            ui,
            &self.d,
            &mut self.expense.customer,
            &mut self.expense.vehicle,
            "purchase_link",
        );
        expense_invoice_combo(ui, &self.d, &mut self.expense);
        ui.separator();
        let cogs_only = self.expense.invoice.is_some();
        let rate = date_valid(&self.expense.date).then(|| self.d.tax_rate(&self.expense.date));
        let mut remove = None;
        for (k, l) in self.work.purchase_lines.iter_mut().enumerate() {
            ui.push_id(k, |ui| {
                card().fill(bg_color()).show(ui, |ui| {
                    ui.add(
                        TextEdit::singleline(&mut l.description)
                            .hint_text("Purchase description / part")
                            .desired_width(f32::INFINITY),
                    );
                    ui.horizontal_wrapped(|ui| {
                        if cogs_only {
                            cogs_account_combo(ui, &self.d, &mut l.category, "purchase_cat");
                        } else {
                            expense_account_combo(ui, &self.d, &mut l.category, "purchase_cat");
                        }
                        ui.label("Net $");
                        money_edit(ui, &mut l.net, 90.);
                        l.refresh_hst(rate);
                        ui.label("HST $");
                        if money_edit(ui, &mut l.hst, 90.).changed() {
                            l.hst_manual = true;
                        }
                        if l.hst_manual && ui.small_button("Use auto HST").clicked() {
                            l.hst_manual = false;
                            l.refresh_hst(rate);
                        }
                        ui.label("ITC");
                        ui.add(DragValue::new(&mut l.claimable).range(0..=100).suffix("%"));
                        if ui.small_button("×").clicked() {
                            remove = Some(k)
                        }
                    });
                });
            });
        }
        if let Some(k) = remove {
            self.work.purchase_lines.remove(k);
        }
        if ui.button("+ Add purchase line").clicked() {
            self.work.purchase_lines.push(PurchaseEdit::default())
        }
        field(ui, "Memo", &mut self.expense.memo);
        if self.protect(&self.expense.date) {
            ui.checkbox(
                &mut self.unlock,
                "Confirm entry into locked period (logged)",
            );
        }
        let draft_total = self.work.purchase_lines.iter().try_fold(0_i64, |total, line| {
            let net = cents(&line.net).ok()?;
            let hst = cents(&line.hst).ok()?;
            total.checked_add(net)?.checked_add(hst)
        });
        let duplicate_bills = draft_total
            .map(|total| {
                self.d.expenses.iter()
                    .filter(|existing| !existing.voided)
                    .filter(|existing| existing.vendor.eq_ignore_ascii_case(&self.expense.vendor))
                    .filter(|existing| existing.net + existing.hst == total)
                    .filter(|existing| {
                        let existing_date = NaiveDate::parse_from_str(&existing.date, "%Y-%m-%d");
                        let draft_date = NaiveDate::parse_from_str(&self.expense.date, "%Y-%m-%d");
                        matches!((existing_date, draft_date), (Ok(a), Ok(b)) if (a - b).num_days().abs() <= 7)
                    })
                    .take(5)
                    .map(|existing| format!("EXP-{}", existing.id))
                    .collect::<Vec<_>>()
            })
            .unwrap_or_default();
        if !duplicate_bills.is_empty() {
            ui.colored_label(
                orange_color(),
                format!("Possible duplicate supplier bill: {}.", duplicate_bills.join(", ")),
            );
            ui.checkbox(&mut self.work.purchase_duplicate_confirmed, "Save this bill anyway");
        } else {
            self.work.purchase_duplicate_confirmed = false;
        }
        let duplicate_ready = duplicate_bills.is_empty() || self.work.purchase_duplicate_confirmed;
        let purchase_clicked = if duplicate_ready {
            primary(
                ui,
                if self.expense.paid {
                    "Save paid expense"
                } else {
                    "Save supplier bill"
                },
            )
            .clicked()
        } else {
            ui.add_enabled(
                false,
                Button::new(if self.expense.paid {
                    "Confirm duplicate to save"
                } else {
                    "Confirm duplicate to save"
                }),
            )
            .clicked()
        };
        if purchase_clicked {
            if self.protect(&self.expense.date) {
                self.error = "Confirm the locked-period entry first".into();
                return;
            }
            let lines = self
                .work
                .purchase_lines
                .iter()
                .map(|l| {
                    validate_expense_account(&self.d, &l.category)?;
                    Ok(PurchaseLine {
                        expense: 0,
                        description: l.description.clone(),
                        category: l.category.clone(),
                        net: cents(&l.net)?,
                        hst: cents(&l.hst)?,
                        claimable: l.claimable,
                    })
                })
                .collect::<Result<Vec<_>, String>>();
            match lines {
                Ok(lines) => {
                    let mut e = self.expense.clone();
                    e.category = lines
                        .first()
                        .map(|l| l.category.clone())
                        .unwrap_or_default();
                    let bank = self.work.account.clone();
                    self.commit(|d| {
                        d.book_purchase(e, lines, &bank)?;
                        Ok(())
                    });
                    if self.error.is_empty() {
                        self.dialog.clear();
                        self.page = 4
                    }
                }
                Err(e) => self.error = e,
            }
        }
    }
    pub(super) fn purchase_detail(&mut self, ui: &mut Ui) {
        self.popup_width(ui, 760.);
        let Some(e) = self
            .d
            .expenses
            .iter()
            .find(|e| e.id == self.work.target)
            .cloned()
        else {
            return;
        };
        ui.label(
            RichText::new(format!("EXP-{} · {}", e.id, e.vendor))
                .size(22.)
                .strong(),
        );
        ui.label(format!("{} · due {}", e.date, e.due));
        let linked_customer = self.d.linked_customer_name(e.customer);
        if !linked_customer.is_empty() {
            let linked_vehicle = self.d.linked_vehicle_name(e.customer, e.vehicle);
            if linked_vehicle.is_empty() {
                ui.label(format!("Customer: {linked_customer}"));
            } else {
                ui.label(format!("Customer: {linked_customer} · Vehicle: {linked_vehicle}"));
            }
        }
        let linked_invoice = self.d.linked_invoice_number(e.invoice);
        if !linked_invoice.is_empty() {
            if ui.link(format!("Invoice: {linked_invoice}")).clicked() {
                if let Some(invoice) = e.invoice {
                    self.open_record(crate::records::Target::Document(invoice), false);
                }
            }
        }
        report_row(ui, "Total", e.net + e.hst, true);
        report_row(ui, "Unpaid balance", self.d.bill_balance(&e), true);
        let credit = self.supplier_available_credit(&e.vendor);
        if self.d.bill_balance(&e) > 0 && credit > 0 && account_next_step(ui,
            &format!("{} in supplier credit is available to put toward this bill.", money(credit)),
            Some("Apply supplier credit"),
        ) {
            self.start_funds_application(FundsParty::Supplier(e.vendor.clone()), Some(e.id));
        }
        table_export(ui, "purchase-lines", || {
            let mut rows = export_header(&["Supplier", "Bill", "Customer", "Vehicle", "Description", "Account", "Net", "HST", "Claimable %"]);
            for l in self.d.ops.purchase_lines.iter().filter(|l| l.expense == e.id) {
                rows.push(vec![e.vendor.clone(), format!("EXP-{}", e.id),
                    self.d.linked_customer_name(e.customer), self.d.linked_vehicle_name(e.customer, e.vehicle),
                    l.description.clone(), l.category.clone(),
                    decimal(l.net), decimal(l.hst), l.claimable.to_string()]);
            }
            rows
        });
        for l in self
            .d
            .ops
            .purchase_lines
            .iter()
            .filter(|l| l.expense == e.id)
        {
            ui.label(format!(
                "{} · {} · net {} · HST {} · {}% claimable",
                l.description,
                l.category,
                money(l.net),
                money(l.hst),
                l.claimable
            ));
        }
        ui.horizontal_wrapped(|ui| {
            if self.d.bill_balance(&e) > 0 && primary(ui, "Record bill payment").clicked() {
                self.open_money("Pay bill", e.id, 0, self.d.bill_balance(&e));
            }
            if ui.button("Supplier return / credit").clicked() {
                self.open_money("Supplier return", e.id, 0, 0);
                self.work.net = format!(
                    "{:.2}",
                    (e.net
                        - self
                            .d
                            .ops
                            .vendor_credits
                            .iter()
                            .filter(|c| c.expense == e.id)
                            .map(|c| c.net)
                            .sum::<i64>()) as f64
                        / 100.
                );
                self.work.tax = format!(
                    "{:.2}",
                    (e.hst
                        - self
                            .d
                            .ops
                            .vendor_credits
                            .iter()
                            .filter(|c| c.expense == e.id)
                            .map(|c| c.hst)
                            .sum::<i64>()) as f64
                        / 100.
                );
            }
            if ui.button("Attach receipt photo…").clicked() {
                match file_picker(false, "Attach receipt image") {
                    Ok(Some(p)) => {
                        if let Some(s) = &self.store {
                            let folder = s.path.parent().unwrap().join("receipts");
                            match attach_image(&p, &folder, e.id) {
                                Ok(file) => {
                                    let label = p
                                        .file_name()
                                        .unwrap_or_default()
                                        .to_string_lossy()
                                        .to_string();
                                    self.commit(|d| {
                                        d.ops.attachments.push(Attachment {
                                            expense: e.id,
                                            file,
                                            label,
                                        });
                                        d.log(format!("Receipt attached to EXP-{}", e.id));
                                        Ok(())
                                    });
                                }
                                Err(e) => self.error = e,
                            }
                        }
                    }
                    Ok(None) => {}
                    Err(e) => self.error = e,
                }
            }
        });
        let mut payment_entry = None;
        for p in self
            .d
            .ops
            .bill_payments
            .iter()
            .filter(|p| p.expense == e.id)
        {
            ui.label(format!(
                "Payment {} · {} · {}",
                p.date,
                p.account,
                money(p.amount)
            ));
            if p.amount > 0 && ui.small_button("Open payment entry").clicked() {
                payment_entry = self.d.payment_journal(JournalPayment::Supplier(p.id));
                if payment_entry.is_none() { self.error = "No unique journal entry was found for this payment.".into(); }
            }
        }
        if let Some(index) = payment_entry { self.open_record(crate::records::Target::Journal(index), false); }
        for a in self
            .d
            .ops
            .attachments
            .clone()
            .into_iter()
            .filter(|a| a.expense == e.id)
        {
            if ui.link(format!("Receipt · {}", a.label)).clicked() {
                if let Some(s) = &self.store {
                    if let Err(e) =
                        open_document(&s.path.parent().unwrap().join("receipts").join(&a.file))
                    {
                        self.error = e
                    }
                }
            }
        }
        for c in self
            .d
            .ops
            .vendor_credits
            .clone()
            .into_iter()
            .filter(|c| c.expense == e.id)
        {
            ui.horizontal(|ui| {
                ui.label(format!(
                    "Supplier credit VCR-{} · total {} · remaining {}",
                    c.id,
                    money(c.net + c.hst),
                    money(self.d.vendor_credit_available(c.id))
                ));
                if self.d.vendor_credit_available(c.id) > 0
                    && ui.button("Record refund received").clicked()
                {
                    self.open_money(
                        "Supplier refund",
                        c.id,
                        0,
                        self.d.vendor_credit_available(c.id),
                    )
                }
            });
        }
    }
    fn supplier_available_credit(&self, name: &str) -> i64 {
        self.d.ops.vendor_credits.iter().filter(|c| c.vendor == name)
            .map(|c| self.d.vendor_credit_available(c.id)).sum()
    }

    fn start_supplier_bill(&mut self, vendor: &Vendor) {
        let category = if vendor.category.trim().is_empty() { "Parts".into() } else { vendor.category.clone() };
        self.new_expense();
        self.expense.vendor = vendor.name.clone();
        self.expense.due = self.d.vendor_due_date(&vendor.name, &self.expense.date);
        self.expense.paid = false;
        self.expense.category = category.clone();
        if let Some(line) = self.work.purchase_lines.first_mut() { line.category = category; }
    }

    pub(super) fn new_supplier(&mut self) {
        self.work.vendor = Vendor { category: "Parts".into(), ..Default::default() };
        self.workspace_tab = 0;
        self.dialog = "vendor".into();
    }

    pub(super) fn vendor_panel(&mut self, ui: &mut Ui) {
        let key = Id::new(("supplier_directory", self.active_tab_id(), &self.work.companies.active));
        let (mut filter, mut sort) = ui.data(|d| d.get_temp::<(usize, usize)>(key)).unwrap_or_default();
        ui.horizontal_wrapped(|ui| {
            ui.label("Show");
            for (index, label) in ["All suppliers", "Open balances", "With credits"].into_iter().enumerate() {
                ui.selectable_value(&mut filter, index, label);
            }
            ui.separator();
            ui.label("Sort");
            let options = ["Name A–Z", "Balance high", "Recent activity"];
            ComboBox::from_id_salt("supplier_sort").selected_text(options[sort]).show_ui(ui, |ui| {
                for (index, label) in options.into_iter().enumerate() {
                    ui.selectable_value(&mut sort, index, label);
                }
            });
        });
        ui.data_mut(|d| d.insert_temp(key, (filter, sort)));
        let mut vendors = self.d.ops.vendors.iter()
            .filter(|v| wild_match(&self.search, &format!("{} {} {} {} {}", v.name, v.phone, v.email, v.address, v.category)))
            .map(|v| {
                let (mut balance, mut recent) = (0_i64, "");
                for e in self.d.expenses.iter().filter(|e| e.vendor == v.name) {
                    balance += self.d.bill_balance(e);
                    recent = recent.max(&e.date);
                }
                (v.clone(), balance, self.supplier_available_credit(&v.name), recent.to_owned())
            })
            .filter(|(_, balance, credit, _)| (filter != 1 || *balance > 0) && (filter != 2 || *credit > 0))
            .collect::<Vec<_>>();
        vendors.sort_by(|a, b| match sort {
            1 => b.1.cmp(&a.1),
            2 => b.3.cmp(&a.3),
            _ => std::cmp::Ordering::Equal,
        }.then_with(|| a.0.name.to_lowercase().cmp(&b.0.name.to_lowercase())));
        table_export(ui, "vendors", || {
            let mut rows = export_header(&["Supplier", "Phone", "Email", "Address", "Payment terms", "Bills owing", "Credits available"]);
            for (v, balance, credit, _) in &vendors {
                let terms = self.d.payment_terms(v.payment_terms_id.or(self.d.ops.default_vendor_terms_id));
                rows.push(vec![v.name.clone(), v.phone.clone(), v.email.clone(), v.address.clone(),
                    terms.map(|t| t.name.clone()).unwrap_or_default(), decimal(*balance), decimal(*credit)]);
            }
            rows
        });
        directory_count(ui, vendors.len(), self.d.ops.vendors.len(), "suppliers");
        let columns = if ui.available_width() >= 700. { 2 } else { 1 };
        for chunk in vendors.chunks(columns) {
            ui.columns(columns, |cols| {
                for (ui, (v, balance, credit, _)) in cols.iter_mut().zip(chunk) {
                    let terms = self.d.payment_terms(v.payment_terms_id.or(self.d.ops.default_vendor_terms_id))
                        .map(|terms| terms.name.clone());
                    directory_card(ui, &v.name, &v.phone, &v.email, terms.as_deref(), |ui, open| {
                        if open {
                            self.work.vendor = v.clone();
                            self.workspace_tab = 0;
                            self.dialog = "vendor".into();
                        }
                        ui.horizontal_wrapped(|ui| {
                            directory_balance(ui, "You owe", *balance);
                            if *credit > 0 { muted(ui, &format!("{} credit available", money(*credit))); }
                        });
                        if ui.small_button("New bill").clicked() { self.start_supplier_bill(v); }
                    });
                }
            });
            ui.add_space(12.);
        }
    }
    pub(super) fn vendor_form(&mut self, ui: &mut Ui) {
        let existing = self.work.vendor.id != 0 || self.d.ops.vendors.iter()
            .any(|v| !v.name.is_empty() && v.name == self.work.vendor.name);
        if existing {
            let bills = self
                .d
                .expenses
                .iter()
                .filter(|expense| expense.vendor == self.work.vendor.name)
                .count();
            let balance = self
                .d
                .expenses
                .iter()
                .filter(|expense| expense.vendor == self.work.vendor.name)
                .map(|expense| self.d.bill_balance(expense))
                .sum::<i64>();
            let name = self.work.vendor.name.clone();
            let credit = self.supplier_available_credit(&name);
            let unpaid_filter = Id::new(("supplier_unpaid", self.active_tab_id(), &self.work.companies.active, &name));
            ui.label(RichText::new(&self.work.vendor.name).size(24.).strong());
            ui.horizontal_wrapped(|ui| {
                if overview_click(customer_metric(ui, "YOU OWE SUPPLIER", &money(balance)), "Show unpaid bills") {
                    ui.data_mut(|data| data.insert_temp(unpaid_filter, true));
                    self.workspace_tab = 1;
                }
                customer_metric(ui, "CREDITS AVAILABLE", &money(credit));
                customer_metric(ui, "BILLS", &bills.to_string());
                let terms = self
                    .d
                    .payment_terms(
                        self.work
                            .vendor
                            .payment_terms_id
                            .or(self.d.ops.default_vendor_terms_id),
                    )
                    .map(|terms| terms.name.clone())
                    .unwrap_or_else(|| "Company default".into());
                customer_metric(ui, "PAYMENT TERMS", &terms);
            });
            if credit > 0 && account_next_step(ui,
                if balance > 0 { "Use supplier credit to reduce an unpaid bill." }
                else { "Credit is available. It can be applied once there is an unpaid bill." },
                (balance > 0).then_some("Apply supplier credit"),
            ) {
                self.start_funds_application(FundsParty::Supplier(name.clone()), None);
            }
            ui.horizontal_wrapped(|ui| {
                if primary(ui, "+ New bill").clicked() {
                    let vendor = self.work.vendor.clone();
                    self.start_supplier_bill(&vendor);
                }
                if ui.button("New recurring expense").clicked() {
                    let vendor = self.work.vendor.clone();
                    self.start_recurring(Some(&vendor));
                }
            });
            ui.horizontal_wrapped(|ui| {
                for (index, label) in ["Overview", "Bills", "Activity"].iter().enumerate() {
                    if ui
                        .selectable_label(self.workspace_tab == index, *label)
                        .clicked()
                    {
                        self.workspace_tab = index;
                    }
                }
            });
            ui.separator();
            if self.workspace_tab == 1 {
                let unpaid = account_unpaid_filter(ui, unpaid_filter, "All bills");
                let mut expenses = self
                    .d
                    .expenses
                    .iter()
                    .filter(|expense| expense.vendor == self.work.vendor.name)
                    .filter(|expense| !unpaid || self.d.bill_balance(expense) > 0)
                    .cloned()
                    .collect::<Vec<_>>();
                let bill_rows = expenses
                    .iter()
                    .map(|expense| {
                        let balance = self.d.bill_balance(expense);
                        let settled = self
                            .d
                            .ops
                            .bill_payments
                            .iter()
                            .filter(|payment| payment.expense == expense.id)
                            .map(|payment| payment.amount)
                            .sum::<i64>()
                            + self
                                .d
                                .ops
                                .vendor_credits
                                .iter()
                                .filter(|credit| credit.expense == expense.id)
                                .map(|credit| credit.applied)
                                .sum::<i64>()
                                + self
                                    .d
                                    .ops
                                    .vendor_allocations
                                    .iter()
                                    .filter(|allocation| allocation.invoice == expense.id)
                                    .map(|allocation| allocation.amount)
                                    .sum::<i64>();
                        let credited = self
                            .d
                            .ops
                            .vendor_credits
                            .iter()
                            .filter(|credit| credit.expense == expense.id)
                            .map(|credit| credit.applied)
                            .sum::<i64>()
                            + self
                                .d
                                .ops
                                .vendor_allocations
                                .iter()
                                .filter(|allocation| allocation.invoice == expense.id)
                                .map(|allocation| allocation.amount)
                                .sum::<i64>();
                        let status = if expense.voided {
                            "Voided"
                        } else if expense.paid {
                            "Paid"
                        } else if balance <= 0 {
                            if credited > 0 {
                                "Credited"
                            } else {
                                "Paid"
                            }
                        } else if expense.due < today() {
                            "Overdue"
                        } else if settled > 0 {
                            "Partial"
                        } else {
                            "Open"
                        }
                        .to_string();
                        let lines = self
                            .d
                            .ops
                            .purchase_lines
                            .iter()
                            .filter(|line| line.expense == expense.id)
                            .map(|line| line.description.clone())
                            .collect::<Vec<_>>()
                            .join(", ");
                        let customer_name = self.d.linked_customer_name(expense.customer);
                        let vehicle_name =
                            self.d.linked_vehicle_name(expense.customer, expense.vehicle);
                        (
                            expense.clone(),
                            lines,
                            status,
                            balance,
                            customer_name,
                            vehicle_name,
                        )
                    })
                    .collect::<Vec<_>>();
                expenses.sort_by(|a, b| b.date.cmp(&a.date).then(b.id.cmp(&a.id)));
                if bill_rows.is_empty() {
                    muted(ui, if unpaid { "No unpaid bills." } else { "No supplier bills recorded yet." });
                    return;
                }
                table_export(ui, "vendor-bills", || {
                    let mut rows = export_header(&["Supplier", "Bill", "Date", "Due", "Memo", "Lines", "Customer", "Vehicle", "Net", "HST", "Total", "Owing", "Status"]);
                    for (expense, lines, status, balance, customer_name, vehicle_name) in
                         &bill_rows
                    {
                        rows.push(vec![expense.vendor.clone(), format!("EXP-{}", expense.id), expense.date.clone(), expense.due.clone(),
                            expense.memo.clone(), lines.clone(), customer_name.clone(), vehicle_name.clone(), decimal(expense.net), decimal(expense.hst), decimal(expense.net + expense.hst), decimal(*balance), status.clone()]);
                    }
                    rows
                });
                let mut open_bill = None;
                let mut pay_bill = None;
                let mut selected_record = None;
                ScrollArea::horizontal().id_salt("supplier_transactions").show(ui, |ui| {
                    ui.spacing_mut().item_spacing.y = 3.;
                    transaction_columns(ui, "Bill", true);
                    for (expense, lines, status, balance, customer_name, vehicle_name) in &bill_rows {
                    ui.push_id(expense.id, |ui| {
                        match transaction_row(ui, &expense.date, &format!("EXP-{}", expense.id), status,
                            expense.net + expense.hst, Some((!expense.voided).then_some(*balance))) {
                            Some(TransactionAction::Open) => open_bill = Some(expense.id),
                            Some(TransactionAction::Payment) => pay_bill = Some((expense.id, *balance)),
                            None => {}
                        }
                        let mut detail =
                            vec![format!("Due {}", expense.due)];
                        if !expense.memo.trim().is_empty() {
                            detail.push(expense.memo.clone());
                        }
                        if lines.trim().is_empty() {
                            if !expense.category.trim().is_empty() {
                                detail.push(expense.category.clone());
                            }
                        } else {
                            detail.push(lines.clone());
                        }
                        transaction_detail(ui, detail.join(" · "), true);
                        ui.horizontal_wrapped(|ui| {
                            if let Some(customer_id) = expense.customer {
                                if !customer_name.is_empty() {
                                    if customer_link(ui, customer_name, 13.).clicked() {
                                        selected_record = Some(
                                            crate::records::Target::Customer(customer_id),
                                        );
                                    }
                                    if !vehicle_name.is_empty() {
                                        if let Some(vehicle) = expense.vehicle {
                                            if ui
                                                .link(
                                                    RichText::new(vehicle_name.clone())
                                                        .color(muted_color())
                                                        .size(13.),
                                                )
                                                .clicked()
                                            {
                                                selected_record = Some(
                                                    crate::records::Target::Vehicle(
                                                        customer_id,
                                                        vehicle,
                                                    ),
                                                );
                                            }
                                        }
                                    }
                                }
                            }
                        });
                    });
                    }
                });
                if let Some(target) = selected_record {
                    self.open_record(target, false);
                } else if let Some(id) = open_bill {
                    self.open_supplier_bill(id);
                } else if let Some((id, balance)) = pay_bill {
                    self.open_supplier_bill(id);
                    self.open_money("Pay bill", id, 0, balance);
                }
                return;
            }
            if self.workspace_tab == 2 {
                let vendor_name = self.work.vendor.name.clone();
                let audit = self
                    .d
                    .audit
                    .iter()
                    .filter(|entry| entry.action.contains(&vendor_name))
                    .rev()
                    .collect::<Vec<_>>();
                let expenses = self
                    .d
                    .expenses
                    .iter()
                    .filter(|expense| expense.vendor == vendor_name)
                    .cloned()
                    .collect::<Vec<_>>();
                let mut activity =
                    Vec::<(String, String, String, Option<u64>, Option<i64>)>::new();
                for expense in &expenses {
                    let lines = self
                        .d
                        .ops
                        .purchase_lines
                        .iter()
                        .filter(|line| line.expense == expense.id)
                        .map(|line| line.description.clone())
                        .collect::<Vec<_>>()
                        .join(", ");
                    let mut detail = vec![format!("due {}", expense.due)];
                    if !expense.memo.trim().is_empty() {
                        detail.push(expense.memo.clone());
                    }
                    if !lines.trim().is_empty() {
                        detail.push(lines);
                    } else if !expense.category.trim().is_empty() {
                        detail.push(expense.category.clone());
                    }
                    let customer_name = self.d.linked_customer_name(expense.customer);
                    if !customer_name.is_empty() {
                        detail.push(customer_name);
                    }
                    let vehicle_name =
                        self.d.linked_vehicle_name(expense.customer, expense.vehicle);
                    if !vehicle_name.is_empty() {
                        detail.push(vehicle_name);
                    }
                    detail.push(format!("Balance {}", money(self.d.bill_balance(expense))));
                    activity.push((
                        expense.date.clone(),
                        format!("Bill · {}", money(expense.net + expense.hst)),
                        detail.join(" · "),
                        Some(expense.id),
                        Some(expense.net + expense.hst),
                    ));
                }
                for payment in &self.d.ops.bill_payments {
                    if expenses.iter().any(|expense| expense.id == payment.expense) {
                        activity.push((
                            payment.date.clone(),
                            format!("Bill payment · {}", money(payment.amount)),
                            payment.account.clone(),
                            Some(payment.expense),
                            Some(-payment.amount),
                        ));
                    }
                }
                for credit in &self.d.ops.vendor_credits {
                    if credit.vendor == vendor_name {
                        let available = money(self.d.vendor_credit_available(credit.id));
                        let detail = if credit.reason.trim().is_empty() {
                            format!("Available {available}")
                        } else {
                            format!("{} · available {}", credit.reason, available)
                        };
                        activity.push((
                            credit.date.clone(),
                            format!(
                                "Supplier credit VCR-{} · {}",
                                credit.id,
                                money(credit.net + credit.hst)
                            ),
                            detail,
                            (credit.expense != 0).then_some(credit.expense),
                            Some(-(credit.net + credit.hst)),
                        ));
                    }
                }
                for allocation in &self.d.ops.vendor_allocations {
                    if expenses
                        .iter()
                        .any(|expense| expense.id == allocation.invoice)
                    {
                        activity.push((
                            allocation.date.clone(),
                            format!(
                                "Supplier credit applied · {}",
                                money(allocation.amount)
                            ),
                            format!("VCR-{}", allocation.source),
                            Some(allocation.invoice),
                            Some(-allocation.amount),
                        ));
                    }
                }
                for entry in &self.d.audit {
                    if !entry.action.contains(&vendor_name) {
                        continue;
                    }
                    if entry.action.starts_with("Purchase EXP-")
                        || entry.action.starts_with("Bill EXP-")
                        || entry.action.starts_with("Supplier return VCR-")
                        || entry.action.contains(" applied to bill ")
                    {
                        continue;
                    }
                    activity.push((
                        entry.time.clone(),
                        entry.action.clone(),
                        String::new(),
                        None,
                        None,
                    ));
                }
                activity.sort_by(|left, right| right.0.cmp(&left.0));
                if activity.is_empty() {
                    muted(ui, "Supplier changes and transactions will appear here.");
                }
                table_export(ui, "vendor-activity", || {
                    let mut rows = export_header(&["Supplier", "Time", "Action"]);
                    for entry in &audit {
                        rows.push(vec![vendor_name.clone(), entry.time.clone(), entry.action.clone()]);
                    }
                    rows
                });
                table_export(ui, "vendor-transactions", || {
                    let mut rows = export_header(&["Supplier", "Date", "Activity", "Detail", "Document", "Amount"]);
                    for (date, title, detail, expense, amount) in &activity {
                        rows.push(vec![vendor_name.clone(), date.clone(), title.clone(), detail.clone(),
                            (*expense).map(|id| format!("EXP-{id}")).unwrap_or_default(),
                            (*amount).map(decimal).unwrap_or_default()]);
                    }
                    rows
                });
                let mut open_bill = None;
                for (date, title, detail, expense, _amount) in activity {
                    ui.horizontal(|ui| {
                        muted(ui, &date);
                        ui.label(RichText::new(&title).strong());
                        if let Some(id) = expense {
                            if ui.link(format!("EXP-{id}")).clicked() {
                                open_bill = Some(id);
                            }
                        }
                    });
                    if !detail.trim().is_empty() {
                        muted(ui, &detail);
                    }
                    ui.separator();
                }
                if let Some(id) = open_bill {
                    self.open_supplier_bill(id);
                }
                return;
            }
            ui.label(RichText::new("Unpaid bills").size(17.).strong());
            let mut unpaid = self.d.expenses.iter().filter(|e| e.vendor == name && self.d.bill_balance(e) > 0)
                .map(|e| (e.id, e.due.clone(), self.d.bill_balance(e))).collect::<Vec<_>>();
            unpaid.sort_by(|a, b| a.1.cmp(&b.1));
            if unpaid.is_empty() { muted(ui, "No unpaid bills."); }
            for (id, due, balance) in unpaid.iter().take(5) {
                ui.horizontal_wrapped(|ui| {
                    if customer_link(ui, &format!("EXP-{id}"), 14.).clicked() {
                        self.open_supplier_bill(*id);
                    }
                    ui.label(format!("{} owing", money(*balance)));
                    muted(ui, &format!("{} {due}", if *due < today() { "Overdue since" } else { "Due" }));
                    if ui.button("Record payment").clicked() { self.open_money("Pay bill", *id, 0, *balance); }
                });
            }
            if unpaid.len() > 5 && ui.button("View all unpaid bills").clicked() {
                ui.data_mut(|data| data.insert_temp(unpaid_filter, true));
                self.workspace_tab = 1;
            }
            ui.separator();
        }
        ui.label(RichText::new("Contact and purchasing").size(17.).strong());
        field(ui, "Supplier name", &mut self.work.vendor.name);
        field(ui, "Email", &mut self.work.vendor.email);
        field(ui, "Phone", &mut self.work.vendor.phone);
        field(ui, "Address", &mut self.work.vendor.address);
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
                    .payment_terms(self.work.vendor.payment_terms_id)
                    .map(|terms| terms.name.clone())
                    .unwrap_or_else(|| "Use supplier default".into()),
            )
            .show_ui(ui, |ui| {
                ui.selectable_value(
                    &mut self.work.vendor.payment_terms_id,
                    None,
                    "Use supplier default",
                );
                for terms in &terms {
                    ui.selectable_value(
                        &mut self.work.vendor.payment_terms_id,
                        Some(terms.id),
                        format!("{} · {} days", terms.name, terms.net_days),
                    );
                }
            });
        expense_account_combo(ui, &self.d, &mut self.work.vendor.category, "vendor_category");
        if primary(ui, "Save supplier").clicked() {
            let mut v = self.work.vendor.clone();
            self.commit(|d| {
                if v.name.trim().is_empty() {
                    return Err("Enter the supplier name".into());
                }
                if v.id == 0 {
                    if let Some(old) = d.ops.vendors.iter().find(|x| x.name == v.name) {
                        v.id = old.id;
                    }
                    if v.id == 0 {
                        v.id = d.id();
                        d.ops.vendors.push(v.clone());
                    } else {
                        *d.ops.vendors.iter_mut().find(|x| x.id == v.id).unwrap() = v.clone();
                    }
                } else {
                    *d.ops
                        .vendors
                        .iter_mut()
                        .find(|x| x.id == v.id)
                        .ok_or("Supplier missing")? = v.clone();
                }
                d.log(format!("Supplier saved · {}", v.name));
                Ok(())
            });
            if self.error.is_empty() {
                self.dialog.clear()
            }
        }
    }
    fn start_recurring(&mut self, supplier: Option<&Vendor>) {
        self.work.recurring = Recurring {
                vendor: supplier.map_or_else(String::new, |v| v.name.clone()),
                category: supplier.map_or_else(|| "Parts".into(), |v| v.category.clone()),
                next_date: today(),
                months: 1,
                claimable: 100,
                alert_days: 30,
                enabled: true,
                ..Default::default()
            };
        self.work.recurring_hst_manual = false;
        self.error.clear();
        self.dialog = "recurring".into();
    }
    pub(super) fn open_supplier_bill(&mut self, id: u64) {
        self.sync_navigation();
        self.work.target = id;
        self.dialog = "purchase_detail".into();
    }
    pub(super) fn recurring_panel(&mut self, ui: &mut Ui) {
        if primary(ui, "+ Recurring expense").clicked() {
            self.start_recurring(None);
        }
        table_export(ui, "recurring-bills", || {
            let mut rows = export_header(&["Supplier", "Account", "Customer", "Vehicle", "Next bill", "Interval months", "Net", "HST", "Total", "Renewal", "Enabled", "Automatic"]);
            for r in &self.d.ops.recurring {
                rows.push(vec![r.vendor.clone(), r.category.clone(),
                    self.d.linked_customer_name(r.customer), self.d.linked_vehicle_name(r.customer, r.vehicle),
                    r.next_date.clone(), r.months.to_string(),
                    decimal(r.net), decimal(r.hst), decimal(r.net + r.hst), r.renewal.clone(), r.enabled.to_string(), r.automatic.to_string()]);
            }
            rows
        });
        for r in self.d.ops.recurring.clone() {
            card().show(ui, |ui| {
                ui.label(RichText::new(&r.vendor).size(18.).strong());
                ui.label(format!(
                    "Next bill {} · every {} month(s) · {}",
                    r.next_date,
                    r.months,
                    money(r.net + r.hst)
                ));
                let linked_customer = self.d.linked_customer_name(r.customer);
                if !linked_customer.is_empty() {
                    let linked_vehicle = self.d.linked_vehicle_name(r.customer, r.vehicle);
                    if linked_vehicle.is_empty() {
                        muted(ui, &format!("Customer: {linked_customer}"));
                    } else {
                        muted(ui, &format!("Customer: {linked_customer} · Vehicle: {linked_vehicle}"));
                    }
                }
                if !r.renewal.is_empty() {
                    let warn = NaiveDate::parse_from_str(&r.renewal, "%Y-%m-%d")
                        .map(|date| (date - Local::now().date_naive()).num_days() <= r.alert_days)
                        .unwrap_or(false);
                    if warn {
                        ui.colored_label(
                            orange_color(),
                            format!("Renewal {} — review the amount before renewing", r.renewal),
                        );
                    } else {
                        muted(ui, &format!("Renewal {}", r.renewal));
                    }
                }
                ui.horizontal(|ui| {
                    if r.enabled
                        && r.next_date <= today()
                        && primary(ui, "Create due bill").clicked()
                    {
                        self.commit(|d| d.generate_recurring(r.id, &today()));
                    }
                    if ui.button("Edit / renew amount").clicked() {
                        self.work.recurring_hst_manual = r.hst != tax(r.net, self.d.tax_rate(&r.next_date));
                        self.work.recurring = r.clone();
                        self.dialog = "recurring".into()
                    }
                });
            });
            ui.add_space(10.);
        }
    }
    pub(super) fn recurring_form(&mut self, ui: &mut Ui) {
        self.popup_width(ui, 620.);
        field(ui, "Vendor", &mut self.work.recurring.vendor);
        expense_account_combo(
            ui,
            &self.d,
            &mut self.work.recurring.category,
            "recurring_category",
        );
        expense_customer_vehicle_combos(
            ui,
            &self.d,
            &mut self.work.recurring.customer,
            &mut self.work.recurring.vehicle,
            "recurring_link",
        );
        date_field(ui, "Next bill date", &mut self.work.recurring.next_date);
        money_drag(ui, "Amount before HST", &mut self.work.recurring.net);
        let r = &mut self.work.recurring;
        let calculated = date_valid(&r.next_date).then(|| tax(r.net, self.d.tax_rate(&r.next_date)));
        if let Some(hst) = calculated.filter(|_| !self.work.recurring_hst_manual) {
            r.hst = hst;
        }
        if money_drag(ui, "HST", &mut r.hst).changed() {
            self.work.recurring_hst_manual = true;
        }
        if self.work.recurring_hst_manual && ui.small_button("Use auto HST").clicked() {
            self.work.recurring_hst_manual = false;
            if let Some(hst) = calculated { r.hst = hst; }
        }
        ui.add(
            DragValue::new(&mut self.work.recurring.claimable)
                .range(0..=100)
                .suffix("% claimable HST"),
        );
        ui.add(
            DragValue::new(&mut self.work.recurring.months)
                .range(1..=120)
                .suffix(" month interval"),
        );
        field(
            ui,
            "Renewal date (optional)",
            &mut self.work.recurring.renewal,
        );
        ui.add(
            DragValue::new(&mut self.work.recurring.alert_days)
                .range(0..=365)
                .suffix(" days advance renewal warning"),
        );
        ui.checkbox(&mut self.work.recurring.enabled, "Enabled");
        ui.checkbox(
            &mut self.work.recurring.automatic,
            "Create due bills automatically when this company opens",
        );
        if primary(ui, "Save recurring expense").clicked() {
            let mut r = self.work.recurring.clone();
            self.commit(|d| {
                validate_expense_account(d, &r.category)?;
                d.validate_optional_customer_vehicle(r.customer, r.vehicle)?;
                if r.vendor.trim().is_empty()
                    || r.net <= 0
                    || r.hst < 0
                    || !date_valid(&r.next_date)
                    || (!r.renewal.is_empty() && !date_valid(&r.renewal))
                {
                    return Err("Check vendor, amounts, and dates".into());
                }
                if r.id == 0 {
                    r.id = d.id();
                    d.ops.recurring.push(r.clone())
                } else {
                    *d.ops
                        .recurring
                        .iter_mut()
                        .find(|x| x.id == r.id)
                        .ok_or("Template missing")? = r.clone();
                }
                d.log(format!("Recurring expense updated · {}", r.vendor));
                Ok(())
            });
            if self.error.is_empty() {
                self.dialog.clear()
            }
        }
    }
    fn assets_panel(&mut self, ui: &mut Ui) {
        if primary(ui, "+ Acquire fixed asset").clicked() {
            self.work.asset = Asset {
                date: today(),
                months: 60,
                ..Default::default()
            };
            self.work.tax = "0.00".into();
            self.dialog = "asset".into();
        }
        muted(ui,"Book depreciation is straight-line. Your accountant should set useful lives and handle income-tax CCA separately.");
        table_export(ui, "fixed-assets", || {
            let mut rows = export_header(&["Asset", "Acquired", "Cost", "Residual", "Useful life months", "Periods posted"]);
            for a in &self.d.ops.assets {
                rows.push(vec![a.name.clone(), a.date.clone(), decimal(a.cost), decimal(a.residual),
                    a.months.to_string(), a.posted_months.len().to_string()]);
            }
            rows
        });
        for a in self.d.ops.assets.clone() {
            card().show(ui, |ui| {
                ui.label(RichText::new(&a.name).size(18.).strong());
                ui.label(format!(
                    "Acquired {} · cost {} · residual {} · {} months",
                    a.date,
                    money(a.cost),
                    money(a.residual),
                    a.months
                ));
                ui.label(format!(
                    "{} depreciation period(s) posted",
                    a.posted_months.len()
                ));
                if ui.button("Post depreciation through today").clicked() {
                    self.commit(|d| d.depreciate(a.id, &today()));
                }
            });
            ui.add_space(10.);
        }
    }
    pub(super) fn asset_form(&mut self, ui: &mut Ui) {
        self.popup_width(ui, 600.);
        field(ui, "Asset name", &mut self.work.asset.name);
        date_field(ui, "Acquisition date", &mut self.work.asset.date);
        money_drag(ui, "Cost before HST", &mut self.work.asset.cost);
        money_field(ui, "Eligible HST input tax credit ($)", &mut self.work.tax);
        money_drag(ui, "Residual value", &mut self.work.asset.residual);
        ui.add(
            DragValue::new(&mut self.work.asset.months)
                .range(1..=1200)
                .suffix(" months of useful life"),
        );
        account_combo(ui, &self.d, &mut self.work.account, "asset_bank", true);
        if self.protect(&self.work.asset.date) {
            ui.checkbox(&mut self.unlock, "Confirm acquisition in locked period");
        }
        if primary(ui, "Record asset acquisition").clicked() {
            if self.protect(&self.work.asset.date) {
                self.error = "Confirm the closed-period entry".into();
                return;
            }
            let a = self.work.asset.clone();
            let bank = self.work.account.clone();
            let tax = cents(&self.work.tax);
            self.commit(|d| d.acquire_asset(a, tax?, &bank));
            if self.error.is_empty() {
                self.dialog.clear()
            }
        }
    }
    pub(super) fn banking_full(&mut self, ui: &mut Ui) {
        self.header(
            ui,
            "Banking & reconciliation",
            "Match your statement to the books, one transaction at a time.",
            "",
        );
        let account_before = self.work.account.clone();
        ui.horizontal_wrapped(|ui| {
            account_combo(ui, &self.d, &mut self.work.account, "bank_view", true);
            if ui.button("Transfer money").clicked() {
                self.work.amount.clear();
                self.work.memo.clear();
                self.work.date = today();
                self.dialog = "transfer".into()
            }
            if ui.button("Import bank CSV").clicked() {
                self.sync_navigation();
                self.work.import_kind = "Bank transactions".into();
                self.work.preview = None;
                self.work.confirmed_import = false;
                self.page = 9;
                self.work.tab = 3;
            }
        });
        if self.work.account != account_before {
            self.work.bank_row = 0;
            self.work.reconciliation_entries.clear();
            self.work.reconciliation_opening.clear();
            self.work.reconciliation_closing.clear();
        }
        let waiting = self.d.ops.bank_rows.iter().filter(|r| r.account == self.work.account && r.matched.is_none()).count();
        ui.horizontal_wrapped(|ui| {
            customer_metric(ui, "BOOK BALANCE", &money(self.d.account(&self.work.account, "0000", &today())));
            customer_metric(ui, "TO REVIEW", &waiting.to_string());
            let last = self.d.ops.reconciliations.iter().filter(|r| r.account == self.work.account && !r.reversed)
                .map(|r| r.date.as_str()).max().unwrap_or("Not yet reconciled");
            customer_metric(ui, "LAST STATEMENT", last);
        });
        ui.horizontal_wrapped(|ui| {
            for (k, n) in [(1, "1. Match statement lines"), (2, "2. Reconcile statement"),
                (3, "3. Reconciliation history"), (0, "Bank ledger")] {
                if ui.selectable_value(&mut self.work.bank_tab, k, n).changed() {
                    self.work.bank_row = 0;
                }
            }
        });
        ui.add_space(12.);
        match self.work.bank_tab {
            0 => {
                card().show(ui, |ui| {
                    let entries = self
                        .d
                        .bank_entries(&self.work.account, &today())
                        .into_iter()
                        .rev()
                        .filter(|(_, date, memo, amount)| crate::records::matches(
                            &self.search, &format!("{date} {memo} {}", money(*amount)),
                        ))
                        .map(|(n, date, memo, amount)| {
                            let reconciled = self.d.ops.reconciliations.iter().any(|r| {
                                !r.reversed && r.account == self.work.account && r.entries.contains(&n)
                            });
                            (n, date, memo, amount, reconciled)
                        })
                        .collect::<Vec<_>>();
                    table_export(ui, "bank-ledger", || {
                        let mut rows = export_header(&["Account", "Date", "Memo", "Amount", "Reconciled"]);
                        for (_, date, memo, amount, reconciled) in &entries {
                            rows.push(vec![self.work.account.clone(), date.clone(), memo.clone(),
                                decimal(*amount), reconciled.to_string()]);
                        }
                        rows
                    });
                    for (n, date, memo, amount, reconciled) in entries {
                        ui.horizontal_wrapped(|ui| {
                            muted(ui, &date);
                            ui.label(RichText::new(money(amount)).strong());
                            if ui.link(memo).clicked() {
                                self.open_record(crate::records::Target::Journal(n), false);
                            }
                            if reconciled { badge(ui, "Reconciled"); }
                        });
                        ui.separator();
                    }
                });
            }
            1 => {
                muted(ui, "Match each imported line to an existing entry before recording anything new. You can also reconcile from a paper statement without importing a file.");
                if ui.button("Continue to reconciliation").clicked() {
                    self.work.bank_tab = 2;
                }
                ui.checkbox(&mut self.work.bank_unmatched_only, "Needs review only");
                let statement = self
                    .d
                    .ops
                    .bank_rows
                    .iter()
                    .filter(|r| {
                        r.account == self.work.account
                            && (!self.work.bank_unmatched_only || r.matched.is_none())
                            && crate::records::matches(
                                &self.search,
                                &format!("{} {} {}", r.date, r.description, money(r.amount)),
                            )
                    })
                    .cloned()
                    .collect::<Vec<_>>();
                table_export(ui, "bank-statement", || {
                    let mut rows = export_header(&["Account", "Date", "Description", "Amount", "Matched"]);
                    for r in &statement {
                        rows.push(vec![r.account.clone(), r.date.clone(), r.description.clone(),
                            decimal(r.amount), r.matched.is_some().to_string()]);
                    }
                    rows
                });
                let mut duplicate_lines = BTreeMap::<(String, i64), usize>::new();
                for row in &statement {
                    *duplicate_lines.entry((row.date.clone(), row.amount)).or_default() += 1;
                }
                let duplicate_count = duplicate_lines.values().filter(|count| **count > 1).count();
                if duplicate_count > 0 {
                    ui.colored_label(
                        orange_color(),
                        format!("{duplicate_count} possible duplicate statement date/amount combination(s). Review each line before matching."),
                    );
                }
                if statement.is_empty() {
                    muted(ui, if waiting == 0 { "No statement lines need review for this account." } else { "No statement lines match this search." });
                }
                for r in statement {
                    card().show(ui, |ui| {
                        ui.horizontal_wrapped(|ui| {
                            ui.label(&r.date);
                            ui.label(&r.description);
                            ui.label(RichText::new(money(r.amount)).strong());
                            if let Some(entry) = r.matched {
                                badge(ui, "Matched");
                                if ui.link("Open ledger entry").clicked() {
                                    self.open_record(crate::records::Target::Journal(entry), false);
                                }
                                let reconciled = self.d.ops.reconciliations.iter().any(|reconciliation| {
                                    !reconciliation.reversed
                                        && reconciliation.account == r.account
                                        && reconciliation.entries.contains(&entry)
                                });
                                if reconciled {
                                    muted(ui, "Undo the active reconciliation before removing this match.");
                                } else {
                                    ui.add(
                                        TextEdit::singleline(&mut self.work.memo)
                                            .hint_text("Reason to unmatch")
                                            .desired_width(150.),
                                    );
                                    if ui.button("Unmatch").clicked() {
                                        let row = r.id;
                                        let reason = self.work.memo.clone();
                                        self.commit(|d| d.unmatch_bank(row, &reason));
                                        if self.error.is_empty() {
                                            self.work.memo.clear();
                                        }
                                    }
                                }
                            } else if ui.selectable_label(self.work.bank_row == r.id, "Review / match").clicked() {
                                if self.work.bank_row == r.id {
                                    self.work.bank_row = 0;
                                    return;
                                }
                                self.work.bank_row = r.id;
                                let matched_entries = self
                                    .d
                                    .ops
                                    .bank_rows
                                    .iter()
                                     .filter(|row| row.account == r.account)
                                     .filter_map(|row| row.matched)
                                    .collect::<BTreeSet<_>>();
                                let reconciled_entries = self
                                    .d
                                    .ops
                                    .reconciliations
                                    .iter()
                                    .filter(|reconciliation| {
                                        !reconciliation.reversed
                                            && reconciliation.account == r.account
                                    })
                                    .flat_map(|reconciliation| reconciliation.entries.iter().copied())
                                    .collect::<BTreeSet<_>>();
                                let candidates = self
                                    .d
                                    .bank_entries(&r.account, "9999-12-31")
                                    .into_iter()
                                    .filter(|entry| {
                                        entry.3 == r.amount
                                            && !matched_entries.contains(&entry.0)
                                            && !reconciled_entries.contains(&entry.0)
                                    })
                                    .collect::<Vec<_>>();
                                self.work.ledger_entry = if candidates.len() == 1 {
                                    candidates[0].0
                                } else {
                                    usize::MAX
                                };
                                 self.work.category.clear();
                            }
                        });
                        if r.matched.is_none() && self.work.bank_row == r.id {
                            ui.separator();
                            self.bank_match_review(ui, &r);
                        }
                    });
                    ui.add_space(8.);
                }
            }
            2 => self.reconciliation_form(ui),
            _ => {
                let mut reconciliations = self
                    .d
                    .ops
                    .reconciliations
                    .iter()
                    .filter(|r| {
                        r.account == self.work.account
                            && crate::records::matches(
                                &self.search,
                                &format!("{} {} {}", r.date, money(r.opening), money(r.closing)),
                            )
                    })
                    .cloned()
                    .collect::<Vec<_>>();
                reconciliations.sort_by(|a, b| b.date.cmp(&a.date).then_with(|| b.id.cmp(&a.id)));
                if reconciliations.is_empty() { muted(ui, "No saved reconciliations match this account and search."); }
                table_export(ui, "bank-reconciliations", || {
                    let mut rows = export_header(&["Account", "Date", "Opening", "Closing", "Cleared entries",
                        "Reversed", "Reversal date", "Reason"]);
                    for r in &reconciliations {
                        rows.push(vec![r.account.clone(), r.date.clone(), decimal(r.opening), decimal(r.closing),
                            r.entries.len().to_string(), r.reversed.to_string(), r.reversal_date.clone(), r.reversal_reason.clone()]);
                    }
                    rows
                });
                for r in reconciliations {
                    card().show(ui, |ui| {
                        ui.label(format!(
                            "{} · opening {} · closing {} · {} cleared entries · difference $0.00",
                            r.date,
                            money(r.opening),
                            money(r.closing),
                            r.entries.len()
                        ));
                        CollapsingHeader::new("Cleared ledger entries").id_salt(("bank_history", r.id)).show(ui, |ui| {
                            for &id in &r.entries {
                                if let Some(entry) = self.d.journal.get(id) {
                                    let label = format!("{} · {}", entry.date, entry.reference);
                                    if ui.link(label).clicked() {
                                        self.open_record(crate::records::Target::Journal(id), false);
                                    }
                                }
                            }
                        });
                        if r.reversed {
                            badge(ui, "Reversed");
                            muted(
                                ui,
                                &format!(
                                    "Reversed {} · {}",
                                    r.reversal_date, r.reversal_reason
                                ),
                            );
                        } else {
                            let has_later = self.d.ops.reconciliations.iter().any(|later| {
                                !later.reversed
                                    && later.account == r.account
                                    && later.date > r.date
                            });
                            if has_later {
                                muted(ui, "Reverse later reconciliations for this account first.");
                            } else {
                                ui.add(
                                    TextEdit::singleline(&mut self.work.memo)
                                        .hint_text("Reason to reverse")
                                        .desired_width(220.),
                                );
                                if ui.button("Reverse reconciliation").clicked() {
                                    let id = r.id;
                                    let reason = self.work.memo.clone();
                                    self.commit(|d| d.reverse_reconciliation(id, &reason));
                                    if self.error.is_empty() {
                                        self.work.memo.clear();
                                    }
                                }
                            }
                        }
                    });
                }
            }
        }
    }
    pub(super) fn transfer_form(&mut self, ui: &mut Ui) {
        self.popup_width(ui, 590.);
        ui.label("From");
        account_combo(ui, &self.d, &mut self.work.account, "transfer_from", true);
        ui.label("To");
        account_combo(
            ui,
            &self.d,
            &mut self.work.other_account,
            "transfer_to",
            true,
        );
        money_field(ui, "Amount ($)", &mut self.work.amount);
        date_field(ui, "Date", &mut self.work.date);
        field(ui, "Memo", &mut self.work.memo);
        if self.protect(&self.work.date) {
            ui.checkbox(&mut self.unlock, "Confirm locked-period transfer");
        }
        if primary(ui, "Record transfer").clicked() {
            let from = self.work.account.clone();
            let to = self.work.other_account.clone();
            let date = self.work.date.clone();
            let memo = self.work.memo.clone();
            let n = cents(&self.work.amount);
            self.commit(|d| d.transfer(&from, &to, n?, &date, &memo));
            if self.error.is_empty() {
                self.dialog.clear()
            }
        }
    }
    pub(super) fn bank_match_form(&mut self, ui: &mut Ui) {
        self.popup_width(ui, 780.);
        let Some(r) = self
            .d
            .ops
            .bank_rows
            .iter()
            .find(|r| r.id == self.work.bank_row)
            .cloned()
        else {
            return;
        };
        self.bank_match_review(ui, &r);
    }

    fn bank_match_review(&mut self, ui: &mut Ui, r: &crate::ops::BankRow) {
        ui.label(format!(
            "{} · {} · {}",
            r.date,
            r.description,
            money(r.amount)
        ));
        ui.label(RichText::new("Match an existing ledger entry").strong());
        let entries = self
            .d
            .bank_entries(&r.account, "9999-12-31")
            .into_iter()
            .filter(|entry| {
                let matched = self
                    .d
                    .ops
                    .bank_rows
                    .iter()
                    .any(|row| row.id != r.id && row.account == r.account && row.matched == Some(entry.0));
                let reconciled = self.d.ops.reconciliations.iter().any(|reconciliation| {
                    !reconciliation.reversed
                        && reconciliation.account == r.account
                        && reconciliation.entries.contains(&entry.0)
                });
                entry.3 == r.amount && !matched && !reconciled
            })
            .collect::<Vec<_>>();
        let statement_date = NaiveDate::parse_from_str(&r.date, "%Y-%m-%d").ok();
        let mut entries = entries;
        entries.sort_by_key(|entry| {
            statement_date
                .and_then(|statement_date| {
                    NaiveDate::parse_from_str(&entry.1, "%Y-%m-%d")
                        .ok()
                        .map(|entry_date| (entry_date - statement_date).num_days().abs())
                })
                .unwrap_or(i64::MAX)
        });
        if entries.is_empty() {
            muted(ui, "No unmatched, unreconciled ledger entries with this amount. You can record a new non-tax transaction below.");
        }
        let selection_is_valid = entries
            .iter()
            .any(|entry| entry.0 == self.work.ledger_entry);
        table_export(ui, "bank-match-candidates", || {
            let mut rows = export_header(&["Account", "Statement date", "Date", "Memo", "Amount", "Selected"]);
            for (n, date, memo, amount) in &entries {
                rows.push(vec![r.account.clone(), r.date.clone(), date.clone(), memo.clone(),
                    decimal(*amount), (*n == self.work.ledger_entry).to_string()]);
            }
            rows
        });
        for (n, date, memo, _) in entries {
            let distance = statement_date
                .and_then(|statement_date| {
                    NaiveDate::parse_from_str(&date, "%Y-%m-%d")
                        .ok()
                        .map(|entry_date| (entry_date - statement_date).num_days().abs())
                })
                .map(|days| format!(" · {days} days apart"))
                .unwrap_or_default();
            ui.radio_value(
                &mut self.work.ledger_entry,
                n,
                format!("{date} · {memo}{distance}"),
            );
        }
        if ui
            .add_enabled(
                selection_is_valid,
                Button::new(RichText::new("Match selected entry").color(on_primary(accent_fill())).strong()).fill(accent_fill()),
            )
            .clicked()
        {
            let entry = self.work.ledger_entry;
            self.commit(|d| d.match_bank(r.id, entry));
            if self.error.is_empty() {
                self.work.bank_row = 0;
                self.dialog.clear();
                self.notice = "Statement line matched to the existing ledger entry.".into();
            }
        }
        ui.separator();
        CollapsingHeader::new("Record a missing non-tax transaction").id_salt(("bank_post", r.id)).show(ui, |ui| {
            muted(ui, "Use this only for an unrecorded transaction, such as a bank fee. Enter taxable purchases and customer payments in their own workflows first.");
            account_combo(ui, &self.d, &mut self.work.category, "bank_category", false);
            if self.protect(&r.date) {
                ui.checkbox(&mut self.unlock, "Confirm locked-period posting");
            }
            let ready = !self.work.category.is_empty() && !self.protect(&r.date);
            if ui.add_enabled(ready, Button::new("Post new transaction and match")).clicked() {
                let category = self.work.category.clone();
                self.commit(|d| d.categorize_bank(r.id, &category));
                if self.error.is_empty() {
                    self.work.bank_row = 0;
                    self.dialog.clear();
                    self.unlock = false;
                    self.notice = "New transaction posted and matched.".into();
                }
            }
        });
    }
    fn reconciliation_form(&mut self, ui: &mut Ui) {
        card().show(ui, |ui| {
            ui.heading("Statement details");
            let last = self
                .d
                .ops
                .reconciliations
                .iter()
                .filter(|r| r.account == self.work.account && !r.reversed)
                .max_by(|a, b| a.date.cmp(&b.date));
            if let Some(last) = last {
                muted(ui, &format!(
                    "Previous statement {} closed at {}",
                    last.date,
                    money(last.closing)
                ));
            }
            date_field(ui, "Statement ending date", &mut self.work.reconc_date);
            if let Some(last) = last {
                report_row(ui, "Statement opening balance", last.closing, false);
            } else {
                money_field(ui, "Statement opening balance ($)", &mut self.work.reconciliation_opening);
            }
            field(
                ui,
                "Statement closing balance ($)",
                &mut self.work.reconciliation_closing,
            );
            if !date_valid(&self.work.reconc_date) || last.is_some_and(|r| r.date >= self.work.reconc_date) {
                muted(ui, "Enter a valid statement date later than the last completed statement, if any.");
                return;
            }
            let opening = last.map(|r| r.closing).or_else(|| cents(&self.work.reconciliation_opening).ok());
            let closing = cents(&self.work.reconciliation_closing).ok();
            let mut matched = BTreeSet::new();
            let mut later = BTreeSet::new();
            let mut unmatched = 0;
            for row in self.d.ops.bank_rows.iter().filter(|r| r.account == self.work.account) {
                match (row.date <= self.work.reconc_date, row.matched) {
                    (true, Some(id)) => { matched.insert(id); }
                    (false, Some(id)) => { later.insert(id); }
                    (true, None) if last.is_none_or(|r| row.date > r.date) => unmatched += 1,
                    _ => {}
                }
            }
            let entries = self
                .d
                .bank_entries(&self.work.account, &self.work.reconc_date)
                .into_iter()
                .filter(|e| {
                    !self
                        .d
                        .ops
                        .reconciliations
                        .iter()
                        .any(|r| {
                            !r.reversed && r.account == self.work.account
                                && r.entries.contains(&e.0)
                        })
                        && !later.contains(&e.0)
                })
                .collect::<Vec<_>>();
            let valid = entries.iter().map(|e| e.0).collect::<BTreeSet<_>>();
            self.work
                .reconciliation_entries
                .retain(|n| valid.contains(n));
            ui.separator();
            ui.heading("Clear entries shown on your statement");
            muted(ui, "Leave transactions that haven't appeared on the bank statement unchecked. They remain available next time.");
            ui.horizontal_wrapped(|ui| {
                if ui.add_enabled(valid.iter().any(|n| matched.contains(n)), Button::new("Select matched entries")).clicked() {
                    self.work.reconciliation_entries.extend(valid.intersection(&matched).copied());
                }
                if ui.button("Clear selection").clicked() { self.work.reconciliation_entries.clear(); }
                if unmatched > 0 && ui.link(format!("{unmatched} imported lines still need matching")).clicked() {
                    self.work.bank_unmatched_only = true;
                    self.work.bank_tab = 1;
                }
            });
            table_export(ui, "bank-reconciliation-entries", || {
                let mut rows = export_header(&["Account", "Statement end", "Date", "Memo", "Amount", "Cleared"]);
                for (n, date, memo, amount) in &entries {
                    rows.push(vec![self.work.account.clone(), self.work.reconc_date.clone(), date.clone(), memo.clone(),
                        decimal(*amount), self.work.reconciliation_entries.contains(n).to_string()]);
                }
                rows
            });
            let mut outstanding = 0;
            let mut cleared = 0_i128;
            for (n, date, memo, amount) in entries {
                let mut selected = self.work.reconciliation_entries.contains(&n);
                let status = if matched.contains(&n) { " · Matched" } else { "" };
                if !crate::records::matches(&self.search, &format!("{date} {memo} {}", money(amount))) {
                    if selected { cleared += i128::from(amount); } else { outstanding += 1; }
                    continue;
                }
                if ui
                    .checkbox(
                        &mut selected,
                        format!("{date} · {memo} · {}{status}", money(amount)),
                    )
                    .changed()
                {
                    if selected {
                        self.work.reconciliation_entries.insert(n);
                    } else {
                        self.work.reconciliation_entries.remove(&n);
                    }
                }
                if selected {
                    cleared += i128::from(amount);
                } else {
                    outstanding += 1;
                }
            }
            ui.separator();
            ui.heading("Review and finish");
            muted(ui, &format!("{} cleared · {outstanding} left outstanding", self.work.reconciliation_entries.len()));
            let matched_not_cleared = valid.intersection(&matched)
                .filter(|id| !self.work.reconciliation_entries.contains(id)).count();
            if matched_not_cleared > 0 {
                muted(ui, &format!("{matched_not_cleared} matched entries are not selected. Review them before finishing."));
            }
            let amounts = opening.zip(closing).and_then(|(opening, closing)| {
                let calculated = i128::from(opening) + cleared;
                Some((opening, closing, i64::try_from(cleared).ok()?, i64::try_from(calculated).ok()?, i64::try_from(i128::from(closing) - calculated).ok()?))
            });
            let Some((opening, closing, cleared, calculated, difference)) = amounts else {
                muted(ui, "Enter valid statement balances to compare against the cleared entries.");
                return;
            };
            report_row(ui, "Cleared activity", cleared, false);
            report_row(ui, "Calculated closing balance", calculated, false);
            report_row(ui, "Bank statement closing balance", closing, false);
            report_row(ui, "Difference to resolve", difference, true);
            if difference != 0 || unmatched > 0 || matched_not_cleared > 0 {
                muted(ui, "Resolve the difference and review the imported statement lines before finishing.");
            }
            if ui.add_enabled(difference == 0 && unmatched == 0 && matched_not_cleared == 0, Button::new("Finish reconciliation")).clicked() {
                let account = self.work.account.clone();
                let date = self.work.reconc_date.clone();
                let selected = self.work.reconciliation_entries.iter().copied().collect();
                self.commit(|d| d.reconcile(&account, &date, opening, closing, selected));
                if self.error.is_empty() {
                    self.work.reconciliation_entries.clear();
                    self.work.reconciliation_closing.clear();
                    self.work.bank_tab = 3;
                    self.notice = format!("Reconciliation saved for {account} through {date}.");
                }
            }
        });
    }
    fn interest_panel(&mut self, ui: &mut Ui) {
        if !self.work.policy_loaded {
            self.work.policy_enabled = self.d.ops.interest_enabled;
            self.work.policy_auto = self.d.ops.interest_auto_post;
            self.work.policy_approved = self.d.ops.interest_approved;
            self.work.policy_loaded = true;
        }
        card().show(ui,|ui|{ui.label(RichText::new("Monthly interest policy").size(20.).strong());ui.checkbox(&mut self.work.policy_enabled,"Enable interest proposals");ui.checkbox(&mut self.work.policy_auto,"Automatically post proposed charges");ui.checkbox(&mut self.work.policy_approved,"I have approved the interest policy and customer wording with my adviser");field(ui,"Annual rate (%)",&mut self.settings.annual_rate);ui.add(DragValue::new(&mut self.settings.grace).range(0..=3650).suffix(" default grace days"));date_field(ui,"Only invoices dated on/after",&mut self.settings.cutoff);muted(ui,"First monthly charge is one month after the due date plus grace period; later posted charges compound monthly. Imported history never accrues. Individual invoice overrides are on invoice details.");if primary(ui,"Save policy and propose due charges").clicked(){let settings=self.settings.clone();let enabled=self.work.policy_enabled;let auto=self.work.policy_auto;let approved=self.work.policy_approved;self.commit(|d|{if !date_valid(&settings.cutoff)||cents(&settings.annual_rate)?<0||cents(&settings.annual_rate)?>6000{return Err("Check the cutoff and annual rate".into())}if enabled&&!approved{return Err("Review and approve the policy before enabling interest".into())}d.settings=settings;d.ops.interest_enabled=enabled;d.ops.interest_auto_post=auto;d.ops.interest_approved=approved;d.log("Interest policy updated");d.propose_interest(&today())?;Ok(())});}});
        ui.add_space(12.);
        table_export(ui, "interest-charges", || {
            let mut rows = export_header(&["Reference", "Invoice ID", "Date", "Amount", "Paid", "Status"]);
            for x in self.d.ops.interest.iter().rev() {
                rows.push(vec![format!("INT-{}", x.id), x.invoice.to_string(), x.date.clone(),
                    decimal(x.amount), decimal(x.paid), x.status.clone()]);
            }
            rows
        });
        for x in self.d.ops.interest.clone().into_iter().rev() {
            card().show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label(format!(
                        "INT-{} · invoice {} · {} · {}",
                        x.id,
                        x.invoice,
                        x.date,
                        money(x.amount)
                    ));
                    badge(ui, &x.status);
                    if x.status == "Proposed" {
                        if ui.button("Post").clicked() {
                            self.commit(|d| d.post_interest(x.id))
                        }
                        if ui.button("Edit amount").clicked() {
                            self.work.target = x.id;
                            self.work.amount = format!("{:.2}", x.amount as f64 / 100.);
                            self.work.action = "Edit proposed interest".into();
                            self.work.memo.clear();
                            self.dialog = "interest_edit".into()
                        }
                    }
                    if ["Proposed", "Posted"].contains(&x.status.as_str())
                        && x.paid == 0
                        && ui.button("Cancel / waive").clicked()
                    {
                        self.work.target = x.id;
                        self.work.action = "Waive interest".into();
                        self.work.memo.clear();
                        self.dialog = "interest_edit".into()
                    }
                    if x.status == "Posted"
                        && x.paid < x.amount
                        && ui.button("Record payment").clicked()
                    {
                        self.open_money("Pay interest", x.id, 0, x.amount - x.paid)
                    }
                });
            });
            ui.add_space(8.);
        }
    }
    pub(super) fn interest_edit(&mut self, ui: &mut Ui) {
        self.popup_width(ui, 550.);
        if self.work.action == "Edit proposed interest" {
            money_field(ui, "Proposed charge ($)", &mut self.work.amount);
        }
        field(ui, "Reason (required)", &mut self.work.memo);
        if primary(ui, "Save logged change").clicked() {
            let id = self.work.target;
            let reason = self.work.memo.clone();
            let edit = self.work.action == "Edit proposed interest";
            let value = cents(&self.work.amount);
            self.commit(|d| {
                if edit {
                    let n = value?;
                    if n <= 0 || reason.trim().is_empty() {
                        return Err("Enter a positive amount and reason".into());
                    }
                    let x = d
                        .ops
                        .interest
                        .iter_mut()
                        .find(|x| x.id == id && x.status == "Proposed")
                        .ok_or("Only proposals can be edited")?;
                    x.amount = n;
                    x.reason = reason.clone();
                    d.log(format!("Interest INT-{id} proposal edited · {reason}"));
                    Ok(())
                } else {
                    d.waive_interest(id, &reason)
                }
            });
            if self.error.is_empty() {
                self.dialog.clear()
            }
        }
    }
    pub(super) fn journal_editor(&mut self, ui: &mut Ui) {
        self.popup_width(ui, 850.);
        muted(ui,"Balanced entries for your accountant. Customer/vendor subledgers must be adjusted through their own sales and purchasing workflows.");
        date_field(ui, "Journal date", &mut self.work.journal_date);
        field(ui, "Memo / reason", &mut self.jmemo);
        let accounts = self
            .d
            .ops
            .accounts
            .iter()
            .filter(|a| a.active)
            .map(|a| a.name.clone())
            .collect::<Vec<_>>();
        let mut remove = None;
        let mut debit = 0;
        let mut credit = 0;
        for (k, line) in self.work.journal_lines.iter_mut().enumerate() {
            ui.push_id(k, |ui| {
                ui.horizontal(|ui| {
                    ComboBox::from_id_salt("journal_account")
                        .width(270.)
                        .selected_text(&line.account)
                        .show_ui(ui, |ui| {
                            for a in &accounts {
                                ui.selectable_value(&mut line.account, a.clone(), a);
                            }
                        });
                    ui.label("Debit $");
                    ui.add(TextEdit::singleline(&mut line.debit).desired_width(110.));
                    ui.label("Credit $");
                    ui.add(TextEdit::singleline(&mut line.credit).desired_width(110.));
                    if ui.small_button("×").clicked() {
                        remove = Some(k)
                    }
                });
            });
            debit += cents(if line.debit.is_empty() {
                "0"
            } else {
                &line.debit
            })
            .unwrap_or(0);
            credit += cents(if line.credit.is_empty() {
                "0"
            } else {
                &line.credit
            })
            .unwrap_or(0);
        }
        if let Some(k) = remove {
            self.work.journal_lines.remove(k);
        }
        if ui.button("+ Split line").clicked() {
            self.work.journal_lines.push(JournalEdit::default())
        }
        ui.label(format!(
            "Debits {} · credits {} · difference {}",
            money(debit),
            money(credit),
            money(debit - credit)
        ));
        if self.protect(&self.work.journal_date) {
            ui.checkbox(
                &mut self.unlock,
                "Confirm journal in locked period (logged)",
            );
        }
        if primary(ui, "Post balanced journal").clicked() {
            let date = self.work.journal_date.clone();
            let memo = self.jmemo.clone();
            let splits=self.work.journal_lines.iter().map(|l|{let dr=cents(if l.debit.is_empty(){"0"}else{&l.debit})?;let cr=cents(if l.credit.is_empty(){"0"}else{&l.credit})?;if dr<0||cr<0||(dr>0&&cr>0){return Err("Each line must have one positive debit or credit".into())}if ["Accounts receivable","Accounts payable"].contains(&l.account.as_str()){return Err("Use customer/vendor opening balances or their transaction workflow for AR/AP".into())}Ok((l.account.clone(),dr-cr))}).collect::<Result<Vec<_>,String>>();
            self.commit(|d| {
                if memo.trim().is_empty() {
                    return Err("Enter a memo".into());
                }
                let s = splits?;
                if s.iter().all(|x| x.1 == 0) {
                    return Err("Enter nonzero debit and credit amounts".into());
                }
                d.source_post("General", &date, "MANUAL", &memo, s)?;
                d.log(format!("Manual journal · {memo}"));
                Ok(())
            });
            if self.error.is_empty() {
                self.dialog.clear()
            }
        }
    }
    pub(super) fn extra_reports(&mut self, ui: &mut Ui) -> bool {
        ui.horizontal_wrapped(|ui| {
            if ui.button("Print / save this report").clicked() {
                self.report_document()
            }
            field(ui, "Save view as", &mut self.work.report_name);
            if ui.button("Save view").clicked() {
                let name = self.work.report_name.clone();
                let report = self.work.extra_report;
                let f = self.from.clone();
                let t = self.to.clone();
                self.commit(|d| {
                    if name.trim().is_empty() {
                        return Err("Name the report view".into());
                    }
                    d.ops.saved_reports.retain(|r| r.name != name);
                    d.ops.saved_reports.push(SavedReport {
                        name,
                        report,
                        from: f,
                        to: t,
                        group: "Customer".into(),
                    });
                    d.log("Report view saved");
                    Ok(())
                });
            }
        });
        ui.add_space(12.);
        if !date_valid(&self.from) || !date_valid(&self.to) || self.from > self.to {
            ui.colored_label(orange_color(), "Choose valid report dates");
            return true;
        }
        match self.work.extra_report {
            0 => false,
            1 => {
                let mut opened = None;
                card().show(ui, |ui| {
                    ui.label(RichText::new("Trial balance").size(22.).strong());
                    let mut dr = 0;
                    let mut cr = 0;
                    let balances = self.d.trial_balance("0000", &self.to);
                    let visible = balances.iter().filter(|(_, _, n)| *n != 0);
                    table_export(ui, "trial-balance", || {
                        let mut rows = export_header(&["Account", "Type", "Debit", "Credit", "Through"]);
                        for (a, k, n) in visible.clone() {
                            rows.push(vec![a.clone(), k.clone(), decimal((*n).max(0)), decimal((-n).max(0)), self.to.clone()]);
                        }
                        rows
                    });
                    for (a, k, n) in visible {
                        let n = *n;
                        if report_amount_link(ui, &format!("{a} · {k}"), &format!("{} {}", if n >= 0 { "Dr" } else { "Cr" }, money(n.abs()))) {
                            opened = Some(a.clone());
                        }
                        dr += n.max(0);
                        cr += (-n).max(0);
                    }
                    ui.separator();
                    report_row(ui, "Total debits", dr, true);
                    report_row(ui, "Total credits", cr, true);
                    report_row(ui, "Difference", dr - cr, true);
                });
                self.report_account_entries(ui, "trial_balance", opened);
                true
            }
            2 => {
                let (op, invest, fin) = self.d.cash_flow(&self.from, &self.to);
                table_export(ui, "cash-flow", || {
                    let mut rows = export_header(&["Movement", "Amount", "From", "To"]);
                    for (label, amount) in [("Operating", op), ("Investing", invest), ("Financing", fin), ("Net movement", op + invest + fin)] {
                        rows.push(vec![label.into(), decimal(amount), self.from.clone(), self.to.clone()]);
                    }
                    rows
                });
                card().show(ui,|ui|{ui.label(RichText::new("Cash flow").size(22.).strong());report_row(ui,"Operating cash movement",op,false);report_row(ui,"Investing cash movement",invest,false);report_row(ui,"Financing cash movement",fin,false);ui.separator();report_row(ui,"Net movement in cash and bank accounts",op+invest+fin,true);muted(ui,"Transfers between cash accounts cancel out; acquiring assets is investing, and owner/loan movements are financing.");});
                true
            }
            3 => {
                self.export_balance_sheet(ui);
                self.balance_sheet(ui);
                true
            }
            4 => {
                self.sales_analysis(ui);
                true
            }
            5 => {
                card().show(ui, |ui| {
                    ui.label(RichText::new("Expenses by account").size(22.).strong());
                    let balances = self.d.trial_balance(&self.from, &self.to);
                    let expenses = balances.iter().filter(|(_, k, _)| k == "Expense");
                    table_export(ui, "expenses-by-account", || {
                        let mut rows = export_header(&["Account", "Amount", "From", "To"]);
                        for (a, _, n) in expenses.clone() {
                            rows.push(vec![a.clone(), decimal(*n), self.from.clone(), self.to.clone()]);
                        }
                        rows
                    });
                    for (a, _, n) in expenses {
                        report_row(ui, a, *n, false)
                    }
                    report_row(ui, "Total costs", self.d.costs(&self.from, &self.to), true);
                });
                true
            }
            6 => {
                card().show(ui, |ui| {
                    ui.label(RichText::new("Year-end accountant package").size(22.).strong());
                    ui.label("Creates detailed CSV records, a complete JSON export, trial balance, and a PDF summary of profit, HST, and cash movements for the selected period.");
                    ui.add_space(8.);
                    ui.label(RichText::new("Export one piece").strong());
                    ui.label(RichText::new("Trial balance").strong());
                    table_export(ui, "accountant-trial-balance", || {
                        let mut rows = vec![headers(["Account", "Type", "Debit", "Credit", "Through"])];
                        for (account, kind, balance) in self.d.trial_balance("0000", &self.to) {
                            rows.push(vec![account, kind, decimal(balance.max(0)), decimal((-balance).max(0)), self.to.clone()]);
                        }
                        rows
                    });
                    ui.label(RichText::new("Journal activity").strong());
                    table_export(ui, "accountant-journal", || {
                        let entries = self.d.journal.iter().enumerate().collect::<Vec<_>>();
                        journal_export_rows(&entries)
                    });
                    ui.label(RichText::new("Cash flow").strong());
                    table_export(ui, "accountant-cash-flow", || {
                        let (operating, investing, financing) = self.d.cash_flow(&self.from, &self.to);
                        vec![
                            headers(["Movement", "Amount", "From", "To"]),
                            vec![String::from("Operating"), decimal(operating), self.from.clone(), self.to.clone()],
                            vec![String::from("Investing"), decimal(investing), self.from.clone(), self.to.clone()],
                            vec![String::from("Financing"), decimal(financing), self.from.clone(), self.to.clone()],
                        ]
                    });
                    ui.label(RichText::new("Bank reconciliations").strong());
                    table_export(ui, "accountant-bank-reconciliations", || {
                        let mut rows = vec![headers(["Account", "Statement date", "Opening", "Closing", "Cleared entries", "Reversed", "Reason"])];
                        for reconciliation in &self.d.ops.reconciliations {
                            if reconciliation.date >= self.from && reconciliation.date <= self.to {
                                rows.push(vec![reconciliation.account.clone(), reconciliation.date.clone(),
                                    decimal(reconciliation.opening), decimal(reconciliation.closing),
                                    reconciliation.entries.len().to_string(), reconciliation.reversed.to_string(),
                                    reconciliation.reversal_reason.clone()]);
                            }
                        }
                        rows
                    });
                    ui.label(RichText::new("HST working paper").strong());
                    self.export_hst_report(ui);
                    ui.label(RichText::new("Balance sheet").strong());
                    self.export_balance_sheet(ui);
                    if primary(ui, "Create accountant package").clicked() {
                        self.save_accountant_package(true);
                    }
                });
                true
            }
            7 => {
                self.export_hst_report(ui);
                self.hst_report(ui);
                true
            }
            _ => {
                table_export(ui, "saved-reports", || {
                    let mut rows = export_header(&["Name", "From", "To"]);
                    for r in &self.d.ops.saved_reports {
                        rows.push(vec![r.name.clone(), r.from.clone(), r.to.clone()]);
                    }
                    rows
                });
                for r in self.d.ops.saved_reports.clone() {
                    ui.horizontal(|ui| {
                        ui.label(&r.name);
                        muted(ui, &format!("{} → {}", r.from, r.to));
                        if ui.button("Open saved view").clicked() {
                            self.from = r.from.clone();
                            self.to = r.to.clone();
                            self.work.extra_report = r.report.min(7);
                        }
                        if ui.button("Remove view").clicked() {
                            let name = r.name.clone();
                            self.commit(|d| {
                                d.ops.saved_reports.retain(|r| r.name != name);
                                d.log("Saved report removed");
                                Ok(())
                            });
                        }
                    });
                }
                true
            }
        }
    }
    pub(super) fn balance_sheet(&mut self, ui: &mut Ui) {
        let mut opened = None;
        card().show(ui, |ui| {
            ui.label(
                RichText::new(format!("Balance sheet · {}", self.to))
                    .size(22.)
                    .strong(),
            );
            let mut assets = 0;
            let mut liabilities = 0;
            let mut equity = 0;
            for group in ["Assets", "Liabilities", "Equity"] {
                ui.add_space(10.);
                ui.label(RichText::new(group).strong().size(17.));
                for (a, k, n) in self.d.trial_balance("0000", &self.to) {
                    let amount = match (group, k.as_str()) {
                        ("Assets", "Asset" | "Contra asset") => {
                            assets += n;
                            Some(n)
                        }
                        ("Liabilities", "Liability") => {
                            liabilities -= n;
                            Some(-n)
                        }
                        ("Equity", "Equity") => {
                            equity -= n;
                            Some(-n)
                        }
                        _ => None,
                    };
                    if let Some(n) = amount {
                        if report_amount_link(ui, &a, &money(n)) { opened = Some(a); }
                    }
                }
            }
            let profit = self.d.revenue("0000", &self.to) - self.d.costs("0000", &self.to);
            report_row(ui, "Accumulated profit / loss", profit, false);
            equity += profit;
            ui.separator();
            report_row(ui, "Total assets", assets, true);
            report_row(
                ui,
                "Total liabilities and equity",
                liabilities + equity,
                true,
            );
            report_row(
                ui,
                "Balance difference",
                assets - liabilities - equity,
                true,
            );
        });
        self.report_account_entries(ui, "balance_sheet", opened);
    }
    fn sales_analysis(&mut self, ui: &mut Ui) {
        ui.horizontal(|ui| {
            ui.label("Group by");
            ComboBox::from_id_salt("sales_group")
                .selected_text(&self.work.category)
                .show_ui(ui, |ui| {
                    for g in ["Customer", "Item", "Category", "Employee"] {
                        ui.selectable_value(&mut self.work.category, g.into(), g);
                    }
                });
        });
        let group = self.work.category.clone();
        let mut groups = std::collections::BTreeMap::<String, (i64, i64, i64)>::new();
        for i in self.d.invoices.iter().filter(|i| {
            i.status == "Posted"
                && i.date >= self.from
                && i.date <= self.to
                && !self.d.ops.imported_openings.contains(&i.id)
        }) {
            if group == "Customer" {
                let entry = groups.entry(self.d.customer(i.customer)).or_default();
                entry.0 += i.subtotal();
                entry.1 += i.hst();
                entry.2 += i.lines.iter().map(|l| l.hours * l.qty).sum::<i64>();
            } else {
                let gross = i.lines.iter().map(Line::net).sum::<i64>();
                for l in &i.lines {
                    let key = match group.as_str() {
                        "Item" => l.description.clone(),
                        "Employee" => {
                            if l.employee.is_empty() {
                                "Unassigned".into()
                            } else {
                                l.employee.clone()
                            }
                        }
                        _ => l.category.clone(),
                    };
                    let net = l.net()
                        - if gross > 0 {
                            i.discount * l.net() / gross
                        } else {
                            0
                        };
                    let e = groups.entry(key).or_default();
                    e.0 += net;
                    e.1 += if l.taxable { tax(net, i.rate) } else { 0 };
                    e.2 += l.hours * l.qty;
                }
            }
        }
        let credits = self.d.ops.credits.iter().filter(|c| c.date >= self.from && c.date <= self.to).map(|c| c.net).sum();
        table_export(ui, "sales-analysis", || {
            let label = match group.as_str() {
                "Customer" | "Item" | "Employee" => group.as_str(),
                _ => "Category",
            };
            let mut rows = export_header(&[label, "Net", "HST", "Billed hours", "Sales credits", "From", "To"]);
            for (key, (net, hst, hours)) in &groups {
                rows.push(vec![key.clone(), decimal(*net), decimal(*hst), format!("{:.2}", *hours as f64 / 100.),
                    String::new(), self.from.clone(), self.to.clone()]);
            }
            rows.push(vec!["Sales credits in period".into(), String::new(), String::new(), String::new(),
                decimal(credits), self.from.clone(), self.to.clone()]);
            rows
        });
        card().show(ui, |ui| {
            ui.heading("Sales and billed hours");
            muted(ui, "Line-group tax/discount allocations are analytical estimates; use the posted ledger and HST report for exact return totals. Credits are listed separately below.");
            ScrollArea::horizontal().id_salt("sales_analysis_amounts").show(ui, |ui| {
                let widths = [240., 120., 110., 100.];
                chart_table_row(ui, &widths, &[1, 2, 3], Some(pale_color()), |col, ui| {
                    ui.label(RichText::new([group.as_str(), "Net", "HST", "Billed hours"][col]).strong());
                });
                for (name, (net, hst, hours)) in groups {
                    chart_table_row(ui, &widths, &[1, 2, 3], None, |col, ui| {
                        let value = match col {
                            0 => name.clone(),
                            1 => money(net),
                            2 => money(hst),
                            _ => format!("{:.2} h", hours as f64 / 100.),
                        };
                        ui.add(Label::new(&value).truncate()).on_hover_text(value);
                    });
                }
            });
            report_row(ui, "Sales credits in period", credits, false);
        });
    }
    fn report_document(&mut self) {
        let mut lines = vec![
            self.d.settings.shop.clone(),
            format!("Financial reports · {} to {}", self.from, self.to),
            String::new(),
            format!("Revenue: {}", money(self.d.revenue(&self.from, &self.to))),
            format!("Costs: {}", money(self.d.costs(&self.from, &self.to))),
            format!(
                "Net profit: {}",
                money(self.d.revenue(&self.from, &self.to) - self.d.costs(&self.from, &self.to))
            ),
            String::new(),
            "TRIAL BALANCE AS OF PERIOD END".into(),
        ];
        for (a, k, n) in self.d.trial_balance("0000", &self.to) {
            if n != 0 {
                lines.push(format!("{:<35} {:<12} {}", a, k, money(n)))
            }
        }
        let r = self.d.tax_summary(&self.from, &self.to);
        lines.extend([
            String::new(),
            "HST WORKING PAPER".into(),
            format!("101 Sales: {}", money(r.revenue)),
            format!("103 HST: {}", money(r.hst)),
            format!("104 Adjustments added: {}", money(r.added)),
            format!("106 ITCs: {}", money(r.itc)),
            format!("107 Adjustments deducted: {}", money(r.deducted)),
            format!("109 Net before other credits: {}", money(r.net)),
        ]);
        self.prepare_text_document("Financial-reports", lines, "");
    }
    pub(super) fn hst_report(&mut self, ui: &mut Ui) {
        let r = self.d.tax_summary(&self.from, &self.to);
        let (_, _, unclassified) = self.d.hst_activity(&self.from, &self.to);
        card().show(ui, |ui| {
            ui.label(RichText::new("Ontario GST/HST working paper").size(22.).strong());
            muted(ui, "Regular method · sales tax when invoiced · eligible purchase ITCs · CAD");
            if unclassified > 0 {
                ui.colored_label(
                    orange_color(),
                    format!(
                        "{unclassified} manual HST posting(s) need classification; they are excluded from source-journal totals."
                    ),
                );
            }
            for (label, value) in [
                ("101 · Sales and other revenue", r.revenue),
                ("103 · GST/HST collected or collectible", r.hst),
                ("104 · Adjustments added", r.added),
                ("105 · Total HST and adjustments", r.hst + r.added),
                ("106 · Eligible input tax credits", r.itc),
                ("107 · Adjustments deducted", r.deducted),
                ("108 · ITCs and adjustments", r.itc + r.deducted),
                ("109 · Net tax before other credits", r.net),
            ] {
                report_row(ui, label, value, label.starts_with("109"));
            }
            field(
                ui,
                "110 · Instalments / annual filer payments ($)",
                &mut self.work.instalments,
            );
            money_field(ui, "111 · Other eligible rebates ($)", &mut self.work.rebates);
            let net = r.net
                - cents(&self.work.instalments).unwrap_or(0)
                - cents(&self.work.rebates).unwrap_or(0);
            report_row(
                ui,
                if net >= 0 {
                    "115 · Estimated payment due"
                } else {
                    "114 · Estimated refund"
                },
                net.abs(),
                true,
            );
            if let Some(original_id) = self.work.tax_amends {
                field(
                    ui,
                    "Reason for amendment (required)",
                    &mut self.work.tax_amendment_reason,
                );
                ui.label("Amendment values are recalculated from the current books for this period. Review the figures and supporting adjustments before saving.");
                if ui.button("Cancel amendment").clicked() {
                    self.work.tax_amends = None;
                    self.work.tax_amendment_reason.clear();
                }
                if ui.button("Save amended return snapshot").clicked() {
                    let mut amended = r.clone();
                    let inst = cents(&self.work.instalments);
                    let rebates = cents(&self.work.rebates);
                    let reason = self.work.tax_amendment_reason.clone();
                    self.commit(|data| {
                        amended.instalments = inst?;
                        amended.rebates = rebates?;
                        amended.amends = Some(original_id);
                        amended.amendment_reason = reason;
                        if amended.instalments < 0 || amended.rebates < 0 {
                            return Err("Credits cannot be negative".into());
                        }
                        data.save_tax_return(amended)
                    });
                    if self.error.is_empty() {
                        self.work.tax_amends = None;
                        self.work.tax_amendment_reason.clear();
                    }
                }
            } else {
                ui.horizontal_wrapped(|ui| {
                    if ui.button("Record tax adjustment").clicked() {
                        self.work.amount.clear();
                        self.work.memo.clear();
                        self.work.date = today();
                        self.dialog = "tax_adjust".into()
                    }
                    if ui.button("Record remittance").clicked() {
                        self.open_money("HST remittance", 0, 0, net.max(0));
                    }
                    if ui.button("Record refund received").clicked() {
                        self.open_money("HST refund", 0, 0, (-net).max(0));
                    }
                    if primary(ui, "Save reviewed return snapshot").clicked() {
                        let mut snapshot = r.clone();
                        let inst = cents(&self.work.instalments);
                        let rebates = cents(&self.work.rebates);
                        self.commit(|data| {
                            snapshot.instalments = inst?;
                            snapshot.rebates = rebates?;
                            if snapshot.instalments < 0 || snapshot.rebates < 0 {
                                return Err("Credits cannot be negative".into());
                            }
                            data.save_tax_return(snapshot)
                        });
                    }
                });
            }
            ui.label("Check adjustments, rebates, instalments and ITC support with your accountant. Saved snapshots are working papers, not filed returns; file through CRA.");
            ui.hyperlink_to(
                "CRA return instructions",
                "https://www.canada.ca/en/revenue-agency/services/tax/businesses/topics/gst-hst-businesses/calculate-prepare-report/instructions-preparing-return.html",
            );
        });
        ui.add_space(12.);
        CollapsingHeader::new("Supporting sales and purchase journal entries").show(ui, |ui| {
            for e in self
                .d
                .journal
                .clone()
                .into_iter()
                .filter(|e| {
                    e.date >= self.from
                        && e.date <= self.to
                        && ["Sales", "Purchases", "Tax adjustments"].contains(&e.journal.as_str())
                })
                .collect::<Vec<_>>()
            {
                ui.label(format!("{} · {} · {}", e.date, e.reference, e.memo));
                for (a, n) in e
                    .splits
                    .iter()
                    .filter(|s| ["HST payable", "HST recoverable"].contains(&s.0.as_str()))
                {
                    ui.label(format!("    {a} · {}", money(*n)));
                }
            }
        });
        for old in self.d.ops.tax_returns.clone() {
            let superseded = self
                .d
                .ops
                .tax_returns
                .iter()
                .any(|candidate| candidate.amends == Some(old.id));
            ui.horizontal(|ui| {
                ui.label(format!(
                    "Saved snapshot {} to {} · net {} · saved {} · {}",
                    old.from,
                    old.to,
                    money(old.net),
                    old.filed_date,
                    if superseded { "superseded" } else { "not filed" }
                ));
                if let Some(original_id) = old.amends {
                    ui.label(format!(
                        "Amends snapshot {original_id} · {}",
                        old.amendment_reason
                    ));
                } else if !superseded && ui.button("Amend").clicked() {
                    self.from = old.from.clone();
                    self.to = old.to.clone();
                    self.work.instalments =
                        format!("{:.2}", old.instalments as f64 / 100.);
                    self.work.rebates = format!("{:.2}", old.rebates as f64 / 100.);
                    self.work.tax_amends = Some(old.id);
                    self.work.tax_amendment_reason.clear();
                }
            });
        }
    }
    pub(super) fn tax_adjust_form(&mut self, ui: &mut Ui) {
        self.popup_width(ui, 600.);
        ComboBox::from_id_salt("taxline")
            .selected_text(&self.work.tax_line)
            .show_ui(ui, |ui| {
                ui.selectable_value(
                    &mut self.work.tax_line,
                    "104".into(),
                    "104 — Add to net tax",
                );
                ui.selectable_value(
                    &mut self.work.tax_line,
                    "107".into(),
                    "107 — Deduct from net tax",
                );
            });
        money_field(ui, "Amount ($)", &mut self.work.amount);
        date_field(ui, "Date", &mut self.work.date);
        field(ui, "Reason and supporting reference", &mut self.work.memo);
        if primary(ui, "Post HST adjustment").clicked() {
            let n = cents(&self.work.amount);
            let date = self.work.date.clone();
            let line = self.work.tax_line.clone();
            let reason = self.work.memo.clone();
            self.commit(|d| d.tax_adjust(&line, n?, &date, &reason));
            if self.error.is_empty() {
                self.dialog.clear()
            }
        }
    }
    fn import_recovery(&mut self, ui: &mut Ui) {
        card().show(ui, |ui| {
            ui.label(RichText::new("CSV imports & QuickBooks migration").size(21.).strong());
            ui.label("Preview every import before committing. Historical invoices remain read-only and never post into the new books; opening balances are imported separately at your cutoff.");
            ComboBox::from_id_salt("import_kind")
                .selected_text(&self.work.import_kind)
                .show_ui(ui, |ui| {
                    for kind in [
                        "Customers",
                        "Items",
                        "Accounts",
                        "Historical invoices",
                        "Opening receivables",
                        "Opening payables",
                        "Payments",
                        "Bank transactions",
                    ] {
                        if ui
                            .selectable_value(&mut self.work.import_kind, kind.into(), kind)
                            .changed()
                        {
                            self.work.preview = None;
                            self.work.confirmed_import = false;
                        }
                    }
                });
            ui.horizontal(|ui| {
                ui.add(
                    TextEdit::singleline(&mut self.work.import_path)
                        .hint_text("CSV file path")
                        .desired_width(450.),
                );
                if ui.button("Choose CSV…").clicked() {
                    match file_picker(false, "Choose QuickBooks or bank CSV") {
                        Ok(Some(path)) => self.work.import_path = path.to_string_lossy().into(),
                        Ok(None) => {}
                        Err(error) => self.error = error,
                    }
                }
                if ui.button("Load columns").clicked() {
                    match std::fs::read_to_string(&self.work.import_path)
                        .map_err(|error| error.to_string())
                        .and_then(|text| importer::parse_csv(&text))
                    {
                        Ok(table) => {
                            self.work.mapping = importer::suggested(&table);
                            self.work.table = Some(table);
                            self.work.preview = None;
                            self.work.confirmed_import = false;
                            self.error.clear();
                        }
                        Err(error) => self.error = error,
                    }
                }
            });
            date_field(
                ui,
                "New books start / cutoff date",
                &mut self.work.import_cutoff,
            );
            ComboBox::from_id_salt("date_format")
                .selected_text(&self.work.date_format)
                .show_ui(ui, |ui| {
                    for (format, label) in [
                        ("%Y-%m-%d", "YYYY-MM-DD"),
                        ("%m/%d/%Y", "MM/DD/YYYY"),
                        ("%d/%m/%Y", "DD/MM/YYYY"),
                    ] {
                        ui.selectable_value(&mut self.work.date_format, format.into(), label);
                    }
                });
            account_combo(ui, &self.d, &mut self.work.account, "import_bank", true);
            if let Some(table) = self.work.table.clone() {
                ui.label(format!(
                    "{} rows loaded. Map only columns whose meaning you have checked.",
                    table.rows.len()
                ));
                CollapsingHeader::new("Column mapping")
                    .default_open(true)
                    .show(ui, |ui| {
                        Grid::new("import_mapping")
                            .num_columns(2)
                            .spacing([20., 8.])
                            .show(ui, |ui| {
                                for key in [
                                    "name", "email", "phone", "address", "vehicle", "vin",
                                    "plate", "mileage", "number", "date", "due", "net", "tax",
                                    "total", "balance", "memo", "price", "cost", "category",
                                    "account", "method", "debit", "credit",
                                ] {
                                    ui.label(key_label(key));
                                    let mut selected = self
                                        .work
                                        .mapping
                                        .get(key)
                                        .copied()
                                        .unwrap_or(usize::MAX);
                                    ComboBox::from_id_salt(key)
                                        .width(290.)
                                        .selected_text(
                                            table
                                                .headers
                                                .get(selected)
                                                .map(|header| header.as_str())
                                                .unwrap_or("Not mapped"),
                                        )
                                        .show_ui(ui, |ui| {
                                            ui.selectable_value(
                                                &mut selected,
                                                usize::MAX,
                                                "Not mapped",
                                            );
                                            for (index, header) in table.headers.iter().enumerate()
                                            {
                                                ui.selectable_value(
                                                    &mut selected,
                                                    index,
                                                    header,
                                                );
                                            }
                                        });
                                    if selected == usize::MAX {
                                        self.work.mapping.remove(key);
                                    } else {
                                        self.work.mapping.insert(key.into(), selected);
                                    }
                                    ui.end_row();
                                }
                            });
                    });
                CollapsingHeader::new("First five rows").show(ui, |ui| {
                    for row in table.rows.iter().take(5) {
                        ui.label(row.join(" | "));
                    }
                });
                ui.label("Historical-invoice imports expect one summary row per invoice. Vehicle details are taken only from mapped columns; uncertain memos stay intact and are flagged for confirmation.");
                if ui.button("Preview import").clicked() {
                    match importer::preview_import_rows(
                        &self.d,
                        &table,
                        &self.work.mapping,
                        &self.work.import_kind,
                        &self.work.import_cutoff,
                        &self.work.date_format,
                        &self.work.account,
                    ) {
                        Ok(result) => {
                            self.work.preview = Some(result);
                            self.work.confirmed_import = false;
                            self.error.clear();
                        }
                        Err(error) => self.error = error,
                    }
                }
                if let Some(result) = self.work.preview.clone() {
                    ui.label(
                        RichText::new(format!(
                            "Preview: {} to add · {} duplicates skipped · {} rows with errors",
                            result.added,
                            result.skipped,
                            result.row_errors.len()
                        ))
                        .strong(),
                    );
                    for row_error in &result.row_errors {
                        ui.colored_label(orange_color(), row_error);
                    }
                    for warning in result.warnings.iter().take(20) {
                        ui.colored_label(orange_color(), warning);
                    }
                    ui.checkbox(
                        &mut self.work.confirmed_import,
                        "I checked the mapping, cutoff, amounts, and any flagged vehicle details",
                    );
                    if ui
                        .add_enabled(
                            self.work.confirmed_import && result.row_errors.is_empty(),
                            Button::new(RichText::new("Commit this import").color(on_primary(accent_fill())).strong()).fill(accent_fill()),
                        )
                        .clicked()
                    {
                        let table = table.clone();
                        let mapping = self.work.mapping.clone();
                        let kind = self.work.import_kind.clone();
                        let cutoff = self.work.import_cutoff.clone();
                        let format = self.work.date_format.clone();
                        let bank = self.work.account.clone();
                        self.commit(|data| {
                            importer::import_rows(
                                data, &table, &mapping, &kind, &cutoff, &format, &bank,
                            )?;
                            Ok(())
                        });
                        if self.error.is_empty() {
                            self.work.preview = None;
                            self.work.confirmed_import = false;
                            self.notice = "Import committed and logged".into();
                            if kind == "Bank transactions" {
                                self.page = 5;
                                self.work.bank_tab = 1;
                                self.work.bank_row = 0;
                                self.work.bank_unmatched_only = true;
                                self.search.clear();
                                self.notice = "Bank statement imported. Review the new lines in Banking.".into();
                            }
                        }
                    }
                }
            }
        });
        ui.add_space(16.);
        card().show(ui, |ui| {
            ui.heading("Backup & recovery");
            ui.horizontal_wrapped(|ui| {
                if ui.button("Create local backup with receipts").clicked() { self.save_local_backup(); }
                if ui.button("Export complete accountant package").clicked() { self.save_accountant_package(false); }
            });
            ui.label("Backup encryption password (not stored in the company database)");
            ui.add(TextEdit::singleline(&mut self.work.backup_password).password(true).desired_width(360.));
            ui.horizontal_wrapped(|ui| {
                if ui.button("Save backup password in keyring").clicked() {
                    match keyring(&self.work.companies.active, "backup", Some(&self.work.backup_password)) {
                        Ok(_) => self.notice = "Backup password stored in the system keyring".into(),
                        Err(e) => self.error = e,
                    }
                }
                if ui.button("Create encrypted database backup").clicked() { self.save_encrypted_backup(); }
            });
            field(ui, "Gmail sender", &mut self.d.ops.smtp_email);
            field(ui, "Monthly backup recipient", &mut self.d.ops.backup_recipient);
            ui.label("Google app password");
            ui.add(TextEdit::singleline(&mut self.work.smtp_password).password(true).desired_width(350.));
            if ui.button("Save Gmail app password in system keyring").clicked() {
                match keyring(&self.work.companies.active, "gmail", Some(&self.work.smtp_password)) {
                    Ok(_) => self.notice = "Gmail credential saved in the system keyring".into(),
                    Err(e) => self.error = e,
                }
            }
            ui.add(DragValue::new(&mut self.d.ops.backup_day).range(1..=28).suffix(" day of each month"));
            ui.checkbox(&mut self.d.ops.backup_enabled, "Email an encrypted database backup monthly (requires saved keyring credentials)");
            ui.horizontal(|ui| {
                if ui.button("Save backup schedule").clicked() {
                    let sender = self.d.ops.smtp_email.clone();
                    let recipient = self.d.ops.backup_recipient.clone();
                    let enabled = self.d.ops.backup_enabled;
                    self.commit(|d| {
                        if enabled && (!sender.contains('@') || !recipient.contains('@')) {
                            return Err("Set sender and recipient before enabling monthly backup".into());
                        }
                        d.log("Monthly backup schedule updated");
                        Ok(())
                    });
                }
                if ui.button("Email encrypted backup now").clicked() { self.email_backup(None); }
            });
            ui.label("If the app is off on backup day, the backup runs the next time the company opens after that date. Receipt images remain in local backups, outside the emailed database.");
            ui.separator();
            field(ui, "Restore file (.sqlite or .enc)", &mut self.work.restore_path);
            if ui.button("Choose backup…").clicked() {
                match file_picker(false, "Choose a backup to restore") {
                    Ok(Some(p)) => self.work.restore_path = p.to_string_lossy().into(),
                    Ok(None) => {},
                    Err(e) => self.error = e,
                }
            }
            ui.checkbox(&mut self.work.restore_confirm, "Restore into a separate company file and keep my current company intact");
            if ui.add_enabled(self.work.restore_confirm, Button::new("Validate backup & restore as another company")).clicked() {
                self.restore_company();
            }
        });
        ui.add_space(16.);
        self.shared_access(ui);
    }
    fn save_accountant_package(&mut self, preview: bool) {
        if !(self.work.extra_report == 0 && self.report == 2)
            && (!date_valid(&self.from) || !date_valid(&self.to) || self.from > self.to) {
            self.error = "Choose valid report dates first".into();
            return;
        }
        let Some(dir) = self.choose_export_folder("Choose where to save the accountant package", "accountant") else { return; };
        match export_accountant(&self.d, &self.from, &self.to, &dir) {
            Ok(path) => {
                self.notice = format!("Accountant package saved: {}", dir.display());
                if preview {
                    self.work.document = Some(path);
                    self.work.document_title = "Accountant summary".into();
                    self.work.document_text.clear();
                    self.work.printers = printers();
                    self.dialog = "print".into();
                }
            }
            Err(e) => self.error = e,
        }
    }

    fn save_encrypted_backup(&mut self) {
        let result = (|| -> Result<Option<PathBuf>, String> {
            let store = self.store.as_ref().ok_or("Database unavailable for backup")?;
            let secret = &self.work.backup_password;
            if secret.len() < 8 {
                return Err("Use a backup password of at least 8 characters".into());
            }
            let Some(mut dest) = file_picker(true, "Save encrypted database backup")? else { return Ok(None); };
            if dest.extension() != Some(std::ffi::OsStr::new("enc")) {
                let mut name = dest.into_os_string();
                name.push(".enc");
                dest = name.into();
            }
            let file = std::fs::File::create_new(&dest).map_err(|e| format!("Could not create a new backup at {}: {e}", dest.display()))?;
            drop(file);
            if let Err(e) = store.backup().and_then(|source| encrypt_backup(&source, &dest, secret, false)) {
                let _ = std::fs::remove_file(&dest);
                return Err(e);
            }
            Ok(Some(dest))
        })();
        match result {
            Ok(Some(path)) => {
                self.error.clear();
                self.notice = format!("Encrypted backup saved: {}", path.display());
            }
            Ok(None) => {},
            Err(e) => self.error = e,
        }
    }

    fn email_backup(&mut self, period: Option<String>) {
        self.error.clear();
        let Some(s) = &self.store else {
            self.error = "Database unavailable for backup.".into();
            return;
        };
        let from = self.d.ops.smtp_email.clone();
        let to = self.d.ops.backup_recipient.clone();
        let company = self.work.companies.active.clone();
        let password = if self.work.smtp_password.is_empty() {
            match keyring(&company, "gmail", None) {
                Ok(password) => password,
                Err(error) => {
                    self.error = format!("Could not retrieve the Gmail app password: {error}");
                    return;
                }
            }
        } else {
            self.work.smtp_password.clone()
        };
        let secret = if self.work.backup_password.is_empty() {
            match keyring(&company, "backup", None) {
                Ok(secret) => secret,
                Err(error) => {
                    self.error = format!("Could not retrieve the backup password: {error}");
                    return;
                }
            }
        } else {
            self.work.backup_password.clone()
        };
        if secret.len() < 8 || password.is_empty() {
            self.error =
                "Set a backup password and save/load your Google app password before sending"
                    .into();
            return;
        }
        match s.backup() {
            Ok(source) => {
                let dest = source.with_extension("sqlite.enc");
                let folder = self.output();
                let subject = format!("{} · encrypted monthly backup", self.d.settings.shop);
                let month = period.unwrap_or_else(|| Local::now().format("%Y-%m").to_string());
                self.run_job("Encrypting and emailing backup",move||{encrypt_backup(&source,&dest,&secret,false)?;let mime=email_mime(&from,&to,&subject,"Encrypted ShopLedger database backup. Receipt photos are backed up locally.",&dest)?;send_gmail(&from,&to,&password,&mime,&folder)?;Ok(JobDone::BackupSent(month))});
            }
            Err(e) => self.error = e,
        }
    }
    fn restore_company(&mut self) {
        let source = PathBuf::from(&self.work.restore_path);
        let decrypted = if source.extension().and_then(|s| s.to_str()) == Some("enc") {
            let p = self.output().join(format!(
                "restore-check-{}.sqlite",
                Local::now().timestamp_millis()
            ));
            if let Err(e) = encrypt_backup(&source, &p, &self.work.backup_password, true) {
                self.error = e;
                return;
            }
            Some(p)
        } else {
            None
        };
        let file = decrypted.as_ref().unwrap_or(&source);
        let result = Store::read_backup(file);
        if let Some(p) = decrypted {
            let _ = std::fs::remove_file(p);
        }
        match result {
            Ok(mut d) => {
                let name = format!("{} (restored {})", d.settings.shop, today());
                match self.work.companies.create(&name, &d.ops.entity, None) {
                    Ok(id) => {
                        let dest = self
                            .work
                            .companies
                            .companies
                            .iter()
                            .find(|c| c.id == id)
                            .unwrap()
                            .file
                            .clone();
                        match Store::open(dest.clone()).and_then(|s| {
                            s.load()?;
                            d.log("Restored from validated backup into a separate company");
                            s.save(&d)
                        }) {
                            Ok(()) => {
                                let receipts =
                                    if source.extension().and_then(|e| e.to_str()) == Some("enc") {
                                        source.with_extension("").with_extension("receipts")
                                    } else {
                                        source.with_extension("receipts")
                                    };
                                if receipts.is_dir() {
                                    let folder = dest.parent().unwrap().join("receipts");
                                    let _ = std::fs::create_dir_all(&folder);
                                    if let Ok(entries) = std::fs::read_dir(receipts) {
                                        for entry in entries.flatten() {
                                            if entry.path().is_file() {
                                                let _ = std::fs::copy(
                                                    entry.path(),
                                                    folder.join(entry.file_name()),
                                                );
                                            }
                                        }
                                    }
                                }
                                self.switch_company(&id);
                                self.notice="Backup validated and restored into a separate company; original books preserved".into()
                            }
                            Err(e) => self.error = e,
                        }
                    }
                    Err(e) => self.error = e,
                }
            }
            Err(e) => self.error = e,
        }
    }
    pub(super) fn start_wages(&mut self, employee: &str) {
        if self.pending_workspace_close { return; }
        self.preserve_active_editor();
        self.sync_navigation();
        let mut employees = self.d.ops.employees.clone();
        if !employee.is_empty() {
            employees.retain(|name| name != employee);
            employees.insert(0, employee.into());
        }
        self.work.wages = WageDraft {
            date: today(), rows: employees.into_iter().map(|name| (name, Default::default())).collect(),
            bank: self.d.ops.bank.clone(),
            ..Default::default()
        };
        self.error.clear();
        self.unlock = false;
        self.dialog = "wages".into();
    }

    pub(super) fn edit_wages(&mut self, reference: &str) {
        if self.pending_workspace_close { return; }
        let Some(record) = self.d.ops.wages.iter().find(|row| row.reference == reference) else { return };
        let Some(entry) = self.d.journal.iter().find(|entry| entry.reference == reference) else { return };
        let amounts = Data::wage_edit_amounts(record, entry);
        let inputs = amounts.map(|amount| amount.map(decimal).unwrap_or_default());
        let draft = WageDraft {
            date: entry.date.clone(), reference: record.payroll_reference.clone(),
            rows: vec![(record.employee.clone(), inputs)],
            correction: Some((reference.into(), amounts.iter().any(Option::is_none))),
            ..Default::default()
        };
        self.preserve_active_editor();
        self.sync_navigation();
        self.work.wages = draft;
        self.error.clear();
        self.unlock = false;
        self.dialog = "wages".into();
    }

    pub(super) fn wage_editor(&mut self, ui: &mut Ui) {
        let draft = &mut self.work.wages;
        if let Some((reference, incomplete)) = &draft.correction {
            ui.heading(format!("Edit wages: {reference}"));
            ui.label(format!("Payroll run {} | Journal date {}", draft.reference, draft.date));
            muted(ui, "Saving posts a reversal and a corrected entry on the original date. If payroll was already paid, net pay must stay the same.");
            if *incomplete {
                muted(ui, "This older journal combined some employee and employer amounts. Only amounts that can be verified from the journal were filled in. Check the remaining fields against your payroll record before posting.");
                ui.checkbox(&mut draft.reviewed_breakdown, "I verified the deductions and employer contributions");
            }
            field(ui, "Reason for correction", &mut draft.reason);
        } else {
            muted(ui, "Enter verified payroll amounts for this run. Leave employees who are not being paid blank. This does not send money or calculate deductions.");
            date_field(ui, "Journal date", &mut draft.date);
        }
        muted(ui, "Enter regular wages before deductions, excluding any bonus. Enter the bonus separately; deductions should reflect both amounts.");
        muted(ui, "Blank amount fields count as zero.");
        let mut rows = Vec::new();
        let mut errors = Vec::new();
        let mut totals = std::collections::BTreeMap::<String, i64>::new();
        Grid::new("wage_run_rows").striped(true).show(ui, |ui| {
            for heading in ["Employee", "Regular wages", "Bonus", "Employee income tax", "Employee CPP/CPP2", "Employee EI", "Other employee deductions", "Employer CPP/CPP2", "Employer EI", "Other employer deductions", "Net pay"] {
                ui.strong(heading);
            }
            ui.end_row();
            for (name, inputs) in &mut draft.rows {
                ui.label(name.as_str());
                for text in &mut *inputs { money_edit(ui, text, 72.); }
                if inputs.iter().all(|text| text.trim().is_empty()) {
                    ui.label("");
                } else {
                    let mut amounts = [0; 9];
                    let parsed = inputs.iter().zip(&mut amounts).try_for_each(|(text, amount)| {
                        if !text.trim().is_empty() { *amount = cents(text).or_else(|err| eval_amount(text).ok_or(err))?; }
                        Ok::<_, String>(())
                    });
                    match parsed.and_then(|()| self.d.wage_splits(amounts, None)) {
                        Ok(splits) => {
                            ui.label(money(amounts[0] + amounts[1] - amounts[2..6].iter().sum::<i64>()));
                            rows.push((name.clone(), amounts));
                            for (account, amount) in splits { *totals.entry(account).or_default() += amount; }
                        }
                        Err(error) => {
                            ui.colored_label(error_color(), "Check amounts");
                            errors.push(format!("{name}: {error}"));
                        }
                    }
                }
                ui.end_row();
            }
        });
        let available: Vec<_> = self.d.ops.employee_profiles.keys()
            .filter(|name| !draft.rows.iter().any(|(existing, _)| existing == *name)).collect();
        if draft.correction.is_none() && !available.is_empty() {
            ui.horizontal(|ui| {
                ComboBox::from_id_salt("off_roster_wage").selected_text(if draft.add_employee.is_empty() { "Off-roster employee" } else { &draft.add_employee })
                    .show_ui(ui, |ui| for name in available { ui.selectable_value(&mut draft.add_employee, name.clone(), name); });
                if ui.add_enabled(!draft.add_employee.is_empty(), Button::new("Add employee")).clicked() {
                    draft.rows.push((std::mem::take(&mut draft.add_employee), Default::default()));
                }
            });
        }
        for error in &errors { ui.colored_label(error_color(), error); }
        if draft.rows.is_empty() { muted(ui, "Add employees to the roster before recording wages."); }
        let net = -totals.get(WAGE_LIABILITIES[0]).copied().unwrap_or(0);
        if draft.correction.is_none() { ui.checkbox(&mut draft.mark_paid, "Mark run paid when posting"); }
        if draft.mark_paid {
            ui.horizontal_wrapped(|ui| {
                ui.label("Paid from");
                ComboBox::from_id_salt("wage_paid_bank").selected_text(&draft.bank).show_ui(ui, |ui| {
                    for account in self.d.ops.accounts.iter().filter(|a| a.active && a.cash && a.kind == "Asset") {
                        ui.selectable_value(&mut draft.bank, account.name.clone(), &account.name);
                    }
                });
            });
            muted(ui, "Use only if the whole run was paid on the journal date. This records one combined bank payment; it does not send money.");
            if !rows.is_empty() && net == 0 { muted(ui, "No net wages to pay. Uncheck this option to post the run."); }
        }
        if !rows.is_empty() {
            ui.strong(format!("{} employees | Gross {} | Net {}", rows.len(), money(*totals.get(WAGE_EXPENSES[0]).unwrap_or(&0)), money(net)));
            CollapsingHeader::new(if draft.correction.is_some() { "Replacement journal preview" } else { "Journal preview" }).show(ui, |ui| {
                for (account, amount) in totals {
                    ui.label(format!("{} {}  {account}", if amount > 0 { "Debit" } else { "Credit" }, money(amount.abs())));
                }
                if draft.mark_paid && net > 0 {
                    ui.separator();
                    ui.label(format!("Payment: Debit {}  {}", money(net), WAGE_LIABILITIES[0]));
                    ui.label(format!("Payment: Credit {}  {}", money(net), draft.bank));
                }
            });
        }
        let date = draft.date.clone();
        let (correction, reason) = (draft.correction.clone(), draft.reason.clone());
        let paid_from = draft.mark_paid.then(|| draft.bank.clone());
        let ready = correction.as_ref().is_none_or(|(_, incomplete)| {
            rows.len() == 1 && !reason.trim().is_empty() && (!incomplete || draft.reviewed_breakdown)
        });
        let valid_payment = paid_from.as_ref().is_none_or(|bank| net > 0
            && self.d.ops.accounts.iter().any(|a| &a.name == bank && a.active && a.cash && a.kind == "Asset"));
        if self.protect(&date) {
            ui.checkbox(&mut self.unlock, "Confirm posting in this closed period (logged)");
        }
        let label = if correction.is_some() { "Post wage correction" } else if paid_from.is_some() { "Post and mark paid" } else { "Post payroll run" };
        let can_post = !self.pending_workspace_close && !rows.is_empty() && errors.is_empty() && date_valid(&date) && ready && valid_payment;
        let mut post = ui.add_enabled(can_post && !self.work.wages.confirm_same_date, Button::new(label)).clicked();
        let mut confirmed_same_date = false;
        if post && correction.is_none() && self.d.has_wages_on(&date) {
            self.work.wages.confirm_same_date = true;
            post = false;
        }
        if self.work.wages.confirm_same_date {
            let key = Id::new(("confirm_wage_date", &self.work.companies.active, self.active_tab_id()));
            let response = Modal::new(key).show(ui.ctx(), |ui| {
                ui.heading("Payroll already posted on this date");
                ui.label(format!("Wages are already recorded for {date}. Post another payroll run anyway?"));
                ui.horizontal(|ui| {
                    let cancel = ui.button("Cancel").clicked();
                    let confirm = ui.add_enabled(can_post, Button::new(if paid_from.is_some() {
                        "Post and mark paid anyway"
                    } else { "Post anyway" })).clicked();
                    (cancel, confirm)
                }).inner
            });
            let (cancel, confirm) = response.inner;
            if cancel || confirm || response.should_close() { self.work.wages.confirm_same_date = false; }
            post = confirm;
            confirmed_same_date = confirm;
        }
        if post {
            self.commit(|d| {
                if let Some((reference, _)) = &correction { d.correct_wages(reference, &reason, rows[0].1).map(|_| ()) }
                else { d.post_wage_run(&date, &rows, paid_from.as_deref(), confirmed_same_date) }
            });
            if self.error.is_empty() {
                self.work.wages = WageDraft::default();
                self.dialog.clear();
                self.navigate_page(13);
                let id = Id::new(("employees_tab", &self.work.companies.active, self.active_tab_id()));
                ui.data_mut(|data| data.insert_temp(id, EmployeeTab::Wages));
                self.notice = if correction.is_some() { "Wage correction posted. The original entry remains in the journal." }
                    else if paid_from.is_some() { "Payroll run and bank payment recorded." }
                    else { "Payroll run posted. Record payment once the employees have been paid." }.into();
            }
        }
    }

    fn wage_summary(&self, ui: &mut Ui, employee: Option<&str>) {
        let key = Id::new(("wage_summary_period", &self.work.companies.active, self.active_tab_id(), employee));
        let (mut from, mut through) = ui.data(|data| data.get_temp::<(String, String)>(key))
            .unwrap_or_else(|| (Local::now().format("%Y-%m-01").to_string(), today()));
        let labels = ["Gross pay", "Regular wages", "Bonus", "Deductions", "Net pay"];
        let metrics = |ui: &mut Ui, totals: [i64; 5]| {
            ui.horizontal_wrapped(|ui| {
                for (label, total) in labels.into_iter().zip(totals) {
                    ui.vertical(|ui| {
                        ui.set_min_width(105.);
                        muted(ui, label);
                        ui.strong(money(total));
                    });
                }
            });
        };
        card().show(ui, |ui| {
            ui.heading("Wage summary");
            ui.horizontal_wrapped(|ui| {
                ui.label("From");
                date_edit(ui, &mut from, 110.);
                ui.label("Through");
                date_edit(ui, &mut through, 110.);
                if ui.small_button("This month").clicked() {
                    from = Local::now().format("%Y-%m-01").to_string();
                    through = today();
                }
                if ui.small_button("This year").clicked() {
                    from = Local::now().format("%Y-01-01").to_string();
                    through = today();
                }
            });
            if !date_valid(&from) || !date_valid(&through) || from > through {
                ui.colored_label(error_color(), "Choose a valid date range.");
                return;
            }
            let summary = self.d.wage_summary(&from, &through, employee);
            table_export(ui, "wage-summary", || wage_summary_export(&summary, &from, &through));
            metrics(ui, summary.totals);
            muted(ui, "Based on wage journal dates. Deductions are employee withholdings only.");
            if summary.employees.is_empty() {
                muted(ui, "No pay periods in this date range.");
                return;
            }
            ui.separator();
            ScrollArea::horizontal().id_salt(key.with("report_scroll")).show(ui, |ui| {
                let mut widths = [230., 105., 115., 100., 105., 105.];
                chart_fill_width(ui, &mut widths, 0);
                let right = [1, 2, 3, 4, 5];
                chart_table_header(ui, &widths, [
                    if employee.is_some() { "Pay period" } else { "Employee / Pay period" },
                    labels[0], labels[1], labels[2], labels[3], labels[4],
                ], &right);
                for (&name, wages) in &summary.employees {
                    let expanded_key = key.with(name);
                    let mut expanded = employee.is_some() || ui.data(|data| data.get_temp::<bool>(expanded_key)).unwrap_or(false);
                    if employee.is_none() {
                        chart_table_row(ui, &widths, &right, Some(chart_section_fill()), |col, ui| {
                            if col == 0 {
                                ui.push_id(expanded_key, |ui| {
                                    let marker = if expanded { "▾" } else { "▸" };
                                    if ui.add(Button::new(format!("{marker} {name}")).frame(false).truncate()).clicked() {
                                        expanded = !expanded;
                                    }
                                });
                            } else {
                                ui.strong(money(wages.totals[col - 1]));
                            }
                        });
                        ui.data_mut(|data| data.insert_temp(expanded_key, expanded));
                    }
                    if expanded {
                        for (index, (&(date, reference, _), totals)) in wages.periods.iter().rev().enumerate() {
                            chart_table_row(ui, &widths, &right, chart_stripe(index), |col, ui| {
                                if col == 0 {
                                    ui.horizontal(|ui| {
                                        if employee.is_none() { ui.add_space(18.); }
                                        ui.add(Label::new(format!("{date}  |  {reference}")).truncate())
                                            .on_hover_text(format!("{date}  |  {reference}"));
                                    });
                                } else {
                                    ui.label(money(totals[col - 1]));
                                }
                            });
                        }
                    }
                }
            });
        });
        ui.data_mut(|data| data.insert_temp(key, (from, through)));
    }

    fn wage_history(&mut self, ui: &mut Ui, employee: Option<&str>) {
        let entries: std::collections::HashMap<_, _> = self.d.journal.iter().enumerate().map(|(index, entry)| (entry.reference.as_str(), (index, entry.date.as_str()))).collect();
        let mut open = None;
        let mut edit = None;
        let mut found = false;
        let mut payment = None;
        let mut seen = std::collections::HashSet::new();
        for record in self.d.ops.wages.iter().rev().filter(|record| employee.is_none_or(|name| name == record.employee)) {
            found = true;
            if let Some(run) = &record.run {
                if seen.insert(run) {
                    let net: i64 = self.d.ops.wages.iter().filter(|row| row.run.as_ref() == Some(run)).map(|row| row.net).sum();
                    ui.separator();
                    ui.horizontal_wrapped(|ui| {
                        ui.strong(format!("Payroll run {} | Net {}", record.payroll_reference, money(net)));
                        if let Some(reference) = &record.payment {
                            ui.label("Paid");
                            if let Some(&(index, date)) = entries.get(reference.as_str()) {
                                if ui.link(format!("Payment {date}")).clicked() { open = Some(index); }
                            }
                        } else if net == 0 {
                            ui.label("No net payment due");
                        } else {
                            ui.label("Unpaid");
                        }
                    });
                    if employee.is_none() && record.payment.is_none() && net > 0 {
                        let key = Id::new(("pay_wage_run", &self.work.companies.active, self.active_tab_id(), run));
                        let (mut date, mut bank) = ui.data(|data| data.get_temp::<(String, String)>(key))
                            .unwrap_or_else(|| (today(), self.d.ops.bank.clone()));
                        ui.push_id(key, |ui| ui.horizontal_wrapped(|ui| {
                            ui.label("Payment date");
                            date_edit(ui, &mut date, 110.);
                            ui.label("Paid from");
                            ComboBox::from_id_salt("bank").selected_text(&bank).show_ui(ui, |ui| {
                                for account in self.d.ops.accounts.iter().filter(|a| a.active && a.cash && a.kind == "Asset") {
                                    ui.selectable_value(&mut bank, account.name.clone(), &account.name);
                                }
                            });
                            if ui.button("Mark run paid").on_hover_text("Record payment already made. Does not send money.").clicked() {
                                payment = Some((run.clone(), date.clone(), bank.clone()));
                            }
                        }));
                        muted(ui, "Records one combined bank payment. Use after the entire run has been paid.");
                        ui.data_mut(|data| data.insert_temp(key, (date, bank)));
                    }
                }
            }
            ui.horizontal_wrapped(|ui| {
                if let Some(&(index, date)) = entries.get(record.reference.as_str()) {
                    if ui.link(&record.reference).clicked() { open = Some(index); }
                    ui.label(date);
                } else { ui.label(&record.reference); }
                ui.label(format!("{} | {} | Gross {} | Net {}", record.employee, record.payroll_reference, money(record.gross), money(record.net)));
                if record.bonus > 0 { ui.label(format!("Includes bonus {}", money(record.bonus))); }
                if ui.small_button("Edit wages").clicked() { edit = Some(record.reference.clone()); }
            });
        }
        if !found { muted(ui, "No wages recorded yet."); }
        if let Some((run, date, bank)) = payment {
            self.unlock = false;
            self.commit(|d| d.pay_wage_run(&run, &date, &bank));
            if self.error.is_empty() { self.notice = "Payroll payment recorded against Wages payable".into(); }
        }
        if let Some(index) = open { self.open_journal_source(index); }
        if let Some(reference) = edit { self.edit_wages(&reference); }
    }

    fn payroll_remittance(&mut self, ui: &mut Ui) {
        let key = Id::new(("payroll_remittance", &self.work.companies.active, self.active_tab_id()));
        let today = today();
        let mut draft = ui.data(|data| data.get_temp::<PayrollRemittanceDraft>(key)).unwrap_or_else(|| PayrollRemittanceDraft {
            date: today.clone(), bank: self.d.ops.bank.clone(), confirmation: String::new(), other: false, amounts: Default::default(),
        });
        let mut post = None;
        let mut open = None;
        card().show(ui, |ui| {
            let current = self.d.payroll_balances(&today);
            let display = |amount: i128| i64::try_from(amount).map(money).unwrap_or_else(|_| "Out of range".into());
            ui.heading("Payroll liabilities");
            ui.horizontal_wrapped(|ui| {
                for (label, balance) in ["Income tax", "CPP / CPP2", "EI", "Other deductions"].into_iter().zip(current) {
                    ui.label(format!("{label}: {}", display(balance)));
                }
            });
            CollapsingHeader::new("Record payroll remittance").show(ui, |ui| {
                muted(ui, "Record a payment already made. ShopLedger does not send money or determine the amount due to the CRA.");
                ui.horizontal_wrapped(|ui| {
                    ui.selectable_value(&mut draft.other, false, "CRA remittance");
                    ui.selectable_value(&mut draft.other, true, "Other deductions");
                });
                ui.horizontal_wrapped(|ui| {
                    ui.label("Payment date");
                    date_edit(ui, &mut draft.date, 110.);
                    ui.label("Paid from");
                    ComboBox::from_id_salt("remittance_bank").selected_text(&draft.bank).show_ui(ui, |ui| {
                        for account in self.d.ops.accounts.iter().filter(|a| a.active && a.cash && a.kind == "Asset") {
                            ui.selectable_value(&mut draft.bank, account.name.clone(), &account.name);
                        }
                    });
                });
                field(ui, "Payment confirmation or bank reference", &mut draft.confirmation);
                let valid_date = date_valid(&draft.date);
                let balances = if valid_date { self.d.payroll_balances(&draft.date) } else { [0; 4] };
                let indices = if draft.other { 3..4 } else { 0..3 };
                if ui.add_enabled(valid_date && indices.clone().any(|i| balances[i] > 0), Button::new("Fill outstanding amounts")).clicked() {
                    for i in indices.clone() {
                        draft.amounts[i] = i64::try_from(balances[i]).ok().filter(|n| *n > 0).map(decimal).unwrap_or_default();
                    }
                }
                muted(ui, "Balances include all postings through the payment date. Check the amounts against the actual payment, especially if it covers an earlier period.");
                let mut amounts = [0; 4];
                let mut valid = valid_date;
                Grid::new("remittance_amounts").show(ui, |ui| {
                    for label in ["Liability", "Balance on payment date", "Amount paid"] { ui.strong(label); }
                    ui.end_row();
                    for i in indices {
                        ui.label(WAGE_LIABILITIES[i + 1]);
                        ui.label(if valid_date { display(balances[i]) } else { "-".into() });
                        let input = money_edit(ui, &mut draft.amounts[i], 100.);
                        let text = draft.amounts[i].trim();
                        if !text.is_empty() {
                            match cents(text).or_else(|error| eval_amount(text).ok_or(error)) {
                                Ok(amount) if amount >= 0 && (amount == 0 || i128::from(amount) <= balances[i]) => amounts[i] = amount,
                                _ => { valid = false; input.on_hover_text("Enter an amount between zero and the outstanding balance."); }
                            }
                        }
                        ui.end_row();
                    }
                });
                let total: i64 = amounts.iter().sum();
                if valid_date && !valid { ui.colored_label(error_color(), "Check that each payment amount is between zero and the outstanding balance."); }
                ui.strong(format!("Total payment: {}", money(total)));
                if !draft.date.is_empty() && !self.d.settings.lock_date.is_empty() && draft.date <= self.d.settings.lock_date {
                    valid = false;
                    muted(ui, "The payment date is in a closed period.");
                }
                if ui.add_enabled(valid && total > 0 && !draft.confirmation.trim().is_empty(), Button::new("Record payment")).clicked() {
                    post = Some(amounts);
                }
            });
            if self.d.journal.iter().any(|entry| entry.reference.starts_with("PAYROLL-REM-")) {
                CollapsingHeader::new("Remittance history").show(ui, |ui| {
                    for (index, entry) in self.d.journal.iter().enumerate().rev().filter(|(_, entry)| entry.reference.starts_with("PAYROLL-REM-")) {
                        ui.horizontal_wrapped(|ui| {
                            if ui.link(&entry.reference).clicked() { open = Some(index); }
                            ui.label(&entry.date);
                            ui.label(&entry.memo);
                        });
                    }
                });
            }
        });
        if let Some(amounts) = post {
            self.unlock = false;
            self.commit(|d| d.remit_payroll(&draft.date, &draft.bank, &draft.confirmation, amounts).map(|_| ()));
            if self.error.is_empty() {
                draft.confirmation.clear();
                draft.amounts = Default::default();
                self.notice = "Payroll remittance recorded against the selected liabilities.".into();
            }
        }
        ui.data_mut(|data| data.insert_temp(key, draft));
        if let Some(index) = open { self.open_journal_source(index); }
    }

    pub(super) fn employees_workspace(&mut self, ui: &mut Ui) {
        use EmployeeTab as Tab;

        self.header(
            ui,
            "Employees",
            "Manage the roster, review billed hours, and record verified wages separately from billed labour.",
            "",
        );
        let id = Id::new(("employees_tab", &self.work.companies.active, self.active_tab_id()));
        let mut tab = ui.data(|data| data.get_temp::<Tab>(id)).unwrap_or_default();
        ui.horizontal_wrapped(|ui| {
            if primary(ui, "+ Record wages").clicked() { self.start_wages(""); }
            ui.selectable_value(&mut tab, Tab::Roster, "Roster");
            ui.selectable_value(&mut tab, Tab::UnassignedLabour, "Unassigned labour");
            ui.selectable_value(&mut tab, Tab::BilledHours, "Billed hours");
            ui.selectable_value(&mut tab, Tab::Wages, "Wages");
        });
        ui.data_mut(|data| data.insert_temp(id, tab));
        ui.add_space(12.);
        match tab {
            Tab::Wages => {
                self.wage_summary(ui, None);
                if self.dialog.is_empty() { self.payroll_remittance(ui); }
                self.wage_history(ui, None);
            }
            Tab::Roster => self.employee_roster(ui),
            Tab::UnassignedLabour => {
                card().show(ui, |ui| self.unassigned_labour_queue(ui));
            }
            Tab::BilledHours => {
                self.period_picker(ui);
                if !date_valid(&self.from) || !date_valid(&self.to) || self.from > self.to {
                    ui.colored_label(
                        orange_color(),
                        "Choose a valid start and end date (YYYY-MM-DD).",
                    );
                } else {
                    self.billed_hours_report(ui, None);
                }
            }
        }
    }

    fn employee_roster(&mut self, ui: &mut Ui) {
        card().show(ui, |ui| {
            ui.horizontal_wrapped(|ui| {
                ui.add(
                    TextEdit::singleline(&mut self.work.new_employee)
                        .hint_text("Employee name")
                        .desired_width(260.),
                );
                if primary(ui, "Add employee").clicked() {
                    self.add_employee();
                }
            });

            let mut employees = self.d.ops.employees.clone();
            employees.retain(|name| crate::records::matches(&self.search, name));
            employees.sort_by_key(|name| name.to_lowercase());
            table_export(ui, "employees", || {
                let mut rows = export_header(&["Employee"]);
                rows.extend(employees.iter().map(|name| vec![name.clone()]));
                rows
            });
            let mut remove = None;
            let mut open = None;
            for name in employees {
                ui.horizontal(|ui| {
                    if customer_link(ui, &name, 15.).on_hover_text("Open employee card").clicked() {
                        open = Some(name.clone());
                    }
                    if ui.small_button("Remove").clicked() {
                        remove = Some(name.clone());
                    }
                });
            }
            if let Some(name) = remove {
                self.remove_employee(&name);
            }
            if let Some(name) = open {
                self.open_employee_card(&name);
            }
            if self.d.ops.employees.is_empty() {
                muted(ui, "No employees yet. Add one to make them available on labour lines.");
            }
            let former: Vec<_> = self.d.ops.employee_profiles.keys()
                .filter(|name| !self.d.ops.employees.contains(name) && crate::records::matches(&self.search, name))
                .cloned().collect();
            if !former.is_empty() {
                CollapsingHeader::new("Off-roster profiles").show(ui, |ui| {
                    for name in former {
                        ui.horizontal_wrapped(|ui| {
                            if customer_link(ui, &name, 15.).on_hover_text("Open employee card").clicked() {
                                self.open_employee_card(&name);
                            }
                            if ui.small_button("Restore to roster").clicked() {
                                self.commit(|d| {
                                    d.ops.employees.push(name.clone());
                                    d.log(format!("Employee restored to roster: {name}"));
                                    Ok(())
                                });
                            }
                        });
                    }
                });
            }
        });
    }

    fn report_account_entries(&mut self, ui: &mut Ui, report: &str, opened: Option<String>) {
        let key = Id::new(("report_account", report, self.active_tab_id(), &self.work.companies.active));
        if let Some(account) = opened { ui.data_mut(|d| d.insert_temp(key, account)); }
        let Some(account) = ui.data(|d| d.get_temp::<String>(key)) else { return };
        let mut open = None;
        card().show(ui, |ui| {
            ui.horizontal_wrapped(|ui| {
                ui.heading(format!("{account} ledger"));
                if ui.small_button("Close detail").clicked() { ui.data_mut(|d| d.remove::<String>(key)); }
            });
            muted(ui, &format!("Through {} · Debit positive, credit negative", self.to));
            let rows = chart_ledger_rows(&self.d, &account, "0000", &self.to);
            table_export(ui, "report-account-entries", || chart_export_rows(&self.d, rows.iter().copied()));
            for (index, split) in rows.into_iter().rev() {
                let entry = &self.d.journal[index];
                report_source_row(ui, &entry.date, &format!("{} · {}", entry.reference, entry.memo), entry.splits[split].1,
                    Some(crate::records::Target::Journal(index)), &mut open);
            }
        });
        if let Some(target) = open { self.open_record(target, false); }
    }

    pub(super) fn open_employee_card(&mut self, name: &str) {
        self.sync_navigation();
        self.work.employee_card_name = name.to_owned();
        self.work.employee_card_tab = 0;
        self.dialog = "employee_card".into();
    }

    pub(super) fn employee_card(&mut self, ui: &mut Ui) {
        let name = self.work.employee_card_name.clone();
        ui.horizontal_wrapped(|ui| {
            avatar(ui, &name, 36.);
            ui.heading(&name);
            if !self.d.ops.employees.iter().any(|employee| employee == &name) {
                muted(ui, "Not on the current roster");
            }
        });
        ui.horizontal_wrapped(|ui| {
            for (tab, label) in ["Billed Hours", "Contact", "Employment", "Emergency Contact", "Wages"].into_iter().enumerate() {
                ui.selectable_value(&mut self.work.employee_card_tab, tab, label);
            }
        });
        if self.work.employee_card_tab == 4 {
            if (self.d.ops.employees.contains(&name) || self.d.ops.employee_profiles.contains_key(&name))
                && primary(ui, "+ Record wages").clicked() { self.start_wages(&name); }
            self.wage_summary(ui, Some(&name));
            self.wage_history(ui, Some(&name));
            return;
        }
        if self.work.employee_card_tab != 0 {
            self.employee_profile_tab(ui, &name);
            return;
        }
        self.period_picker(ui);
        if !date_valid(&self.from) || !date_valid(&self.to) || self.from > self.to {
            ui.colored_label(orange_color(), "Choose a valid start and end date (YYYY-MM-DD).");
            return;
        }
        self.billed_hours_report(ui, Some(&name));
    }

    fn employee_profile_tab(&mut self, ui: &mut Ui, name: &str) {
        if !self.d.ops.employees.iter().any(|employee| employee == name)
            && !self.d.ops.employee_profiles.contains_key(name)
        {
            muted(ui, "Add this employee to the roster before recording HR details.");
            return;
        }
        let key = Id::new(("employee_profile", self.active_tab_id(), &self.work.companies.active, name));
        let saved = self.d.ops.employee_profiles.get(name).cloned().unwrap_or_default();
        let mut draft = ui.data(|data| data.get_temp::<EmployeeProfile>(key)).unwrap_or_else(|| saved.clone());
        let mut save = false;
        let mut discard = false;
        card().show(ui, |ui| {
            muted(ui, "Optional HR details. Not shown in remote screens or reports. Company backups include these details.");
            ui.scope(|ui| {
                ui.set_max_width(520.);
                match self.work.employee_card_tab {
                    1 => {
                        field(ui, "Email", &mut draft.email);
                        field(ui, "Phone", &mut draft.phone);
                        field(ui, "Street address", &mut draft.address);
                        field(ui, "Unit / address line 2", &mut draft.address_extra);
                        field(ui, "City", &mut draft.city);
                        field(ui, "Province / territory", &mut draft.province);
                        field(ui, "Postal code", &mut draft.postal_code);
                    }
                    2 => {
                        field(ui, "Job title", &mut draft.job_title);
                        field(ui, "Employment type (e.g. full-time, part-time)", &mut draft.employment_type);
                        date_field(ui, "Start date (YYYY-MM-DD)", &mut draft.start_date);
                        date_field(ui, "End date (YYYY-MM-DD)", &mut draft.end_date);
                        muted(ui, "End date is for your records. It does not remove the employee from the roster.");
                    }
                    _ => {
                        field(ui, "Contact name", &mut draft.emergency_name);
                        field(ui, "Relationship", &mut draft.emergency_relationship);
                        field(ui, "Contact phone", &mut draft.emergency_phone);
                    }
                }
            });
            if draft != saved {
                ui.horizontal_wrapped(|ui| {
                    save = primary(ui, "Save employee details").clicked();
                    discard = ui.button("Discard unsaved details").clicked();
                });
            }
        });
        if save {
            draft.start_date = draft.start_date.trim().to_owned();
            draft.end_date = draft.end_date.trim().to_owned();
            self.commit(|d| {
                draft.validate()?;
                if draft == EmployeeProfile::default() && d.ops.employees.iter().any(|employee| employee == name) {
                    d.ops.employee_profiles.remove(name);
                } else {
                    d.ops.employee_profiles.insert(name.to_owned(), draft.clone());
                }
                d.log(format!("Employee details updated: {name}"));
                Ok(())
            });
            discard = self.error.is_empty();
        }
        ui.data_mut(|data| {
            if discard || draft == saved {
                data.remove::<EmployeeProfile>(key);
            } else {
                data.insert_temp(key, draft);
            }
        });
    }

    fn unassigned_labour_queue(&mut self, ui: &mut Ui) {
        let mut invoices: Vec<_> = self
            .d
            .invoices
            .iter()
            .filter(|invoice| self.d.allows_labour_attribution(invoice))
            .filter(|invoice| crate::records::matches(&self.search, &format!("{} {}", invoice.number, self.d.customer(invoice.customer))))
            .filter_map(|invoice| {
                let count = invoice
                    .lines
                    .iter()
                    .filter(|line| line.is_unassigned_labour())
                    .count();
                (count > 0).then_some((invoice, count))
            })
            .collect();
        if invoices.is_empty() {
            muted(ui, "No unassigned labour on posted invoices matching this view.");
            return;
        }

        let mut open = None;
        let count = invoices.len();
        let unit = if count == 1 { "invoice" } else { "invoices" };
        CollapsingHeader::new(format!("Unassigned labour · {count} {unit}"))
            .id_salt("employee_unassigned_labour")
            .default_open(true)
            .show(ui, |ui| {
                muted(
                    ui,
                    "Open an invoice to assign its labour without correcting or reposting it.",
                );
                invoices.sort_unstable_by(|(a, _), (b, _)| b.date.cmp(&a.date).then(b.id.cmp(&a.id)));
                table_export(ui, "unassigned-labour", || {
                    let mut rows = export_header(&["Invoice", "Date", "Customer", "Unassigned lines"]);
                    for (invoice, count) in &invoices {
                        rows.push(vec![invoice.number.clone(), invoice.date.clone(), self.d.customer(invoice.customer), count.to_string()]);
                    }
                    rows
                });
                for (invoice, count) in &invoices {
                    ui.horizontal_wrapped(|ui| {
                        if ui.link(&invoice.number).clicked() {
                            open = Some(invoice.id);
                        }
                        muted(
                            ui,
                            &format!(
                                "{} · {} · {count} unassigned",
                                invoice.date,
                                self.d.customer(invoice.customer)
                            ),
                        );
                    });
                }
            });
        if let Some(id) = open {
            self.view_invoice(id);
        }
    }

    fn add_employee(&mut self) {
        self.error.clear();
        let name = self.work.new_employee.trim().to_string();
        if name.is_empty() {
            self.error = "Enter an employee name".into();
            return;
        }
        self.commit(|d| {
            if d.ops
                .employees
                .iter()
                .any(|employee| employee.eq_ignore_ascii_case(&name))
            {
                return Err("That employee is already in the list".into());
            }
            if d.ops.employee_profiles.keys().any(|saved| saved.eq_ignore_ascii_case(&name)) {
                return Err("An off-roster profile already uses this name. Restore it only if this is the same employee.".into());
            }
            d.log(format!("Employee added · {name}"));
            d.ops.employees.push(name);
            Ok(())
        });
        if self.error.is_empty() {
            self.work.new_employee.clear();
        }
    }

    fn remove_employee(&mut self, name: &str) {
        let name = name.to_string();
        self.commit(|d| {
            let Some(index) = d.ops.employees.iter().position(|employee| employee == &name) else {
                return Err("Employee is no longer in the list".into());
            };
            d.ops.employees.remove(index);
            d.log(format!("Employee removed from active list · {name}"));
            Ok(())
        });
    }

    fn invoice_message_settings(&mut self, ui: &mut Ui) {
        let key = Id::new(("invoice_messages", self.active_tab_id(), &self.work.companies.active));
        let mut messages = ui.data(|d| d.get_temp::<Vec<InvoiceMessage>>(key))
            .unwrap_or_else(|| self.d.ops.invoice_messages.clone());
        let mut remove = None;
        card().show(ui, |ui| {
            ui.heading("Invoice messages");
            muted(ui, "Add reusable messages to the customer note on an invoice. Nothing is inserted automatically.");
            for (index, message) in messages.iter_mut().enumerate() {
                ui.push_id(index, |ui| {
                    ui.horizontal(|ui| {
                        ui.add(TextEdit::singleline(&mut message.label).hint_text("Button or menu label"));
                        if ui.small_button("Remove").clicked() {
                            remove = Some(index);
                        }
                    });
                    ui.add(TextEdit::multiline(&mut message.text).hint_text("Customer-facing message").desired_rows(2));
                });
            }
            if let Some(index) = remove {
                messages.remove(index);
            }
            ui.horizontal(|ui| {
                if ui.button("Add message").clicked() {
                    messages.push(InvoiceMessage::default());
                }
                if primary(ui, "Save invoice messages").clicked() {
                    let saved = messages.iter().map(|message| InvoiceMessage {
                        label: message.label.trim().into(),
                        text: message.text.trim().into(),
                    }).collect::<Vec<_>>();
                    self.commit(|d| {
                        if saved.iter().any(|m| m.label.is_empty() || m.text.is_empty()) {
                            return Err("Enter a label and text for each invoice message, or remove it.".into());
                        }
                        d.ops.invoice_messages = saved;
                        d.log("Invoice messages updated");
                        Ok(())
                    });
                    if self.error.is_empty() {
                        messages = self.d.ops.invoice_messages.clone();
                    }
                }
            });
        });
        ui.data_mut(|d| {
            if messages == self.d.ops.invoice_messages {
                d.remove::<Vec<InvoiceMessage>>(key);
            } else {
                d.insert_temp(key, messages);
            }
        });
    }

    pub(super) fn operational_settings(&mut self, ui: &mut Ui) {
        self.estimate_preferences(ui);
        ui.add_space(18.);
        self.invoice_message_settings(ui);
        ui.add_space(18.);
        card().show(ui, |ui| {
            ui.label(
                RichText::new("Company & operating defaults")
                    .size(21.)
                    .strong(),
            );
            ui.horizontal(|ui| {
                if primary(ui, "Manage / switch companies").clicked() {
                    self.dialog = "companies".into()
                }
                badge(ui, &self.d.ops.entity);
            });
            let mut bank = self.d.ops.bank.clone();
            account_combo(ui, &self.d, &mut bank, "default_bank", true);
            if bank != self.d.ops.bank {
                self.commit(|d| {
                    d.ops.bank = bank;
                    d.log("Default bank account updated");
                    Ok(())
                });
            }
            ui.separator();
            ui.label(RichText::new("Payment terms").size(18.).strong());
            muted(ui, "Defaults apply when a customer or supplier card does not select its own terms. Due dates remain editable on each document.");
            let active_terms = self
                .d
                .ops
                .payment_terms
                .iter()
                .filter(|terms| terms.active)
                .cloned()
                .collect::<Vec<_>>();
            let mut customer_default = self.d.ops.default_customer_terms_id;
            let mut vendor_default = self.d.ops.default_vendor_terms_id;
            ComboBox::from_label("Default customer terms")
                .selected_text(self.d.payment_terms(customer_default).map(|terms| terms.name.clone()).unwrap_or_else(|| "None".into()))
                .show_ui(ui, |ui| {
                    for terms in &active_terms {
                        ui.selectable_value(&mut customer_default, Some(terms.id), format!("{} · {} days", terms.name, terms.net_days));
                    }
                });
            ComboBox::from_label("Default supplier terms")
                .selected_text(self.d.payment_terms(vendor_default).map(|terms| terms.name.clone()).unwrap_or_else(|| "None".into()))
                .show_ui(ui, |ui| {
                    for terms in &active_terms {
                        ui.selectable_value(&mut vendor_default, Some(terms.id), format!("{} · {} days", terms.name, terms.net_days));
                    }
                });
            if customer_default != self.d.ops.default_customer_terms_id
                || vendor_default != self.d.ops.default_vendor_terms_id
            {
                self.commit(|d| {
                    d.ops.default_customer_terms_id = customer_default;
                    d.ops.default_vendor_terms_id = vendor_default;
                    if let Some(days) = d.payment_terms(customer_default).map(|terms| terms.net_days) {
                        d.ops.default_terms = days;
                    }
                    d.log("Default customer and supplier payment terms updated");
                    Ok(())
                });
            }
            ui.horizontal(|ui| {
                ui.add(TextEdit::singleline(&mut self.work.new_terms_name).hint_text("New terms name"));
                ui.add(DragValue::new(&mut self.work.new_terms_days).range(0..=3650).suffix(" days"));
                if ui.button("Add payment terms").clicked() {
                    let name = self.work.new_terms_name.trim().to_string();
                    let days = self.work.new_terms_days;
                    self.commit(|d| {
                        if name.is_empty() || d.ops.payment_terms.iter().any(|terms| terms.name.eq_ignore_ascii_case(&name)) {
                            return Err("Enter a unique payment-terms name".into());
                        }
                        let id = d.ops.payment_terms.iter().map(|terms| terms.id).max().unwrap_or(0) + 1;
                        d.ops.payment_terms.push(PaymentTerms { id, name: name.clone(), net_days: days, active: true });
                        d.log(format!("Payment terms added · {name} · {days} days"));
                        Ok(())
                    });
                    if self.error.is_empty() {
                        self.work.new_terms_name.clear();
                    }
                }
            });
            ui.add(
                DragValue::new(&mut self.settings_invoice_start)
                    .range(1..=99999999)
                    .prefix("First invoice number "),
            );
            ui.checkbox(
                &mut self.settings.cash_round,
                "Round cash receipts to the nearest 5¢ and post the difference separately",
            );
            if ui.button("Save operating defaults").clicked() {
                let cash = self.settings.cash_round;
                let invoice_start = self.settings_invoice_start;
                self.commit(|d| {
                    d.settings.cash_round = cash;
                    d.ops.invoice_start = invoice_start;
                    d.log("Operating defaults updated");
                    Ok(())
                });
            }
            ui.label("Tax rates with effective dates");
            table_export(ui, "tax-rates", || {
                let mut rows = export_header(&["Effective date", "Rate %"]);
                for r in &self.d.ops.rates {
                    rows.push(vec![r.date.clone(), format!("{:.2}", r.bps as f64 / 100.)]);
                }
                rows
            });
            for r in &self.d.ops.rates {
                ui.label(format!("{} · {:.2}%", r.date, r.bps as f64 / 100.));
            }
            ui.horizontal(|ui| {
                date_edit(ui, &mut self.work.rate_date, 110.);
                ui.add(TextEdit::singleline(&mut self.work.rate).desired_width(90.));
                if ui.button("Save effective rate").clicked() {
                    let date = self.work.rate_date.clone();
                    let rate = cents(&self.work.rate);
                    self.commit(|d| {
                        let bps = rate?;
                        if !date_valid(&date) || !(0..=10000).contains(&bps) {
                            return Err("Enter a valid effective date and tax rate".into());
                        }
                        d.ops.rates.retain(|r| r.date != date);
                        d.ops.rates.push(Rate { date, bps });
                        d.log("Effective tax rate added; posted invoices retain their rate");
                        Ok(())
                    });
                }
            });
        });
        ui.add_space(18.);
        card().show(ui, |ui| {
            ui.label(RichText::new("Chart of accounts").size(21.).strong());
            muted(ui, "Manage accounts and reporting classifications in the dedicated accounting workspace.");
            if ui.button("Open chart of accounts").clicked() {
                self.navigate_page(12);
            }
            ui.separator();
            muted(ui, "Set non-customer/vendor opening balances here. Import customer and supplier opening balances in Imports & recovery.");
            account_combo(ui, &self.d, &mut self.work.category, "opening_account", false);
            money_field(ui, "Signed opening balance ($): debit positive, credit negative", &mut self.work.amount);
            date_field(ui, "Opening date", &mut self.work.date);
            field(ui, "Opening balance reference", &mut self.work.memo);
            if ui.button("Post opening balance against opening equity").clicked() {
                let account = self.work.category.clone();
                let amount = cents(&self.work.amount);
                let date = self.work.date.clone();
                let memo = self.work.memo.clone();
                self.commit(|data| data.opening_balance(&account, amount?, &date, &memo));
            }
        });
    }
    pub(super) fn chart_of_accounts_editor(&mut self, ui: &mut Ui) {
        let ledger = self.work.chart_ledger.clone();
        let form = self.work.chart_form.clone();
        if ledger.is_some() || form.is_none() {
            self.period_picker(ui);
            if !date_valid(&self.from) || !date_valid(&self.to) || self.from > self.to {
                muted(ui, "Enter a valid start and end date (YYYY-MM-DD).");
                return;
            }
        }
        let had_transaction = self.work.chart_split.is_some();
        let top = Rect::from_min_size(ui.cursor().min, vec2(1., 1.));
        if let Some(account) = &ledger {
            self.chart_account_ledger(ui, account);
        } else {
            match &form {
                Some(ChartForm::New) => self.chart_new_account(ui),
                Some(ChartForm::Edit(name)) => self.chart_edit_account(ui, name),
                None => self.chart_accounts_table(ui),
            }
        }
        if self.work.chart_ledger != ledger || self.work.chart_form != form
            || (!had_transaction && self.work.chart_split.is_some())
        {
            ui.scroll_to_rect(top, Some(Align::Min));
        }
    }

    fn chart_accounts_table(&mut self, ui: &mut Ui) {
        let through = &self.to;
        let controls_id = ui.make_persistent_id("chart-account-controls");
        let ledger_controls_id = ui.make_persistent_id("chart-ledger-controls");
        let mut controls = ui.data(|d| d.get_temp::<ChartAccountControls>(controls_id)).unwrap_or_default();
        let mut balances = chart_balances(&self.d, &self.from, through);
        let mut rows = Vec::new();
        for account in &self.d.ops.accounts {
            let balance = balances.remove(account.name.as_str()).unwrap_or_default();
            rows.push((account.name.as_str(), Some(account), balance));
        }
        rows.extend(balances.into_iter().map(|(name, balance)| (name, None, balance)));

        card().inner_margin(12).show(ui, |ui| {
            ui.horizontal_wrapped(|ui| {
                ui.label(RichText::new("Accounts").size(19.).strong());
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if primary(ui, "+ New account").clicked() {
                        self.work.chart_form = Some(ChartForm::New);
                    }
                });
            });
            muted(ui, &format!("Net change: {} to {through} · Ending balance: through {through} · Debit positive, credit negative", self.from));
            ui.add_space(6.);
            ui.horizontal_wrapped(|ui| {
                for (index, filter) in controls.filters.iter_mut().enumerate() {
                    let col = index + 1;
                    let options: BTreeSet<_> = rows.iter()
                        .map(|&(name, account, _)| chart_account_text(name, account, col)).collect();
                    let title = CHART_ACCOUNT_HEADERS[col];
                    ComboBox::from_id_salt(("chart-account-filter", col))
                        .selected_text(filter.as_ref().map_or_else(|| title.to_owned(), |value| format!("{title}: {value}")))
                        .show_ui(ui, |ui| {
                            ui.selectable_value(filter, None, "All");
                            for option in options {
                                ui.selectable_value(filter, Some(option.to_owned()), option);
                            }
                        });
                }
                if controls.filters.iter().any(Option::is_some) && ui.small_button("Clear filters").clicked() {
                    controls.filters = Default::default();
                }
                if controls.sort.is_some() && ui.small_button("Reset sort").clicked() {
                    controls.sort = None;
                }
            });
            let total = rows.len();
            chart_prepare_accounts(&mut rows, &self.search, &controls);
            muted(ui, &format!("{} of {total} shown · Headers sort within sections", rows.len()));
            if rows.is_empty() {
                muted(ui, if total == 0 {
                    "No accounts in this chart."
                } else {
                    "No accounts match the search and filters."
                });
                return;
            }

            table_export(ui, "chart-of-accounts", || chart_export_accounts(&rows, &self.from, through));
            ScrollArea::horizontal().id_salt("chart_accounts_table").show(ui, |ui| {
                ui.spacing_mut().item_spacing.y = 0.;
                let widths = [210., 106., 76., 136., 88., 76., 108., 142., 62.];
                chart_sort_header(ui, &widths, CHART_ACCOUNT_HEADERS, &[6, 7, 8], 8, &mut controls.sort);

                let mut section = None;
                for (index, (name, account, (change, balance))) in rows.into_iter().enumerate() {
                    let group = account.map_or(5, |account| chart_account_group(account).0);
                    if section != Some(group) {
                        chart_table_row(ui, &[widths.iter().sum()], &[], Some(chart_section_fill()), |_, ui| {
                            ui.label(RichText::new(CHART_SECTIONS[group]).strong().color(ink()));
                        });
                        section = Some(group);
                    }
                    let draft = account.is_some() && self.work.chart_drafts.contains_key(name);
                    ui.push_id(("chart_account", name), |ui| {
                        chart_table_row(ui, &widths, &[6, 7, 8], chart_stripe(index), |col, ui| {
                            let open = match col {
                                 0 => chart_table_link(ui, name).on_hover_text(format!("View ledger: {name}")).clicked(),
                                 1..=5 => {
                                     chart_table_text(ui, chart_account_text(name, account, col));
                                     false
                                 }
                                 6 => chart_table_link(ui, RichText::new(money(change)).monospace())
                                    .on_hover_text("View account ledger for the selected period").clicked(),
                                 7 => chart_table_link(ui, RichText::new(money(balance)).monospace())
                                    .on_hover_text(format!("View all transactions making up the balance through {through}")).clicked(),
                                _ => {
                                    if account.is_some() && ui.small_button(if draft { "Draft" } else { "Edit" })
                                        .on_hover_text(if draft { "Resume unsaved changes" } else { "Edit account" }).clicked()
                                    {
                                        self.work.chart_form = Some(ChartForm::Edit(name.to_owned()));
                                    }
                                    false
                                }
                            };
                            if open {
                                self.work.chart_ledger = Some(name.to_owned());
                                 self.work.chart_ledger_through = col == 7;
                                 self.work.chart_split = None;
                                 ui.data_mut(|d| d.remove::<ChartLedgerControls>(ledger_controls_id));
                            }
                        });
                    });
                }
            });
            ui.add_space(6.);
            muted(ui, "Select an account name or Net Change to open its ledger for the selected period, or a Balance at End Date to see every transaction that makes up that balance. Invoice category mappings affect new invoice lines only.");
        });
        ui.data_mut(|d| d.insert_temp(controls_id, controls));
    }

    fn chart_new_account(&mut self, ui: &mut Ui) {
        if ui.button("Back to accounts").clicked() {
            self.work.chart_form = None;
            return;
        }
        ui.add_space(6.);
        card().show(ui, |ui| {
            ui.label(RichText::new("New account").size(19.).strong());
            muted(ui, "New accounts are active and start with no posted balance.");
            ui.add_space(6.);
            chart_name_field(ui, &mut self.work.new_account);
            muted(ui, "Account type");
            chart_kind_combo(ui, "account_kind", &mut self.work.new_account_kind);
            if self.work.new_account_kind == "Revenue" {
                muted(ui, "Invoice revenue category");
                chart_sales_combo(ui, "new_account_sales_category", &mut self.work.new_account_category);
            }
            if self.work.new_account_kind == "Asset" {
                ui.checkbox(&mut self.work.new_account_cash, "Cash / bank asset");
            }
            ui.add_space(6.);
            if primary(ui, "Create account").clicked() {
                self.create_chart_account();
            }
        });
    }

    fn create_chart_account(&mut self) {
        let classification = match self.work.new_account_kind.as_str() {
            "Revenue" => "Revenue",
            "Expense" => "SG&A",
            _ => "Other",
        };
        let account = Account {
            name: self.work.new_account.trim().into(),
            kind: self.work.new_account_kind.clone(),
            cash: self.work.new_account_kind == "Asset" && self.work.new_account_cash,
            active: true,
            reporting_class: classification.into(),
            sales_category: if self.work.new_account_kind == "Revenue" {
                self.work.new_account_category.clone()
            } else {
                String::new()
            },
        };
        self.commit(|data| {
            if account.name.is_empty()
                || data.ops.accounts.iter().any(|existing| existing.name == account.name)
            {
                return Err("Choose a unique account name".into());
            }
            if account.kind == "Revenue"
                && !account.sales_category.is_empty()
                && data.ops.accounts.iter().any(|existing| {
                    existing.kind == "Revenue" && existing.active && existing.sales_category == account.sales_category
                })
            {
                return Err("Only one active revenue account can own each invoice category".into());
            }
            data.ops.accounts.push(account);
            data.log("Account added to chart");
            Ok(())
        });
        if self.error.is_empty() {
            self.work.new_account.clear();
            self.work.new_account_category.clear();
            self.work.new_account_cash = false;
            self.work.chart_form = None;
        }
    }

    fn chart_edit_account(&mut self, ui: &mut Ui, old_name: &str) {
        let Some(saved) = self.d.ops.accounts.iter().find(|a| a.name == old_name).cloned() else {
            self.work.chart_form = None;
            return;
        };
        let mut draft = self.work.chart_drafts.get(old_name).cloned().unwrap_or_else(|| saved.clone());
        let (mut save, mut discard, mut close) = (false, false, false);
        ui.push_id(("chart_edit_account", old_name), |ui| {
            card().show(ui, |ui| {
                ui.label(RichText::new(format!("Edit {old_name}")).size(19.).strong());
                muted(ui, "Changes are applied to the chart only after saving.");
                ui.add_space(6.);
                if Data::chart_name_is_fixed(old_name) {
                    muted(ui, "This system account name is required for automatic posting or reporting.");
                } else {
                    chart_name_field(ui, &mut draft.name);
                }
                muted(ui, "Account type");
                chart_kind_combo(ui, "kind", &mut draft.kind);
                muted(ui, "Reporting class");
                ComboBox::from_id_salt("class")
                    .width(114.)
                    .selected_text(draft.reporting_class())
                    .show_ui(ui, |ui| {
                        for class in ["Revenue", "COGS", "SG&A", "Other"] {
                            ui.selectable_value(&mut draft.reporting_class, class.into(), class);
                        }
                    });
                if draft.kind == "Revenue" {
                    muted(ui, "Invoice revenue category");
                    chart_sales_combo(ui, "sales", &mut draft.sales_category);
                }
                ui.horizontal_wrapped(|ui| {
                    ui.checkbox(&mut draft.active, "Active");
                    if draft.kind == "Asset" || draft.cash {
                        ui.checkbox(&mut draft.cash, "Cash / bank asset");
                    }
                });
                ui.add_space(6.);
                let changed = chart_account_changed(&saved, &draft);
                ui.horizontal_wrapped(|ui| {
                    ui.add_enabled_ui(changed, |ui| save = primary(ui, "Save changes").clicked());
                    close = ui.button(if changed { "Keep draft" } else { "Back to accounts" }).clicked();
                    if changed {
                        discard = ui.button("Discard changes").clicked();
                    }
                });
            });
        });
        if discard || !chart_account_changed(&saved, &draft) {
            self.work.chart_drafts.remove(old_name);
        } else {
            self.work.chart_drafts.insert(old_name.to_owned(), draft.clone());
        }
        if save {
            self.save_chart_account(old_name, draft);
            close = self.error.is_empty();
        }
        if discard || close {
            self.work.chart_form = None;
            self.error.clear();
        }
    }

    fn save_chart_account(&mut self, old_name: &str, mut account: Account) {
        account.name = account.name.trim().to_string();
        if account.kind != "Revenue" {
            account.sales_category.clear();
        }
        let new_name = account.name.clone();
        self.commit(|data| {
            let index = data.ops.accounts.iter().position(|account| account.name == old_name)
                .ok_or("Account no longer exists")?;
            if account.cash && account.kind != "Asset" {
                return Err("Only assets can be cash or bank accounts".into());
            }
            if account.kind == "Revenue"
                && account.active
                && !account.sales_category.is_empty()
                && data.ops.accounts.iter().any(|other| {
                    other.name != old_name && other.kind == "Revenue" && other.active
                        && other.sales_category == account.sales_category
                })
            {
                return Err("Only one active revenue account can own each invoice category".into());
            }
            data.rename_account(old_name, &new_name)?;
            if account.reporting_class.is_empty() && account.kind == data.ops.accounts[index].kind {
                account.reporting_class = data.ops.accounts[index].reporting_class.clone();
            }
            data.ops.accounts[index] = account;
            data.log(format!("Chart of accounts updated: {new_name}"));
            Ok(())
        });
        if self.error.is_empty() {
            self.work.chart_drafts.remove(old_name);
            for selection in [&mut self.work.account, &mut self.work.other_account, &mut self.work.category] {
                if selection == old_name {
                    *selection = new_name.clone();
                }
            }
        }
    }

    fn chart_account_ledger(&mut self, ui: &mut Ui, account: &str) {
        let through = self.work.chart_ledger_through;
        if ui.button("Back to accounts").clicked() {
            self.work.chart_ledger = None;
            self.work.chart_ledger_through = false;
            self.work.chart_split = None;
            return;
        }
        ui.heading(format!("{account} ledger"));
        let balance = self.d.account(account, "0000", &self.to);
        if through {
            muted(ui, &format!("All transactions through {} · Balance: {} · Debit positive, credit negative", self.to, money(balance)));
        } else {
            let change = self.d.account(account, &self.from, &self.to);
            muted(ui, &format!("Net change: {} · Balance through {}: {} · Debit positive, credit negative", money(change), self.to, money(balance)));
        }

        let from = if through { "0000" } else { self.from.as_str() };
        let mut rows = chart_ledger_rows(&self.d, account, from, &self.to);
        if let Some((index, split)) = self.work.chart_split {
            if let Some(entry) = self.d.journal.get(index).filter(|entry| {
                split < entry.splits.len() && rows.iter().any(|&(row, _)| row == index)
            }) {
                let entry = entry.clone();
                card().show(ui, |ui| {
                    ui.horizontal_wrapped(|ui| {
                        ui.heading(&entry.reference);
                        muted(ui, &format!("{} · {}", entry.date, entry.journal));
                        if ui.small_button("Open Transaction").clicked() {
                            self.open_journal_source(index);
                        }
                        if ui.small_button("Close transaction").clicked() {
                            self.work.chart_split = None;
                        }
                    });
                    if !entry.memo.is_empty() {
                        ui.label(&entry.memo);
                    }
                    table_export(ui, "chart-transaction-splits", || {
                        chart_export_rows(&self.d, (0..entry.splits.len()).map(|i| (index, i)))
                    });
                    ScrollArea::horizontal().id_salt("chart_transaction_splits").show(ui, |ui| {
                        ui.spacing_mut().item_spacing.y = 0.;
                        let mut widths = [52., 180., 108., 108.];
                        chart_fill_width(ui, &mut widths, 1);
                        chart_table_header(ui, &widths, ["Split", "Account", "Debit", "Credit"], &[2, 3]);
                        for (i, (name, amount)) in entry.splits.iter().enumerate() {
                            let fill = if i == split { Some(chart_section_fill()) } else { chart_stripe(i) };
                            chart_table_row(ui, &widths, &[2, 3], fill, |col, ui| match col {
                                0 => {
                                    if ui.selectable_label(i == split, (i + 1).to_string()).clicked() {
                                        self.work.chart_split = Some((index, i));
                                    }
                                }
                                1 => chart_table_text(ui, name),
                                _ => chart_debit_credit(ui, *amount, col == 3),
                            });
                        }
                    });
                    self.ledger_source_details_for_split(ui, index, self.work.chart_split.map(|(_, split)| split));
                });
            } else {
                self.work.chart_split = None;
            }
        }

        if rows.is_empty() {
            muted(ui, if through {
                "No journal entries are posted to this account through the end date."
            } else {
                "No journal entries are posted to this account in the selected period."
            });
            return;
        }
        muted(ui, "Select a reference to inspect the posted transaction and its source.");
        let controls_id = ui.make_persistent_id("chart-ledger-controls");
        let mut controls = ui.data(|d| d.get_temp::<ChartLedgerControls>(controls_id)).unwrap_or_default();
        card().inner_margin(12).show(ui, |ui| {
            ui.horizontal_wrapped(|ui| {
                ui.add(TextEdit::singleline(&mut controls.filter).id_salt("chart-ledger-filter")
                    .hint_text("Filter ledger rows").desired_width(190.))
                    .on_hover_text("Filter by date, reference, journal, or memo.");
                if !controls.filter.is_empty() && ui.small_button("Clear filter").clicked() {
                    controls.filter.clear();
                }
            });
            let total = rows.len();
            chart_prepare_ledger(&self.d, &mut rows, &controls);
            if !controls.filter.trim().is_empty() {
                let visible_net: i64 = rows.iter().map(|&(index, split)| self.d.journal[index].splits[split].1).sum();
                muted(ui, &format!("{} of {total} splits shown · Net of shown splits: {} · Ledger totals above include hidden splits",
                    rows.len(), money(visible_net)));
            }
            if rows.is_empty() {
                muted(ui, "No ledger rows match the filter.");
                return;
            }
            table_export(ui, "chart-account-ledger", || chart_export_rows(&self.d, rows.iter().copied()));
            ScrollArea::horizontal().id_salt(("chart_ledger", account)).show(ui, |ui| {
                ui.spacing_mut().item_spacing.y = 0.;
                let mut widths = [100., 146., 160., 108., 108.];
                chart_fill_width(ui, &mut widths, 2);
                chart_sort_header(ui, &widths, ["Date", "Reference", "Journal / memo", "Debit", "Credit"], &[3, 4], 5, &mut controls.sort);
                for (row, (index, split)) in rows.into_iter().enumerate() {
                    ui.push_id((index, split), |ui| {
                        let entry = &self.d.journal[index];
                        let reference = chart_ledger_reference(entry);
                        chart_table_row(ui, &widths, &[3, 4], chart_stripe(row), |col, ui| match col {
                            0 => chart_table_text(ui, &entry.date),
                            1 => {
                                let label = format!("{reference} · #{}", split + 1);
                                if chart_table_link(ui, &label).on_hover_text(label).clicked() {
                                    self.work.chart_split = Some((index, split));
                                }
                            }
                            2 => chart_table_text(ui, &format!("{} · {}", entry.journal, entry.memo)),
                            _ => chart_debit_credit(ui, entry.splits[split].1, col == 4),
                        });
                    });
                }
            });
        });
        ui.data_mut(|d| d.insert_temp(controls_id, controls));
    }

    pub(super) fn ledger_source_details(&self, ui: &mut Ui, index: usize) -> Option<crate::records::Target> {
        self.render_ledger_source_details(ui, index, None)
    }

    fn ledger_source_details_for_split(&mut self, ui: &mut Ui, index: usize, split: Option<usize>) {
        if let Some(target) = self.render_ledger_source_details(ui, index, split) {
            self.open_record(target, false);
        }
    }

    fn render_ledger_source_details(&self, ui: &mut Ui, index: usize, split: Option<usize>) -> Option<crate::records::Target> {
        use crate::records::{self, Target};

        let Some(source) = records::source(&self.d, index) else {
            muted(ui, "No linked source document for this journal entry.");
            return None;
        };
        let document = chart_source_document(&self.d, &source);
        let mut open = None;
        ui.horizontal_wrapped(|ui| {
            let label = match source {
                Target::Document(_) => "Open source invoice",
                Target::Expense(_) => "Open source purchase",
                _ => "Open source record",
            };
            if ui.link(label).clicked() {
                open = Some(source.clone());
            }
            if let Some(document) = document.as_ref().filter(|document| **document != source) {
                let label = match document {
                    Target::Document(_) => "Open related invoice",
                    _ => "Open related purchase",
                };
                if ui.link(label).clicked() {
                    open = Some(document.clone());
                }
            }
        });
        match document {
            Some(Target::Document(id)) => {
                if let Some((invoice, historical)) = chart_source_invoice(&self.d, index, id) {
                    if !invoice.lines.is_empty() {
                        muted(ui, if historical {
                            "Invoice lines at posting"
                        } else {
                            "Current invoice lines"
                        });
                        for (i, line) in invoice.lines.iter().enumerate() {
                            ui.label(format!("{}. {} · {} × {} · {}",
                                i + 1, line.description, line.qty, money(line.price), money(line.net())));
                        }
                    } else {
                        muted(ui, "No invoice lines available.");
                    }
                }
            }
            Some(Target::Expense(id)) => {
                let mut lines = self.d.ops.purchase_lines.iter().filter(|line| line.expense == id).peekable();
                if lines.peek().is_none() {
                    if let Some(expense) = self.d.expenses.iter().find(|expense| expense.id == id) {
                        muted(ui, "Purchase recorded without separate lines");
                        ui.label(format!("{} · {}", expense.memo, money(expense.net)));
                    }
                }
                let matched = split.filter(|split| chart_purchase_split_matches(&self.d, index, *split, id));
                for (i, line) in lines.enumerate() {
                    if i == 0 {
                        muted(ui, "Linked purchase lines (before tax)");
                    }
                    let text = format!("{}. {} · {} · {}", i + 1, line.description, line.category, money(line.net));
                    if matched == Some(i) {
                        ui.label(RichText::new(format!("{text} · Selected split")).strong());
                    } else {
                        ui.label(text);
                    }
                }
            }
            _ => {}
        }
        open
    }

    fn shared_access(&mut self, ui: &mut Ui) {
        card().show(ui,|ui|{ui.label(RichText::new("Private network companion").size(21.).strong());ui.label("Open invoices, PDFs, customer vehicles, and balances on another shop computer or phone. This companion is read-only; transaction entry stays in the desktop app. The access link is private and changes when sharing restarts.");ui.add(DragValue::new(&mut self.work.share_port).range(1024..=65535).prefix("Local port "));if self.work.share.is_none(){if primary(ui,"Start private local companion").clicked(){match SharedViewer::start(self.d.clone(),self.work.share_port,self.output()){Ok(s)=>self.work.share=Some(s),Err(e)=>self.error=e}}}else{let s=self.work.share.as_ref().unwrap();let url=format!("http://{}:{}/?key={}",local_address(),s.port,s.token);ui.horizontal(|ui|{ui.add(TextEdit::singleline(&mut url.clone()).desired_width(650.));if ui.button("Copy link").clicked(){ui.ctx().copy_text(url.clone());}});if ui.button("Stop sharing").clicked(){self.work.share=None;}}});
    }
    pub(super) fn extended_modal(&mut self, ctx: &Context) -> bool {
        let mode = self.dialog.clone();
        if ![
            "companies",
            "print",
            "email",
            "statement",
            "money",
            "purchase_detail",
            "vendor",
            "recurring",
            "asset",
            "transfer",
            "bank_match",
            "interest_edit",
            "tax_adjust",
        ]
        .contains(&mode.as_str())
        {
            return false;
        }
        let mut open = true;
        self.popup_window(
            ctx,
            match mode.as_str() {
                "companies" => "Companies",
                "print" => "Print & PDF",
                "email" => "Email document",
                "statement" => "Customer statement",
                "money" => "Record transaction",
                "purchase_detail" => "Purchase details",
                "vendor" => "Supplier",
                "recurring" => "Recurring expense",
                "asset" => "Fixed asset",
                "transfer" => "Transfer",
                "bank_match" => "Match bank transaction",
                "interest_edit" => "Interest change",
                _ => "HST adjustment",
            },
            "operation_modal",
        )
        .open(&mut open)
        .show(ctx, |ui| {
            self.popup_controls(ui);
            ScrollArea::both()
                .id_salt((
                    "operation_scroll",
                    self.active_tab_id(),
                    mode.clone(),
                    self.popup_fullscreen,
                ))
                .max_height(ctx.screen_rect().height() - 130.)
                .auto_shrink([false, true])
                .show(ui, |ui| {
                    match mode.as_str() {
                        "companies" => self.company_controls(ui),
                        "print" => self.print_form(ui),
                        "email" => self.email_form(ui),
                        "statement" => self.statement_form(ui),
                        "money" => self.money_form(ui),
                        "purchase_detail" => self.purchase_detail(ui),
                        "vendor" => self.vendor_form(ui),
                        "recurring" => self.recurring_form(ui),
                        "asset" => self.asset_form(ui),
                        "transfer" => self.transfer_form(ui),
                        "bank_match" => self.bank_match_form(ui),
                        "interest_edit" => self.interest_edit(ui),
                        _ => self.tax_adjust_form(ui),
                    }
                    if !self.d.settings.lock_date.is_empty() {
                        ui.checkbox(
                            &mut self.unlock,
                            "Allow an entry in a closed period (audited)",
                        );
                    }
                    if !self.work.busy.is_empty() {
                        ui.spinner();
                        ui.label(&self.work.busy);
                    }
                    if !self.error.is_empty() {
                        ui.colored_label(error_color(), &self.error);
                    }
                    if !self.notice.is_empty() {
                        muted(ui, &self.notice);
                    }
                });
        });
        if !open {
            self.dialog.clear();
            self.error.clear();
        }
        true
    }

    pub(super) fn operation_full_page(&mut self, ui: &mut Ui) {
        let mode = self.dialog.clone();
        self.popup_width(ui, 760.);
        match mode.as_str() {
            "companies" => self.company_controls(ui),
            "print" => self.print_form(ui),
            "email" => self.email_form(ui),
            "statement" => self.statement_form(ui),
            "money" => self.money_form(ui),
            "recurring" => self.recurring_form(ui),
            "asset" => self.asset_form(ui),
            "transfer" => self.transfer_form(ui),
            "bank_match" => self.bank_match_form(ui),
            "interest_edit" => self.interest_edit(ui),
            "tax_adjust" => self.tax_adjust_form(ui),
            _ => {}
        }
        if !self.d.settings.lock_date.is_empty() {
            ui.checkbox(&mut self.unlock, "Allow an entry in a closed period (audited)");
        }
        if !self.work.busy.is_empty() {
            ui.spinner();
            ui.label(&self.work.busy);
        }
        if !self.error.is_empty() {
            ui.colored_label(error_color(), &self.error);
        }
        if !self.notice.is_empty() {
            muted(ui, &self.notice);
        }
    }
}
const CHART_SECTIONS: [&str; 6] = [
    "Balance sheet",
    "Revenue",
    "Expense: COGS",
    "Expense: SG&A",
    "Other expenses",
    "Unclassified",
];

const CHART_ACCOUNT_HEADERS: [&str; 9] = [
    "Account", "Type", "Class", "Invoice category", "Cash / bank", "Status", "Net Change", "Balance at End Date", "Action",
];

#[derive(Clone, Copy)]
struct ChartSort {
    column: usize,
    descending: bool,
}

#[derive(Clone, Default)]
struct ChartAccountControls {
    filters: [Option<String>; 5],
    sort: Option<ChartSort>,
}

#[derive(Clone)]
struct ChartLedgerControls {
    filter: String,
    sort: Option<ChartSort>,
}

impl Default for ChartLedgerControls {
    fn default() -> Self {
        Self { filter: String::new(), sort: Some(ChartSort { column: 0, descending: true }) }
    }
}

fn chart_section_fill() -> Color32 { pale_color() }

fn chart_stripe(index: usize) -> Option<Color32> {
    (index % 2 == 0).then_some(bg_color())
}

fn chart_fill_width(ui: &Ui, widths: &mut [f32], flex: usize) {
    widths[flex] += (ui.available_width() - widths.iter().sum::<f32>()).max(0.);
}

pub(super) fn chart_table_row(
    ui: &mut Ui,
    widths: &[f32],
    right_aligned: &[usize],
    fill: Option<Color32>,
    mut cell: impl FnMut(usize, &mut Ui),
) {
    let height = 25.;
    let (row, _) = ui.allocate_exact_size(vec2(widths.iter().sum(), height), Sense::hover());
    if !ui.is_rect_visible(row) {
        return;
    }
    if let Some(fill) = fill {
        ui.painter().rect_filled(row, 0., fill);
    }
    let mut left = row.left();
    for (col, &width) in widths.iter().enumerate() {
        let rect = Rect::from_min_size(pos2(left + 6., row.top()), vec2(width - 12., height));
        let layout = if right_aligned.contains(&col) {
            Layout::right_to_left(Align::Center)
        } else {
            Layout::left_to_right(Align::Center)
        };
        let mut child = ui.new_child(UiBuilder::new().max_rect(rect).layout(layout));
        child.spacing_mut().interact_size.y = 20.;
        child.set_clip_rect(ui.clip_rect().intersect(rect));
        cell(col, &mut child);
        left += width;
    }
}

fn chart_table_header<const N: usize>(ui: &mut Ui, widths: &[f32; N], labels: [&str; N], right: &[usize]) {
    chart_table_row(ui, widths, right, Some(border_color()), |col, ui| {
        ui.add(Label::new(RichText::new(labels[col]).color(ink()).size(12.).strong()).truncate());
    });
}

fn chart_sort_header<const N: usize>(
    ui: &mut Ui, widths: &[f32; N], labels: [&str; N], right: &[usize], sortable: usize, sort: &mut Option<ChartSort>,
) {
    chart_table_row(ui, widths, right, Some(border_color()), |col, ui| {
        let active = sort.filter(|s| s.column == col);
        let title = match active {
            Some(s) => {
                let arrow = if s.descending { "↓" } else { "↑" };
                if right.contains(&col) { format!("{arrow} {}", labels[col]) } else { format!("{} {arrow}", labels[col]) }
            }
            None => labels[col].to_owned(),
        };
        let label = Label::new(RichText::new(title).color(ink()).size(12.).strong()).truncate();
        if col >= sortable {
            ui.add(label);
        } else {
            let descending = active.is_some_and(|s| !s.descending);
            if ui.add(label.sense(Sense::click())).on_hover_cursor(CursorIcon::PointingHand)
                .on_hover_text(if descending { "Sort descending" } else { "Sort ascending" }).clicked()
            {
                *sort = Some(ChartSort { column: col, descending });
                ui.ctx().request_repaint();
            }
        }
    });
}

type ChartAccountRow<'a> = (&'a str, Option<&'a Account>, (i64, i64));

fn chart_account_text<'a>(name: &'a str, account: Option<&'a Account>, column: usize) -> &'a str {
    match column {
        0 => name,
        1 => account.map_or("Unclassified", |a| &a.kind),
        2 => account.map_or("—", Account::reporting_class),
        3 => account.filter(|a| a.kind == "Revenue").map_or("—", |a| chart_sales_label(&a.sales_category)),
        4 => if account.is_some_and(|a| a.cash) { "Yes" } else { "—" },
        5 => account.map_or("Unlisted", |a| if a.active { "Active" } else { "Inactive" }),
        _ => unreachable!(),
    }
}

fn chart_prepare_accounts(rows: &mut Vec<ChartAccountRow<'_>>, search: &str, controls: &ChartAccountControls) {
    rows.retain(|&(name, account, _)| {
        crate::estimates::text_matches(search, name) && controls.filters.iter().enumerate().all(|(index, filter)| {
            filter.as_ref().is_none_or(|value| value == chart_account_text(name, account, index + 1))
        })
    });
    let group = |account: Option<&Account>| account.map_or((5, 0), chart_account_group);
    rows.sort_by_cached_key(|&(name, account, _)| (group(account), name.to_lowercase(), name));
    if let Some(sort) = controls.sort {
        let ordered = |ord: std::cmp::Ordering| if sort.descending { ord.reverse() } else { ord };
        match sort.column {
            6 | 7 => rows.sort_by(|&(_, a, (change_a, balance_a)), &(_, b, (change_b, balance_b))| {
                group(a).0.cmp(&group(b).0).then_with(|| ordered(if sort.column == 6 {
                    change_a.cmp(&change_b)
                } else {
                    balance_a.cmp(&balance_b)
                }))
            }),
            col if sort.descending => rows.sort_by_cached_key(|&(name, account, _)| {
                (group(account).0, std::cmp::Reverse(chart_account_text(name, account, col).to_lowercase()))
            }),
            col => rows.sort_by_cached_key(|&(name, account, _)| {
                (group(account).0, chart_account_text(name, account, col).to_lowercase())
            }),
        }
    }
}

fn chart_export_accounts(rows: &[ChartAccountRow<'_>], from: &str, to: &str) -> Vec<Vec<String>> {
    let mut out = export_header(&["Account", "Type", "Class", "Invoice category", "Cash / bank",
        "Status", "Net Change", "Balance at End Date", "Start date", "End date"]);
    for &(name, account, (change, balance)) in rows {
        out.push(vec![name.into(), chart_account_text(name, account, 1).into(),
            account.map_or("", Account::reporting_class).into(),
            account.filter(|a| a.kind == "Revenue").map_or("", |a| chart_sales_label(&a.sales_category)).into(),
            account.map_or("", |a| if a.cash { "Yes" } else { "No" }).into(),
            chart_account_text(name, account, 5).into(), decimal(change), decimal(balance), from.into(), to.into()]);
    }
    out
}

fn chart_table_text(ui: &mut Ui, value: &str) {
    ui.add(Label::new(RichText::new(value).size(13.)).truncate());
}

fn chart_table_link(ui: &mut Ui, text: impl Into<RichText>) -> Response {
    ui.add(Label::new(text.into().color(accent()).size(13.).underline()).truncate().sense(Sense::click()))
        .on_hover_cursor(CursorIcon::PointingHand)
}

fn chart_balances<'a>(data: &'a Data, from: &str, through: &str) -> BTreeMap<&'a str, (i64, i64)> {
    let mut balances: BTreeMap<&str, (i64, i64)> = BTreeMap::new();
    for entry in &data.journal {
        let through_end = entry.date.as_str() >= "0000" && entry.date.as_str() <= through;
        for (name, amount) in &entry.splits {
            let (change, balance) = balances.entry(name.as_str()).or_default();
            if through_end {
                *balance += amount;
                if entry.date.as_str() >= from {
                    *change += amount;
                }
            }
        }
    }
    balances
}

fn chart_name_field(ui: &mut Ui, name: &mut String) {
    muted(ui, "Account name");
    ui.add(TextEdit::singleline(name).id_salt("name").desired_width(ui.available_width().min(360.)));
}

fn chart_kind_combo(ui: &mut Ui, id: &str, value: &mut String) {
    ComboBox::from_id_salt(id).width(114.).selected_text(value.as_str()).show_ui(ui, |ui| {
        for kind in ["Asset", "Contra asset", "Liability", "Equity", "Revenue", "Expense"] {
            ui.selectable_value(value, kind.into(), kind);
        }
    });
}

const CHART_SALES_CATEGORIES: [(&str, &str); 5] = [
    ("", "Unassigned"),
    ("All", "All sales (fallback)"),
    ("Labour", "Labour"),
    ("Parts", "Parts"),
    ("Fees", "Fees"),
];

fn chart_sales_label(value: &str) -> &str {
    CHART_SALES_CATEGORIES.iter().find(|(key, _)| *key == value).map_or(value, |(_, label)| *label)
}

fn chart_sales_combo(ui: &mut Ui, id: &str, value: &mut String) {
    ComboBox::from_id_salt(id).width(140.).selected_text(chart_sales_label(value)).show_ui(ui, |ui| {
        for (key, label) in CHART_SALES_CATEGORIES {
            ui.selectable_value(value, key.into(), label);
        }
    });
}

fn chart_account_group(account: &Account) -> (usize, usize) {
    match account.kind.as_str() {
        "Asset" => (0, 0),
        "Contra asset" => (0, 1),
        "Liability" => (0, 2),
        "Equity" => (0, 3),
        "Revenue" => (1, 0),
        "Expense" => match account.reporting_class() {
            "COGS" => (2, 0),
            "SG&A" => (3, 0),
            _ => (4, 0),
        },
        _ => (5, 0),
    }
}

fn chart_account_changed(saved: &Account, draft: &Account) -> bool {
    saved.name != draft.name || saved.kind != draft.kind || saved.active != draft.active
        || saved.cash != draft.cash || saved.reporting_class != draft.reporting_class
        || saved.sales_category != draft.sales_category
}

fn chart_ledger_rows(data: &Data, account: &str, from: &str, through: &str) -> Vec<(usize, usize)> {
    let mut rows = Vec::new();
    for (index, entry) in data.journal.iter().enumerate() {
        if entry.date.as_str() < from || entry.date.as_str() > through {
            continue;
        }
        for (split, (name, amount)) in entry.splits.iter().enumerate() {
            if name == account && *amount != 0 {
                rows.push((index, split));
            }
        }
    }
    rows.sort_by(|&(a, a_split), &(b, b_split)| {
        data.journal[b].date.cmp(&data.journal[a].date)
            .then_with(|| b.cmp(&a))
            .then_with(|| a_split.cmp(&b_split))
    });
    rows
}

fn chart_ledger_reference(entry: &Entry) -> &str {
    if entry.reference.is_empty() { "Journal entry" } else { &entry.reference }
}

fn chart_prepare_ledger(data: &Data, rows: &mut Vec<(usize, usize)>, controls: &ChartLedgerControls) {
    if !controls.filter.trim().is_empty() {
        rows.retain(|&(index, _)| {
            let entry = &data.journal[index];
            crate::estimates::text_matches(&controls.filter, &format!("{} {} {} {}",
                entry.date, chart_ledger_reference(entry), entry.journal, entry.memo))
        });
    }
    let Some(sort) = controls.sort else { return };
    let ordered = |ord: std::cmp::Ordering| if sort.descending { ord.reverse() } else { ord };
    match sort.column {
        1 | 2 => {
            let key = |&(index, _): &(usize, usize)| {
                let entry = &data.journal[index];
                if sort.column == 1 { chart_ledger_reference(entry).to_lowercase() }
                else { format!("{} · {}", entry.journal, entry.memo).to_lowercase() }
            };
            if sort.descending { rows.sort_by_cached_key(|row| std::cmp::Reverse(key(row))); }
            else { rows.sort_by_cached_key(key); }
        }
        3 | 4 => {
            let key = |(index, split): (usize, usize)| {
                let amount = data.journal[index].splits[split].1;
                if sort.column == 3 { amount.max(0) as u64 }
                else { amount.min(0).unsigned_abs() }
            };
            rows.sort_by(|&a, &b| ordered(key(a).cmp(&key(b))));
        }
        0 if !sort.descending => rows.sort_by(|&(a, _), &(b, _)| data.journal[a].date.cmp(&data.journal[b].date)),
        _ => {} // Rows arrive newest-first; sort ties retain posting order within each day.
    }
}

fn export_header(labels: &[&str]) -> Vec<Vec<String>> {
    vec![labels.iter().map(|label| label.to_string()).collect()]
}

fn wage_summary_export(summary: &WageSummary<'_>, from: &str, through: &str) -> Vec<Vec<String>> {
    let mut rows = vec![headers(["Row", "Employee", "From", "Through", "Payroll run", "Gross pay", "Regular wages", "Bonus", "Deductions", "Net pay"])];
    let mut append = |kind: &str, name: &str, from: &str, through: &str, reference: &str, totals: [i64; 5]| {
        let mut row = [kind, name, from, through, reference].map(str::to_owned).to_vec();
        row.extend(totals.map(decimal));
        rows.push(row);
    };
    append("Report total", "", from, through, "", summary.totals);
    for (&name, wages) in &summary.employees {
        append("Employee total", name, from, through, "", wages.totals);
        for (&(date, reference, _), &totals) in wages.periods.iter().rev() {
            append("Pay period", name, date, date, reference, totals);
        }
    }
    rows
}

fn chart_export_rows(data: &Data, splits: impl Iterator<Item = (usize, usize)>) -> Vec<Vec<String>> {
    let mut rows = export_header(&["Date", "Reference", "Journal", "Memo", "Split", "Account", "Debit", "Credit"]);
    for (index, split) in splits {
        let entry = &data.journal[index];
        let (account, amount) = &entry.splits[split];
        rows.push(vec![entry.date.clone(), entry.reference.clone(), entry.journal.clone(), entry.memo.clone(),
            (split + 1).to_string(), account.clone(),
            if *amount > 0 { decimal(*amount) } else { String::new() },
            if *amount < 0 { decimal(*amount).trim_start_matches('-').to_string() } else { String::new() }]);
    }
    rows
}

fn chart_debit_credit(ui: &mut Ui, amount: i64, credit: bool) {
    if (credit && amount < 0) || (!credit && amount > 0) {
        ui.add(Label::new(RichText::new(money(amount.saturating_abs())).size(13.).monospace()).truncate());
    }
}

fn chart_source_document(data: &Data, source: &crate::records::Target) -> Option<crate::records::Target> {
    use crate::records::Target;

    match source {
        Target::Document(_) | Target::Expense(_) => Some(source.clone()),
        Target::Stored(group, key) => {
            let id: u64 = key.strip_prefix("id:")?.parse().ok()?;
            match group.as_str() {
                "ops.invoice_corrections" => data.ops.invoice_corrections.iter()
                    .find(|correction| correction.id == id)
                    .map(|correction| Target::Document(correction.invoice)),
                "ops.credits" => data.ops.credits.iter().find(|credit| credit.id == id)
                    .map(|credit| Target::Document(credit.invoice)),
                "ops.vendor_credits" => data.ops.vendor_credits.iter().find(|credit| credit.id == id)
                    .map(|credit| Target::Expense(credit.expense)),
                "ops.interest" => data.ops.interest.iter().find(|entry| entry.id == id)
                    .map(|entry| Target::Document(entry.invoice)),
                "ops.deposits" => data.ops.deposits.iter().find(|deposit| deposit.id == id)
                    .and_then(|deposit| deposit.correction_invoice).map(Target::Document),
                "ops.refunds" => {
                    let refund = data.ops.refunds.iter().find(|refund| refund.id == id)?;
                    match refund.kind.as_str() {
                        "Credit" => data.ops.credits.iter().find(|credit| credit.id == refund.source)
                            .map(|credit| Target::Document(credit.invoice)),
                        "Deposit" => data.ops.deposits.iter().find(|deposit| deposit.id == refund.source)
                            .and_then(|deposit| deposit.correction_invoice).map(Target::Document),
                        _ => None,
                    }
                }
                _ => None,
            }
        }
        _ => None,
    }.filter(|target| match target {
        Target::Document(id) => data.invoices.iter().any(|invoice| invoice.id == *id),
        Target::Expense(id) => data.expenses.iter().any(|expense| expense.id == *id),
        _ => false,
    })
}

fn chart_source_invoice(data: &Data, index: usize, id: u64) -> Option<(&Invoice, bool)> {
    let invoice = data.invoices.iter().find(|invoice| invoice.id == id)?;
    let entry = data.journal.get(index)?;
    if let Some(correction) = data.invoice_correction_source(&entry.reference) {
        return if entry.reference == correction.credit_memo {
            Some((&correction.before, true))
        } else if entry.reference == correction.replacement {
            Some((&correction.after, true))
        } else {
            None // Fund movements have no sale lines of their own.
        };
    }
    if entry.reference == invoice.number {
        let action = if entry.memo.starts_with("Invoice ·") {
            Some(("Invoice ·", "Posted"))
        } else if entry.memo.starts_with("Corrected invoice") {
            Some(("Corrected invoice", "Corrected"))
        } else if entry.memo.starts_with("Reversal ·") {
            Some(("Reversal ·", "Voided"))
        } else {
            None
        };
        if let Some((memo_prefix, event_action)) = action {
            let events = data.ops.invoice_events.iter()
                .filter(|event| event.invoice == id && event.action == event_action && event.correction.is_none());
            let postings = data.journal.iter().filter(|other| {
                other.reference == invoice.number && other.memo.starts_with(memo_prefix)
            });
            // A legacy invoice may predate event capture; don't guess if counts differ.
            if events.clone().count() == postings.count() {
                let ordinal = data.journal[..index].iter().filter(|other| {
                    other.reference == invoice.number && other.memo.starts_with(memo_prefix)
                }).count();
                if let Some(event) = events.clone().nth(ordinal) {
                    return Some((&event.snapshot, true));
                }
            }
        }
        if entry.memo.starts_with("Invoice correction reversal") {
            let corrections = data.ops.invoice_events.iter()
                .filter(|event| event.invoice == id && event.action == "Corrected" && event.correction.is_none());
            let reversals = |other: &&Entry| other.reference == invoice.number
                && other.memo.starts_with("Invoice correction reversal");
            if corrections.clone().count() == data.journal.iter().filter(reversals).count() {
                let ordinal = data.journal[..index].iter().filter(reversals).count();
                let previous = if ordinal == 0 {
                    data.ops.invoice_events.iter().find(|event| event.invoice == id && event.action == "Posted")
                } else {
                    corrections.clone().nth(ordinal - 1)
                };
                if let Some(event) = previous {
                    return Some((&event.snapshot, true));
                }
            }
        }
    }
    Some((invoice, false))
}

fn chart_purchase_split_matches(data: &Data, index: usize, split: usize, id: u64) -> bool {
    let Some(entry) = data.journal.get(index) else { return false };
    let Some(expense) = data.expenses.iter().find(|expense| expense.id == id) else { return false };
    if entry.reference != format!("EXP-{id}") || entry.journal != "Purchases" || entry.memo != expense.vendor {
        return false;
    }
    let Some(line) = data.ops.purchase_lines.iter().filter(|line| line.expense == id).nth(split) else { return false };
    let itc = (i128::from(line.hst) * i128::from(line.claimable) + 50) / 100;
    entry.splits.get(split).is_some_and(|(account, amount)| {
        account == &line.category && i128::from(*amount) == i128::from(line.net) + i128::from(line.hst) - itc
    })
}

#[cfg(test)]
mod employee_tests {
    use super::*;

    #[test]
    fn wage_export_contains_totals_and_only_current_pay_periods() {
        let mut data = Data::default();
        data.ops.employees.push("Ari".into());
        let date = "2026-12-11";
        let mut amounts = [10_000, 0, 1_000, 0, 0, 0, 0, 0, 0];
        data.post_wage_run(date, &[("Ari".into(), amounts)], None, false).unwrap();
        let original = data.ops.wages[0].reference.clone();
        amounts[1] = 2_000;
        data.correct_wages(&original, "Add bonus", amounts).unwrap();
        let rows = wage_summary_export(&data.wage_summary(date, date, None), date, date);
        assert_eq!(rows.len(), 4);
        assert_eq!(&rows[1][5..], ["120.00", "100.00", "20.00", "10.00", "110.00"]);
        assert_eq!(&rows[2][..2], ["Employee total", "Ari"]);
        assert_eq!(&rows[3][..4], ["Pay period", "Ari", date, date]);
    }

    #[test]
    fn billed_hours_moves_to_employees_and_opens_source_invoice() {
        let ctx = Context::default();
        ctx.style_mut(|style| style.animation_time = 0.);
        let mut app = ShopApp::from_context(&ctx, None);
        app.period = 3;
        app.from = "2026-02-01".into();
        app.to = "2026-02-28".into();
        let mut invoice = app.d.invoices[0].clone();
        invoice.number = "EMP-TEST".into();
        invoice.status = "Posted".into();
        invoice.date = app.from.clone();
        invoice.lines = vec![Line {
            description: "Shop labour".into(),
            category: "Labour".into(),
            qty: 2,
            price: 10000,
            taxable: true,
            hours: 125,
            employee: "Test employee".into(),
            vehicle: None,
            service_package: None,
        }];
        let mut outside_period = invoice.clone();
        outside_period.id += 1;
        outside_period.date = "2026-03-01".into();
        let mut draft = invoice.clone();
        draft.id += 2;
        draft.status = "Draft".into();
        app.d.invoices = vec![invoice.clone(), outside_period, draft];

        let render = |app: &mut ShopApp, events| {
            ctx.run(
                RawInput {
                    screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(1100., 1100.))),
                    events,
                    ..Default::default()
                },
                |ctx| {
                    CentralPanel::default().show(ctx, |ui| match app.page {
                        6 => app.reports(ui),
                        13 => app.employees_workspace(ui),
                        _ => {},
                    });
                },
            )
        };
        let label = |output: &FullOutput, value: &str| {
            output.shapes.iter().find_map(|shape| match &shape.shape {
                Shape::Text(text) if text.galley.job.text == value => {
                    Some(text.galley.rect.translate(text.pos.to_vec2()))
                }
                _ => None,
            })
        };
        let click = |app: &mut ShopApp, pos| {
            render(app, vec![Event::PointerMoved(pos)]);
            for pressed in [true, false] {
                render(app, vec![Event::PointerButton {
                    pos,
                    button: PointerButton::Primary,
                    pressed,
                    modifiers: Modifiers::NONE,
                }]);
            }
        };

        app.navigate_page(6);
        assert!(label(&render(&mut app, vec![]), "Billed hours").is_none());
        app.navigate_page(13);
        assert_eq!(app.current_page_label(), "Employees");
        let output = render(&mut app, vec![]);
        assert!(label(&output, "Roster").is_some());
        assert!(label(&output, "Unassigned labour").is_some());
        assert!(label(&output, "REPORTING PERIOD").is_none());
        click(&mut app, label(&output, "Billed hours").unwrap().center());

        let output = render(&mut app, vec![]);
        for text in ["REPORTING PERIOD", "Custom", "Export CSV", "Open in Excel"] {
            assert!(label(&output, text).is_some(), "missing label: {text}");
        }
        click(
            &mut app,
            label(&output, "Test employee  |  2.50 h").unwrap().center(),
        );
        let output = render(&mut app, vec![]);
        let invoice_label = format!(
            "{}  |  {}  |  {}  |  2.50 h",
            invoice.number,
            invoice.date,
            app.d.vehicle_name(&invoice)
        );
        click(&mut app, label(&output, &invoice_label).unwrap().center());
        let output = render(&mut app, vec![]);
        assert!(label(&output, "Shop labour: 1.25 h per unit × 2 = 2.50 h").is_some());
        assert!(label(&output, &app.d.customer(invoice.customer)).is_some());
        click(&mut app, label(&output, "Open invoice").unwrap().center());
        assert_eq!(
            app.record,
            Some(crate::records::Target::Document(invoice.id))
        );
        assert_eq!(app.selected, invoice.id);

        app.history_step(false);
        assert_eq!(app.current_page_label(), "Employees");
        assert!(label(&render(&mut app, vec![]), "Billed hours by employee").is_some());
        app.to = "2026-01-31".into();
        let output = render(&mut app, vec![]);
        assert!(label(&output, "Choose a valid start and end date (YYYY-MM-DD).").is_some());
        assert!(label(&output, "Export CSV").is_none());
    }
}

#[cfg(test)]
mod chart_tests {
    use super::*;

    #[test]
    fn chart_sorts_new_and_reclassified_accounts_into_the_right_sections() {
        let make = |name: &str, kind: &str, class: &str| Account {
            name: name.into(),
            kind: kind.into(),
            reporting_class: class.into(),
            ..Account::default()
        };
        let mut accounts = vec![
            make("Rent", "Expense", "SG&A"),
            make("Sales", "Revenue", ""),
            make("Parts & supplies", "Expense", ""),
            make("Bank", "Asset", ""),
            make("Consumables", "Expense", "COGS"),
        ];
        let ordered_names = |accounts: &mut Vec<Account>| {
            accounts.sort_by_cached_key(|a| (chart_account_group(a), a.name.to_lowercase()));
            accounts.iter().map(|a| a.name.clone()).collect::<Vec<_>>()
        };
        assert_eq!(
            ordered_names(&mut accounts),
            ["Bank", "Sales", "Consumables", "Parts & supplies", "Rent"]
        );
        accounts[2].reporting_class = "SG&A".into();
        assert_eq!(
            ordered_names(&mut accounts),
            ["Bank", "Sales", "Parts & supplies", "Consumables", "Rent"]
        );
    }

    #[test]
    fn chart_csv_uses_the_searched_filtered_and_numerically_sorted_rows() {
        let asset = Account { kind: "Asset".into(), active: true, ..Default::default() };
        let revenue = Account { kind: "Revenue".into(), active: true, ..Default::default() };
        let inactive = Account { active: false, ..asset.clone() };
        let candidates = vec![
            ("Shop inactive", Some(&inactive), (0, -9999)),
            ("Shop A", Some(&asset), (-4000, -250)),
            ("Shop Z", Some(&asset), (200, -1200)),
            ("Shop sales", Some(&revenue), (900, -8000)),
            ("Other bank", Some(&asset), (0, 0)),
            ("Shop legacy", None, (0, 600)),
        ];
        let mut controls = ChartAccountControls::default();
        controls.filters[4] = Some("Active".into());
        for (descending, expected) in [(false, ["Shop Z", "Shop A"]), (true, ["Shop A", "Shop Z"])] {
            controls.sort = Some(ChartSort { column: 7, descending });
            let mut rows = candidates.clone();
            chart_prepare_accounts(&mut rows, "shop", &controls);
            let csv = chart_export_accounts(&rows, "2026-02-01", "2026-02-28");
            assert_eq!(csv[1..].iter().map(|r| r[0].as_str()).collect::<Vec<_>>(), [expected[0], expected[1], "Shop sales"]);
            assert_eq!(&csv[3][6..], ["9.00", "-80.00", "2026-02-01", "2026-02-28"]);
        }
    }

    #[test]
    fn chart_drafts_and_drilldown_round_trip_in_workspace_state() {
        let mut work = WorkState::default();
        let mut draft = Account { name: "Renamed account".into(), ..Default::default() };
        draft.reporting_class = "COGS".into();
        work.chart_drafts.insert("Previous name".into(), draft);
        work.chart_form = Some(ChartForm::Edit("Previous name".into()));
        work.chart_ledger = Some("Previous name".into());
        work.chart_ledger_through = true;
        work.chart_split = Some((3, 1));

        let mut restored = WorkState::default();
        restored.restore_view(&work.view());
        assert_eq!(restored.chart_drafts["Previous name"].name, "Renamed account");
        assert_eq!(restored.chart_drafts["Previous name"].reporting_class, "COGS");
        assert!(matches!(restored.chart_form, Some(ChartForm::Edit(name)) if name == "Previous name"));
        assert_eq!(restored.chart_ledger.as_deref(), Some("Previous name"));
        assert!(restored.chart_ledger_through);
        assert_eq!(restored.chart_split, Some((3, 1)));
    }

    #[test]
    fn chart_table_keeps_read_values_and_links_when_edit_drafts_exist() {
        fn render(ctx: &Context, app: &mut ShopApp, events: Vec<Event>) -> FullOutput {
            ctx.run(RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(1100., 720.))),
                events,
                ..Default::default()
            }, |ctx| {
                CentralPanel::default().show(ctx, |ui| app.chart_of_accounts_editor(ui));
            })
        }
        fn label(output: &FullOutput, value: &str) -> Option<Rect> {
            output.shapes.iter().find_map(|shape| match &shape.shape {
                Shape::Text(text) if text.galley.job.text == value => {
                    Some(text.galley.rect.translate(text.pos.to_vec2()))
                }
                _ => None,
            })
        }
        fn click(ctx: &Context, app: &mut ShopApp, pos: Pos2) {
            render(ctx, app, vec![Event::PointerMoved(pos)]);
            for pressed in [true, false] {
                render(ctx, app, vec![Event::PointerButton {
                    pos, button: PointerButton::Primary, pressed, modifiers: Modifiers::NONE,
                }]);
            }
        }

        let ctx = Context::default();
        let mut app = ShopApp::from_context(&ctx, None);
        app.d = Data::default();
        app.d.ops.accounts = vec![Account {
            name: "Sample revenue".into(), kind: "Revenue".into(), active: true,
            ..Default::default()
        }];
        app.from = "2026-02-01".into();
        app.to = "2026-02-28".into();
        app.d.journal = vec![Entry {
            date: app.from.clone(), journal: "Sales".into(), reference: "SAMPLE".into(),
            memo: "Sample transaction".into(), splits: vec![("Sample revenue".into(), -12345)],
        }, Entry {
            date: "2026-01-31".into(), journal: "Sales".into(), reference: "OPENING".into(),
            memo: String::new(), splits: vec![("Sample revenue".into(), -5000)],
        }, Entry {
            date: "2026-03-01".into(), journal: "Sales".into(), reference: "FUTURE".into(),
            memo: String::new(), splits: vec![("Sample revenue".into(), -8000)],
        }];
        render(&ctx, &mut app, vec![]);
        let output = render(&ctx, &mut app, vec![]);
        let amount = label(&output, &money(-17345)).unwrap();
        let balance_header = label(&output, "Balance at End Date").unwrap();
        assert!((balance_header.right() - amount.right()).abs() <= 1., "header: {balance_header:?}, amount: {amount:?}");
        let change = label(&output, &money(-12345)).unwrap();
        assert!((label(&output, "Net Change").unwrap().right() - change.right()).abs() <= 1.);
        assert!(label(&output, "Cash / bank").is_some());
        assert!(label(&output, "Account name").is_none());

        click(&ctx, &mut app, label(&output, "Edit").unwrap().center());
        assert!(matches!(&app.work.chart_form, Some(ChartForm::Edit(name)) if name == "Sample revenue"));
        let mut draft = app.d.ops.accounts[0].clone();
        draft.name = "Draft name".into();
        app.work.chart_drafts.insert("Sample revenue".into(), draft);
        let output = render(&ctx, &mut app, vec![]);
        click(&ctx, &mut app, label(&output, "Keep draft").unwrap().center());
        assert!(app.work.chart_form.is_none());

        let output = render(&ctx, &mut app, vec![]);
        assert!(label(&output, "Draft").is_some());
        assert!(label(&output, "Draft name").is_none());
        click(&ctx, &mut app, label(&output, "Sample revenue").unwrap().center());
        assert_eq!(app.work.chart_ledger.as_deref(), Some("Sample revenue"));
        assert!(!app.work.chart_ledger_through);
        let output = render(&ctx, &mut app, vec![]);
        assert!(label(&output, "OPENING · #1").is_none());
        assert!(label(&output, "FUTURE · #1").is_none());
        click(&ctx, &mut app, label(&output, "SAMPLE · #1").unwrap().center());
        assert_eq!(app.work.chart_split, Some((0, 0)));
        assert!(app.work.chart_drafts.contains_key("Sample revenue"));

        click(&ctx, &mut app, label(&output, "Back to accounts").unwrap().center());
        assert!(app.work.chart_ledger.is_none());
        let output = render(&ctx, &mut app, vec![]);
        click(&ctx, &mut app, label(&output, &money(-17345)).unwrap().center());
        assert_eq!(app.work.chart_ledger.as_deref(), Some("Sample revenue"));
        assert!(app.work.chart_ledger_through);
        let output = render(&ctx, &mut app, vec![]);
        assert!(label(&output, "OPENING · #1").is_some());
        assert!(label(&output, "SAMPLE · #1").is_some());
        assert!(label(&output, "FUTURE · #1").is_none());
        click(&ctx, &mut app, label(&output, "Credit").unwrap().center());
        let output = render(&ctx, &mut app, vec![]);
        assert!(label(&output, "↑ Credit").is_some());
        assert!(label(&output, "OPENING · #1").unwrap().top() < label(&output, "SAMPLE · #1").unwrap().top());
        click(&ctx, &mut app, label(&output, "OPENING · #1").unwrap().center());
        assert_eq!(app.work.chart_split, Some((1, 0)));
        let output = render(&ctx, &mut app, vec![]);
        assert!(label(&output, "OPENING").is_some());

        click(&ctx, &mut app, label(&output, "Filter ledger rows").unwrap().center());
        let output = render(&ctx, &mut app, vec![Event::Text("sample".into())]);
        assert!(label(&output, "OPENING · #1").is_none());
        assert!(label(&output, "SAMPLE · #1").is_some());
        assert!(label(&output, &format!("1 of 2 splits shown · Net of shown splits: {} · Ledger totals above include hidden splits", money(-12345))).is_some());
        assert!(label(&output, &format!("All transactions through {} · Balance: {} · Debit positive, credit negative", app.to, money(-17345))).is_some());
        assert_eq!(app.work.chart_split, Some((1, 0)));

        click(&ctx, &mut app, label(&output, "Back to accounts").unwrap().center());
        let output = render(&ctx, &mut app, vec![]);
        click(&ctx, &mut app, label(&output, "Balance at End Date").unwrap().center());
        let output = render(&ctx, &mut app, vec![]);
        assert!(label(&output, "↑ Balance at End Date").is_some());
        click(&ctx, &mut app, label(&output, &money(-17345)).unwrap().center());
        let output = render(&ctx, &mut app, vec![]);
        assert!(label(&output, "OPENING · #1").is_some());
        assert!(label(&output, "SAMPLE · #1").is_some());
        assert!(label(&output, "Date ↓").is_some());
        click(&ctx, &mut app, label(&output, "OPENING · #1").unwrap().center());
        let output = render(&ctx, &mut app, vec![]);
        assert!(label(&output, "Close transaction").is_some());
        click(&ctx, &mut app, label(&output, "Open Transaction").unwrap().center());
        assert_eq!(app.record, Some(crate::records::Target::Journal(1)));
    }

    #[test]
    fn chart_edits_survive_serialization_and_normalization() {
        let mut data = Data::default();
        data.rename_account("Parts revenue", "Component revenue").unwrap();
        assert!(data.rename_account("Accounts receivable", "Trade debtors").is_err());
        data.ops.accounts.iter_mut().find(|a| a.name == "Service revenue").unwrap().sales_category.clear();
        let saved = serde_json::to_value(&data).unwrap();
        let mut loaded: Data = serde_json::from_value(saved.clone()).unwrap();
        loaded.normalize();
        assert!(!loaded.ops.accounts.iter().any(|a| a.name == "Parts revenue"));
        assert!(loaded.ops.accounts.iter().any(|a| a.name == "Component revenue" && a.sales_category == "Parts"));
        assert!(loaded.ops.accounts.iter().any(|a| a.name == "Service revenue" && a.sales_category.is_empty()));

        let mut legacy = saved;
        let legacy_service = legacy["ops"]["accounts"].as_array_mut().unwrap().iter_mut()
            .find(|a| a["name"] == "Service revenue").unwrap();
        legacy_service.as_object_mut().unwrap().remove("sales_category");
        let mut legacy: Data = serde_json::from_value(legacy).unwrap();
        legacy.normalize();
        assert!(legacy.ops.accounts.iter().any(|a| a.name == "Service revenue" && a.sales_category == "All"));
    }

    #[test]
    fn chart_ledger_keeps_each_matching_split_and_exact_purchase_lines() {
        let mut data = Data::default();
        let vendor = "Brake supplier";
        let id = data.book_purchase(
            Expense {
                id: 0, vendor: vendor.into(), category: "Parts".into(),
                date: "2026-01-02".into(), due: "2026-01-02".into(), net: 0, hst: 0,
                claimable: 100, paid: false, memo: String::new(), voided: false, customer: None, vehicle: None, invoice: None,
            },
            ["Pads", "Rotors"].into_iter().map(|description| PurchaseLine {
                description: description.into(), category: "Parts".into(), net: 10_000,
                hst: 1_300, claimable: 50, ..Default::default()
            }).collect(),
            "Bank account",
        ).unwrap();
        data.pay_bill(id, 5000, "Bank account", "2026-01-03").unwrap();
        assert_eq!(chart_ledger_rows(&data, "Parts", "0000", "2026-01-03"), vec![(0, 0), (0, 1)]);
        assert_eq!(chart_ledger_rows(&data, "Accounts payable", "0000", "2026-01-03"), vec![(1, 0), (0, 3)]);
        assert!(chart_purchase_split_matches(&data, 0, 1, id));
        assert!(!chart_purchase_split_matches(&data, 0, 2, id));
        assert!(!chart_purchase_split_matches(&data, 1, 0, id));
        assert_eq!(crate::records::source(&data, 1), Some(crate::records::Target::Expense(id)));
    }

    #[test]
    fn chart_export_matches_balance_and_period_drilldowns() {
        let mut data = Data::default();
        for (date, amount) in [("2026-01-31", 1200), ("2026-02-28", -300), ("2026-03-01", 500)] {
            data.journal.push(Entry {
                date: date.into(), reference: date.into(), journal: "General".into(), memo: String::new(),
                splits: vec![("Bank".into(), amount), ("Other".into(), -amount)],
            });
        }
        let export = |from| chart_export_rows(&data, chart_ledger_rows(&data, "Bank", from, "2026-02-28").into_iter());
        let cumulative = export("0000");
        assert_eq!(cumulative.len(), 3);
        assert_eq!(&cumulative[1][5..], ["Bank", "", "3.00"]);
        assert_eq!(&cumulative[2][5..], ["Bank", "12.00", ""]);
        assert_eq!(export("2026-02-01"), cumulative[..2]);
    }

    #[test]
    fn chart_invoice_source_prefers_the_posted_snapshot() {
        let mut data = Data::demo();
        let mut invoice = data.invoices[0].clone();
        invoice.number = "CHART-SOURCE".into();
        invoice.status = "Posted".into();
        invoice.lines[0].description = "Original line".into();
        let index = data.journal.len();
        data.issue(invoice).unwrap();
        let current = data.invoices.last_mut().unwrap();
        current.lines[0].description = "Different current line".into();
        let id = current.id;
        let (source, historical) = chart_source_invoice(&data, index, id).unwrap();
        assert!(historical);
        assert_eq!(source.lines[0].description, "Original line");
        assert_eq!(crate::records::source(&data, index), Some(crate::records::Target::Document(id)));
    }
}

fn safe_filename(s: &str) -> String {
    s.chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '-' || c == '_' {
                c
            } else {
                '_'
            }
        })
        .take(100)
        .collect()
}
fn customer_combo(ui: &mut Ui, d: &Data, value: &mut u64, id: &str) {
    ComboBox::from_id_salt(id)
        .width(380.)
        .selected_text(if *value == 0 {
            "Choose customer".to_string()
        } else {
            d.customer(*value)
        })
        .show_ui(ui, |ui| {
            for c in &d.customers {
                ui.selectable_value(value, c.id, &c.name);
            }
        });
}
fn account_combo(ui: &mut Ui, d: &Data, value: &mut String, id: &str, bank: bool) {
    ComboBox::from_id_salt(id)
        .width(280.)
        .selected_text(value.as_str())
        .show_ui(ui, |ui| {
            for a in d.ops.accounts.iter().filter(|a| {
                a.active
                    && (!bank
                        || a.cash
                        || a.kind == "Liability"
                            && ![
                                "Accounts payable",
                                "HST payable",
                                "Customer deposits",
                                "Customer credits",
                            ]
                            .contains(&a.name.as_str()))
            }) {
                ui.selectable_value(value, a.name.clone(), &a.name);
            }
        });
}
fn eligible_expense_account(account: &Account) -> bool {
    // COGS is a reporting class of expense accounts.
    account.active && account.kind == "Expense"
}

fn validate_expense_account(d: &Data, name: &str) -> Result<(), String> {
    if d.ops.accounts.iter().any(|a| a.name == name && eligible_expense_account(a)) {
        Ok(())
    } else {
        Err("Choose an active COGS or expense account.".into())
    }
}

fn expense_customer_vehicle_combos(
    ui: &mut Ui,
    d: &Data,
    customer: &mut Option<u64>,
    vehicle: &mut Option<usize>,
    salt: &str,
) {
    if let Some(id) = *customer {
        match d.customers.iter().find(|c| c.id == id) {
            Some(c) => {
                if vehicle.map(|index| c.vehicles.get(index).is_none()).unwrap_or(false) {
                    *vehicle = None;
                }
            }
            None => {
                *customer = None;
                *vehicle = None;
            }
        }
    }
    let previous = *customer;
    ComboBox::from_id_salt(format!("{salt}_customer"))
        .selected_text(if previous.is_some() {
            d.linked_customer_name(previous)
        } else {
            "No customer (not required)".into()
        })
        .show_ui(ui, |ui| {
            ui.selectable_value(customer, None, "No customer (not required)");
            for c in &d.customers {
                ui.selectable_value(customer, Some(c.id), &c.name);
            }
        });
    if *customer != previous {
        *vehicle = None;
    }
    if let Some(id) = *customer {
        let vehicles = d
            .customers
            .iter()
            .find(|c| c.id == id)
            .map(|c| c.vehicles.iter().map(|v| v.name.clone()).collect::<Vec<_>>())
            .unwrap_or_default();
        ComboBox::from_id_salt(format!("{salt}_vehicle"))
            .selected_text(
                (*vehicle)
                    .and_then(|index| vehicles.get(index))
                    .cloned()
                    .unwrap_or_else(|| "Whole customer".into()),
            )
            .show_ui(ui, |ui| {
                ui.selectable_value(vehicle, None, "Whole customer");
                for (index, name) in vehicles.iter().enumerate() {
                    ui.selectable_value(vehicle, Some(index), name.clone());
                }
            });
    }
}
fn eligible_cogs_account(account: &Account) -> bool {
    eligible_expense_account(account) && account.reporting_class() == "COGS"
}

fn cogs_account_combo(ui: &mut Ui, d: &Data, value: &mut String, id: &str) {
    ComboBox::from_id_salt(id)
        .selected_text(if d.ops.accounts.iter().any(|a| a.name == *value && eligible_cogs_account(a)) { value.as_str() } else { "Choose COGS account" })
        .show_ui(ui, |ui| {
            for a in d.ops.accounts.iter().filter(|a| eligible_cogs_account(a)) {
                ui.selectable_value(value, a.name.clone(), &a.name);
            }
        });
}

fn expense_invoice_combo(ui: &mut Ui, d: &Data, expense: &mut Expense) {
    let options = d.invoices.iter()
        .filter(|i| i.status == "Posted" && !d.is_estimate(i))
        .filter(|i| expense.customer.is_none_or(|c| c == i.customer))
        .filter(|i| expense.vehicle.is_none_or(|v| v == i.vehicle))
        .collect::<Vec<_>>();
    let label_of = |i: &Invoice| format!("{} · {} · {}", i.number, i.date, d.customer(i.customer));
    let previous = expense.invoice;
    ComboBox::from_id_salt("purchase_invoice_link")
        .selected_text(previous.and_then(|id| options.iter().find(|i| i.id == id)).map(|i| label_of(i))
            .unwrap_or_else(|| "No invoice (not required)".into()))
        .show_ui(ui, |ui| {
            ui.selectable_value(&mut expense.invoice, None, "No invoice (not required)");
            for i in &options {
                ui.selectable_value(&mut expense.invoice, Some(i.id), label_of(i));
            }
        });
    if expense.invoice != previous {
        if let Some(id) = expense.invoice {
            if let Some(invoice) = d.invoices.iter().find(|i| i.id == id) {
                expense.customer = Some(invoice.customer);
                expense.vehicle = Some(invoice.vehicle);
            }
        }
    }
    if expense.invoice.is_some() {
        muted(ui, "Attached to an invoice: only COGS accounts can be used on this bill.");
    }
}

fn expense_account_combo(ui: &mut Ui, d: &Data, value: &mut String, id: &str) {
    ComboBox::from_id_salt(id)
        .selected_text(if validate_expense_account(d, value).is_ok() { value.as_str() } else { "Choose expense account" })
        .show_ui(ui, |ui| {
            for a in d.ops.accounts.iter().filter(|a| eligible_expense_account(a)) {
                ui.selectable_value(value, a.name.clone(), &a.name);
            }
        });
}

impl PurchaseEdit {
    fn refresh_hst(&mut self, rate: Option<i64>) {
        if let Some(rate) = rate.filter(|_| !self.hst_manual) {
            if self.net.trim().is_empty() {
                self.hst = "0.00".into();
            } else if let Ok(net) = cents(&self.net) {
                self.hst = decimal(tax(net, rate));
            }
        }
    }
}

fn money_drag(ui: &mut Ui, label: &str, value: &mut i64) -> Response {
    ui.horizontal(|ui| {
        ui.label(label);
        ui.add(
            DragValue::new(value)
                .speed(100)
                .custom_formatter(|v, _| format!("${:.2}", v / 100.))
                .custom_parser(|s| cents(s).ok().map(|n| n as f64)),
        )
    }).inner
}
fn key_label(s: &str) -> &str {
    match s {
        "name" => "Customer / supplier / item name",
        "email" => "Email",
        "phone" => "Phone",
        "address" => "Address",
        "vehicle" => "Vehicle name (year / make / model)",
        "vin" => "VIN",
        "plate" => "Plate",
        "mileage" => "Mileage",
        "number" => "Invoice number",
        "date" => "Date",
        "due" => "Due date",
        "net" => "Invoice net / subtotal",
        "tax" => "HST amount",
        "total" => "Total / signed bank amount",
        "balance" => "Unpaid opening balance",
        "memo" => "Memo / description",
        "price" => "Item selling price",
        "cost" => "Item supplier cost",
        "category" => "Category / account type",
        "account" => "Account name",
        "method" => "Payment method",
        "debit" => "Bank withdrawals",
        "credit" => "Bank deposits",
        _ => s,
    }
}
impl ShopApp {
    pub(super) fn invoice_package_tools(&mut self, ui: &mut Ui) {
        CollapsingHeader::new("Save as service package").show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.add(
                    TextEdit::singleline(&mut self.work.invoice_number)
                        .hint_text("Package name")
                        .desired_width(260.),
                );
                if ui.button("Save these lines as a service package").clicked() {
                    match self.draft() {
                        Ok(i) => {
                            let name = self.work.invoice_number.trim().to_string();
                            self.commit(|d| {
                                if name.is_empty() {
                                    return Err("Enter a package name".into());
                                }
                                let id = d.id();
                                d.ops.packages.retain(|p| p.name != name);
                                d.ops.packages.push(Package {
                                    id,
                                    name: name.clone(),
                                    lines: i.lines.iter().cloned().map(|mut line| {
                                        line.vehicle = None;
                                        line.service_package = None;
                                        line
                                    }).collect(),
                                    target: i.total(),
                                });
                                d.log(format!("Service package saved · {name}"));
                                Ok(())
                            });
                        }
                        Err(e) => self.error = e,
                    }
                }
            });
        });
    }
    pub(super) fn payment_account(&mut self, ui: &mut Ui) {
        account_combo(ui, &self.d, &mut self.work.account, "payment_account", true);
        if self.method == "Cash" && self.d.settings.cash_round {
            if let Ok(n) = cents(&self.payment) {
                muted(
                    ui,
                    &format!(
                        "Cash received after 5¢ rounding: {}",
                        money((n + 2) / 5 * 5)
                    ),
                );
            }
        }
    }
    pub(super) fn receipts_report(&mut self, ui: &mut Ui) {
        let mut open = None;
        card().show(ui, |ui| {
            ui.heading("Money received by payment method");
            muted(ui, "Select a payment method to see its receipts. Deposits count when received, not when applied.");
            let methods = ["Cash", "Cheque", "Credit card", "Debit", "E-transfer"];
            let amounts = methods.map(|method| {
                self.d.payments.iter().filter(|p| p.method == method && p.date >= self.from && p.date <= self.to)
                    .map(|p| self.d.received(p)).sum::<i64>()
                    + self.d.ops.deposits.iter().filter(|p| p.method == method && p.date >= self.from && p.date <= self.to)
                        .map(|p| p.amount).sum::<i64>()
            });
            customer_metric(ui, "TOTAL RECEIVED", &money(amounts.iter().sum()));
            let bar = report_bars(ui, &methods, &amounts).map(|index| methods[index]);
            ui.separator();
            let key = ui.make_persistent_id(("receipt_method", self.active_tab_id(), &self.work.companies.active));
            let mut selected = bar.or_else(|| ui.data(|d| d.get_temp::<&'static str>(key)));
            let mut total = 0;
            for (method, amount) in methods.into_iter().zip(amounts) {
                let payments = self.d.payments.iter().filter(|p| p.method == method && p.date >= self.from && p.date <= self.to);
                let deposits = self.d.ops.deposits.iter().filter(|p| p.method == method && p.date >= self.from && p.date <= self.to);
                total += amount;
                if report_amount_link(ui, method, &money(amount)) {
                    selected = (selected != Some(method)).then_some(method);
                }
                if selected == Some(method) {
                    let mut rows = payments.map(|p| {
                        let invoice = self.d.invoices.iter().find(|i| i.id == p.invoice);
                        let label = invoice.map(|i| format!("{} · {}", i.number, self.d.customer(i.customer)))
                            .unwrap_or_else(|| format!("Payment #{}", p.id));
                        (&p.date, label, self.d.received(p), invoice.map(|i| crate::records::Target::Document(i.id)))
                    }).chain(deposits.map(|p| {
                        (&p.date, format!("DEP-{} · {}", p.id, self.d.customer(p.customer)), p.amount,
                            Some(crate::records::Target::Customer(p.customer)))
                    })).collect::<Vec<_>>();
                    rows.sort_by(|a, b| b.0.cmp(a.0));
                    if rows.is_empty() { muted(ui, "No receipts for this method in the selected period."); }
                    for (date, label, amount, target) in rows {
                        report_source_row(ui, date, &label, amount, target, &mut open);
                    }
                }
            }
            ui.data_mut(|d| if let Some(method) = selected { d.insert_temp(key, method); }
                else { d.remove::<&'static str>(key); });
            ui.separator();
            report_row(ui, "Total invoice payments and deposits", total, true);
            let refunds = self.d.ops.refunds.iter().filter(|r| r.date >= self.from && r.date <= self.to);
            eframe::egui::collapsing_header::CollapsingState::load_with_default_open(ui.ctx(), ui.make_persistent_id("receipt_refunds"), false).show_header(ui, |ui| {
                report_row(ui, "Customer refunds paid", refunds.clone().map(|r| r.amount).sum(), false);
            }).body(|ui| {
                for r in refunds {
                    let reference = format!("REF-{}", r.id);
                    let target = self.d.journal.iter().position(|e| e.reference == reference).map(crate::records::Target::Journal);
                    report_source_row(ui, &r.date, &reference, r.amount, target, &mut open);
                }
            });
            muted(ui, "Cash amounts reflect rounding. Interest receipts appear in the bank ledger.");
        });
        match open {
            Some(crate::records::Target::Document(id)) => self.open_account_invoice(id, true),
            Some(crate::records::Target::Customer(id)) => self.open_report_customer(id),
            Some(target) => self.open_record(target, false),
            None => {}
        }
    }
}

fn report_source_row(ui: &mut Ui, date: &str, label: &str, amount: i64, target: Option<crate::records::Target>, open: &mut Option<crate::records::Target>) {
    ui.horizontal_wrapped(|ui| {
        muted(ui, date);
        if let Some(target) = target {
            if ui.link(label).clicked() { *open = Some(target); }
        } else { ui.label(label); }
        ui.label(money(amount));
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn statement_preview_aligns_dated_payments_with_their_column() {
        let ctx = Context::default();
        let mut app = ShopApp::from_context(&ctx, None);
        app.d = Data::demo();
        app.d.invoices.truncate(1);
        let invoice = &mut app.d.invoices[0];
        invoice.status = "Posted".into();
        invoice.date = "2026-01-01".into();
        invoice.number = "INV-PREVIEW".into();
        app.work.party = invoice.customer;
        app.from = "2026-01-01".into();
        app.to = "2026-01-31".into();
        app.d.payments = vec![
            Payment { id: 1, invoice: invoice.id, date: "2026-01-11".into(), amount: 3000,
                method: "Cheque".into(), reference: String::new() },
            Payment { id: 2, invoice: invoice.id, date: "2026-02-01".into(), amount: 4000,
                method: "Cash".into(), reference: String::new() },
        ];
        let output = ctx.run(RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(1080., 740.))),
            ..Default::default()
        }, |ctx| {
            CentralPanel::default().show(ctx, |ui| app.statement_form(ui));
        });
        let labels = |value: &str| output.shapes.iter().filter_map(|shape| match &shape.shape {
            Shape::Text(text) if text.galley.job.text == value => {
                Some(text.galley.rect.translate(text.pos.to_vec2()))
            }
            _ => None,
        }).collect::<Vec<_>>();
        let header = labels("Payments / credits")[0];
        let invoice = labels("Invoice INV-PREVIEW")[0];
        let payment = labels("Payment (Cheque)")[0];
        let amount = labels("$30.00");
        assert_eq!(amount.len(), 2); // summary and individual payment
        assert!(amount.iter().all(|amount| (header.right() - amount.right()).abs() <= 1.));
        assert!(payment.left() > invoice.left() && payment.top() > invoice.top());
        assert!(labels("Payment (Cash)").is_empty());
    }

    #[test]
    fn expanded_workspaces_and_document_controls_render() {
        let ctx = Context::default();
        let mut app = ShopApp::from_context(&ctx, None);
        let run = |app: &mut ShopApp, action: &mut dyn FnMut(&mut ShopApp, &mut Ui)| {
            let _ = ctx.run(
                RawInput {
                    screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(1440., 940.))),
                    ..Default::default()
                },
                |ctx| {
                    CentralPanel::default().show(ctx, |ui| {
                        ScrollArea::both().show(ui, |ui| action(app, ui));
                    });
                },
            );
        };
        for tab in 0..=6 {
            app.work.tab = tab;
            run(&mut app, &mut |app, ui| app.operations(ui));
        }
        for report in 0..=8 {
            app.work.extra_report = report;
            run(&mut app, &mut |app, ui| {
                app.extra_reports(ui);
            });
        }
        app.work.extra_report = 6;
        let package = ctx.run(
            RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(1440., 940.))),
                ..Default::default()
            },
            |ctx| {
                CentralPanel::default().show(ctx, |ui| {
                    ScrollArea::both().show(ui, |ui| app.extra_reports(ui));
                });
            },
        );
        let package_text = package.shapes.iter().filter_map(|shape| match &shape.shape {
            Shape::Text(text) => Some(text.galley.job.text.as_str()),
            _ => None,
        }).collect::<Vec<_>>();
        for label in [
            "Trial balance",
            "Journal activity",
            "Cash flow",
            "Bank reconciliations",
            "HST working paper",
            "Balance sheet",
        ] {
            assert!(package_text.contains(&label), "missing accountant export label: {label}");
        }
        for tab in 0..=3 {
            app.work.bank_tab = tab;
            run(&mut app, &mut |app, ui| app.banking_full(ui));
        }
        run(&mut app, &mut |app, ui| app.operational_settings(ui));
        app.work.party = app.d.customers[0].id;
        app.work.target = app.d.expenses[0].id;
        app.selected = app.d.invoices[0].id;
        app.prepare_invoice_document(app.selected);
        assert!(app.work.document.as_ref().unwrap().is_file());
        for mode in [
            "companies",
            "print",
            "email",
            "statement",
            "money",
            "purchase_detail",
            "vendor",
            "recurring",
            "asset",
            "transfer",
            "interest_edit",
            "tax_adjust",
        ] {
            app.dialog = mode.into();
            let _ = ctx.run(RawInput::default(), |ctx| {
                assert!(app.extended_modal(ctx));
            });
        }
    }
    #[test]
    fn archiving_prevents_writes_but_preserves_records() {
        let ctx = Context::default();
        let mut app = ShopApp::from_context(&ctx, None);
        let count = app.d.invoices.len();
        app.work
            .companies
            .companies
            .iter_mut()
            .find(|c| c.id == app.work.companies.active)
            .unwrap()
            .archived = true;
        app.commit(|d| {
            d.invoices.clear();
            Ok(())
        });
        assert_eq!(app.d.invoices.len(), count);
        assert!(app.error.contains("archived"));
    }
    #[test]
    fn emailing_backup_reports_when_database_is_unavailable() {
        let ctx = Context::default();
        let mut app = ShopApp::from_context(&ctx, None);
        app.store = None;

        app.email_backup(None);

        assert_eq!(app.error, "Database unavailable for backup.");
    }
}
#[cfg(test)]
mod export_tests {
    use super::*;
    #[test]
    fn exported_hst_includes_prepayments_and_adjustments() {
        let ctx = Context::default();
        let mut app = ShopApp::from_context(&ctx, None);
        let customer = app.d.customers[0].clone();
        app.d = Data::default();
        app.d.customers.push(customer.clone());
        app.d.next = customer.id;
        app.d
            .take_prepayment(
                customer.id,
                10000,
                "Debit",
                "Bank account",
                "2027-01-01",
                "",
            )
            .unwrap();
        app.d
            .tax_adjust("104", 200, "2027-01-02", "Correction")
            .unwrap();
        app.from = "2027-01-01".into();
        app.to = "2027-01-31".into();
        let dir = app.output().join("chosen-report-destination");
        app.export_reports_to(&dir).unwrap();
        assert!(dir.join("monthly-kpis.csv").is_file());
        let csv = std::fs::read_to_string(dir.join("hst-working-paper.csv")).unwrap();
        assert!(csv.contains(",101,Sales and other revenue,10000"));
        assert!(csv.contains(",104,Adjustments added,200"));
        assert!(csv.contains(",109,Net before other credits,1500"));
    }

    #[test]
    fn expense_line_hst_auto_calculates_until_manual_override() {
        let mut line = PurchaseEdit::default();
        line.net = "100.00".into();
        line.refresh_hst(Some(1300));
        assert_eq!(line.hst, "13.00");
        line.net = "50.00".into();
        line.refresh_hst(Some(1300));
        assert_eq!(line.hst, "6.50");
        line.hst = "9.99".into();
        line.hst_manual = true;
        line.net = "200.00".into();
        line.refresh_hst(Some(1300));
        assert_eq!(line.hst, "9.99");
        line.hst_manual = false;
        line.refresh_hst(Some(1300));
        assert_eq!(line.hst, "26.00");
        line.net.clear();
        line.refresh_hst(Some(1300));
        assert_eq!(line.hst, "0.00");
        let account = |kind: &str, active: bool, reporting_class: &str| Account {
            name: "Test".into(), kind: kind.into(), cash: false, active, reporting_class: reporting_class.into(),
            sales_category: String::new(),
        };
        assert!(eligible_expense_account(&account("Expense", true, "COGS")));
        assert!(!eligible_expense_account(&account("Asset", true, "COGS")));
        assert!(!eligible_expense_account(&account("Expense", false, "COGS")));
    }
}
