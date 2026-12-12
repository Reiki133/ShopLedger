use super::*;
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
    pub claimable: i64,
}
impl Default for PurchaseEdit {
    fn default() -> Self {
        Self {
            description: String::new(),
            category: "Parts & supplies".into(),
            net: String::new(),
            hst: "0.00".into(),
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
    pub purchase_filter: String,
    pub purchase_sort: usize,
    pub purchase_compact: bool,
    pub restore_path: String,
    pub restore_confirm: bool,
    pub journal_lines: Vec<JournalEdit>,
    pub journal_date: String,
    pub extra_report: usize,
    pub report_name: String,
    pub new_account: String,
    pub new_account_kind: String,
    pub new_account_cash: bool,
    pub new_account_category: String,
    chart_drafts: BTreeMap<String, Account>,
    chart_form: Option<ChartForm>,
    chart_ledger: Option<String>,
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
    purchase_compact: bool,
    restore_path: String,
    restore_confirm: bool,
    journal_lines: Vec<JournalEdit>,
    journal_date: String,
    extra_report: usize,
    report_name: String,
    new_account: String,
    new_account_kind: String,
    new_account_cash: bool,
    new_account_category: String,
    chart_drafts: BTreeMap<String, Account>,
    chart_form: Option<ChartForm>,
    chart_ledger: Option<String>,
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
            purchase_compact: self.purchase_compact.clone(),
            restore_path: self.restore_path.clone(),
            restore_confirm: self.restore_confirm.clone(),
            journal_lines: self.journal_lines.clone(),
            journal_date: self.journal_date.clone(),
            extra_report: self.extra_report.clone(),
            report_name: self.report_name.clone(),
            new_account: self.new_account.clone(),
            new_account_kind: self.new_account_kind.clone(),
            new_account_cash: self.new_account_cash.clone(),
            new_account_category: self.new_account_category.clone(),
            chart_drafts: self.chart_drafts.clone(),
            chart_form: self.chart_form.clone(),
            chart_ledger: self.chart_ledger.clone(),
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
        self.purchase_compact = view.purchase_compact.clone();
        self.restore_path = view.restore_path.clone();
        self.restore_confirm = view.restore_confirm.clone();
        self.journal_lines = view.journal_lines.clone();
        self.journal_date = view.journal_date.clone();
        self.extra_report = view.extra_report.clone();
        self.report_name = view.report_name.clone();
        self.new_account = view.new_account.clone();
        self.new_account_kind = view.new_account_kind.clone();
        self.new_account_cash = view.new_account_cash.clone();
        self.new_account_category = view.new_account_category.clone();
        self.chart_drafts = view.chart_drafts.clone();
        self.chart_form = view.chart_form.clone();
        self.chart_ledger = view.chart_ledger.clone();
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
            asset: Asset {
                date: today(),
                months: 60,
                ..Default::default()
            },
            purchase_lines: vec![PurchaseEdit::default()],
            bank_tab: 0,
            bank_unmatched_only: true,
            bank_row: 0,
            ledger_entry: 0,
            category: "Parts & supplies".into(),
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
            purchase_filter: "All bills".into(),
            purchase_sort: 0,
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
            extra_report: 0,
            report_name: String::new(),
            new_account: String::new(),
            new_account_kind: "Expense".into(),
            new_account_cash: false,
            new_account_category: String::new(),
            chart_drafts: BTreeMap::new(),
            chart_form: None,
            chart_ledger: None,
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
        if ctx.input(|i| i.modifiers.command && i.key_pressed(Key::P)) && self.selected != 0 {
            self.prepare_invoice_document(self.selected);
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
            if i.status == "Posted" && primary(ui, "Correct invoice").clicked() {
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
                    "Add employees under Settings > Billing & operations > Employees.",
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
                billed_hours_override: l.category == "Labour" && l.hours > 0,
            })
            .collect();
        self.sync_invoice_flow();
        self.dialog = "invoice".into()
    }
    pub(super) fn available_funds(&mut self, ui: &mut Ui, i: &Invoice) {
        let deposits = self
            .d
            .ops
            .deposits
            .iter()
            .filter(|x| x.customer == i.customer && self.d.deposit_available(x.id) > 0)
            .map(|x| ("Deposit", x.id, self.d.deposit_available(x.id)))
            .chain(
                self.d
                    .ops
                    .credits
                    .iter()
                    .filter(|x| x.customer == i.customer && self.d.credit_available(x.id) > 0)
                    .map(|x| ("Credit", x.id, self.d.credit_available(x.id))),
            )
            .collect::<Vec<_>>();
        for (kind, id, available) in deposits {
            ui.horizontal(|ui| {
                ui.label(format!("{kind} {id} available · {}", money(available)));
                if self.d.balance(i) > 0 && ui.button("Apply to this invoice").clicked() {
                    let amount = available.min(self.d.balance(i));
                    self.commit(|d| d.apply_customer_funds(kind, id, i.id, amount, &today()));
                }
            });
        }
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
                "Suppliers",
                "Recurring bills",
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
            1 => self.vendor_panel(ui),
            2 => self.recurring_panel(ui),
            3 => self.assets_panel(ui),
            4 => self.interest_panel(ui),
            5 => self.import_recovery(ui),
            _ => self.company_controls(ui),
        }
    }
    fn open_money(&mut self, action: &str, target: u64, party: u64, amount: i64) {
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
        ui.label(RichText::new(&self.work.action).size(23.).strong());
        if self.work.action == "Customer deposit" || self.work.action == "Taxable prepayment" {
            customer_combo(ui, &self.d, &mut self.work.party, "deposit_customer");
            if self.work.party == 0 {
                muted(ui, "Choose the customer who made this payment before posting.");
            }
        }
        if self.work.action == "Credit invoice" || self.work.action == "Supplier return" {
            field(ui, "Credit / return before tax ($)", &mut self.work.net);
            field(ui, "HST being credited ($)", &mut self.work.tax);
        } else {
            field(ui, "Amount ($)", &mut self.work.amount);
        }
        if self.work.action == "Supplier return" {
            muted(ui,"Aggregate returns are prorated across the purchase's original expense accounts and ITC proportions. Use your accountant's adjustment journal for a different line-specific allocation.");
        }
        if self.work.action == "Taxable prepayment" {
            muted(ui,"Enter the pre-tax advance amount; HST is charged now and offset when applied to the final invoice.");
        } else if self.work.action == "Customer deposit" {
            muted(ui,"A deposit is held as a liability until applied. Use Taxable prepayment for an advance payment for an agreed taxable supply.");
        }
        field(ui, "Date (YYYY-MM-DD)", &mut self.work.date);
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
            Ok(()) => {
                self.work.document = Some(p);
                self.work.document_text = lines;
                self.work.document_title = name.into();
                self.work.email_subject = format!("{} · {name}", self.d.settings.shop);
                self.work.email_to = email.into();
                self.work.printers = printers();
                self.work.printer = self.work.printers.default.clone();
                self.dialog = "print".into()
            }
            Err(e) => self.error = e,
        }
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
        customer_combo(ui, &self.d, &mut self.work.party, "statement_customer");
        if self.work.party == 0 {
            muted(ui, "Choose a customer to preview their balance and create a statement.");
            return;
        }
        ui.horizontal(|ui| {
            ui.add(TextEdit::singleline(&mut self.from).desired_width(110.));
            ui.label("to");
            ui.add(TextEdit::singleline(&mut self.to).desired_width(110.));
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
        let rows = self
            .d
            .statement_rows(self.work.party, self.work.statement_vehicle);
        let opening = rows
            .iter()
            .filter(|r| r.0 < self.from)
            .map(|r| r.3)
            .sum::<i64>();
        let mut balance = opening;
        let mut lines = vec![
            self.d.settings.shop.clone(),
            if self.work.reminder {
                "PAYMENT REMINDER"
            } else {
                "CUSTOMER STATEMENT"
            }
            .into(),
            self.d.customer(self.work.party),
            format!("Period: {} to {}", self.from, self.to),
            format!("Opening balance: {}", money(opening)),
            String::new(),
        ];
        if self.work.reminder {
            lines.push("Please review the outstanding balance below and contact us to arrange payment. Thank you.".into());
        }
        report_row(ui, "Opening balance", opening, true);
        for (date, reference, memo, amount) in rows
            .into_iter()
            .filter(|r| r.0 >= self.from && r.0 <= self.to)
        {
            balance += amount;
            ui.horizontal(|ui| {
                ui.label(&date);
                ui.label(&reference);
                ui.label(&memo);
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.label(money(amount));
                });
            });
            lines.push(format!("{date} {reference} {memo} {}", money(amount)));
        }
        ui.separator();
        report_row(ui, "Closing balance", balance, true);
        lines.push(format!("Closing balance: {}", money(balance)));
        lines.push(format!(
            "Unapplied deposits: {} · credits: {}",
            money(self.d.customer_deposit(self.work.party)),
            money(self.d.customer_credit(self.work.party))
        ));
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
            self.prepare_text_document(&title, lines, &email);
        }
    }
    pub(super) fn purchase_toolbar(&mut self, ui: &mut Ui) {
        ui.horizontal_wrapped(|ui| {
            if ui.button("Suppliers").clicked() {
                self.page = 9;
                self.work.tab = 1;
            }
            if ui.button("Recurring bills & renewal alerts").clicked() {
                self.page = 9;
                self.work.tab = 2;
            }
            if ui.button("Fixed assets").clicked() {
                self.page = 9;
                self.work.tab = 3;
            }
        });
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
        ui.horizontal(|ui| {
            ui.label("Date");
            let previous_date = self.expense.date.clone();
            let automatic_due = self.d.vendor_due_date(&self.expense.vendor, &previous_date);
            if ui
                .add(TextEdit::singleline(&mut self.expense.date).desired_width(115.))
                .changed()
                && self.expense.due == automatic_due
            {
                self.expense.due = self
                    .d
                    .vendor_due_date(&self.expense.vendor, &self.expense.date);
            }
            ui.label("Due");
            ui.add(TextEdit::singleline(&mut self.expense.due).desired_width(115.));
            ui.checkbox(&mut self.expense.paid, "Paid now");
        });
        if self.expense.paid {
            account_combo(ui, &self.d, &mut self.work.account, "purchase_bank", true);
        }
        ui.separator();
        let accounts = self
            .d
            .ops
            .accounts
            .iter()
            .filter(|a| a.active && a.kind == "Expense")
            .map(|a| a.name.clone())
            .collect::<Vec<_>>();
        let mut remove = None;
        for (k, l) in self.work.purchase_lines.iter_mut().enumerate() {
            ui.push_id(k, |ui| {
                card().fill(bg_color()).show(ui, |ui| {
                    ui.add(
                        TextEdit::singleline(&mut l.description)
                            .hint_text("Purchase description / part")
                            .desired_width(f32::INFINITY),
                    );
                    ui.horizontal(|ui| {
                        ComboBox::from_id_salt("purchase_cat")
                            .selected_text(&l.category)
                            .show_ui(ui, |ui| {
                                for a in &accounts {
                                    ui.selectable_value(&mut l.category, a.clone(), a);
                                }
                            });
                        ui.label("Net $");
                        ui.add(TextEdit::singleline(&mut l.net).desired_width(90.));
                        ui.label("HST $");
                        ui.add(TextEdit::singleline(&mut l.hst).desired_width(90.));
                        if ui.small_button("13%").clicked() {
                            if let Ok(n) = cents(&l.net) {
                                l.hst = format!(
                                    "{:.2}",
                                    tax(n, self.d.tax_rate(&self.expense.date)) as f64 / 100.
                                );
                            }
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
        if primary(
            ui,
            if self.expense.paid {
                "Save paid expense"
            } else {
                "Save supplier bill"
            },
        )
        .clicked()
        {
            if self.protect(&self.expense.date) {
                self.error = "Confirm the locked-period entry first".into();
                return;
            }
            let lines = self
                .work
                .purchase_lines
                .iter()
                .map(|l| {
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
        report_row(ui, "Total", e.net + e.hst, true);
        report_row(ui, "Unpaid balance", self.d.bill_balance(&e), true);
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
        for credit in self
            .d
            .ops
            .vendor_credits
            .clone()
            .into_iter()
            .filter(|c| c.vendor == e.vendor && self.d.vendor_credit_available(c.id) > 0)
            .collect::<Vec<_>>()
        {
            ui.horizontal(|ui| {
                ui.label(format!(
                    "Supplier credit {} available {}",
                    credit.id,
                    money(self.d.vendor_credit_available(credit.id))
                ));
                if self.d.bill_balance(&e) > 0 && ui.button("Apply supplier credit").clicked() {
                    let n = self
                        .d
                        .vendor_credit_available(credit.id)
                        .min(self.d.bill_balance(&e));
                    self.commit(|d| d.apply_vendor_credit(credit.id, e.id, n, &today()));
                }
            });
        }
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
        }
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
    fn vendor_panel(&mut self, ui: &mut Ui) {
        if primary(ui, "+ Add supplier").clicked() {
            self.work.vendor = Vendor {
                category: "Parts & supplies".into(),
                ..Default::default()
            };
            self.dialog = "vendor".into();
        }
        for v in self.d.ops.vendors.clone() {
            card().show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label(RichText::new(&v.name).size(18.).strong());
                    ui.label(&v.phone);
                    ui.label(&v.email);
                    if let Some(terms) = self
                        .d
                        .payment_terms(v.payment_terms_id.or(self.d.ops.default_vendor_terms_id))
                    {
                        ui.label(RichText::new(format!("Terms: {}", terms.name)).color(muted_color()));
                    }
                    if ui.button("Edit").clicked() {
                        self.work.vendor = v.clone();
                        self.workspace_tab = 0;
                        self.dialog = "vendor".into()
                    }
                });
                let balance = self
                    .d
                    .expenses
                    .iter()
                    .filter(|e| e.vendor == v.name)
                    .map(|e| self.d.bill_balance(e))
                    .sum();
                report_row(ui, "Bills owing", balance, false);
                for e in self
                    .d
                    .expenses
                    .clone()
                    .into_iter()
                    .filter(|e| e.vendor == v.name)
                {
                    if ui
                        .link(format!(
                            "EXP-{} · {} · {}",
                            e.id,
                            e.date,
                            money(e.net + e.hst)
                        ))
                        .clicked()
                    {
                        self.work.target = e.id;
                        self.dialog = "purchase_detail".into()
                    }
                }
            });
            ui.add_space(10.);
        }
    }
    pub(super) fn vendor_form(&mut self, ui: &mut Ui) {
        let existing = self.work.vendor.id != 0;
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
            ui.label(RichText::new(&self.work.vendor.name).size(24.).strong());
            ui.horizontal_wrapped(|ui| {
                customer_metric(ui, "BILLS OWING", &money(balance));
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
            ui.horizontal(|ui| {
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
                let expenses = self
                    .d
                    .expenses
                    .iter()
                    .filter(|expense| expense.vendor == self.work.vendor.name)
                    .cloned()
                    .collect::<Vec<_>>();
                if expenses.is_empty() {
                    muted(ui, "No supplier bills recorded yet.");
                }
                for expense in expenses.iter().rev() {
                    card().inner_margin(12).show(ui, |ui| {
                        ui.horizontal(|ui| {
                            if ui
                                .link(RichText::new(format!("EXP-{}", expense.id)).strong())
                                .clicked()
                            {
                                self.work.target = expense.id;
                                self.dialog = "purchase_detail".into();
                            }
                            ui.label(&expense.memo);
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                ui.label(RichText::new(money(expense.net + expense.hst)).strong());
                            });
                        });
                        muted(ui, &format!("{} · due {}", expense.date, expense.due));
                    });
                    ui.add_space(7.);
                }
                return;
            }
            if self.workspace_tab == 2 {
                let activity = self
                    .d
                    .audit
                    .iter()
                    .filter(|entry| entry.action.contains(&self.work.vendor.name))
                    .rev()
                    .collect::<Vec<_>>();
                if activity.is_empty() {
                    muted(ui, "Supplier changes and transactions will appear here.");
                }
                for entry in activity {
                    ui.label(RichText::new(&entry.action).strong());
                    muted(ui, &entry.time);
                    ui.separator();
                }
                return;
            }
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
        account_combo(
            ui,
            &self.d,
            &mut self.work.vendor.category,
            "vendor_category",
            false,
        );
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
    fn recurring_panel(&mut self, ui: &mut Ui) {
        if primary(ui, "+ Recurring expense").clicked() {
            self.work.recurring = Recurring {
                next_date: today(),
                months: 1,
                claimable: 100,
                alert_days: 30,
                enabled: true,
                ..Default::default()
            };
            self.dialog = "recurring".into();
        }
        for r in self.d.ops.recurring.clone() {
            card().show(ui, |ui| {
                ui.label(RichText::new(&r.vendor).size(18.).strong());
                ui.label(format!(
                    "Next bill {} · every {} month(s) · {}",
                    r.next_date,
                    r.months,
                    money(r.net + r.hst)
                ));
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
        account_combo(
            ui,
            &self.d,
            &mut self.work.recurring.category,
            "recurring_category",
            false,
        );
        money_drag(ui, "Amount before HST", &mut self.work.recurring.net);
        money_drag(ui, "HST", &mut self.work.recurring.hst);
        ui.add(
            DragValue::new(&mut self.work.recurring.claimable)
                .range(0..=100)
                .suffix("% claimable HST"),
        );
        field(ui, "Next bill date", &mut self.work.recurring.next_date);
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
        field(ui, "Acquisition date", &mut self.work.asset.date);
        money_drag(ui, "Cost before HST", &mut self.work.asset.cost);
        field(ui, "Eligible HST input tax credit ($)", &mut self.work.tax);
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
            "↓  Export transactions",
        );
        ui.horizontal(|ui| {
            account_combo(ui, &self.d, &mut self.work.account, "bank_view", true);
            if ui.button("Transfer money").clicked() {
                self.work.amount.clear();
                self.work.memo.clear();
                self.work.date = today();
                self.dialog = "transfer".into()
            }
            if ui.button("Import bank CSV").clicked() {
                self.work.import_kind = "Bank transactions".into();
                self.page = 9;
                self.work.tab = 5;
            }
        });
        report_row(
            ui,
            "Book balance",
            self.d.account(&self.work.account, "0000", &today()),
            true,
        );
        ui.horizontal_wrapped(|ui| {
            for (k, n) in [
                "Ledger transactions",
                "Imported statement rows",
                "Reconcile statement",
                "Completed reconciliations",
            ]
            .iter()
            .enumerate()
            {
                ui.selectable_value(&mut self.work.bank_tab, k, *n);
            }
        });
        ui.add_space(12.);
        match self.work.bank_tab {
            0 => {
                card().show(ui, |ui| {
                    for (n, date, memo, amount) in self
                        .d
                        .bank_entries(&self.work.account, &today())
                        .into_iter()
                        .rev()
                    {
                        if !crate::records::matches(
                            &self.search,
                            &format!("{date} {memo} {}", money(amount)),
                        ) {
                            continue;
                        }
                        ui.horizontal(|ui| {
                            muted(ui, &date);
                            if ui.link(memo).clicked() {
                                self.open_record(crate::records::Target::Journal(n), false);
                            }
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                if self.d.ops.reconciliations.iter().any(|r| {
                                    !r.reversed
                                        && r.account == self.work.account
                                        && r.entries.contains(&n)
                                }) {
                                    badge(ui, "Reconciled");
                                }
                                ui.label(money(amount));
                            });
                        });
                        ui.separator();
                    }
                });
            }
            1 => {
                ui.checkbox(&mut self.work.bank_unmatched_only, "Unmatched rows only");
                for r in self
                    .d
                    .ops
                    .bank_rows
                    .clone()
                    .into_iter()
                    .filter(|r| {
                        r.account == self.work.account
                            && (!self.work.bank_unmatched_only || r.matched.is_none())
                            && crate::records::matches(
                                &self.search,
                                &format!("{} {} {}", r.date, r.description, money(r.amount)),
                            )
                    })
                    .collect::<Vec<_>>()
                {
                    card().show(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.label(&r.date);
                            ui.label(&r.description);
                            ui.label(RichText::new(money(r.amount)).strong());
                            if let Some(entry) = r.matched {
                                badge(ui, "Matched");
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
                            } else if ui.button("Review / match").clicked() {
                                self.work.bank_row = r.id;
                                let matched_entries = self
                                    .d
                                    .ops
                                    .bank_rows
                                    .iter()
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
                                self.dialog = "bank_match".into()
                            }
                        });
                    });
                    ui.add_space(8.);
                }
            }
            2 => self.reconciliation_form(ui),
            _ => {
                for r in self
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
                    .collect::<Vec<_>>()
                {
                    card().show(ui, |ui| {
                        ui.label(format!(
                            "{} · opening {} · closing {} · {} cleared entries · difference $0.00",
                            r.date,
                            money(r.opening),
                            money(r.closing),
                            r.entries.len()
                        ));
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
        field(ui, "Amount ($)", &mut self.work.amount);
        field(ui, "Date", &mut self.work.date);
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
                    .any(|row| row.id != r.id && row.matched == Some(entry.0));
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
                self.dialog.clear()
            }
        }
        ui.separator();
        ui.label(RichText::new("Or record a new non-tax transaction").strong());
        account_combo(ui, &self.d, &mut self.work.category, "bank_category", false);
        muted(ui,"For taxable purchases or customer payments, enter the expense/payment first, then match it here. No automatic categorizing rules are applied.");
        if ui.button("Post to selected account and match").clicked() {
            let category = self.work.category.clone();
            self.commit(|d| d.categorize_bank(r.id, &category));
            if self.error.is_empty() {
                self.dialog.clear()
            }
        }
    }
    fn reconciliation_form(&mut self, ui: &mut Ui) {
        card().show(ui, |ui| {
            if let Some(last) = self
                .d
                .ops
                .reconciliations
                .iter()
                .filter(|r| r.account == self.work.account && !r.reversed)
                .max_by(|a, b| a.date.cmp(&b.date))
            {
                ui.label(format!(
                    "Previous statement {} closed at {}",
                    last.date,
                    money(last.closing)
                ));
                if ui.button("Use previous closing as opening").clicked() {
                    self.work.reconciliation_opening = format!("{:.2}", last.closing as f64 / 100.);
                }
            }
            field(ui, "Statement ending date", &mut self.work.reconc_date);
            field(
                ui,
                "Statement opening balance ($)",
                &mut self.work.reconciliation_opening,
            );
            field(
                ui,
                "Statement closing balance ($)",
                &mut self.work.reconciliation_closing,
            );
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
                        && crate::records::matches(
                            &self.search,
                            &format!("{} {} {}", e.1, e.2, money(e.3)),
                        )
                })
                .collect::<Vec<_>>();
            let valid = entries.iter().map(|e| e.0).collect::<BTreeSet<_>>();
            self.work
                .reconciliation_entries
                .retain(|n| valid.contains(n));
            let mut cleared = 0;
            for (n, date, memo, amount) in entries {
                let mut selected = self.work.reconciliation_entries.contains(&n);
                if ui
                    .checkbox(
                        &mut selected,
                        format!("{date} · {memo} · {}", money(amount)),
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
                    cleared += amount
                }
            }
            let opening = cents(&self.work.reconciliation_opening).unwrap_or(0);
            let closing = cents(&self.work.reconciliation_closing).unwrap_or(0);
            report_row(ui, "Cleared change", cleared, false);
            report_row(
                ui,
                "Statement difference",
                closing - opening - cleared,
                true,
            );
            if primary(ui, "Finish reconciliation").clicked() {
                let account = self.work.account.clone();
                let date = self.work.reconc_date.clone();
                let selected = self.work.reconciliation_entries.iter().copied().collect();
                let opening = cents(&self.work.reconciliation_opening);
                let closing = cents(&self.work.reconciliation_closing);
                self.commit(|d| d.reconcile(&account, &date, opening?, closing?, selected));
                if self.error.is_empty() {
                    self.work.reconciliation_entries.clear()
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
        card().show(ui,|ui|{ui.label(RichText::new("Monthly interest policy").size(20.).strong());ui.checkbox(&mut self.work.policy_enabled,"Enable interest proposals");ui.checkbox(&mut self.work.policy_auto,"Automatically post proposed charges");ui.checkbox(&mut self.work.policy_approved,"I have approved the interest policy and customer wording with my adviser");field(ui,"Annual rate (%)",&mut self.settings.annual_rate);ui.add(DragValue::new(&mut self.settings.grace).range(0..=3650).suffix(" default grace days"));field(ui,"Only invoices dated on/after",&mut self.settings.cutoff);muted(ui,"First monthly charge is one month after the due date plus grace period; later posted charges compound monthly. Imported history never accrues. Individual invoice overrides are on invoice details.");if primary(ui,"Save policy and propose due charges").clicked(){let settings=self.settings.clone();let enabled=self.work.policy_enabled;let auto=self.work.policy_auto;let approved=self.work.policy_approved;self.commit(|d|{if !date_valid(&settings.cutoff)||cents(&settings.annual_rate)?<0||cents(&settings.annual_rate)?>6000{return Err("Check the cutoff and annual rate".into())}if enabled&&!approved{return Err("Review and approve the policy before enabling interest".into())}d.settings=settings;d.ops.interest_enabled=enabled;d.ops.interest_auto_post=auto;d.ops.interest_approved=approved;d.log("Interest policy updated");d.propose_interest(&today())?;Ok(())});}});
        ui.add_space(12.);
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
            field(ui, "Proposed charge ($)", &mut self.work.amount);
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
        field(ui, "Journal date", &mut self.work.journal_date);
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
            ComboBox::from_id_salt("report_collection")
                .selected_text(
                    [
                        "Standard reports",
                        "Trial balance",
                        "Cash flow",
                        "Full balance sheet",
                        "Sales analysis",
                        "Expense analysis",
                        "Accountant package",
                        "HST filing & payments",
                        "Saved reports",
                    ][self.work.extra_report],
                )
                .show_ui(ui, |ui| {
                    for (k, n) in [
                        "Standard reports",
                        "Trial balance",
                        "Cash flow",
                        "Full balance sheet",
                        "Sales analysis",
                        "Expense analysis",
                        "Accountant package",
                        "HST filing & payments",
                        "Saved reports",
                    ]
                    .iter()
                    .enumerate()
                    {
                        ui.selectable_value(&mut self.work.extra_report, k, *n);
                    }
                });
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
                card().show(ui, |ui| {
                    ui.label(RichText::new("Trial balance").size(22.).strong());
                    let mut dr = 0;
                    let mut cr = 0;
                    for (a, k, n) in self.d.trial_balance("0000", &self.to) {
                        if n == 0 {
                            continue;
                        }
                        ui.horizontal(|ui| {
                            ui.label(format!("{a} · {k}"));
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                ui.label(format!(
                                    "{} {}",
                                    if n >= 0 { "Dr" } else { "Cr" },
                                    money(n.abs())
                                ));
                            });
                        });
                        dr += n.max(0);
                        cr += (-n).max(0);
                    }
                    ui.separator();
                    report_row(ui, "Total debits", dr, true);
                    report_row(ui, "Total credits", cr, true);
                    report_row(ui, "Difference", dr - cr, true);
                });
                true
            }
            2 => {
                let (op, invest, fin) = self.d.cash_flow(&self.from, &self.to);
                card().show(ui,|ui|{ui.label(RichText::new("Cash flow").size(22.).strong());report_row(ui,"Operating cash movement",op,false);report_row(ui,"Investing cash movement",invest,false);report_row(ui,"Financing cash movement",fin,false);ui.separator();report_row(ui,"Net movement in cash and bank accounts",op+invest+fin,true);muted(ui,"Transfers between cash accounts cancel out; acquiring assets is investing, and owner/loan movements are financing.");});
                true
            }
            3 => {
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
                    for (a, k, n) in self.d.trial_balance(&self.from, &self.to) {
                        if k == "Expense" {
                            report_row(ui, &a, n, false)
                        }
                    }
                    report_row(ui, "Total costs", self.d.costs(&self.from, &self.to), true);
                });
                true
            }
            6 => {
                card().show(ui, |ui| {
                    ui.label(RichText::new("Year-end accountant package").size(22.).strong());
                    ui.label("Creates detailed CSV records, a complete JSON export, trial balance, and a PDF summary of profit, HST, and cash movements for the selected period.");
                    if primary(ui, "Create accountant package").clicked() {
                        self.save_accountant_package(true);
                    }
                });
                true
            }
            7 => {
                self.hst_report(ui);
                true
            }
            _ => {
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
                        report_row(ui, &a, n, false)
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
        card().show(ui,|ui|{ui.label(RichText::new("Sales and billed hours").size(22.).strong());muted(ui,"Line-group tax/discount allocations are analytical estimates; use the posted ledger and HST report for exact return totals. Credits are listed separately below.");for(k,(net,hst,hours))in groups{ui.horizontal(|ui|{ui.label(k);ui.with_layout(Layout::right_to_left(Align::Center),|ui|{ui.label(format!("Net {} · HST {} · {:.2} h",money(net),money(hst),hours as f64/100.));});});}let credits=self.d.ops.credits.iter().filter(|c|c.date>=self.from&&c.date<=self.to).map(|c|c.net).sum();report_row(ui,"Sales credits in period",credits,false);});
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
            field(ui, "111 · Other eligible rebates ($)", &mut self.work.rebates);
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
        field(ui, "Amount ($)", &mut self.work.amount);
        field(ui, "Date", &mut self.work.date);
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
            field(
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
        if !date_valid(&self.from) || !date_valid(&self.to) || self.from > self.to {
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
    fn employee_settings(&mut self, ui: &mut Ui) {
        card().show(ui, |ui| {
            ui.label(RichText::new("Employees").size(21.).strong());
            muted(
                ui,
                "Assign billed service hours to employees. This is reporting attribution, not time-clock or payroll tracking.",
            );
            ui.horizontal(|ui| {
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
            employees.sort_by_key(|name| name.to_lowercase());
            let mut remove = None;
            for name in employees {
                ui.horizontal(|ui| {
                    ui.label(&name);
                    if ui.small_button("Remove").clicked() {
                        remove = Some(name.clone());
                    }
                });
            }
            if let Some(name) = remove {
                self.remove_employee(&name);
            }
            if self.d.ops.employees.is_empty() {
                muted(ui, "No employees yet. Add one to make them available on labour lines.");
            }
            ui.separator();
            self.unassigned_labour_queue(ui);
        });
    }

    fn unassigned_labour_queue(&mut self, ui: &mut Ui) {
        let mut invoices: Vec<_> = self
            .d
            .invoices
            .iter()
            .filter(|invoice| self.d.allows_labour_attribution(invoice))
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
            muted(ui, "No unassigned labour on posted invoices.");
            return;
        }

        let mut open = None;
        let count = invoices.len();
        let unit = if count == 1 { "invoice" } else { "invoices" };
        CollapsingHeader::new(format!("Unassigned labour · {count} {unit}"))
            .id_salt("employee_unassigned_labour")
            .show(ui, |ui| {
                muted(
                    ui,
                    "Open an invoice to assign its labour without correcting or reposting it.",
                );
                invoices.sort_unstable_by(|(a, _), (b, _)| b.date.cmp(&a.date).then(b.id.cmp(&a.id)));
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
            d.ops.employees.push(name.clone());
            d.log(format!("Employee added · {name}"));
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

    pub(super) fn operational_settings(&mut self, ui: &mut Ui) {
        self.estimate_preferences(ui);
        ui.add_space(18.);
        self.employee_settings(ui);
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
            for r in &self.d.ops.rates {
                ui.label(format!("{} · {:.2}%", r.date, r.bps as f64 / 100.));
            }
            ui.horizontal(|ui| {
                ui.add(TextEdit::singleline(&mut self.work.rate_date).desired_width(110.));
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
            field(ui, "Signed opening balance ($): debit positive, credit negative", &mut self.work.amount);
            field(ui, "Opening date", &mut self.work.date);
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
        let mut balances = chart_balances(&self.d, &self.from, through);
        let mut rows = Vec::new();
        for account in &self.d.ops.accounts {
            let balance = balances.remove(account.name.as_str()).unwrap_or_default();
            if crate::estimates::text_matches(&self.search, &account.name) {
                rows.push((account.name.as_str(), Some(account), balance));
            }
        }
        rows.extend(
            balances.into_iter()
                .filter(|(name, _)| crate::estimates::text_matches(&self.search, name))
                .map(|(name, balance)| (name, None, balance)),
        );
        rows.sort_by_cached_key(|(name, account, _)| {
            (account.map_or((5, 0), chart_account_group), name.to_lowercase())
        });

        card().inner_margin(12).show(ui, |ui| {
            ui.horizontal_wrapped(|ui| {
                ui.label(RichText::new("Accounts").size(19.).strong());
                muted(ui, &format!("{} shown", rows.len()));
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if primary(ui, "+ New account").clicked() {
                        self.work.chart_form = Some(ChartForm::New);
                    }
                });
            });
            muted(ui, &format!("Net change: {} to {through} · Ending balance: through {through} · Debit positive, credit negative", self.from));
            ui.add_space(6.);
            if rows.is_empty() {
                muted(ui, if self.search.trim().is_empty() {
                    "No accounts in this chart."
                } else {
                    "No accounts match the page filter."
                });
                return;
            }

            ScrollArea::horizontal().id_salt("chart_accounts_table").show(ui, |ui| {
                ui.spacing_mut().item_spacing.y = 0.;
                let widths = [210., 106., 76., 136., 88., 76., 108., 142., 62.];
                chart_table_header(ui, &widths, [
                    "Account", "Type", "Class", "Invoice category", "Cash / bank", "Status", "Net Change", "Balance at End Date", "Action",
                ], &[6, 7, 8]);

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
                                1 => { chart_table_text(ui, account.map_or("Unclassified", |a| &a.kind)); false }
                                2 => { chart_table_text(ui, account.map_or("—", Account::reporting_class)); false }
                                3 => {
                                    let category = match account {
                                        Some(a) if a.kind == "Revenue" => chart_sales_label(&a.sales_category),
                                        _ => "—",
                                    };
                                    chart_table_text(ui, category);
                                    false
                                }
                                4 => { chart_table_text(ui, if account.is_some_and(|a| a.cash) { "Yes" } else { "—" }); false }
                                5 => {
                                    chart_table_text(ui, match account {
                                        Some(a) if a.active => "Active",
                                        Some(_) => "Inactive",
                                        None => "Unlisted",
                                    });
                                    false
                                }
                                 6 | 7 => chart_table_link(ui, RichText::new(money(if col == 6 { change } else { balance })).monospace())
                                    .on_hover_text("View account ledger").clicked(),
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
                                self.work.chart_split = None;
                            }
                        });
                    });
                }
            });
            ui.add_space(6.);
            muted(ui, "Select an account name or balance to open its ledger. Invoice category mappings affect new invoice lines only.");
        });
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
        if ui.button("Back to accounts").clicked() {
            self.work.chart_ledger = None;
            self.work.chart_split = None;
            return;
        }
        ui.heading(format!("{account} ledger"));
        let balance = self.d.account(account, "0000", &self.to);
        let change = self.d.account(account, &self.from, &self.to);
        muted(ui, &format!("Net change: {} · Balance through {}: {} · Debit positive, credit negative", money(change), self.to, money(balance)));

        if let Some((index, split)) = self.work.chart_split {
            if let Some(entry) = self.d.journal.get(index).filter(|entry| {
                split < entry.splits.len() && entry.date >= self.from && entry.date <= self.to
                    && entry.splits.iter().any(|(name, _)| name == account)
            }) {
                let entry = entry.clone();
                card().show(ui, |ui| {
                    ui.horizontal_wrapped(|ui| {
                        ui.heading(&entry.reference);
                        muted(ui, &format!("{} · {}", entry.date, entry.journal));
                        if ui.small_button("Close transaction").clicked() {
                            self.work.chart_split = None;
                        }
                    });
                    if !entry.memo.is_empty() {
                        ui.label(&entry.memo);
                    }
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

        let rows = chart_ledger_rows(&self.d, account).into_iter().filter(|(index, _)| {
            let date = &self.d.journal[*index].date;
            date >= &self.from && date <= &self.to
        }).collect::<Vec<_>>();
        if rows.is_empty() {
            muted(ui, "No journal entries are posted to this account in the selected period.");
            return;
        }
        muted(ui, "Select a reference to inspect the posted transaction and its source.");
        card().inner_margin(12).show(ui, |ui| {
            ScrollArea::horizontal().id_salt(("chart_ledger", account)).show(ui, |ui| {
                ui.spacing_mut().item_spacing.y = 0.;
                let mut widths = [100., 146., 160., 108., 108.];
                chart_fill_width(ui, &mut widths, 2);
                chart_table_header(ui, &widths, ["Date", "Reference", "Journal / memo", "Debit", "Credit"], &[3, 4]);
                for (row, (index, split)) in rows.into_iter().enumerate() {
                    ui.push_id((index, split), |ui| {
                        let entry = &self.d.journal[index];
                        let reference = if entry.reference.is_empty() { "Journal entry" } else { &entry.reference };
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
fn chart_section_fill() -> Color32 { pale_color() }

fn chart_stripe(index: usize) -> Option<Color32> {
    (index % 2 == 0).then_some(bg_color())
}

fn chart_fill_width(ui: &Ui, widths: &mut [f32], flex: usize) {
    widths[flex] += (ui.available_width() - widths.iter().sum::<f32>()).max(0.);
}

fn chart_table_row(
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

fn chart_ledger_rows(data: &Data, account: &str) -> Vec<(usize, usize)> {
    let mut rows = Vec::new();
    for (index, entry) in data.journal.iter().enumerate() {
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
    fn chart_drafts_and_drilldown_round_trip_in_workspace_state() {
        let mut work = WorkState::default();
        let mut draft = Account { name: "Renamed account".into(), ..Default::default() };
        draft.reporting_class = "COGS".into();
        work.chart_drafts.insert("Previous name".into(), draft);
        work.chart_form = Some(ChartForm::Edit("Previous name".into()));
        work.chart_ledger = Some("Previous name".into());
        work.chart_split = Some((3, 1));

        let mut restored = WorkState::default();
        restored.restore_view(&work.view());
        assert_eq!(restored.chart_drafts["Previous name"].name, "Renamed account");
        assert_eq!(restored.chart_drafts["Previous name"].reporting_class, "COGS");
        assert!(matches!(restored.chart_form, Some(ChartForm::Edit(name)) if name == "Previous name"));
        assert_eq!(restored.chart_ledger.as_deref(), Some("Previous name"));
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
        let output = render(&ctx, &mut app, vec![]);
        assert!(label(&output, "OPENING · #1").is_none());
        assert!(label(&output, "FUTURE · #1").is_none());
        click(&ctx, &mut app, label(&output, "SAMPLE · #1").unwrap().center());
        assert_eq!(app.work.chart_split, Some((0, 0)));
        assert!(app.work.chart_drafts.contains_key("Sample revenue"));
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
                id: 0, vendor: vendor.into(), category: "Parts & supplies".into(),
                date: "2026-01-02".into(), due: "2026-01-02".into(), net: 0, hst: 0,
                claimable: 100, paid: false, memo: String::new(), voided: false,
            },
            ["Pads", "Rotors"].into_iter().map(|description| PurchaseLine {
                description: description.into(), category: "Parts & supplies".into(), net: 10_000,
                hst: 1_300, claimable: 50, ..Default::default()
            }).collect(),
            "Bank account",
        ).unwrap();
        data.pay_bill(id, 5000, "Bank account", "2026-01-03").unwrap();
        assert_eq!(chart_ledger_rows(&data, "Parts & supplies"), vec![(0, 0), (0, 1)]);
        assert_eq!(chart_ledger_rows(&data, "Accounts payable"), vec![(1, 0), (0, 3)]);
        assert!(chart_purchase_split_matches(&data, 0, 1, id));
        assert!(!chart_purchase_split_matches(&data, 0, 2, id));
        assert!(!chart_purchase_split_matches(&data, 1, 0, id));
        assert_eq!(crate::records::source(&data, 1), Some(crate::records::Target::Expense(id)));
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
fn money_drag(ui: &mut Ui, label: &str, value: &mut i64) {
    ui.horizontal(|ui| {
        ui.label(label);
        ui.add(
            DragValue::new(value)
                .speed(100)
                .custom_formatter(|v, _| format!("${:.2}", v / 100.))
                .custom_parser(|s| cents(s).ok().map(|n| n as f64)),
        );
    });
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
                                    lines: i.lines.clone(),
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
        card().show(ui,|ui|{ui.label(RichText::new("Money received by payment method").size(21.).strong());let mut total=0;for method in["Cash","Cheque","Credit card","Debit","E-transfer"]{let n=self.d.payments.iter().filter(|p|p.method==method&&p.date>=self.from&&p.date<=self.to).map(|p|self.d.received(p)).sum::<i64>()+self.d.ops.deposits.iter().filter(|p|p.method==method&&p.date>=self.from&&p.date<=self.to).map(|p|p.amount).sum::<i64>();report_row(ui,method,n,false);total+=n;}report_row(ui,"Total invoice payments and deposits",total,true);let refunds=self.d.ops.refunds.iter().filter(|r|r.date>=self.from&&r.date<=self.to).map(|r|r.amount).sum();report_row(ui,"Customer refunds paid",refunds,false);muted(ui,"Deposits are included when received and never counted again when applied. Cash amounts reflect rounding. Interest receipts appear in the bank ledger.");});
    }
}

#[cfg(test)]
mod tests {
    use super::*;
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
}
