use crate::data::*;
use chrono::{Duration, Months, NaiveDate};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Serialize, Deserialize, Default)]
pub struct Account {
    pub name: String,
    pub kind: String,
    pub cash: bool,
    pub active: bool,
    #[serde(default)]
    pub reporting_class: String,
    #[serde(default = "missing_sales_category")]
    pub sales_category: String,
}

// On load, distinguish an older account with no mapping field from an explicit Unassigned.
const MISSING_SALES_CATEGORY: &str = "\0legacy-sales-category";

fn missing_sales_category() -> String {
    MISSING_SALES_CATEGORY.into()
}
impl Account {
    pub fn reporting_class(&self) -> &str {
        if !self.reporting_class.is_empty() {
            &self.reporting_class
        } else if self.kind == "Revenue" {
            "Revenue"
        } else if self.kind == "Expense" && matches!(self.name.as_str(), "Parts" | "Parts & supplies") {
            "COGS"
        } else if self.kind == "Expense" {
            "SG&A"
        } else {
            "Other"
        }
    }
}
#[derive(Clone, Serialize, Deserialize, Default)]
pub struct Vendor {
    pub id: u64,
    pub name: String,
    pub email: String,
    pub phone: String,
    pub address: String,
    pub category: String,
    #[serde(default)]
    pub payment_terms_id: Option<u64>,
}
#[derive(Clone, Serialize, Deserialize, PartialEq, Debug)]
pub struct PaymentTerms {
    pub id: u64,
    pub name: String,
    pub net_days: i64,
    pub active: bool,
}
#[derive(Clone, Serialize, Deserialize)]
pub struct InvoiceEvent {
    pub invoice: u64,
    pub time: String,
    pub action: String,
    pub reason: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub correction: Option<u64>,
    pub customer_name: String,
    pub vehicle_name: String,
    pub snapshot: Invoice,
}

// A reversal and replacement of a sale, not a spendable customer credit.
#[derive(Clone, Serialize, Deserialize)]
pub struct InvoiceCorrection {
    pub id: u64,
    pub invoice: u64,
    pub date: String,
    pub reason: String,
    pub reversed_reference: String,
    pub credit_memo: String,
    pub replacement: String,
    pub fund_adjustments: Vec<String>,
    pub before: Invoice,
    pub after: Invoice,
}

impl Line {
    pub fn is_unassigned_labour(&self) -> bool {
        self.category == "Labour" && self.employee.trim().is_empty()
    }
}

#[derive(Clone, Serialize, Deserialize, Default)]
pub struct Package {
    pub id: u64,
    pub name: String,
    pub lines: Vec<Line>,
    pub target: i64,
}
#[derive(Clone, Serialize, Deserialize, Default)]
pub struct Credit {
    pub id: u64,
    pub invoice: u64,
    pub customer: u64,
    pub date: String,
    pub net: i64,
    pub hst: i64,
    pub reason: String,
}
#[derive(Clone, Serialize, Deserialize, Default)]
pub struct Allocation {
    #[serde(default)]
    pub tax: i64,
    pub source: u64,
    pub invoice: u64,
    pub amount: i64,
    pub date: String,
}
#[derive(Clone, Serialize, Deserialize, Default)]
pub struct Deposit {
    #[serde(default)]
    pub kind: String,
    #[serde(default)]
    pub correction_invoice: Option<u64>,
    #[serde(default)]
    pub prepaid_hst: i64,
    #[serde(default)]
    pub prepaid_net: i64,
    pub id: u64,
    pub customer: u64,
    pub date: String,
    pub amount: i64,
    pub method: String,
    pub account: String,
    pub reference: String,
}
#[derive(Clone, Serialize, Deserialize, Default)]
pub struct Refund {
    #[serde(default)]
    pub tax: i64,
    pub id: u64,
    pub source: u64,
    pub kind: String,
    pub date: String,
    pub amount: i64,
    pub account: String,
    pub reason: String,
}
#[derive(Clone, Serialize, Deserialize, Default)]
pub struct CashRounding {
    pub payment: u64,
    pub actual: i64,
    pub difference: i64,
}
#[derive(Clone, Serialize, Deserialize, Default)]
pub struct BillPayment {
    pub id: u64,
    pub expense: u64,
    pub date: String,
    pub amount: i64,
    pub account: String,
}
#[derive(Clone, Serialize, Deserialize, Default)]
pub struct VendorCredit {
    pub id: u64,
    pub expense: u64,
    pub vendor: String,
    pub date: String,
    pub net: i64,
    pub hst: i64,
    pub itc: i64,
    pub applied: i64,
    pub refunded: i64,
    pub reason: String,
}
#[derive(Clone, Serialize, Deserialize, Default)]
pub struct PurchaseLine {
    pub expense: u64,
    pub description: String,
    pub category: String,
    pub net: i64,
    pub hst: i64,
    pub claimable: i64,
}
#[derive(Clone, Serialize, Deserialize, Default)]
pub struct Recurring {
    pub id: u64,
    pub vendor: String,
    pub category: String,
    pub net: i64,
    pub hst: i64,
    pub claimable: i64,
    pub next_date: String,
    pub months: u32,
    pub renewal: String,
    pub alert_days: i64,
    pub enabled: bool,
    pub automatic: bool,
    #[serde(default)]
    pub customer: Option<u64>,
    #[serde(default)]
    pub vehicle: Option<usize>,
}
#[derive(Clone, Serialize, Deserialize, Default)]
pub struct Attachment {
    pub expense: u64,
    pub file: String,
    pub label: String,
}
#[derive(Clone, Serialize, Deserialize, Default)]
pub struct Asset {
    pub id: u64,
    pub name: String,
    pub date: String,
    pub cost: i64,
    pub residual: i64,
    pub months: u32,
    pub posted_months: Vec<String>,
}
#[derive(Clone, Serialize, Deserialize, Default)]
pub struct Interest {
    pub id: u64,
    pub invoice: u64,
    pub date: String,
    pub amount: i64,
    pub status: String,
    pub reason: String,
    pub paid: i64,
    #[serde(default)]
    pub waived_date: String,
}
#[derive(Clone, Serialize, Deserialize, Default)]
pub struct InterestPayment {
    pub interest: u64,
    pub date: String,
    pub amount: i64,
}
#[derive(Clone, Serialize, Deserialize, Default)]
pub struct InterestRule {
    pub invoice: u64,
    pub mode: String,
    pub grace: i64,
}
#[derive(Clone, Serialize, Deserialize, Default)]
pub struct Rate {
    pub date: String,
    pub bps: i64,
}
#[derive(Clone, Serialize, Deserialize, Default)]
pub struct BankRow {
    pub id: u64,
    pub account: String,
    pub date: String,
    pub description: String,
    pub amount: i64,
    pub fingerprint: String,
    pub matched: Option<usize>,
}
#[derive(Clone, Serialize, Deserialize, Default)]
pub struct Reconciliation {
    pub id: u64,
    pub account: String,
    pub date: String,
    pub opening: i64,
    pub closing: i64,
    pub entries: Vec<usize>,
    #[serde(default)]
    pub reversed: bool,
    #[serde(default)]
    pub reversal_reason: String,
    #[serde(default)]
    pub reversal_date: String,
}
#[derive(Clone, Serialize, Deserialize, Default)]
pub struct TaxAdjustment {
    pub id: u64,
    pub date: String,
    pub line: String,
    pub amount: i64,
    pub reason: String,
}
#[derive(Clone, Serialize, Deserialize, Default)]
pub struct TaxReturn {
    pub id: u64,
    pub from: String,
    pub to: String,
    pub revenue: i64,
    pub hst: i64,
    pub itc: i64,
    pub added: i64,
    pub deducted: i64,
    pub instalments: i64,
    pub rebates: i64,
    pub net: i64,
    pub filed_date: String,
    #[serde(default)]
    pub amends: Option<u64>,
    #[serde(default)]
    pub amendment_reason: String,
}
#[derive(Clone, Serialize, Deserialize, Default)]
pub struct PrintSnapshot {
    pub invoice: u64,
    pub settings: Settings,
    pub customer: Customer,
    pub vehicle: Vehicle,
}
#[derive(Clone, Serialize, Deserialize, Default)]
pub struct SavedReport {
    pub name: String,
    pub report: usize,
    pub from: String,
    pub to: String,
    pub group: String,
}
#[derive(Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct InvoiceMessage {
    pub label: String,
    pub text: String,
}

const RETORQUE_REMINDER: &str =
    "Please return to the shop after driving 100 km to have your wheel lug nuts retorqued.";

#[derive(Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct EmployeeProfile {
    pub email: String,
    pub phone: String,
    pub address: String,
    pub address_extra: String,
    pub city: String,
    pub province: String,
    pub postal_code: String,
    pub job_title: String,
    pub employment_type: String,
    pub start_date: String,
    pub end_date: String,
    pub emergency_name: String,
    pub emergency_relationship: String,
    pub emergency_phone: String,
}

#[derive(Clone, Serialize, Deserialize)]
pub(crate) struct WageRecord {
    pub employee: String,
    pub reference: String,
    pub payroll_reference: String,
    pub gross: i64,
    #[serde(default)]
    pub bonus: i64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub amounts: Option<[i64; 9]>,
    pub net: i64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub run: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub payment: Option<String>,
}

#[derive(Default)]
pub(crate) struct WageSummary<'a> {
    pub totals: [i64; 5],
    pub employees: BTreeMap<&'a str, EmployeeWageSummary<'a>>,
}

#[derive(Default)]
pub(crate) struct EmployeeWageSummary<'a> {
    pub totals: [i64; 5],
    pub periods: BTreeMap<(&'a str, &'a str, Option<&'a str>), [i64; 5]>,
}

pub(crate) const WAGE_LIABILITIES: [&str; 5] = ["Wages payable", "Payroll income tax payable", "CPP payable", "EI payable", "Other payroll deductions payable"];
pub(crate) const WAGE_EXPENSES: [&str; 2] = ["Wages and salaries", "Employer payroll contributions"];

#[derive(Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) enum JournalPayment {
    Customer(u64),
    Supplier(u64),
}

enum ReversalSource {
    Journal,
    Payment(JournalPayment),
    PayrollPayment(String),
}

impl EmployeeProfile {
    pub(crate) fn validate(&self) -> Result<(), String> {
        for (label, date) in [("Start date", &self.start_date), ("End date", &self.end_date)] {
            if !date.is_empty() && !date_valid(date) {
                return Err(format!("{label} must be a valid date (YYYY-MM-DD)."));
            }
        }
        if !self.start_date.is_empty() && !self.end_date.is_empty() && self.end_date < self.start_date {
            return Err("End date cannot be before start date.".into());
        }
        Ok(())
    }
}

#[derive(Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Operations {
    pub invoice_messages: Vec<InvoiceMessage>,
    pub document_style: crate::branding::DocumentStyle,
    pub estimate_meta: Vec<crate::estimates::EstimateMeta>,
    pub estimate_events: Vec<crate::estimates::EstimateEvent>,
    pub invoice_events: Vec<InvoiceEvent>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub invoice_corrections: Vec<InvoiceCorrection>,
    pub estimate_valid_days: i64,
    #[serde(skip)]
    pub allow_locked: bool,
    pub accounts: Vec<Account>,
    #[serde(skip_serializing_if = "BTreeSet::is_empty")]
    renamed_chart_defaults: BTreeSet<String>,
    pub vendors: Vec<Vendor>,
    pub employees: Vec<String>,
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub employee_profiles: BTreeMap<String, EmployeeProfile>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub(crate) wages: Vec<WageRecord>,
    wages_cogs_migrated: bool,
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub(crate) journal_payments: BTreeMap<usize, JournalPayment>,
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub(crate) journal_reversals: BTreeMap<usize, usize>,
    pub payment_terms: Vec<PaymentTerms>,
    pub default_customer_terms_id: Option<u64>,
    pub default_vendor_terms_id: Option<u64>,
    pub packages: Vec<Package>,
    pub credits: Vec<Credit>,
    pub credit_allocations: Vec<Allocation>,
    pub deposits: Vec<Deposit>,
    pub deposit_allocations: Vec<Allocation>,
    pub refunds: Vec<Refund>,
    pub cash_rounding: Vec<CashRounding>,
    pub bill_payments: Vec<BillPayment>,
    pub vendor_credits: Vec<VendorCredit>,
    pub vendor_allocations: Vec<Allocation>,
    pub purchase_lines: Vec<PurchaseLine>,
    pub recurring: Vec<Recurring>,
    pub attachments: Vec<Attachment>,
    pub assets: Vec<Asset>,
    pub interest: Vec<Interest>,
    pub interest_payments: Vec<InterestPayment>,
    pub interest_rules: Vec<InterestRule>,
    pub rates: Vec<Rate>,
    pub bank_rows: Vec<BankRow>,
    pub reconciliations: Vec<Reconciliation>,
    pub tax_adjustments: Vec<TaxAdjustment>,
    pub tax_returns: Vec<TaxReturn>,
    pub snapshots: Vec<PrintSnapshot>,
    pub saved_reports: Vec<SavedReport>,
    pub bank: String,
    pub entity: String,
    pub fiscal_start: String,
    pub default_terms: i64,
    pub markup_bps: i64,
    pub interest_enabled: bool,
    pub interest_auto_post: bool,
    pub interest_approved: bool,
    pub smtp_email: String,
    pub backup_recipient: String,
    pub backup_day: u32,
    pub backup_enabled: bool,
    pub backup_last_sent: String,
    pub import_batches: Vec<String>,
    pub imported_openings: Vec<u64>,
    pub opening_sources: Vec<(String, u64)>,
    pub invoice_start: u64,
}
impl Default for Operations {
    fn default() -> Self {
        Self {
            invoice_messages: vec![InvoiceMessage {
                label: "Retorque reminder".into(),
                text: RETORQUE_REMINDER.into(),
            }],
            document_style: Default::default(),
            estimate_meta: vec![],
            estimate_events: vec![],
            invoice_events: vec![],
            invoice_corrections: vec![],
            estimate_valid_days: 30,
            allow_locked: false,
            accounts: standard_accounts(),
            renamed_chart_defaults: BTreeSet::new(),
            vendors: vec![],
            employees: vec![],
            employee_profiles: BTreeMap::new(),
            wages: vec![],
            wages_cogs_migrated: false,
            journal_payments: BTreeMap::new(),
            journal_reversals: BTreeMap::new(),
            payment_terms: default_payment_terms(),
            // Normalize maps the legacy numeric default into these selectors.
            default_customer_terms_id: None,
            default_vendor_terms_id: None,
            packages: vec![],
            credits: vec![],
            credit_allocations: vec![],
            deposits: vec![],
            deposit_allocations: vec![],
            refunds: vec![],
            cash_rounding: vec![],
            bill_payments: vec![],
            vendor_credits: vec![],
            vendor_allocations: vec![],
            purchase_lines: vec![],
            recurring: vec![],
            attachments: vec![],
            assets: vec![],
            interest: vec![],
            interest_payments: vec![],
            interest_rules: vec![],
            rates: vec![],
            bank_rows: vec![],
            reconciliations: vec![],
            tax_adjustments: vec![],
            tax_returns: vec![],
            snapshots: vec![],
            saved_reports: vec![],
            bank: "Bank account".into(),
            entity: "Sole proprietor".into(),
            fiscal_start: "01-01".into(),
            default_terms: 0,
            markup_bps: 3000,
            interest_enabled: false,
            interest_auto_post: false,
            interest_approved: false,
            smtp_email: String::new(),
            backup_recipient: String::new(),
            backup_day: 1,
            backup_enabled: false,
            backup_last_sent: String::new(),
            import_batches: vec![],
            imported_openings: vec![],
            opening_sources: vec![],
            invoice_start: 1001,
        }
    }
}
pub fn default_payment_terms() -> Vec<PaymentTerms> {
    [
        (1, "Due on receipt", 0),
        (2, "Net 7", 7),
        (3, "Net 15", 15),
        (4, "Net 30", 30),
        (5, "Net 45", 45),
        (6, "Net 60", 60),
    ]
    .into_iter()
    .map(|(id, name, net_days)| PaymentTerms {
        id,
        name: name.into(),
        net_days,
        active: true,
    })
    .collect()
}

#[cfg(test)]
mod tests {
    use super::{Customer, Data, Expense, Line, Operations, PurchaseLine, Recurring, Vehicle};

    #[test]
    fn older_company_data_defaults_to_an_empty_employee_roster() {
        let operations: Operations =
            serde_json::from_str("{}").expect("default operations should deserialize");

        assert!(operations.employees.is_empty());
        assert!(operations.employee_profiles.is_empty());
    }

    #[test]
    fn employee_roster_survives_serialization() {
        let mut operations = Operations::default();
        operations.employees = vec!["Ari".into(), "Riley".into()];

        let saved = serde_json::to_string(&operations).expect("operations should serialize");
        let loaded: Operations =
            serde_json::from_str(&saved).expect("serialized operations should deserialize");

        assert_eq!(
            loaded.employees,
            vec!["Ari".to_string(), "Riley".to_string()]
        );
    }

    #[test]
    fn employee_profile_round_trips_and_rejects_invalid_dates() {
        let mut operations = Operations::default();
        let mut profile = super::EmployeeProfile {
            address: "123 Test Street".into(),
            start_date: "2024-02-29".into(),
            emergency_phone: "555-0101".into(),
            ..Default::default()
        };
        assert!(profile.validate().is_ok());
        operations.employee_profiles.insert("Ari".into(), profile.clone());
        let loaded: Operations = serde_json::from_value(serde_json::to_value(operations).unwrap()).unwrap();
        assert!(loaded.employee_profiles["Ari"] == profile);
        profile.end_date = "2025-02-29".into();
        assert!(profile.validate().is_err());
        profile.end_date = "2024-02-28".into();
        assert!(profile.validate().is_err());
    }

    #[test]
    fn wages_balance_and_reject_duplicate_or_locked_postings() {
        let mut data = Data::default();
        data.ops.employees.push("Ari".into());
        let amounts = [100_000, 0, 15_000, 5_000, 2_000, 1_000, 5_000, 2_800, 1_200];
        let reference = data.record_wages("Ari", "2026-12-11", "Run 24", amounts, Some("Bank account")).unwrap();
        let entry = data.journal.last().unwrap();
        assert_eq!(entry.reference, reference);
        assert_eq!(entry.splits, [
            ("Wages and salaries".into(), 100_000), ("Employer payroll contributions".into(), 9_000),
            ("Bank account".into(), -77_000), ("Payroll income tax payable".into(), -15_000),
            ("CPP payable".into(), -10_000), ("EI payable".into(), -4_800),
            ("Other payroll deductions payable".into(), -2_200),
        ]);
        assert_eq!(data.ops.wages[0].net, 77_000);
        assert!(data.record_wages("Ari", "2026-12-11", "run 24", amounts, None).is_err());
        assert!(data.wage_splits([100, 0, 101, 0, 0, 0, 0, 0, 0], None).is_err());
        assert!(data.wage_splits(amounts, Some("Credit card")).is_err());
        data.settings.lock_date = "2026-12-12".into();
        assert!(data.record_wages("Ari", "2026-12-12", "Run 25", amounts, None).is_err());
        assert_eq!(data.journal.len(), 1);
        assert_eq!(data.ops.wages.len(), 1);
        data.record_wages("Ari", "2026-12-13", "Run 25", amounts, None).unwrap();
        assert!(data.journal.last().unwrap().splits.contains(&("Wages payable".into(), -77_000)));
    }

    #[test]
    fn wages_are_cogs_for_new_and_existing_books() {
        let mut data = Data::default();
        let wages = |data: &Data| data.ops.accounts.iter().position(|a| a.name == "Wages and salaries").unwrap();
        let index = wages(&data);
        assert_eq!(data.ops.accounts[index].reporting_class(), "COGS");
        data.ops.accounts[index].reporting_class = "SG&A".into();
        data.normalize();
        assert_eq!(data.ops.accounts[wages(&data)].reporting_class(), "COGS");
    }

    #[test]
    fn reversing_payroll_payment_allows_repayment_without_reposting_wages() {
        let mut data = Data::default();
        data.ops.employees.push("Ari".into());
        data.record_wage_run("2026-12-11", "Run 24", &[("Ari".into(), [10_000, 0, 1_000, 0, 0, 0, 0, 0, 0])], Some("Bank account")).unwrap();
        let run = data.ops.wages[0].run.clone().unwrap();
        data.reverse_journal(1, "2026-12-12", "Wrong payment account").unwrap();
        assert!(data.ops.wages[0].payment.is_none());
        assert!(data.pay_wage_run(&run, "2026-12-11", "Bank account").is_err());
        data.pay_wage_run(&run, "2026-12-12", "Bank account").unwrap();
        assert_ne!(data.journal[1].reference, data.journal[3].reference);
        assert_eq!(data.account("Wages and salaries", "0000", "9999"), 10_000);
        assert_eq!(data.account("Wages payable", "0000", "9999"), 0);
    }

    #[test]
    fn same_date_payroll_requires_confirmation_and_gets_a_distinct_run() {
        let mut data = Data::default();
        data.ops.employees.push("Ari".into());
        let rows = [("Ari".into(), [10_000, 0, 0, 0, 0, 0, 0, 0, 0])];
        let date = "2026-12-11";
        data.post_wage_run(date, &rows, None, false).unwrap();
        assert!(data.post_wage_run(date, &rows, None, false).is_err());
        assert_eq!(data.journal.len(), 1);
        data.post_wage_run(date, &rows, None, true).unwrap();
        assert_ne!(data.ops.wages[0].payroll_reference, data.ops.wages[1].payroll_reference);
        assert_eq!(data.wage_summary(date, date, None).employees["Ari"].periods.len(), 2);
    }

    #[test]
    fn wage_summary_uses_inclusive_posting_dates_and_employee_scope() {
        let mut data = Data::default();
        data.ops.employees = vec!["Ari".into(), "Sam".into()];
        let ari = [10_000, 2_000, 1_000, 500, 200, 100, 500, 280, 0];
        let sam = [8_000, 0, 600, 0, 0, 0, 0, 0, 0];
        data.record_wage_run("2026-12-01", "Start", &[("Ari".into(), ari)], None).unwrap();
        data.record_wage_run("2026-12-15", "End", &[("Sam".into(), sam)], Some("Bank account")).unwrap();
        data.record_wage_run("2026-12-16", "Later", &[("Ari".into(), ari)], None).unwrap();

        let summary = data.wage_summary("2026-12-01", "2026-12-15", None);
        assert_eq!(summary.totals, [20_000, 18_000, 2_000, 2_400, 17_600]);
        assert_eq!(summary.employees.len(), 2);
        assert_eq!(summary.employees["Ari"].totals[4], 10_200);
        assert_eq!(summary.employees["Sam"].totals[4], 7_400);
        let ari = data.wage_summary("2026-12-01", "2026-12-15", Some("Ari"));
        assert_eq!(ari.totals, [12_000, 10_000, 2_000, 1_800, 10_200]);
        assert_eq!(ari.employees["Ari"].periods.len(), 1);
        assert!(!ari.employees.contains_key("Sam"));
        let extended = data.wage_summary("2026-12-01", "2026-12-16", None);
        assert_eq!(extended.employees["Ari"].periods.len(), 2);
        assert_eq!(extended.employees["Ari"].totals, [24_000, 20_000, 4_000, 3_600, 20_400]);
        let empty = data.wage_summary("2026-12-02", "2026-12-14", None);
        assert_eq!(empty.totals, [0; 5]);
        assert!(empty.employees.is_empty());
    }

    #[test]
    fn wage_editor_prefills_saved_amounts_and_only_unambiguous_legacy_deductions() {
        let mut data = Data::default();
        data.ops.employees.push("Ari".into());
        let ambiguous = [10_000, 200, 1_000, 300, 100, 0, 300, 140, 0];
        let recoverable = [10_000, 0, 1_000, 300, 0, 0, 300, 0, 0];
        let date = "2026-12-11";
        data.record_wages("Ari", date, "Combined", ambiguous, None).unwrap();
        data.record_wages("Ari", date, "Single contribution", recoverable, None).unwrap();
        assert_eq!(Data::wage_edit_amounts(&data.ops.wages[0], &data.journal[0]), ambiguous.map(Some));

        data.ops.wages[0].amounts = None;
        data.ops.wages[1].amounts = None;
        assert_eq!(Data::wage_edit_amounts(&data.ops.wages[0], &data.journal[0]),
            [Some(10_000), Some(200), Some(1_000), None, None, Some(0), None, None, Some(0)]);
        assert_eq!(Data::wage_edit_amounts(&data.ops.wages[1], &data.journal[1]), recoverable.map(Some));
    }

    #[test]
    fn wage_correction_preserves_original_and_uses_corrected_net_for_payment() {
        let mut data = Data::default();
        data.ops.employees.push("Ari".into());
        let date = "2026-12-11";
        let original = [10_000, 0, 1_000, 0, 0, 0, 0, 0, 0];
        data.record_wage_run(date, "Run 24", &[("Ari".into(), original)], None).unwrap();
        let run = data.ops.wages[0].reference.clone();
        let original_splits = data.journal[0].splits.clone();
        let mut updated = original;
        updated[1] = 2_000;
        data.settings.lock_date = date.into();
        assert!(data.correct_wages(&run, "Missed bonus", updated).is_err());
        assert_eq!(data.journal.len(), 1);
        data.settings.lock_date.clear();
        let replacement = data.correct_wages(&run, "Missed bonus", updated).unwrap();
        assert_eq!(data.journal[0].splits, original_splits);
        assert_eq!(data.journal[1].splits, original_splits.into_iter().map(|(account, value)| (account, -value)).collect::<Vec<_>>());
        assert_eq!(data.journal[2].reference, replacement);
        assert_eq!(data.ops.wages[0].amounts, Some(updated));
        let summary = data.wage_summary(date, date, None);
        assert_eq!(summary.totals, [12_000, 10_000, 2_000, 1_000, 11_000]);
        assert_eq!(summary.employees["Ari"].periods.len(), 1);
        assert_eq!(summary.employees["Ari"].periods[&(date, "Run 24", Some(run.as_str()))], summary.totals);
        assert!(data.correct_wages(&run, "Outdated form", original).is_err());
        data.pay_wage_run(&run, date, "Bank account").unwrap();
        assert_eq!(data.journal[3].splits, [("Wages payable".into(), 11_000), ("Bank account".into(), -11_000)]);
        assert!(data.correct_wages(&replacement, "Changes net", original).is_err());
        updated[0] += 1_000;
        updated[2] += 1_000;
        data.correct_wages(&replacement, "Tax and wages understated", updated).unwrap();
        assert_eq!(data.ops.wages[0].net, 11_000);
        assert_eq!(data.ops.wages[0].payment.as_deref(), Some(data.journal[3].reference.as_str()));
        assert!(!data.journal[4..].iter().any(|entry| entry.splits.iter().any(|(account, _)| account == "Bank account")));
    }

    #[test]
    fn wage_correction_cannot_over_clear_a_remitted_liability() {
        let mut data = Data::default();
        data.ops.employees.push("Ari".into());
        let original = [10_000, 0, 1_000, 0, 0, 0, 0, 0, 0];
        data.record_wage_run("2026-12-11", "Run 24", &[("Ari".into(), original)], None).unwrap();
        let reference = data.ops.wages[0].reference.clone();
        data.remit_payroll("2026-12-12", "Bank account", "CRA-24", [1_000, 0, 0, 0]).unwrap();
        let mut updated = original;
        updated[2] = 900;
        assert!(data.correct_wages(&reference, "Lower tax", updated).unwrap_err().contains("over-clear"));
        assert_eq!(data.journal.len(), 2);
    }

    #[test]
    fn payroll_remittance_clears_only_the_paid_liabilities() {
        let mut data = Data::default();
        data.ops.employees.push("Ari".into());
        let amounts = [100_000, 0, 15_000, 5_000, 2_000, 1_000, 5_000, 2_800, 1_200];
        data.record_wage_run("2026-12-11", "Run 24", &[("Ari".into(), amounts)], None).unwrap();
        assert_eq!(data.payroll_balances("2026-12-10"), [0; 4]);
        assert_eq!(data.payroll_balances("2026-12-11"), [15_000, 10_000, 4_800, 2_200]);
        assert!(data.remit_payroll("2026-12-11", "Bank account", "Mix", [1, 0, 0, 1]).is_err());
        assert!(data.remit_payroll("2026-12-11", "Bank account", "Excess", [0, 10_001, 0, 0]).is_err());
        data.settings.lock_date = "2026-12-11".into();
        assert!(data.remit_payroll("2026-12-11", "Bank account", "Locked", [1, 0, 0, 0]).is_err());
        assert_eq!(data.journal.len(), 1);

        data.remit_payroll("2026-12-12", "Bank account", "CRA-123", [12_000, 10_000, 4_800, 0]).unwrap();
        assert_eq!(data.payroll_balances("2026-12-12"), [3_000, 0, 0, 2_200]);
        assert_eq!(data.journal.last().unwrap().splits, [
            ("Payroll income tax payable".into(), 12_000), ("CPP payable".into(), 10_000),
            ("EI payable".into(), 4_800), ("Bank account".into(), -26_800),
        ]);
        assert!(data.remit_payroll("2026-12-13", "Bank account", "cra-123", [1, 0, 0, 0]).is_err());
        data.remit_payroll("2026-12-13", "Bank account", "Benefits-123", [0, 0, 0, 2_200]).unwrap();
        assert_eq!(data.payroll_balances("2026-12-13"), [3_000, 0, 0, 0]);
        assert!(data.ops.wages[0].payment.is_none());
    }

    #[test]
    fn payroll_run_can_post_and_mark_paid_atomically() {
        let mut data = Data::default();
        data.ops.employees = vec!["Ari".into(), "Sam".into()];
        let rows = [("Ari".into(), [10_000, 5_000, 1_000, 0, 0, 0, 0, 0, 0]),
            ("Sam".into(), [20_000, 0, 2_000, 0, 0, 0, 0, 0, 0])];
        let before = (data.next, data.audit.len());
        let date = "2026-12-11";
        assert!(data.record_wage_run(date, "Run 24", &rows, Some("Credit card")).is_err());
        assert!(data.journal.is_empty() && data.ops.wages.is_empty());
        assert_eq!(before, (data.next, data.audit.len()));

        data.record_wage_run(date, "Run 24", &rows, Some("Bank account")).unwrap();
        assert_eq!(data.journal.len(), 3);
        let payment = &data.journal[2];
        assert_eq!(payment.date, date);
        assert_eq!(payment.splits, [("Wages payable".into(), 32_000), ("Bank account".into(), -32_000)]);
        assert_eq!(data.journal[0].splits[0], ("Wages and salaries".into(), 15_000));
        assert_eq!(data.ops.wages.len(), 2);
        assert_eq!((data.ops.wages[0].gross, data.ops.wages[0].bonus, data.ops.wages[0].net), (15_000, 5_000, 14_000));
        assert!(data.ops.wages.iter().all(|row| row.payment.as_deref() == Some(payment.reference.as_str())));
    }

    #[test]
    fn payroll_run_posts_atomically_and_pays_net_once() {
        let mut data = Data::default();
        data.ops.employees = vec!["Ari".into(), "Sam".into()];
        let amounts = [100_000, 0, 15_000, 5_000, 2_000, 1_000, 5_000, 2_800, 1_200];
        let before = (data.next, data.audit.len());
        let invalid = [("Ari".into(), amounts), ("Sam".into(), [0; 9])];
        assert!(data.record_wage_run("2026-12-11", "Run 24", &invalid, None).is_err());
        assert!(data.journal.is_empty() && data.ops.wages.is_empty());
        assert_eq!(before, (data.next, data.audit.len()));

        let rows = [("Ari".into(), amounts), ("Sam".into(), [0, 20_000, 2_000, 0, 0, 0, 0, 0, 0])];
        data.record_wage_run("2026-12-11", "Run 24", &rows, None).unwrap();
        assert!(data.record_wage_run("2026-12-11", "run 24", &rows, None).is_err());
        let run = data.ops.wages[0].run.clone().unwrap();
        assert_eq!(data.ops.wages[1].run.as_ref(), Some(&run));
        assert!(data.pay_wage_run(&run, "2026-12-10", "Bank account").is_err());
        assert!(data.pay_wage_run(&run, "2026-12-11", "Credit card").is_err());
        data.settings.lock_date = "2026-12-11".into();
        assert!(data.pay_wage_run(&run, "2026-12-11", "Bank account").is_err());
        assert_eq!(data.journal.len(), 2);
        data.pay_wage_run(&run, "2026-12-12", "Bank account").unwrap();
        assert_eq!(data.journal.last().unwrap().splits, [("Wages payable".into(), 95_000), ("Bank account".into(), -95_000)]);
        assert!(data.ops.wages.iter().all(|row| row.payment.as_deref() == Some(data.journal[2].reference.as_str())));
        assert!(data.pay_wage_run(&run, "2026-12-12", "Bank account").is_err());
        assert_eq!(data.journal.len(), 3);
    }

    fn posted_labour_fixture() -> Data {
        let mut d = Data::demo();
        d.ops.employees = vec!["Ari".into(), "Riley".into()];
        let mut invoice = d.invoices[0].clone();
        invoice.number = "INV-LABOUR-TEST".into();
        invoice.lines[0].employee.clear();
        invoice.lines.push(Line {
            category: "Parts".into(),
            description: "Brake pads".into(),
            qty: 1,
            price: 4500,
            taxable: true,
            hours: 0,
            employee: String::new(),
            vehicle: None,
            service_package: None,
        });
        d.issue(invoice).unwrap();
        d
    }

    #[test]
    fn assigning_invoice_labour_preserves_paid_closed_period_invoice_and_ledger() {
        let mut d = posted_labour_fixture();
        let invoice = d.invoices.last().unwrap().clone();
        d.pay(invoice.id, invoice.total(), "Debit", &invoice.date, "")
            .unwrap();
        d.settings.lock_date = invoice.date.clone();
        let mut expected = d.clone();
        expected.invoices.last_mut().unwrap().lines[0].employee = "Riley".into();

        d.assign_invoice_labour(invoice.id, 0, "Riley").unwrap();

        let event = d.ops.invoice_events.pop().unwrap();
        assert_eq!(event.invoice, invoice.id);
        assert_eq!(event.action, "Labour assigned");
        assert!(event.reason.contains("Labour line 1") && event.reason.contains("Riley"));
        assert_eq!(event.snapshot.lines[0].employee, "Riley");
        let audit = d.audit.pop().unwrap();
        assert!(audit.action.contains(&invoice.number) && audit.action.contains("Riley"));
        assert_eq!(d.balance(d.invoices.last().unwrap()), 0);
        assert_eq!(
            serde_json::to_value(&d.journal).unwrap(),
            serde_json::to_value(&expected.journal).unwrap()
        );
        assert_eq!(
            serde_json::to_value(&d).unwrap(),
            serde_json::to_value(&expected).unwrap(),
            "the only mutation besides the two audit entries is the employee attribution"
        );
    }

    #[test]
    fn assigning_invoice_labour_rejects_ineligible_lines_and_employees() {
        let mut d = posted_labour_fixture();
        let id = d.invoices.last().unwrap().id;
        let assigned_id = d.invoices[0].id;
        let before = serde_json::to_value(&d).unwrap();
        for (invoice, line, employee) in [
            (id, 0, "Not in roster"),
            (id, 0, " "),
            (id, 1, "Ari"),
            (id, 2, "Ari"),
            (assigned_id, 0, "Ari"),
            (u64::MAX, 0, "Ari"),
        ] {
            assert!(d.assign_invoice_labour(invoice, line, employee).is_err());
        }
        assert_eq!(serde_json::to_value(&d).unwrap(), before);

        for status in ["Draft", "Estimate", "Voided", "History"] {
            d.invoices.last_mut().unwrap().status = status.into();
            assert!(d.assign_invoice_labour(id, 0, "Ari").is_err());
        }
        assert!(d.invoices.last().unwrap().lines[0].is_unassigned_labour());
    }

    fn linked_expense_fixture() -> (Data, u64) {
        let mut d = Data::default();
        let customer_id = d.id();
        d.customers.push(Customer {
            id: customer_id,
            name: "Linked Customer".into(),
            vehicles: vec![Vehicle {
                name: "2020 Test Car".into(),
                ..Default::default()
            }],
            ..Default::default()
        });
        (d, customer_id)
    }
    fn linked_expense(customer: Option<u64>, vehicle: Option<usize>) -> Expense {
        Expense {
            id: 0,
            vendor: "Supplier".into(),
            category: "Parts".into(),
            date: "2027-01-01".into(),
            due: "2027-01-01".into(),
            net: 0,
            hst: 0,
            claimable: 100,
            paid: false,
            memo: String::new(),
            voided: false,
            customer,
            vehicle,
            invoice: None,
        }
    }
    fn linked_lines() -> Vec<PurchaseLine> {
        vec![PurchaseLine {
            expense: 0,
            description: "Part".into(),
            category: "Parts".into(),
            net: 1000,
            hst: 130,
            claimable: 100,
        }]
    }

    #[test]
    fn expense_customer_vehicle_link_is_optional_and_validated() {
        let (mut d, customer_id) = linked_expense_fixture();
        let unlinked = d
            .book_purchase(linked_expense(None, None), linked_lines(), "")
            .unwrap();
        let whole = d
            .book_purchase(linked_expense(Some(customer_id), None), linked_lines(), "")
            .unwrap();
        let vehicle = d
            .book_purchase(linked_expense(Some(customer_id), Some(0)), linked_lines(), "")
            .unwrap();
        let stored = |id: u64| {
            d.expenses
                .iter()
                .find(|e| e.id == id)
                .unwrap()
                .clone()
        };
        assert_eq!(stored(unlinked).customer, None);
        assert_eq!(stored(unlinked).vehicle, None);
        assert_eq!(stored(whole).customer, Some(customer_id));
        assert_eq!(stored(whole).vehicle, None);
        assert_eq!(stored(vehicle).customer, Some(customer_id));
        assert_eq!(stored(vehicle).vehicle, Some(0));
        assert_eq!(d.linked_customer_name(Some(customer_id)), "Linked Customer");
        assert_eq!(
            d.linked_vehicle_name(Some(customer_id), Some(0)),
            "2020 Test Car"
        );

        let invoice_id = d.id();
        d.invoices.push(crate::data::Invoice {
            id: invoice_id,
            customer: customer_id,
            vehicle: 0,
            mileage: String::new(),
            date: "2027-01-01".into(),
            due: "2027-01-01".into(),
            number: "INV-1".into(),
            status: "Posted".into(),
            lines: vec![Line {
                description: "Service".into(),
                category: "Labour".into(),
                qty: 1,
                price: 10000,
                taxable: false,
                hours: 0,
                employee: String::new(),
                vehicle: None,
                service_package: None,
            }],
            discount: 0,
            rate: 0,
            note: String::new(),
            imported: false,
            tax_override: Some(0),
        });
        let attached = |category: &str, claimable: i64| {
            let mut e = linked_expense(Some(customer_id), Some(0));
            e.invoice = Some(invoice_id);
            let mut lines = linked_lines();
            lines[0].category = category.into();
            lines[0].net = 4000;
            lines[0].hst = 520;
            lines[0].claimable = claimable;
            e.category = category.into();
            (e, lines)
        };
        let (e, lines) = attached("Rent", 0);
        assert!(d.book_purchase(e, lines, "").is_err());
        let (mut e, lines) = attached("Parts", 0);
        e.customer = Some(u64::MAX);
        assert!(d.book_purchase(e, lines, "").is_err());
        let (e, lines) = attached("Parts", 0);
        d.book_purchase(e, lines, "").unwrap();
        let invoice = d.invoices.iter().find(|i| i.id == invoice_id).unwrap().clone();
        assert_eq!(d.invoice_profit(&invoice), (10000, 4520, 5480));
        assert_eq!(d.linked_invoice_number(Some(invoice_id)), "INV-1");

        let expense_count = d.expenses.len();
        let journal_count = d.journal.len();
        for (customer, vehicle_index) in [
            (None, Some(0)),
            (Some(u64::MAX), None),
            (Some(customer_id), Some(9)),
            (Some(u64::MAX), Some(0)),
        ] {
            assert!(
                d.book_purchase(
                    linked_expense(customer, vehicle_index),
                    linked_lines(),
                    ""
                )
                .is_err()
            );
        }
        assert_eq!(d.expenses.len(), expense_count);
        assert_eq!(d.journal.len(), journal_count);

        let mut legacy_expense = serde_json::to_value(linked_expense(None, None)).unwrap();
        let expense_object = legacy_expense.as_object_mut().unwrap();
        expense_object.remove("customer");
        expense_object.remove("vehicle");
        let loaded: Expense = serde_json::from_value(legacy_expense).unwrap();
        assert_eq!(loaded.customer, None);
        assert_eq!(loaded.vehicle, None);

        let mut legacy_recurring =
            serde_json::to_value(Recurring::default()).unwrap();
        let recurring_object = legacy_recurring.as_object_mut().unwrap();
        recurring_object.remove("customer");
        recurring_object.remove("vehicle");
        let loaded: Recurring = serde_json::from_value(legacy_recurring).unwrap();
        assert_eq!(loaded.customer, None);
        assert_eq!(loaded.vehicle, None);
    }

    #[test]
    fn normalize_clears_dangling_expense_and_recurring_links() {
        let (mut d, customer_id) = linked_expense_fixture();
        d.expenses.push(linked_expense(Some(u64::MAX), Some(0)));
        d.expenses.push(linked_expense(Some(customer_id), Some(9)));
        d.expenses.push(linked_expense(None, Some(0)));
        d.expenses.push(linked_expense(Some(customer_id), Some(0)));
        let first_recurring = d.id();
        d.ops.recurring.push(Recurring {
            id: first_recurring,
            customer: Some(u64::MAX),
            vehicle: Some(0),
            ..Default::default()
        });
        let second_recurring = d.id();
        d.ops.recurring.push(Recurring {
            id: second_recurring,
            customer: Some(customer_id),
            vehicle: Some(9),
            ..Default::default()
        });

        d.normalize();

        assert_eq!(d.expenses[0].customer, None);
        assert_eq!(d.expenses[0].vehicle, None);
        assert_eq!(d.expenses[1].customer, Some(customer_id));
        assert_eq!(d.expenses[1].vehicle, None);
        assert_eq!(d.expenses[2].customer, None);
        assert_eq!(d.expenses[2].vehicle, None);
        assert_eq!(d.expenses[3].customer, Some(customer_id));
        assert_eq!(d.expenses[3].vehicle, Some(0));
        assert_eq!(d.ops.recurring[0].customer, None);
        assert_eq!(d.ops.recurring[0].vehicle, None);
        assert_eq!(d.ops.recurring[1].customer, Some(customer_id));
        assert_eq!(d.ops.recurring[1].vehicle, None);
    }

    #[test]
    fn recurring_generation_carries_customer_vehicle_link() {
        let (mut d, customer_id) = linked_expense_fixture();
        let id = d.id();
        d.ops.recurring.push(Recurring {
            id,
            vendor: "Rent vendor".into(),
            category: "Rent".into(),
            net: 10000,
            hst: 1300,
            claimable: 100,
            next_date: "2027-01-01".into(),
            months: 1,
            enabled: true,
            customer: Some(customer_id),
            vehicle: Some(0),
            ..Default::default()
        });
        d.generate_recurring(id, "2027-01-01").unwrap();
        let generated = d.expenses.last().unwrap();
        assert_eq!(generated.customer, Some(customer_id));
        assert_eq!(generated.vehicle, Some(0));
        assert_eq!(d.ops.recurring[0].next_date, "2027-02-01");

        let bad = d.id();
        d.ops.recurring.push(Recurring {
            id: bad,
            vendor: "Bad vendor".into(),
            category: "Rent".into(),
            net: 100,
            hst: 13,
            claimable: 100,
            next_date: "2027-01-01".into(),
            months: 1,
            enabled: true,
            customer: None,
            vehicle: Some(0),
            ..Default::default()
        });
        let expense_count = d.expenses.len();
        assert!(d.generate_recurring(bad, "2027-01-01").is_err());
        assert_eq!(d.expenses.len(), expense_count);
        assert_eq!(
            d.ops.recurring.iter().find(|r| r.id == bad).unwrap().next_date,
            "2027-01-01"
        );
    }
}
pub fn standard_accounts() -> Vec<Account> {
    let mut a = vec![];
    for (kind, names, cash) in [
        ("Asset", vec!["Bank account", "Cash on hand"], true),
        (
            "Asset",
            vec![
                "Accounts receivable",
                "HST recoverable",
                "Vendor credits",
                "Equipment",
            ],
            false,
        ),
        ("Contra asset", vec!["Accumulated depreciation"], false),
        (
            "Liability",
            vec![
                "Accounts payable",
                "HST payable",
                "Customer deposits",
                "Customer credits",
                "Loan payable",
                "Credit card",
                WAGE_LIABILITIES[0], WAGE_LIABILITIES[1], WAGE_LIABILITIES[2], WAGE_LIABILITIES[3], WAGE_LIABILITIES[4],
            ],
            false,
        ),
        (
            "Equity",
            vec![
                "Owner contributions",
                "Owner draws",
                "Opening balance equity",
            ],
            false,
        ),
        (
            "Revenue",
            vec![
                "Service revenue",
                "Parts revenue",
                "Interest revenue",
                "Other revenue",
            ],
            false,
        ),
        (
            "Expense",
            vec![
                "Parts",
                "Supplies",
                "Rent",
                "Insurance",
                "Utilities",
                "Repairs & maintenance",
                "Meals",
                "Office expenses",
                "Bank fees",
                "Cash rounding",
                "Depreciation",
                "Tax adjustments",
                WAGE_EXPENSES[0], WAGE_EXPENSES[1],
            ],
            false,
        ),
    ] {
        for n in names {
            let reporting_class = if kind == "Revenue" {
                "Revenue".into()
            } else if kind == "Expense" && (n == "Parts" || n == WAGE_EXPENSES[0]) {
                "COGS".into()
            } else if kind == "Expense" {
                "SG&A".into()
            } else {
                "Other".into()
            };
            let sales_category = match n {
                "Parts revenue" => "Parts",
                "Service revenue" => "All",
                _ => "",
            }
            .into();
            a.push(Account {
                name: n.into(),
                kind: kind.into(),
                cash,
                active: true,
                reporting_class,
                sales_category,
            })
        }
    }
    a
}
fn valid_amount(n: i64) -> Result<(), String> {
    if n <= 0 || n > 100_000_000_000 {
        Err("Enter a positive amount within the supported range".into())
    } else {
        Ok(())
    }
}
fn valid_date(s: &str) -> Result<(), String> {
    if date_valid(s) {
        Ok(())
    } else {
        Err("Enter a valid date (YYYY-MM-DD)".into())
    }
}
pub fn next_month(date: &str, n: u32) -> Result<String, String> {
    NaiveDate::parse_from_str(date, "%Y-%m-%d")
        .ok()
        .and_then(|d| d.checked_add_months(Months::new(n)))
        .map(|d| d.to_string())
        .ok_or("Invalid date or month interval".into())
}
pub fn monthly_backup_due(last: &str, date: &str, scheduled_day: u32) -> Option<String> {
    use chrono::Datelike;
    let date = NaiveDate::parse_from_str(date, "%Y-%m-%d").ok()?;
    let period = if date.day() >= scheduled_day.clamp(1, 28) {
        date.with_day(1)?
    } else {
        date.with_day(1)?.checked_sub_months(Months::new(1))?
    };
    let key = period.format("%Y-%m").to_string();
    if last < key.as_str() {
        Some(key)
    } else {
        None
    }
}
impl Data {
    pub fn invoice_revenue_splits(&self, invoice: &Invoice) -> Result<Vec<(String, i64)>, String> {
        let gross_total = invoice.lines.iter().map(|line| line.net() as i128).sum::<i128>();
        if gross_total == 0 {
            return Ok(Vec::new());
        }
        if invoice.discount < 0 || invoice.discount as i128 > gross_total {
            return Err("Invoice discount exceeds its line total".into());
        }
        let mut splits = BTreeMap::<String, i64>::new();
        let mut remaining_discount = invoice.discount as i128;
        let last_positive = invoice.lines.iter().rposition(|line| line.net() > 0);
        for (index, line) in invoice.lines.iter().enumerate() {
            let gross = line.net() as i128;
            if gross <= 0 {
                continue;
            }
            let discount = if Some(index) == last_positive {
                remaining_discount
            } else {
                gross * invoice.discount as i128 / gross_total
            };
            remaining_discount -= discount;
            let net = gross - discount;
            if net == 0 {
                continue;
            }
            let account = self.invoice_revenue_account(&line.category)?;
            *splits.entry(account).or_default() += i64::try_from(net)
                .map_err(|_| "Invoice line exceeds the supported account total")?;
        }
        Ok(splits.into_iter().collect())
    }

    fn invoice_revenue_account(&self, category: &str) -> Result<String, String> {
        let revenue_accounts = self.ops.accounts.iter()
            .filter(|account| account.active && account.kind == "Revenue")
            .collect::<Vec<_>>();
        let exact = revenue_accounts.iter()
            .filter(|account| account.sales_category == category)
            .collect::<Vec<_>>();
        if exact.len() == 1 {
            return Ok(exact[0].name.clone());
        }
        if exact.len() > 1 {
            return Err(format!("More than one revenue account is mapped to {category} invoice lines"));
        }
        let fallback = revenue_accounts.iter()
            .filter(|account| account.sales_category == "All")
            .collect::<Vec<_>>();
        if fallback.len() == 1 {
            return Ok(fallback[0].name.clone());
        }
        if fallback.len() > 1 {
            return Err("Choose only one default revenue account for unmapped invoice lines".into());
        }
        if revenue_accounts.len() == 1 {
            return Ok(revenue_accounts[0].name.clone());
        }
        Err(format!("Assign a revenue account to {category} invoice lines in the chart of accounts"))
    }

    pub fn invoice_correction_source(&self, reference: &str) -> Option<&InvoiceCorrection> {
        self.ops.invoice_corrections.iter().find(|correction| {
            correction.credit_memo == reference
                || correction.replacement == reference
                || correction.fund_adjustments.iter().any(|r| r == reference)
        })
    }

    fn posted_invoice_entry(&self, invoice: &Invoice) -> Result<Option<&Entry>, String> {
        if let Some(correction) = self.ops.invoice_corrections.iter().rev()
            .find(|correction| correction.invoice == invoice.id)
        {
            return self.journal.iter().rev().find(|entry| {
                entry.journal == "Sales" && entry.reference == correction.replacement
            }).map(Some).ok_or_else(|| "The corrected invoice's replacement posting is missing".into());
        }
        // Older saves posted both the original sale and any replacements under the INV number.
        Ok(self.journal.iter().rev().find(|entry| {
            entry.reference == invoice.number
                && (entry.journal == "Sales" || (entry.journal == "General" && invoice.subtotal() == 0))
                && (entry.memo.starts_with("Invoice ·") || entry.memo.starts_with("Corrected invoice"))
        }))
    }

    pub fn posted_invoice_revenue_splits(&self, invoice: &Invoice) -> Result<Vec<(String, i64)>, String> {
        if let Some(entry) = self.posted_invoice_entry(invoice)? {
            return Ok(entry.splits.iter()
                .filter(|(name, amount)| *amount < 0 && name != "Accounts receivable" && name != "HST payable")
                .map(|(name, amount)| (name.clone(), -*amount))
                .collect());
        }
        self.invoice_revenue_splits(invoice)
    }

    pub fn allocate_invoice_revenue(&self, invoice: &Invoice, amount: i64) -> Result<Vec<(String, i64)>, String> {
        if amount < 0 {
            return Err("Revenue allocation cannot be negative".into());
        }
        let revenue = self.posted_invoice_revenue_splits(invoice)?;
        let total = revenue.iter().map(|(_, value)| *value as i128).sum::<i128>();
        if amount == 0 || total == 0 {
            return Ok(Vec::new());
        }
        let mut remaining = amount;
        let last = revenue.len().saturating_sub(1);
        Ok(revenue.into_iter().enumerate().map(|(index, (account, value))| {
            let allocated = if index == last {
                remaining
            } else {
                ((amount as i128 * value as i128) / total) as i64
            };
            remaining -= allocated;
            (account, allocated)
        }).filter(|(_, value)| *value > 0).collect())
    }

    pub fn chart_name_is_fixed(name: &str) -> bool {
        if WAGE_LIABILITIES.contains(&name) || WAGE_EXPENSES.contains(&name) { return true; }
        // These names are identifiers in automatic postings or cash-flow logic.
        matches!(name,
            "Bank account" | "Cash on hand" | "Accounts receivable" | "Accounts payable"
            | "HST recoverable" | "HST payable" | "Vendor credits" | "Customer deposits"
            | "Customer credits" | "Equipment" | "Accumulated depreciation" | "Depreciation"
            | "Loan payable" | "Owner contributions" | "Owner draws" | "Opening balance equity"
            | "Interest revenue" | "Cash rounding" | "Tax adjustments"
        )
    }

    pub fn rename_account(&mut self, old_name: &str, new_name: &str) -> Result<(), String> {
        let new_name = new_name.trim();
        if old_name != new_name && Self::chart_name_is_fixed(old_name) {
            return Err("This system account name is required for automatic posting or reporting".into());
        }
        if new_name.is_empty() || self.ops.accounts.iter().any(|account| account.name == new_name && account.name != old_name) {
            return Err("Choose a unique, non-empty account name".into());
        }
        let account = self
            .ops
            .accounts
            .iter_mut()
            .find(|account| account.name == old_name)
            .ok_or("Account no longer exists")?;
        if old_name == new_name {
            return Ok(());
        }
        account.reporting_class = account.reporting_class().into();
        account.name = new_name.into();
        if standard_accounts().iter().any(|account| account.name == old_name) {
            self.ops.renamed_chart_defaults.insert(old_name.into());
        }
        self.ops.renamed_chart_defaults.remove(new_name);

        for entry in &mut self.journal {
            for (account, _) in &mut entry.splits {
                if account == old_name {
                    *account = new_name.to_string();
                }
            }
        }
        for line in &mut self.ops.purchase_lines {
            if line.category == old_name {
                line.category = new_name.to_string();
            }
        }
        for expense in &mut self.expenses {
            if expense.category == old_name {
                expense.category = new_name.to_string();
            }
        }
        for recurring in &mut self.ops.recurring {
            if recurring.category == old_name {
                recurring.category = new_name.to_string();
            }
        }
        for deposit in &mut self.ops.deposits {
            if deposit.account == old_name {
                deposit.account = new_name.to_string();
            }
        }
        for refund in &mut self.ops.refunds {
            if refund.account == old_name {
                refund.account = new_name.to_string();
            }
        }
        for payment in &mut self.ops.bill_payments {
            if payment.account == old_name {
                payment.account = new_name.to_string();
            }
        }
        for row in &mut self.ops.bank_rows {
            if row.account == old_name {
                row.account = new_name.to_string();
            }
        }
        for reconciliation in &mut self.ops.reconciliations {
            if reconciliation.account == old_name {
                reconciliation.account = new_name.to_string();
            }
        }
        if self.ops.bank == old_name {
            self.ops.bank = new_name.to_string();
        }
        Ok(())
    }
    pub fn normalize(&mut self) {
        for message in &mut self.ops.invoice_messages {
            if message.label == "Retorque reminder"
                && message.text == "Please return to the shop to have your wheel fasteners retorqued. Contact us to confirm when to return."
            {
                message.text = RETORQUE_REMINDER.into();
            }
        }
        for terms in default_payment_terms() {
            if !self
                .ops
                .payment_terms
                .iter()
                .any(|t| t.id == terms.id || t.name == terms.name)
            {
                self.ops.payment_terms.push(terms);
            }
        }
        if self.ops.default_customer_terms_id.is_none() {
            self.ops.default_customer_terms_id = self.terms_id_for_days(self.ops.default_terms);
        }
        if self.ops.default_vendor_terms_id.is_none() {
            self.ops.default_vendor_terms_id = self.terms_id_for_days(self.ops.default_terms);
        }
        for a in standard_accounts() {
            if !self.ops.renamed_chart_defaults.contains(&a.name)
                && !self.ops.accounts.iter().any(|x| x.name == a.name)
            {
                self.ops.accounts.push(a)
            }
        }
        if !self.ops.wages_cogs_migrated {
            for account in &mut self.ops.accounts {
                if account.kind == "Expense" && account.name == WAGE_EXPENSES[0]
                    && (account.reporting_class.is_empty() || account.reporting_class == "SG&A")
                {
                    account.reporting_class = "COGS".into();
                }
            }
            self.ops.wages_cogs_migrated = true;
        }
        for account in &mut self.ops.accounts {
            if account.sales_category == MISSING_SALES_CATEGORY {
                account.sales_category = match (account.kind.as_str(), account.name.as_str()) {
                    ("Revenue", "Parts revenue") => "Parts".into(),
                    ("Revenue", "Service revenue") => "All".into(),
                    _ => String::new(),
                };
            }
        }
        for e in &self.expenses {
            if !self.ops.vendors.iter().any(|v| v.name == e.vendor) {
                self.ops.vendors.push(Vendor {
                    id: 0,
                    name: e.vendor.clone(),
                    category: e.category.clone(),
                    ..Default::default()
                })
            }
        }
        let customer_ids = self
            .customers
            .iter()
            .map(|c| c.id)
            .collect::<BTreeSet<_>>();
        let mut vehicle_links = BTreeSet::new();
        for c in &self.customers {
            for index in 0..c.vehicles.len() {
                vehicle_links.insert((c.id, index));
            }
        }
        let clean_link = |customer: &mut Option<u64>, vehicle: &mut Option<usize>| {
            if let Some(id) = *customer {
                if !customer_ids.contains(&id) {
                    *customer = None;
                    *vehicle = None;
                    return;
                }
            }
            if let Some(index) = *vehicle {
                let valid = customer
                    .map(|id| vehicle_links.contains(&(id, index)))
                    .unwrap_or(false);
                if !valid {
                    *vehicle = None;
                }
            }
        };
        for e in &mut self.expenses {
            clean_link(&mut e.customer, &mut e.vehicle);
        }
        for r in &mut self.ops.recurring {
            clean_link(&mut r.customer, &mut r.vehicle);
        }
        for invoice in &mut self.invoices {
            for line in &mut invoice.lines {
                if let Some(index) = line.vehicle {
                    if !vehicle_links.contains(&(invoice.customer, index)) {
                        line.vehicle = None;
                    }
                }
            }
        }
        let invoice_links = self.invoices.iter().map(|i| (i.id, (i.customer, i.vehicle, self.is_estimate(i)))).collect::<BTreeMap<_, _>>();
        for e in &mut self.expenses {
            if let Some(id) = e.invoice {
                match invoice_links.get(&id) {
                    Some((customer, vehicle, estimate)) if !estimate
                        && e.customer.is_none_or(|c| c == *customer)
                        && e.vehicle.is_none_or(|v| v == *vehicle) => {}
                    _ => e.invoice = None,
                }
            }
        }
        if self.ops.packages.is_empty() {
            for (name, oil, target) in [
                ("Conventional oil change", 3982, 6000),
                ("Synthetic oil change", 7079, 9500),
            ] {
                self.ops.packages.push(Package {
                    id: 0,
                    name: name.into(),
                    target,
                    lines: vec![
                        Line {
                            description: "Oil change labour".into(),
                            category: "Labour".into(),
                            qty: 1,
                            price: 1328,
                            taxable: true,
                            hours: 50,
                            employee: String::new(),
                            vehicle: None,
                            service_package: None,
                        },
                        Line {
                            description: "Oil & filter".into(),
                            category: "Parts".into(),
                            qty: 1,
                            price: oil,
                            taxable: true,
                            hours: 0,
                            employee: String::new(),
                            vehicle: None,
                            service_package: None,
                        },
                    ],
                })
            }
        }
        let mut next = self.next;
        for vendor in &mut self.ops.vendors {
            if vendor.id == 0 {
                next += 1;
                vendor.id = next;
            }
        }
        for package in &mut self.ops.packages {
            if package.id == 0 {
                next += 1;
                package.id = next;
            }
        }
        let existing = self
            .ops
            .invoice_events
            .iter()
            .map(|event| event.invoice)
            .collect::<BTreeSet<_>>();
        let legacy = self
            .invoices
            .iter()
            .filter(|invoice| !self.is_estimate(invoice) && !existing.contains(&invoice.id))
            .cloned()
            .collect::<Vec<_>>();
        for invoice in legacy {
            self.record_invoice_event(
                &invoice,
                "Existing document",
                "Earlier revision details are unavailable.",
            );
        }
        self.next = next;
    }
    pub fn terms_id_for_days(&self, days: i64) -> Option<u64> {
        self.ops
            .payment_terms
            .iter()
            .find(|terms| terms.active && terms.net_days == days)
            .map(|terms| terms.id)
            .or_else(|| {
                self.ops
                    .payment_terms
                    .iter()
                    .find(|terms| terms.active)
                    .map(|terms| terms.id)
            })
    }
    pub fn payment_terms(&self, id: Option<u64>) -> Option<&PaymentTerms> {
        id.and_then(|id| {
            self.ops
                .payment_terms
                .iter()
                .find(|terms| terms.id == id && terms.active)
        })
    }
    pub fn customer_terms_days(&self, customer: u64) -> i64 {
        let selected = self
            .customers
            .iter()
            .find(|entry| entry.id == customer)
            .and_then(|entry| entry.payment_terms_id)
            .or(self.ops.default_customer_terms_id);
        self.payment_terms(selected)
            .map(|terms| terms.net_days)
            .unwrap_or(self.ops.default_terms)
    }
    pub fn vendor_terms_days(&self, vendor: &str) -> i64 {
        let selected = self
            .ops
            .vendors
            .iter()
            .find(|entry| entry.name == vendor)
            .and_then(|entry| entry.payment_terms_id)
            .or(self.ops.default_vendor_terms_id);
        self.payment_terms(selected)
            .map(|terms| terms.net_days)
            .unwrap_or(self.ops.default_terms)
    }
    pub fn customer_due_date(&self, customer: u64, date: &str) -> String {
        crate::estimates::plus_days(date, self.customer_terms_days(customer))
    }
    pub fn vendor_due_date(&self, vendor: &str, date: &str) -> String {
        crate::estimates::plus_days(date, self.vendor_terms_days(vendor))
    }
    pub fn record_invoice_event(&mut self, invoice: &Invoice, action: &str, reason: &str) {
        self.ops.invoice_events.push(InvoiceEvent {
            invoice: invoice.id,
            time: chrono::Local::now().format("%Y-%m-%d %H:%M:%S").to_string(),
            action: action.into(),
            reason: reason.into(),
            correction: None,
            customer_name: self.customer(invoice.customer),
            vehicle_name: self.vehicle_name(invoice),
            snapshot: invoice.clone(),
        });
    }

    pub fn allows_labour_attribution(&self, invoice: &Invoice) -> bool {
        invoice.status == "Posted"
            && !self.is_estimate(invoice)
            && !self.ops.imported_openings.contains(&invoice.id)
    }

    pub fn assign_invoice_labour(
        &mut self,
        invoice_id: u64,
        line_index: usize,
        employee: &str,
    ) -> Result<(), String> {
        let employee = employee.trim();
        if employee.is_empty() || !self.ops.employees.iter().any(|name| name == employee) {
            return Err("Choose an employee from the active roster".into());
        }
        let index = self
            .invoices
            .iter()
            .position(|invoice| invoice.id == invoice_id)
            .ok_or("Invoice not found")?;
        if !self.allows_labour_attribution(&self.invoices[index]) {
            return Err("Labour attribution is only available on posted service invoices".into());
        }

        let invoice = &mut self.invoices[index];
        let line = invoice.lines.get_mut(line_index).ok_or("Line not found")?;
        if line.category != "Labour" {
            return Err("Only labour lines can be assigned".into());
        }
        if !line.is_unassigned_labour() {
            return Err("This labour line already has an employee".into());
        }
        line.employee = employee.into();
        let detail = format!(
            "Labour line {} ({}) assigned to {employee}",
            line_index + 1,
            line.description
        );
        let invoice = invoice.clone();
        self.record_invoice_event(&invoice, "Labour assigned", &detail);
        self.log(format!("Invoice {}: {detail} (reporting only)", invoice.number));
        Ok(())
    }

    pub fn validate(&self) -> Result<(), String> {
        if self
            .journal
            .iter()
            .any(|e| e.splits.iter().map(|s| s.1 as i128).sum::<i128>() != 0)
        {
            return Err("The imported books contain an unbalanced journal entry".into());
        }
        let mut ids = BTreeSet::new();
        if self.invoices.iter().any(|i| !ids.insert(i.id)) {
            return Err("Duplicate invoice identifiers in this file".into());
        }
        Ok(())
    }
    pub fn source_post(
        &mut self,
        source: &str,
        date: &str,
        reference: &str,
        memo: &str,
        splits: Vec<(String, i64)>,
    ) -> Result<(), String> {
        valid_date(date)?;
        self.post(date, reference, memo, splits)?;
        self.journal.last_mut().unwrap().journal = source.into();
        Ok(())
    }
    fn reversal_source(&self, index: usize) -> Result<ReversalSource, String> {
        let entry = self.journal.get(index).ok_or("Journal entry not found")?;
        if self.ops.journal_reversals.contains_key(&index) {
            return Err("This entry has already been reversed.".into());
        }
        if let Some(payment) = self.ops.journal_payments.get(&index) {
            return Ok(ReversalSource::Payment(*payment));
        }
        if let Some(run) = self.ops.wages.iter().find(|row| row.payment.as_deref() == Some(&entry.reference)).and_then(|row| row.run.clone()) {
            return Ok(ReversalSource::PayrollPayment(run));
        }
        if entry.journal == "General" && (entry.reference == "MANUAL" || entry.reference == "OPENING"
            || entry.reference.starts_with("TRF-") || entry.reference.starts_with("PAYROLL-REM-"))
            && !entry.splits.iter().any(|(name, _)| matches!(name.as_str(), "Accounts receivable" | "Accounts payable")) {
            return Ok(ReversalSource::Journal);
        }
        // Older payments did not store a journal link. Only infer an unambiguous match.
        let candidates: Vec<_> = if let Some(method) = entry.memo.strip_prefix("Payment · ").filter(|_| entry.journal == "Cash receipts") {
            self.payments.iter().filter(|row| row.amount > 0 && row.date == entry.date && row.method == method
                && self.invoices.iter().any(|invoice| invoice.id == row.invoice && invoice.number == entry.reference)
                && entry.splits.contains(&("Accounts receivable".into(), -row.amount)))
                .map(|row| JournalPayment::Customer(row.id)).collect()
        } else if let Some(expense) = entry.reference.strip_prefix("EXP-").and_then(|id| id.parse::<u64>().ok())
            .filter(|_| entry.journal == "Cash payments" && entry.memo.starts_with("Bill paid · ")) {
            self.ops.bill_payments.iter().filter(|row| row.amount > 0 && row.expense == expense && row.date == entry.date
                && entry.splits.contains(&("Accounts payable".into(), row.amount)) && entry.splits.contains(&(row.account.clone(), -row.amount)))
                .map(|row| JournalPayment::Supplier(row.id)).collect()
        } else {
            return Err("This posting needs a correction through its source record. A journal-only reversal could leave its balance wrong.".into());
        };
        let same_entry = self.journal.iter().filter(|other| other.reference == entry.reference && other.date == entry.date
            && other.journal == entry.journal && other.splits == entry.splits && other.memo == entry.memo).count();
        if let [payment] = candidates.as_slice() {
            if same_entry == 1 { return Ok(ReversalSource::Payment(*payment)); }
        }
        Err("This older payment cannot be matched uniquely to its journal entry. Do not reverse the journal alone.".into())
    }

    pub(crate) fn can_reverse_journal(&self, index: usize) -> bool {
        self.reversal_source(index).is_ok()
    }

    pub(crate) fn payment_journal(&self, payment: JournalPayment) -> Option<usize> {
        self.ops.journal_payments.iter().find_map(|(&index, &linked)| (linked == payment).then_some(index))
            .or_else(|| {
                let mut candidates = (0..self.journal.len()).filter(|&index| {
                    matches!(self.reversal_source(index), Ok(ReversalSource::Payment(linked)) if linked == payment)
                });
                let index = candidates.next()?;
                candidates.next().is_none().then_some(index)
            })
    }

    pub(crate) fn reverse_journal(&mut self, index: usize, date: &str, reason: &str) -> Result<usize, String> {
        let source = self.reversal_source(index)?;
        let original = &self.journal[index];
        valid_date(date)?;
        if date < original.date.as_str() { return Err("The reversal date cannot be before the original posting.".into()); }
        let reason = reason.trim();
        if reason.is_empty() || reason.chars().count() > 200 || reason.chars().any(char::is_control) {
            return Err("Enter a reversal reason (up to 200 characters).".into());
        }
        if self.ops.reconciliations.iter().any(|row| !row.reversed && row.entries.contains(&index)) {
            return Err("Undo the bank reconciliation before reversing this entry.".into());
        }
        if self.ops.bank_rows.iter().any(|row| row.matched == Some(index)) {
            return Err("Remove the bank match before reversing this entry.".into());
        }
        let mut receipt = None;
        let mut bill_payment = None;
        let mut invoice = None;
        let mut cash_rounding = None;
        let payment_link = match source {
            ReversalSource::Payment(payment) => Some(payment),
            _ => None,
        };
        if payment_link.is_some_and(|payment| self.ops.journal_payments.iter().any(|(entry, linked)| {
            *linked == payment && self.ops.journal_reversals.contains_key(entry)
        })) {
            return Err("This payment has already been reversed.".into());
        }
        match source {
            ReversalSource::Payment(JournalPayment::Customer(id)) => {
                let row = self.payments.iter().find(|row| row.id == id && row.amount > 0).ok_or("Customer payment not found")?;
                let document = self.invoices.iter().find(|invoice| invoice.id == row.invoice && invoice.status == "Posted").ok_or("Posted invoice not found")?;
                if self.ops.deposits.iter().any(|deposit| deposit.correction_invoice == Some(row.invoice)) {
                    return Err("This invoice has a correction that moved funds to a deposit. Review the linked funds before reversing the payment.".into());
                }
                invoice = Some(document.clone());
                cash_rounding = self.ops.cash_rounding.iter().find(|rounding| rounding.payment == id).map(|rounding| (-rounding.actual, -rounding.difference));
                receipt = Some(row.clone());
            }
            ReversalSource::Payment(JournalPayment::Supplier(id)) => {
                let row = self.ops.bill_payments.iter().find(|row| row.id == id && row.amount > 0).ok_or("Supplier payment not found")?;
                if !self.expenses.iter().any(|expense| expense.id == row.expense && !expense.voided && !expense.paid) {
                    return Err("The original unpaid supplier bill was not found.".into());
                }
                bill_payment = Some(row.clone());
            }
            _ => {}
        }
        let id = self.next.checked_add(1).ok_or("No reversal reference numbers available")?;
        let reference = format!("JREV-{id}");
        if self.journal.iter().any(|entry| entry.reference == reference) { return Err("Reversal reference already exists.".into()); }
        let splits = original.splits.iter().map(|(account, amount)| amount.checked_neg().map(|amount| (account.clone(), amount))
            .ok_or("Invalid original posting amount")).collect::<Result<Vec<_>, _>>()?;
        let journal = original.journal.clone();
        let memo = format!("Reversal of {} (#{}): {reason}", original.reference, index + 1);
        self.source_post(&journal, date, &reference, &memo, splits)?;
        self.next = id;
        let reversal = self.journal.len() - 1;
        self.ops.journal_reversals.insert(index, reversal);
        if let Some(payment) = payment_link { self.ops.journal_payments.insert(index, payment); }
        if let Some(row) = receipt {
            self.payments.push(Payment { id, date: date.into(), amount: -row.amount, reference: reference.clone(), ..row });
            if let Some((actual, difference)) = cash_rounding {
                self.ops.cash_rounding.push(CashRounding { payment: id, actual, difference });
            }
        }
        if let Some(row) = bill_payment {
            self.ops.bill_payments.push(BillPayment { id, date: date.into(), amount: -row.amount, ..row });
        }
        if let Some(invoice) = invoice { self.record_invoice_event(&invoice, "Payment reversed", &memo); }
        if let ReversalSource::PayrollPayment(run) = source {
            for row in self.ops.wages.iter_mut().filter(|row| row.run.as_deref() == Some(&run)) { row.payment = None; }
        }
        self.log(format!("{reference}: {memo}"));
        Ok(reversal)
    }

    pub fn bank_valid(&self, a: &str) -> Result<(), String> {
        if self.ops.accounts.iter().any(|x| {
            x.name == a
                && x.active
                && !WAGE_LIABILITIES.contains(&a)
                && (x.cash
                    || x.kind == "Liability"
                        && ![
                            "Accounts payable",
                            "HST payable",
                            "Customer deposits",
                            "Customer credits",
                        ]
                        .contains(&x.name.as_str()))
        }) {
            Ok(())
        } else {
            Err("Choose an active bank, cash, card, or loan account".into())
        }
    }
    pub fn tax_rate(&self, date: &str) -> i64 {
        self.ops
            .rates
            .iter()
            .filter(|r| r.date.as_str() <= date)
            .max_by(|a, b| a.date.cmp(&b.date))
            .map(|r| r.bps)
            .unwrap_or(self.settings.rate)
    }
    pub fn revenue(&self, f: &str, t: &str) -> i64 {
        -self
            .ops
            .accounts
            .iter()
            .filter(|a| a.kind == "Revenue")
            .map(|a| self.account(&a.name, f, t))
            .sum::<i64>()
    }
    pub fn costs(&self, f: &str, t: &str) -> i64 {
        self.ops
            .accounts
            .iter()
            .filter(|a| a.kind == "Expense")
            .map(|a| self.account(&a.name, f, t))
            .sum()
    }
    pub fn snapshot_invoice(&mut self, id: u64) {
        if self.ops.snapshots.iter().any(|s| s.invoice == id) {
            return;
        }
        if let Some(i) = self.invoices.iter().find(|i| i.id == id) {
            if let Some(c) = self.customers.iter().find(|c| c.id == i.customer) {
                if let Some(v) = c.vehicles.get(i.vehicle) {
                    self.ops.snapshots.push(PrintSnapshot {
                        invoice: id,
                        settings: self.settings.clone(),
                        customer: c.clone(),
                        vehicle: v.clone(),
                    })
                }
            }
        }
    }
    pub fn received(&self, p: &Payment) -> i64 {
        self.ops
            .cash_rounding
            .iter()
            .find(|r| r.payment == p.id)
            .map(|r| r.actual)
            .unwrap_or(p.amount)
    }
    pub fn credit_applied(&self, id: u64) -> i64 {
        self.ops
            .credit_allocations
            .iter()
            .filter(|a| a.invoice == id)
            .map(|a| a.amount)
            .sum()
    }
    pub fn credit_available(&self, id: u64) -> i64 {
        self.ops
            .credits
            .iter()
            .find(|c| c.id == id)
            .map(|c| {
                c.net + c.hst
                    - self
                        .ops
                        .credit_allocations
                        .iter()
                        .filter(|a| a.source == id)
                        .map(|a| a.amount)
                        .sum::<i64>()
                    - self
                        .ops
                        .refunds
                        .iter()
                        .filter(|r| r.kind == "Credit" && r.source == id)
                        .map(|r| r.amount)
                        .sum::<i64>()
            })
            .unwrap_or(0)
    }
    pub fn deposit_available(&self, id: u64) -> i64 {
        self.ops
            .deposits
            .iter()
            .find(|c| c.id == id)
            .map(|c| {
                c.amount
                    - self
                        .ops
                        .deposit_allocations
                        .iter()
                        .filter(|a| a.source == id)
                        .map(|a| a.amount)
                        .sum::<i64>()
                    - self
                        .ops
                        .refunds
                        .iter()
                        .filter(|r| r.kind == "Deposit" && r.source == id)
                        .map(|r| r.amount)
                        .sum::<i64>()
            })
            .unwrap_or(0)
    }
    pub fn customer_credit(&self, id: u64) -> i64 {
        self.ops
            .credits
            .iter()
            .filter(|c| c.customer == id)
            .map(|c| self.credit_available(c.id))
            .sum()
    }
    pub fn customer_deposit(&self, id: u64) -> i64 {
        self.ops
            .deposits
            .iter()
            .filter(|c| c.customer == id)
            .map(|c| self.deposit_available(c.id))
            .sum()
    }
    pub fn interest_due(&self, invoice: u64) -> i64 {
        self.ops
            .interest
            .iter()
            .filter(|x| x.invoice == invoice && x.status == "Posted")
            .map(|x| x.amount - x.paid)
            .sum()
    }
    pub fn customer_due(&self, id: u64) -> i64 {
        self.invoices
            .iter()
            .filter(|i| i.customer == id)
            .map(|i| self.balance(i) + self.interest_due(i.id))
            .sum()
    }
    pub fn receive(
        &mut self,
        invoice: u64,
        amount: i64,
        method: &str,
        account: &str,
        date: &str,
        reference: &str,
    ) -> Result<(), String> {
        valid_amount(amount)?;
        valid_date(date)?;
        self.bank_valid(account)?;
        let i = self
            .invoices
            .iter()
            .find(|i| i.id == invoice)
            .ok_or("Invoice not found")?
            .clone();
        if amount > self.balance(&i) {
            return Err(
                "Payment exceeds the invoice balance; record excess as a customer deposit".into(),
            );
        }
        let actual = if method == "Cash" && self.settings.cash_round {
            ((amount + 2) / 5) * 5
        } else {
            amount
        };
        let diff = amount - actual;
        let mut splits = vec![
            (account.into(), actual),
            ("Accounts receivable".into(), -amount),
        ];
        if diff != 0 {
            splits.push(("Cash rounding".into(), diff))
        }
        self.source_post(
            "Cash receipts",
            date,
            &i.number,
            &format!("Payment · {method}"),
            splits,
        )?;
        let id = self.id();
        self.payments.push(Payment {
            id,
            invoice,
            date: date.into(),
            method: method.into(),
            amount,
            reference: reference.into(),
        });
        self.ops.journal_payments.insert(self.journal.len() - 1, JournalPayment::Customer(id));
        if diff != 0 {
            self.ops.cash_rounding.push(CashRounding {
                payment: id,
                actual,
                difference: diff,
            })
        }
        self.log(format!(
            "Payment {} · {} · actual {}",
            i.number,
            method,
            money(actual)
        ));
        self.record_invoice_event(
            &i,
            "Payment received",
            &format!("{} via {} · reference {}", money(amount), method, reference),
        );
        Ok(())
    }
    pub fn credit_invoice(
        &mut self,
        invoice: u64,
        net: i64,
        hst: i64,
        date: &str,
        reason: &str,
    ) -> Result<u64, String> {
        valid_date(date)?;
        if reason.trim().is_empty() || net < 0 || hst < 0 || net + hst <= 0 {
            return Err("Enter credit amounts and a reason".into());
        }
        let i = self
            .invoices
            .iter()
            .find(|i| i.id == invoice && i.status == "Posted")
            .ok_or("Only a posted invoice can be credited")?
            .clone();
        let prior_net = self
            .ops
            .credits
            .iter()
            .filter(|c| c.invoice == invoice)
            .map(|c| c.net)
            .sum::<i64>();
        let prior_hst = self
            .ops
            .credits
            .iter()
            .filter(|c| c.invoice == invoice)
            .map(|c| c.hst)
            .sum::<i64>();
        if net > i.subtotal() - prior_net || hst > i.hst() - prior_hst {
            return Err("Credit exceeds the uncredited sale or tax".into());
        }
        let apply = (net + hst).min(self.balance(&i));
        let residual = net + hst - apply;
        let id = self.id();
        let mut splits = self.allocate_invoice_revenue(&i, net)?;
        splits.push(("HST payable".into(), hst));
        if apply > 0 {
            splits.push(("Accounts receivable".into(), -apply))
        }
        if residual > 0 {
            splits.push(("Customer credits".into(), -residual))
        }
        self.source_post("Sales", date, &format!("CR-{id}"), reason, splits)?;
        self.ops.credits.push(Credit {
            id,
            invoice,
            customer: i.customer,
            date: date.into(),
            net,
            hst,
            reason: reason.into(),
        });
        if apply > 0 {
            self.ops.credit_allocations.push(Allocation {
                tax: 0,
                source: id,
                invoice,
                amount: apply,
                date: date.into(),
            })
        }
        self.log(format!("Credit CR-{id} linked to {} · {reason}", i.number));
        self.record_invoice_event(
            &i,
            "Credit issued",
            &format!("CR-{id} · {} · {reason}", money(net + hst)),
        );
        Ok(id)
    }
    pub fn take_deposit(
        &mut self,
        customer: u64,
        amount: i64,
        method: &str,
        account: &str,
        date: &str,
        reference: &str,
    ) -> Result<u64, String> {
        valid_amount(amount)?;
        valid_date(date)?;
        self.bank_valid(account)?;
        if !self.customers.iter().any(|c| c.id == customer) {
            return Err("Choose a customer".into());
        }
        let id = self.id();
        self.source_post(
            "Cash receipts",
            date,
            &format!("DEP-{id}"),
            &format!("Customer deposit · {}", self.customer(customer)),
            vec![
                (account.into(), amount),
                ("Customer deposits".into(), -amount),
            ],
        )?;
        self.ops.deposits.push(Deposit {
            kind: "Deposit".into(),
            correction_invoice: None,
            prepaid_hst: 0,
            prepaid_net: 0,
            id,
            customer,
            date: date.into(),
            amount,
            method: method.into(),
            account: account.into(),
            reference: reference.into(),
        });
        self.log(format!("Deposit DEP-{id} · {}", money(amount)));
        Ok(id)
    }
    pub fn take_prepayment(
        &mut self,
        customer: u64,
        net: i64,
        method: &str,
        account: &str,
        date: &str,
        reference: &str,
    ) -> Result<u64, String> {
        valid_amount(net)?;
        let hst = tax(net, self.tax_rate(date));
        let id = self.take_deposit(customer, net + hst, method, account, date, reference)?;
        self.source_post(
            "Sales",
            date,
            &format!("PRE-{id}"),
            "HST due on advance payment",
            vec![
                ("Customer deposits".into(), hst),
                ("HST payable".into(), -hst),
            ],
        )?;
        let p = self.ops.deposits.iter_mut().find(|p| p.id == id).unwrap();
        p.kind = "Prepayment".into();
        p.prepaid_hst = hst;
        p.prepaid_net = net;
        self.log(format!("Prepayment PRE-{id} includes HST {}", money(hst)));
        Ok(id)
    }
    fn deposit_tax_part(&self, id: u64, amount: i64) -> i64 {
        let Some(p) = self.ops.deposits.iter().find(|p| p.id == id) else {
            return 0;
        };
        if p.prepaid_hst == 0 {
            return 0;
        }
        let used = p.amount - self.deposit_available(id);
        let before =
            (p.prepaid_hst as i128 * used as i128 + p.amount as i128 / 2) / p.amount as i128;
        let after = (p.prepaid_hst as i128 * (used + amount) as i128 + p.amount as i128 / 2)
            / p.amount as i128;
        (after - before) as i64
    }
    pub fn apply_customer_funds(
        &mut self,
        kind: &str,
        source: u64,
        invoice: u64,
        amount: i64,
        date: &str,
    ) -> Result<(), String> {
        valid_amount(amount)?;
        valid_date(date)?;
        let i = self
            .invoices
            .iter()
            .find(|i| i.id == invoice && i.status == "Posted")
            .ok_or("Choose a posted invoice")?
            .clone();
        let (available, customer, liability) = if kind == "Deposit" {
            let d = self
                .ops
                .deposits
                .iter()
                .find(|x| x.id == source)
                .ok_or("Deposit not found")?;
            (
                self.deposit_available(source),
                d.customer,
                "Customer deposits",
            )
        } else {
            let c = self
                .ops
                .credits
                .iter()
                .find(|x| x.id == source)
                .ok_or("Credit not found")?;
            (
                self.credit_available(source),
                c.customer,
                "Customer credits",
            )
        };
        if customer != i.customer || amount > available || amount > self.balance(&i) {
            return Err("Amount exceeds available funds or invoice balance, or belongs to a different customer".into());
        }
        let fund_tax = if kind == "Deposit" {
            self.deposit_tax_part(source, amount)
        } else {
            0
        };
        let mut splits = vec![
            (liability.into(), amount - fund_tax),
            ("Accounts receivable".into(), -amount),
        ];
        if fund_tax != 0 {
            splits.push(("HST payable".into(), fund_tax));
        }
        self.source_post(
            if fund_tax != 0 { "Sales" } else { "General" },
            date,
            &i.number,
            &format!("Apply {kind} {source}"),
            splits,
        )?;
        let a = Allocation {
            tax: fund_tax,
            source,
            invoice,
            amount,
            date: date.into(),
        };
        if kind == "Deposit" {
            self.ops.deposit_allocations.push(a)
        } else {
            self.ops.credit_allocations.push(a)
        }
        self.log(format!(
            "Applied {kind} {source} to {} · {}",
            i.number,
            money(amount)
        ));
        self.record_invoice_event(
            &i,
            &format!("{kind} applied"),
            &format!("{kind} {source} · {}", money(amount)),
        );
        Ok(())
    }
    pub fn refund_customer(
        &mut self,
        kind: &str,
        source: u64,
        amount: i64,
        account: &str,
        date: &str,
        reason: &str,
    ) -> Result<(), String> {
        valid_amount(amount)?;
        valid_date(date)?;
        self.bank_valid(account)?;
        if reason.trim().is_empty() {
            return Err("Enter a refund reason".into());
        }
        let available = if kind == "Deposit" {
            self.deposit_available(source)
        } else {
            self.credit_available(source)
        };
        if amount > available {
            return Err("Refund exceeds available customer funds".into());
        }
        let liability = if kind == "Deposit" {
            "Customer deposits"
        } else {
            "Customer credits"
        };
        let id = self.id();
        let fund_tax = if kind == "Deposit" {
            self.deposit_tax_part(source, amount)
        } else {
            0
        };
        let mut splits = vec![
            (liability.into(), amount - fund_tax),
            (account.into(), -amount),
        ];
        if fund_tax != 0 {
            splits.push(("HST payable".into(), fund_tax));
        }
        self.source_post(
            if fund_tax != 0 {
                "Sales"
            } else {
                "Cash payments"
            },
            date,
            &format!("REF-{id}"),
            reason,
            splits,
        )?;
        self.ops.refunds.push(Refund {
            tax: fund_tax,
            id,
            source,
            kind: kind.into(),
            date: date.into(),
            amount,
            account: account.into(),
            reason: reason.into(),
        });
        self.log(format!("Refund REF-{id} · {} · {reason}", money(amount)));
        Ok(())
    }
    pub fn save_estimate(&mut self, mut i: Invoice) -> Result<(), String> {
        if i.id == 0 {
            return self.issue(i);
        }
        let old = self
            .invoices
            .iter()
            .find(|x| x.id == i.id)
            .ok_or("Estimate not found")?;
        if !["Estimate", "Accepted", "Declined", "Expired", "Draft"].contains(&old.status.as_str())
        {
            return Err("Posted documents are corrected with credits and new invoices".into());
        }
        if !self.valid_invoice_vehicles(&i) || i.discount < 0 {
            return Err("Choose vehicles belonging to the customer, and check the discount".into());
        }
        if i.lines.is_empty()
            || i.lines
                .iter()
                .any(|l| l.qty < 1 || l.price < 0 || l.description.trim().is_empty())
            || i.subtotal() < 0
            || !date_valid(&i.date)
            || !date_valid(&i.due)
        {
            return Err("Check dates, lines, prices, and discount".into());
        }
        i.number = old.number.clone();
        i.status = if i.status == "Draft" {
            "Draft"
        } else {
            "Estimate"
        }
        .into();
        let quote = self.is_estimate(&i) || self.estimate_meta(i.id).is_some();
        if quote {
            self.ensure_estimate_meta(i.id, true);
        }
        *self.invoices.iter_mut().find(|x| x.id == i.id).unwrap() = i.clone();
        if quote {
            self.ops.snapshots.retain(|s| s.invoice != i.id);
            self.snapshot_invoice(i.id);
            self.record_estimate_event(
                i.id,
                "Revision saved",
                "Lines and customer-facing details saved; earlier versions remain in the timeline.",
            );
        } else {
            self.record_invoice_event(&i, "Draft revised", "Draft changes saved");
        }
        self.log(format!("Estimate {} revised", i.number));
        Ok(())
    }
    pub fn correct_invoice(
        &mut self,
        id: u64,
        mut revised: Invoice,
        correction_date: &str,
        reason: &str,
    ) -> Result<(), String> {
        let reason = reason.trim();
        valid_date(correction_date)?;
        let old = self
            .invoices
            .iter()
            .find(|invoice| invoice.id == id)
            .cloned()
            .ok_or("Invoice not found")?;
        if old.status != "Posted" || self.is_estimate(&old) || old.imported
            || self.ops.imported_openings.contains(&id)
        {
            return Err("Only a native posted invoice can be reopened for correction".into());
        }
        let applied_funds = self.paid(id) + self.credit_applied(id);
        if old.customer != revised.customer
            && (self.payments.iter().any(|payment| payment.invoice == id)
                || self.ops.credits.iter().any(|credit| credit.invoice == id)
                || self.ops.credit_allocations.iter().any(|allocation| allocation.invoice == id)
                || self.ops.deposit_allocations.iter().any(|allocation| allocation.invoice == id)
                || self.ops.interest.iter().any(|interest| interest.invoice == id))
        {
            return Err("Keep the original customer when correcting an invoice with payment, credit, deposit, or interest history".into());
        }
        let prior_credits = self
            .ops
            .credits
            .iter()
            .filter(|credit| credit.invoice == id)
            .fold((0, 0), |(net, hst), credit| {
                (net + credit.net, hst + credit.hst)
            });
        if prior_credits.0 > revised.subtotal() || prior_credits.1 > revised.hst() {
            return Err(
                "The corrected invoice cannot be lower than credit notes already issued"
                    .into(),
            );
        }
        if !date_valid(&revised.date)
            || !date_valid(&revised.due)
            || revised.due < revised.date
            || revised.lines.is_empty()
            || revised.lines.len() > 1000
            || !(0..=10000).contains(&revised.rate)
            || revised
                .lines
                .iter()
                .any(|line| line.qty < 1 || line.price < 0 || line.description.trim().is_empty())
            || revised.lines.iter().map(|line| i128::from(line.net())).sum::<i128>()
                > 100_000_000_000
            || revised.discount < 0
            || revised.subtotal() < 0
            || !(0..=100_000_000_000).contains(&revised.hst())
            || !self.valid_invoice_vehicles(&revised)
        {
            return Err(
                "Check the corrected customer, vehicle, dates, lines, prices, and discount".into(),
            );
        }
        revised.id = old.id;
        revised.number = old.number.clone();
        revised.status = "Posted".into();
        revised.imported = false;
        if serde_json::to_value(&old).ok() == serde_json::to_value(&revised).ok() {
            return Err("The corrected invoice has no changes".into());
        }
        let original = self.posted_invoice_entry(&old)?
            .ok_or("Cannot correct an invoice without its posted sale entry")?;
        if correction_date < original.date.as_str() || correction_date < revised.date.as_str() {
            return Err("The correction date cannot precede the sale posting or revised invoice date".into());
        }
        let posted_amount = |account: &str| original.splits.iter()
            .filter(|(name, _)| name == account)
            .map(|(_, amount)| i128::from(*amount))
            .sum::<i128>();
        if posted_amount("Accounts receivable") != i128::from(old.total())
            || posted_amount("HST payable") != -i128::from(old.hst())
        {
            return Err("The current invoice does not match its posted amounts".into());
        }
        let reversal_splits = original.splits.iter()
            .map(|(account, amount)| amount.checked_neg().map(|amount| (account.clone(), amount)))
            .collect::<Option<Vec<_>>>()
            .ok_or("The original sale amounts cannot be reversed")?;
        let mut excess = (applied_funds - revised.total()).max(0);
        if excess > 0 && (self.payments.iter().any(|p| p.invoice == id && p.date.as_str() > correction_date)
            || self.ops.credit_allocations.iter().chain(&self.ops.deposit_allocations)
                .any(|a| a.invoice == id && a.date.as_str() > correction_date)
            || self.ops.deposits.iter().any(|d| d.correction_invoice == Some(id) && d.date.as_str() > correction_date))
        {
            return Err("The correction would release funds before they were recorded. Use a date on or after the latest fund activity.".into());
        }
        let revised_revenue = self.invoice_revenue_splits(&revised)?;
        let mut staged = self.clone();
        let (correction_id, credit_memo, replacement) = loop {
            let correction_id = staged.id();
            let credit_memo = format!("CM-{correction_id}");
            let replacement = format!("COR-{correction_id}");
            let adjustment_prefix = format!("{replacement}-");
            if !staged.journal.iter().map(|entry| entry.reference.as_str())
                .chain(staged.invoices.iter().map(|invoice| invoice.number.as_str()))
                .any(|reference| {
                    reference.eq_ignore_ascii_case(&credit_memo)
                        || reference.eq_ignore_ascii_case(&replacement)
                        || reference.get(..adjustment_prefix.len())
                            .is_some_and(|prefix| prefix.eq_ignore_ascii_case(&adjustment_prefix))
                })
            {
                break (correction_id, credit_memo, replacement);
            }
        };
        let note = if reason.is_empty() { String::new() } else { format!(" · {reason}") };
        staged.source_post(
            "Sales",
            correction_date,
            &credit_memo,
            &format!("Correction credit memo · {}{note}", old.number),
            reversal_splits,
        )?;
        let mut corrected_splits = vec![("Accounts receivable".into(), revised.total())];
        corrected_splits.extend(
            revised_revenue
                .into_iter()
                .map(|(account, amount)| (account, -amount)),
        );
        corrected_splits.push(("HST payable".into(), -revised.hst()));
        staged.source_post(
            "Sales",
            correction_date,
            &replacement,
            &format!("Corrected invoice · {}{note}", old.number),
            corrected_splits,
        )?;
        let adjustment_start = staged.journal.len();
        let credit_sources = staged
            .ops
            .credit_allocations
            .iter()
            .filter(|allocation| allocation.invoice == id && allocation.amount > 0)
            .map(|allocation| allocation.source)
            .collect::<BTreeSet<_>>();
        for source in credit_sources {
            if excess == 0 {
                break;
            }
            let applied = staged
                .ops
                .credit_allocations
                .iter()
                .filter(|allocation| allocation.invoice == id && allocation.source == source)
                .map(|allocation| allocation.amount)
                .sum::<i64>();
            let release = excess.min(applied.max(0));
            if release == 0 {
                continue;
            }
            staged.source_post(
                "General",
                correction_date,
                &format!("{replacement}-CR-{source}"),
                &format!("Release applied customer credit CR-{source}"),
                vec![
                    ("Accounts receivable".into(), release),
                    ("Customer credits".into(), -release),
                ],
            )?;
            staged.ops.credit_allocations.push(Allocation {
                tax: 0,
                source,
                invoice: id,
                amount: -release,
                date: correction_date.into(),
            });
            excess -= release;
        }
        let deposit_sources = staged
            .ops
            .deposit_allocations
            .iter()
            .filter(|allocation| allocation.invoice == id && allocation.amount > 0)
            .map(|allocation| allocation.source)
            .collect::<BTreeSet<_>>();
        for source in deposit_sources {
            if excess == 0 {
                break;
            }
            let allocations = staged
                .ops
                .deposit_allocations
                .iter()
                .filter(|allocation| allocation.invoice == id && allocation.source == source)
                .cloned()
                .collect::<Vec<_>>();
            let applied = allocations.iter().map(|allocation| allocation.amount).sum::<i64>();
            let used_tax = allocations.iter().map(|allocation| allocation.tax).sum::<i64>();
            let original_amount = staged
                .ops
                .deposit_allocations
                .iter()
                .filter(|allocation| {
                    allocation.invoice == id
                        && allocation.source == source
                        && allocation.amount > 0
                })
                .map(|allocation| allocation.amount)
                .sum::<i64>();
            let original_tax = staged
                .ops
                .deposit_allocations
                .iter()
                .filter(|allocation| {
                    allocation.invoice == id
                        && allocation.source == source
                        && allocation.amount > 0
                })
                .map(|allocation| allocation.tax)
                .sum::<i64>();
            let release = excess.min(applied.max(0));
            if release == 0 {
                continue;
            }
            let released_before = original_amount - applied;
            let released_after = released_before + release;
            let tax_released_after = if original_amount > 0 {
                (original_tax as i128 * released_after as i128
                    + original_amount as i128 / 2)
                    / original_amount as i128
            } else {
                0
            } as i64;
            let tax_release = (tax_released_after - (original_tax - used_tax)).max(0);
            staged.source_post(
                "General",
                correction_date,
                &format!("{replacement}-DEP-{source}"),
                &format!("Release applied customer deposit DEP-{source}"),
                vec![
                    ("Accounts receivable".into(), release),
                    ("Customer deposits".into(), -(release - tax_release)),
                    ("HST payable".into(), -tax_release),
                ],
            )?;
            staged.ops.deposit_allocations.push(Allocation {
                tax: -tax_release,
                source,
                invoice: id,
                amount: -release,
                date: correction_date.into(),
            });
            excess -= release;
        }
        if excess > 0 {
            let source = staged.id();
            staged.source_post(
                "General",
                correction_date,
                &format!("{replacement}-OVERPAY"),
                "Move invoice correction overpayment to customer deposit",
                vec![
                    ("Accounts receivable".into(), excess),
                    ("Customer deposits".into(), -excess),
                ],
            )?;
            staged.ops.deposits.push(Deposit {
                kind: "Correction credit".into(),
                correction_invoice: Some(id),
                id: source,
                customer: old.customer,
                date: correction_date.into(),
                amount: excess,
                method: "Invoice correction".into(),
                account: String::new(),
                reference: format!("{replacement}-OVERPAY"),
                ..Default::default()
            });
        }
        *staged
            .invoices
            .iter_mut()
            .find(|invoice| invoice.id == id)
            .unwrap() = revised.clone();
        staged
            .ops
            .snapshots
            .retain(|snapshot| snapshot.invoice != id);
        staged.snapshot_invoice(id);
        staged.record_invoice_event(&revised, "Corrected", reason);
        staged.ops.invoice_events.last_mut().unwrap().correction = Some(correction_id);
        staged.log(format!(
            "Invoice {} corrected · credit memo {credit_memo} · replacement {replacement}{note}",
            revised.number
        ));
        staged.ops.invoice_corrections.push(InvoiceCorrection {
            id: correction_id,
            invoice: id,
            date: correction_date.into(),
            reason: reason.into(),
            reversed_reference: original.reference.clone(),
            credit_memo,
            replacement,
            fund_adjustments: staged.journal[adjustment_start..].iter()
                .map(|entry| entry.reference.clone()).collect(),
            before: old,
            after: revised,
        });
        *self = staged;
        Ok(())
    }
    pub fn validate_optional_customer_vehicle(
        &self,
        customer: Option<u64>,
        vehicle: Option<usize>,
    ) -> Result<(), String> {
        match customer {
            None => {
                if vehicle.is_some() {
                    return Err(
                        "Choose a customer before linking an expense to one of their vehicles"
                            .into(),
                    );
                }
                Ok(())
            }
            Some(id) => {
                let c = self
                    .customers
                    .iter()
                    .find(|c| c.id == id)
                    .ok_or("Linked customer not found")?;
                if let Some(index) = vehicle {
                    if c.vehicles.get(index).is_none() {
                        return Err(
                            "Linked vehicle is not one of the chosen customer's vehicles"
                                .into(),
                        );
                    }
                }
                Ok(())
            }
        }
    }
    pub(crate) fn wage_edit_amounts(record: &WageRecord, entry: &Entry) -> [Option<i64>; 9] {
        if let Some(amounts) = record.amounts { return amounts.map(Some); }
        let mut amounts = [None; 9];
        amounts[0] = record.gross.checked_sub(record.bonus);
        amounts[1] = Some(record.bonus);
        let balance = |account: &str| entry.splits.iter().filter(|(name, _)| name == account)
            .map(|(_, amount)| i128::from(*amount)).sum::<i128>();
        let tax = -balance(WAGE_LIABILITIES[1]);
        amounts[2] = i64::try_from(tax).ok().filter(|amount| *amount >= 0);
        let combined = [2, 3, 4].map(|i| -balance(WAGE_LIABILITIES[i]));
        let employer = balance(WAGE_EXPENSES[1]);
        let total = combined.iter().sum::<i128>();
        if combined.iter().any(|amount| *amount < 0) || !(0..=total).contains(&employer)
            || i128::from(record.gross) - i128::from(record.net) != tax + total - employer
        {
            return amounts;
        }
        for (i, payable) in combined.into_iter().enumerate() {
            // The other liabilities can absorb at most their combined balance.
            let minimum = (employer - (total - payable)).max(0);
            let maximum = employer.min(payable);
            if minimum == maximum {
                amounts[3 + i] = i64::try_from(payable - minimum).ok();
                amounts[6 + i] = i64::try_from(minimum).ok();
            }
        }
        amounts
    }

    pub(crate) fn wage_splits(&self, amounts: [i64; 9], bank: Option<&str>) -> Result<Vec<(String, i64)>, String> {
        let [regular, bonus, tax, cpp, ei, other, employer_cpp, employer_ei, other_employer] = amounts;
        if amounts.iter().any(|amount| !(0..=100_000_000_000).contains(amount)) {
            return Err("Payroll amounts must be nonnegative and within the supported range.".into());
        }
        let gross = regular + bonus;
        valid_amount(gross)?;
        let net = gross - tax - cpp - ei - other;
        if net < 0 { return Err("Employee deductions cannot exceed gross wages.".into()); }
        let mut splits = Vec::new();
        for (account, kind, cash, amount) in [
            (WAGE_EXPENSES[0], "Expense", false, gross),
            (WAGE_EXPENSES[1], "Expense", false, employer_cpp + employer_ei + other_employer),
            (bank.unwrap_or(WAGE_LIABILITIES[0]), if bank.is_some() { "Asset" } else { "Liability" }, bank.is_some(), -net),
            (WAGE_LIABILITIES[1], "Liability", false, -tax),
            (WAGE_LIABILITIES[2], "Liability", false, -cpp - employer_cpp),
            (WAGE_LIABILITIES[3], "Liability", false, -ei - employer_ei),
            (WAGE_LIABILITIES[4], "Liability", false, -other - other_employer),
        ] {
            if amount == 0 { continue; }
            if !self.ops.accounts.iter().any(|a| a.name == account && a.active && a.kind == kind && a.cash == cash) {
                return Err(format!("Choose or enable an active {kind} account for {account}."));
            }
            splits.push((account.into(), amount));
        }
        Ok(splits)
    }

    pub(crate) fn record_wages(&mut self, employee: &str, date: &str, payroll_reference: &str, amounts: [i64; 9], bank: Option<&str>) -> Result<String, String> {
        if !self.ops.employees.iter().any(|name| name == employee) && !self.ops.employee_profiles.contains_key(employee) {
            return Err("Choose an employee from the roster or off-roster profiles.".into());
        }
        let payroll_reference = payroll_reference.trim();
        if payroll_reference.is_empty() || payroll_reference.chars().count() > 100 || payroll_reference.chars().any(char::is_control) {
            return Err("Enter a payroll run reference (up to 100 characters).".into());
        }
        if self.ops.wages.iter().any(|record| record.employee == employee && record.payroll_reference.eq_ignore_ascii_case(payroll_reference)) {
            return Err("This payroll reference has already been recorded for this employee.".into());
        }
        let splits = self.wage_splits(amounts, bank)?;
        let mut id = self.next.checked_add(1).ok_or("No wage reference numbers available")?;
        while self.journal.iter().any(|entry| entry.reference == format!("WAGE-{id}")) {
            id = id.checked_add(1).ok_or("No wage reference numbers available")?;
        }
        let reference = format!("WAGE-{id}");
        self.source_post("General", date, &reference, "Employee wages recorded", splits)?;
        self.next = id;
        self.ops.wages.push(WageRecord {
            employee: employee.into(), reference: reference.clone(), payroll_reference: payroll_reference.into(),
            gross: amounts[0] + amounts[1], bonus: amounts[1],
            net: amounts[0] + amounts[1] - amounts[2..6].iter().sum::<i64>(),
            amounts: Some(amounts),
            run: None, payment: None,
        });
        self.log(format!("Wages recorded: {reference}"));
        Ok(reference)
    }
    pub(crate) fn has_wages_on(&self, date: &str) -> bool {
        let references: BTreeSet<_> = self.journal.iter().filter(|entry| entry.date == date)
            .map(|entry| entry.reference.as_str()).collect();
        self.ops.wages.iter().any(|row| references.contains(row.reference.as_str()))
    }

    pub(crate) fn post_wage_run(&mut self, date: &str, rows: &[(String, [i64; 9])], paid_from: Option<&str>, confirmed_same_date: bool) -> Result<(), String> {
        if !confirmed_same_date && self.has_wages_on(date) {
            return Err("Wages are already posted on this date. Confirm before posting another run.".into());
        }
        let mut id = self.next;
        let reference = loop {
            id = id.checked_add(1).ok_or("No payroll reference numbers available")?;
            let reference = format!("Payroll {id}");
            if !self.ops.wages.iter().any(|row| row.payroll_reference.eq_ignore_ascii_case(&reference)) {
                break reference;
            }
        };
        self.record_wage_run(date, &reference, rows, paid_from)
    }

    fn record_wage_run(&mut self, date: &str, reference: &str, rows: &[(String, [i64; 9])], paid_from: Option<&str>) -> Result<(), String> {
        if rows.is_empty() { return Err("Enter wages for at least one employee.".into()); }
        if self.ops.wages.iter().any(|row| row.run.is_some() && row.payroll_reference.eq_ignore_ascii_case(reference.trim())) {
            return Err("That payroll run reference has already been posted.".into());
        }
        let checkpoint = (self.next, self.journal.len(), self.ops.wages.len(), self.audit.len());
        let result = (|| {
            let mut run = None;
            for (employee, amounts) in rows {
                let id = self.record_wages(employee, date, reference, *amounts, None)
                    .map_err(|error| format!("{employee}: {error}"))?;
                self.ops.wages.last_mut().unwrap().run = Some(run.get_or_insert(id).clone());
            }
            if let (Some(run), Some(bank)) = (run, paid_from) {
                self.pay_wage_run(&run, date, bank)?;
            }
            Ok(())
        })();
        if result.is_err() {
            self.next = checkpoint.0;
            self.journal.truncate(checkpoint.1);
            self.ops.wages.truncate(checkpoint.2);
            self.audit.truncate(checkpoint.3);
        }
        result
    }

    pub(crate) fn correct_wages(&mut self, reference: &str, reason: &str, amounts: [i64; 9]) -> Result<String, String> {
        let reason = reason.trim();
        if reason.is_empty() || reason.chars().count() > 200 || reason.chars().any(char::is_control) {
            return Err("Enter a correction reason (up to 200 characters).".into());
        }
        let index = self.ops.wages.iter().position(|row| row.reference == reference)
            .ok_or("This wage entry is no longer current. Reopen it from wage history.")?;
        let row = &self.ops.wages[index];
        let original = self.journal.iter().find(|entry| entry.reference == reference)
            .ok_or("Original wage journal entry not found.")?;
        let date = original.date.clone();
        let splits = self.wage_splits(amounts, None)?;
        let gross = amounts[0] + amounts[1];
        let net = gross - amounts[2..6].iter().sum::<i64>();
        if row.net > 0 && !original.splits.contains(&(WAGE_LIABILITIES[0].into(), -row.net)) {
            return Err("This older wage entry posted directly to the bank. Use a reviewed payroll adjustment so the bank entry is preserved.".into());
        }
        let paid = row.payment.is_some() || row.run.as_ref().is_some_and(|run| {
            self.journal.iter().enumerate().any(|(index, entry)| entry.reference == format!("PAY-{run}") && !self.ops.journal_reversals.contains_key(&index))
        });
        if paid && net != row.net {
            return Err("This run is already paid. A correction that changes net pay requires a separate payroll adjustment.".into());
        }
        if row.amounts == Some(amounts) {
            return Err("No wage amounts have changed.".into());
        }
        // A reduction cannot leave a payroll liability over-cleared at any later posting date.
        for account in WAGE_LIABILITIES {
            let credit = |splits: &[(String, i64)]| splits.iter().filter(|(name, _)| name == account)
                .map(|(_, amount)| -i128::from(*amount)).sum::<i128>();
            let reduction = credit(&original.splits) - credit(&splits);
            if reduction <= 0 { continue; }
            let mut balance = 0;
            let mut later = BTreeMap::new();
            for entry in &self.journal {
                let change = credit(&entry.splits);
                if entry.date <= date { balance += change; }
                else if change != 0 { *later.entry(&entry.date).or_insert(0) += change; }
            }
            if balance < reduction || later.values().any(|change| { balance += change; balance < reduction }) {
                return Err(format!("This correction would over-clear {account}. Review the recorded payments or remittances first."));
            }
        }
        let reversal = original.splits.iter().map(|(name, amount)| {
            amount.checked_neg().map(|value| (name.clone(), value)).ok_or("Invalid original wage amount.")
        }).collect::<Result<Vec<_>, _>>()?;
        let mut id = self.next;
        let (replacement, reverse_ref) = loop {
            id = id.checked_add(1).ok_or("No wage reference numbers available")?;
            let replacement = format!("WAGE-{id}");
            let reverse_ref = format!("REV-{replacement}");
            if !self.journal.iter().any(|entry| entry.reference == replacement || entry.reference == reverse_ref) {
                break (replacement, reverse_ref);
            }
        };
        let checkpoint = self.journal.len();
        self.source_post("General", &date, &reverse_ref, &format!("Reversal of {reference}; replaced by {replacement}: {reason}"), reversal)?;
        if let Err(error) = self.source_post("General", &date, &replacement, &format!("Correction of {reference}: {reason}"), splits) {
            self.journal.truncate(checkpoint);
            return Err(error);
        }
        self.next = id;
        let row = &mut self.ops.wages[index];
        row.reference = replacement.clone();
        row.gross = gross;
        row.bonus = amounts[1];
        row.net = net;
        row.amounts = Some(amounts);
        self.log(format!("Wages corrected: {reference} -> {replacement}"));
        Ok(replacement)
    }

    pub(crate) fn pay_wage_run(&mut self, run: &str, date: &str, bank: &str) -> Result<(), String> {
        let records: Vec<_> = self.ops.wages.iter().filter(|row| row.run.as_deref() == Some(run)).collect();
        if records.is_empty() || records.iter().any(|row| row.payment.is_some()) {
            return Err("This payroll run is missing or already marked paid.".into());
        }
        let base = format!("PAY-{run}");
        let mut reference = base.clone();
        let mut attempt = 1;
        while let Some((index, _)) = self.journal.iter().enumerate().find(|(_, entry)| entry.reference == reference) {
            let reversal = self.ops.journal_reversals.get(&index).and_then(|index| self.journal.get(*index))
                .ok_or("A payment with this payroll reference is still active.")?;
            if reversal.date.as_str() > date { return Err("The replacement payment cannot be dated before the reversal.".into()); }
            attempt += 1;
            reference = format!("{base}-{attempt}");
        }
        if !self.journal.iter().any(|entry| entry.reference == run && entry.date.as_str() <= date) {
            return Err("Payment date cannot be before the wage posting date.".into());
        }
        let net = records.iter().try_fold(0_i64, |total, row| total.checked_add(row.net)).ok_or("Payroll total is too large.")?;
        if net <= 0 { return Err("This payroll run has no net wages to pay.".into()); }
        for (name, kind, cash) in [(WAGE_LIABILITIES[0], "Liability", false), (bank, "Asset", true)] {
            if !self.ops.accounts.iter().any(|a| a.name == name && a.active && a.kind == kind && a.cash == cash) {
                return Err(format!("Choose or enable an active {kind} account for {name}."));
            }
        }
        self.source_post("General", date, &reference, "Payroll net wages paid", vec![(WAGE_LIABILITIES[0].into(), net), (bank.into(), -net)])?;
        for row in self.ops.wages.iter_mut().filter(|row| row.run.as_deref() == Some(run)) {
            row.payment = Some(reference.clone());
        }
        self.log(format!("Payroll run marked paid: {reference}"));
        Ok(())
    }
    pub(crate) fn wage_summary(&self, from: &str, through: &str, employee: Option<&str>) -> WageSummary<'_> {
        let dates: BTreeMap<_, _> = self.journal.iter()
            .filter(|entry| (from..=through).contains(&entry.date.as_str()))
            .map(|entry| (entry.reference.as_str(), entry.date.as_str())).collect();
        let mut summary = WageSummary::default();
        // Wage records point to the current posting, not its prior versions or reversals.
        for wage in &self.ops.wages {
            if !employee.is_none_or(|name| name == wage.employee) { continue; }
            if let Some(&date) = dates.get(wage.reference.as_str()) {
                let key = (date, wage.payroll_reference.as_str(), wage.run.as_deref());
                let employee = summary.employees.entry(wage.employee.as_str()).or_default();
                let period = employee.periods.entry(key).or_default();
                let totals = [wage.gross, wage.gross - wage.bonus, wage.bonus, wage.gross - wage.net, wage.net];
                for (i, total) in totals.into_iter().enumerate() {
                    summary.totals[i] += total;
                    employee.totals[i] += total;
                    period[i] += total;
                }
            }
        }
        summary
    }

    pub(crate) fn payroll_balances(&self, date: &str) -> [i128; 4] {
        let mut balances = [0; 4];
        for entry in self.journal.iter().filter(|entry| entry.date.as_str() <= date) {
            for (account, amount) in &entry.splits {
                if let Some(index) = WAGE_LIABILITIES[1..].iter().position(|name| name == account) {
                    balances[index] -= i128::from(*amount);
                }
            }
        }
        balances
    }

    pub(crate) fn remit_payroll(&mut self, date: &str, bank: &str, confirmation: &str, amounts: [i64; 4]) -> Result<String, String> {
        valid_date(date)?;
        let confirmation = confirmation.trim();
        if confirmation.is_empty() || confirmation.chars().count() > 120 || confirmation.chars().any(char::is_control) {
            return Err("Enter a payment confirmation or bank reference (up to 120 characters).".into());
        }
        if amounts[3] != 0 && amounts[..3].iter().any(|&amount| amount != 0) {
            return Err("Record CRA and other deductions as separate payments.".into());
        }
        let memo = format!("Payroll remittance ({}) · {confirmation}", if amounts[3] == 0 { "CRA" } else { "Other deductions" });
        if self.journal.iter().enumerate().any(|(index, entry)| entry.reference.starts_with("PAYROLL-REM-") && entry.memo.eq_ignore_ascii_case(&memo)
            && (!self.ops.journal_reversals.contains_key(&index) || self.ops.journal_reversals.get(&index).and_then(|index| self.journal.get(*index)).is_none_or(|entry| entry.date.as_str() > date))) {
            return Err("This payroll payment reference has already been recorded.".into());
        }
        if !self.ops.accounts.iter().any(|a| a.name == bank && a.active && a.cash && a.kind == "Asset") {
            return Err("Choose an active bank or cash account.".into());
        }
        let balances = self.payroll_balances(date);
        let mut splits = Vec::new();
        for ((&name, amount), balance) in WAGE_LIABILITIES[1..].iter().zip(amounts).zip(balances) {
            if amount == 0 { continue; }
            valid_amount(amount)?;
            if i128::from(amount) > balance {
                return Err(format!("Payment exceeds the amount owed for {name} on that date."));
            }
            if !self.ops.accounts.iter().any(|a| a.name == name && a.active && !a.cash && a.kind == "Liability") {
                return Err(format!("Enable an active liability account for {name}."));
            }
            splits.push((name.into(), amount));
        }
        let total = splits.iter().map(|(_, amount)| amount).sum();
        valid_amount(total)?;
        splits.push((bank.into(), -total));
        let mut id = self.next.checked_add(1).ok_or("No remittance reference numbers available")?;
        let reference = loop {
            let reference = format!("PAYROLL-REM-{id}");
            if !self.journal.iter().any(|entry| entry.reference == reference) { break reference; }
            id = id.checked_add(1).ok_or("No remittance reference numbers available")?;
        };
        self.source_post("General", date, &reference, &memo, splits)?;
        self.next = id;
        self.log(format!("Payroll remittance recorded: {reference}"));
        Ok(reference)
    }

    pub fn linked_customer_name(&self, customer: Option<u64>) -> String {
        customer
            .and_then(|id| self.customers.iter().find(|c| c.id == id))
            .map(|c| c.name.clone())
            .unwrap_or_default()
    }
    pub fn linked_invoice_number(&self, invoice: Option<u64>) -> String {
        invoice
            .and_then(|id| self.invoices.iter().find(|i| i.id == id))
            .map(|i| i.number.clone())
            .unwrap_or_default()
    }
    pub fn validate_invoice_attached_expense(
        &self,
        e: &Expense,
        lines: &[PurchaseLine],
    ) -> Result<(), String> {
        let Some(id) = e.invoice else { return Ok(()) };
        let invoice = self.invoices.iter().find(|i| i.id == id)
            .ok_or("Attached invoice not found")?;
        if self.is_estimate(invoice) {
            return Err("Attach expenses only to posted invoices, not estimates".into());
        }
        if e.customer.is_some_and(|c| c != invoice.customer) {
            return Err("The linked customer does not match the attached invoice".into());
        }
        if e.vehicle.is_some_and(|v| v != invoice.vehicle) {
            return Err("The linked vehicle does not match the attached invoice".into());
        }
        for line in lines {
            let account = self.ops.accounts.iter().find(|a| a.name == line.category)
                .ok_or_else(|| format!("Unknown account '{}'", line.category))?;
            if account.kind != "Expense" || account.reporting_class() != "COGS" {
                return Err(format!("Only COGS accounts can be attached to an invoice ('{}' cannot)", line.category));
            }
        }
        Ok(())
    }
    pub fn invoice_profit(&self, invoice: &Invoice) -> (i64, i64, i64) {
        let revenue = invoice.subtotal();
        let cogs = self.expenses.iter()
            .filter(|e| !e.voided && e.invoice == Some(invoice.id))
            .map(|e| {
                let itc = if e.hst > 0 && e.claimable > 0 { (e.hst * e.claimable + 50) / 100 } else { 0 };
                e.net + e.hst - itc
            })
            .sum::<i64>();
        (revenue, cogs, revenue - cogs)
    }
    pub fn linked_vehicle_name(
        &self,
        customer: Option<u64>,
        vehicle: Option<usize>,
    ) -> String {
        customer
            .and_then(|id| self.customers.iter().find(|c| c.id == id))
            .and_then(|c| vehicle.and_then(|index| c.vehicles.get(index)))
            .map(|v| v.name.clone())
            .unwrap_or_default()
    }
    pub fn book_purchase(
        &mut self,
        mut e: Expense,
        lines: Vec<PurchaseLine>,
        account: &str,
    ) -> Result<u64, String> {
        if e.vendor.trim().is_empty() || lines.is_empty() {
            return Err("Enter vendor and purchase lines".into());
        }
        self.validate_optional_customer_vehicle(e.customer, e.vehicle)?;
        self.validate_invoice_attached_expense(&e, &lines)?;
        valid_date(&e.date)?;
        valid_date(&e.due)?;
        if e.paid {
            self.bank_valid(account)?;
        }
        let mut splits = vec![];
        let mut total = 0;
        let mut hst = 0;
        let mut net = 0;
        let mut itcs = 0;
        for l in &lines {
            if l.net < 0 || l.hst < 0 || !(0..=100).contains(&l.claimable) {
                return Err("Check amounts and claimable HST percentages".into());
            }
            let itc = (l.hst * l.claimable + 50) / 100;
            itcs += itc;
            net += l.net;
            hst += l.hst;
            total += l.net + l.hst;
            splits.push((l.category.clone(), l.net + l.hst - itc));
        }
        valid_amount(total)?;
        e.id = self.id();
        e.net = net;
        e.hst = hst;
        e.claimable = if hst > 0 { itcs * 100 / hst } else { 0 };
        splits.push(("HST recoverable".into(), itcs));
        splits.push((
            if e.paid {
                account.into()
            } else {
                "Accounts payable".into()
            },
            -total,
        ));
        self.source_post(
            "Purchases",
            &e.date,
            &format!("EXP-{}", e.id),
            &e.vendor,
            splits,
        )?;
        for mut l in lines {
            l.expense = e.id;
            self.ops.purchase_lines.push(l)
        }
        let id = e.id;
        self.log(format!(
            "Purchase EXP-{id} · {} · {}",
            e.vendor,
            money(total)
        ));
        if !self.ops.vendors.iter().any(|v| v.name == e.vendor) {
            let vid = self.id();
            self.ops.vendors.push(Vendor {
                id: vid,
                name: e.vendor.clone(),
                category: e.category.clone(),
                ..Default::default()
            })
        }
        self.expenses.push(e);
        Ok(id)
    }
    pub fn bill_balance(&self, e: &Expense) -> i64 {
        if e.voided || e.paid {
            0
        } else {
            (e.net + e.hst
                - self
                    .ops
                    .bill_payments
                    .iter()
                    .filter(|p| p.expense == e.id)
                    .map(|p| p.amount)
                    .sum::<i64>()
                - self
                    .ops
                    .vendor_credits
                    .iter()
                    .filter(|c| c.expense == e.id)
                    .map(|c| c.applied)
                    .sum::<i64>()
                - self
                    .ops
                    .vendor_allocations
                    .iter()
                    .filter(|a| a.invoice == e.id)
                    .map(|a| a.amount)
                    .sum::<i64>())
            .max(0)
        }
    }
    pub fn pay_bill(
        &mut self,
        expense: u64,
        amount: i64,
        account: &str,
        date: &str,
    ) -> Result<(), String> {
        valid_amount(amount)?;
        valid_date(date)?;
        self.bank_valid(account)?;
        let e = self
            .expenses
            .iter()
            .find(|e| e.id == expense)
            .ok_or("Bill not found")?
            .clone();
        if amount > self.bill_balance(&e) {
            return Err("Payment exceeds the remaining bill balance".into());
        }
        let id = self.id();
        self.source_post(
            "Cash payments",
            date,
            &format!("EXP-{expense}"),
            &format!("Bill paid · {}", e.vendor),
            vec![
                ("Accounts payable".into(), amount),
                (account.into(), -amount),
            ],
        )?;
        self.ops.bill_payments.push(BillPayment {
            id,
            expense,
            date: date.into(),
            amount,
            account: account.into(),
        });
        self.ops.journal_payments.insert(self.journal.len() - 1, JournalPayment::Supplier(id));
        self.log(format!("Bill EXP-{expense} payment · {}", money(amount)));
        Ok(())
    }
    pub fn return_purchase(
        &mut self,
        expense: u64,
        net: i64,
        hst: i64,
        date: &str,
        reason: &str,
    ) -> Result<(), String> {
        valid_date(date)?;
        if reason.trim().is_empty() || net < 0 || hst < 0 || net + hst <= 0 {
            return Err("Enter return amounts and reason".into());
        }
        let e = self
            .expenses
            .iter()
            .find(|e| e.id == expense)
            .ok_or("Purchase not found")?
            .clone();
        let prev = self
            .ops
            .vendor_credits
            .iter()
            .filter(|c| c.expense == expense);
        let prior_net = prev.clone().map(|c| c.net).sum::<i64>();
        let prior_hst = prev.map(|c| c.hst).sum::<i64>();
        if net > e.net - prior_net || hst > e.hst - prior_hst {
            return Err("Return exceeds the uncredited purchase".into());
        }
        let original_itc = self
            .ops
            .purchase_lines
            .iter()
            .filter(|l| l.expense == expense)
            .map(|l| (l.hst * l.claimable + 50) / 100)
            .sum::<i64>();
        let orig = if self.ops.purchase_lines.iter().any(|l| l.expense == expense) {
            original_itc
        } else {
            e.hst * e.claimable / 100
        };
        let prior_itc = self
            .ops
            .vendor_credits
            .iter()
            .filter(|c| c.expense == expense)
            .map(|c| c.itc)
            .sum::<i64>();
        let itc = if hst == e.hst - prior_hst {
            orig - prior_itc
        } else {
            if e.hst > 0 {
                (hst * orig + e.hst / 2) / e.hst
            } else {
                0
            }
        };
        let applied = (net + hst).min(self.bill_balance(&e));
        let id = self.id();
        let residual = net + hst - applied;
        let cost_credit = net + hst - itc;
        let mut weights = BTreeMap::<String, i64>::new();
        for line in self
            .ops
            .purchase_lines
            .iter()
            .filter(|l| l.expense == expense)
        {
            *weights.entry(line.category.clone()).or_default() +=
                line.net + line.hst - (line.hst * line.claimable + 50) / 100;
        }
        if weights.is_empty() {
            weights.insert(e.category.clone(), e.net + e.hst - orig);
        }
        let weight = weights.values().sum::<i64>();
        let mut assigned = 0;
        let len = weights.len();
        let mut splits = vec![("HST recoverable".into(), -itc)];
        for (index, (category, w)) in weights.into_iter().enumerate() {
            let value = if index + 1 == len {
                cost_credit - assigned
            } else if weight > 0 {
                (cost_credit as i128 * w as i128 / weight as i128) as i64
            } else {
                0
            };
            assigned += value;
            splits.push((category, -value));
        }
        if applied > 0 {
            splits.push(("Accounts payable".into(), applied))
        }
        if residual > 0 {
            splits.push(("Vendor credits".into(), residual))
        }
        self.source_post("Purchases", date, &format!("VCR-{id}"), reason, splits)?;
        self.ops.vendor_credits.push(VendorCredit {
            id,
            expense,
            vendor: e.vendor,
            date: date.into(),
            net,
            hst,
            itc,
            applied,
            refunded: 0,
            reason: reason.into(),
        });
        self.log(format!("Supplier return VCR-{id} · {reason}"));
        Ok(())
    }
    pub fn vendor_credit_available(&self, id: u64) -> i64 {
        self.ops
            .vendor_credits
            .iter()
            .find(|c| c.id == id)
            .map(|c| {
                c.net + c.hst
                    - c.applied
                    - c.refunded
                    - self
                        .ops
                        .vendor_allocations
                        .iter()
                        .filter(|a| a.source == id)
                        .map(|a| a.amount)
                        .sum::<i64>()
            })
            .unwrap_or(0)
    }
    pub fn apply_vendor_credit(
        &mut self,
        id: u64,
        bill: u64,
        amount: i64,
        date: &str,
    ) -> Result<(), String> {
        valid_amount(amount)?;
        valid_date(date)?;
        let c = self
            .ops
            .vendor_credits
            .iter()
            .find(|c| c.id == id)
            .ok_or("Supplier credit missing")?
            .clone();
        let e = self
            .expenses
            .iter()
            .find(|e| e.id == bill)
            .ok_or("Bill missing")?
            .clone();
        if c.vendor != e.vendor
            || amount > self.vendor_credit_available(id)
            || amount > self.bill_balance(&e)
        {
            return Err(
                "Credit and bill must belong to the same supplier and have enough balance".into(),
            );
        }
        self.source_post(
            "General",
            date,
            &format!("VCR-{id}"),
            &format!("Apply supplier credit to EXP-{bill}"),
            vec![
                ("Accounts payable".into(), amount),
                ("Vendor credits".into(), -amount),
            ],
        )?;
        self.ops.vendor_allocations.push(Allocation {
            tax: 0,
            source: id,
            invoice: bill,
            amount,
            date: date.into(),
        });
        self.log(format!("Supplier credit {id} applied to bill {bill}"));
        Ok(())
    }
    pub fn vendor_refund(
        &mut self,
        id: u64,
        amount: i64,
        account: &str,
        date: &str,
    ) -> Result<(), String> {
        valid_amount(amount)?;
        valid_date(date)?;
        self.bank_valid(account)?;
        let _credit = self
            .ops
            .vendor_credits
            .iter()
            .find(|c| c.id == id)
            .ok_or("Vendor credit not found")?
            .clone();
        if amount > self.vendor_credit_available(id) {
            return Err("Refund exceeds supplier credit".into());
        }
        self.source_post(
            "Cash receipts",
            date,
            &format!("VCR-{id}"),
            "Supplier refund received",
            vec![(account.into(), amount), ("Vendor credits".into(), -amount)],
        )?;
        self.ops
            .vendor_credits
            .iter_mut()
            .find(|c| c.id == id)
            .unwrap()
            .refunded += amount;
        self.log(format!("Supplier refund VCR-{id} · {}", money(amount)));
        Ok(())
    }
    pub fn generate_recurring(&mut self, id: u64, asof: &str) -> Result<(), String> {
        valid_date(asof)?;
        let r = self
            .ops
            .recurring
            .iter()
            .find(|r| r.id == id)
            .ok_or("Template not found")?
            .clone();
        if !r.enabled || r.next_date.as_str() > asof {
            return Err("This recurring purchase is not due".into());
        }
        self.validate_optional_customer_vehicle(r.customer, r.vehicle)?;
        let e = Expense {
            id: 0,
            vendor: r.vendor.clone(),
            category: r.category.clone(),
            date: r.next_date.clone(),
            due: r.next_date.clone(),
            net: r.net,
            hst: r.hst,
            claimable: r.claimable,
            paid: false,
            memo: format!("Recurring template {id}"),
            voided: false, customer: r.customer, vehicle: r.vehicle, invoice: None,
        };
        self.book_purchase(
            e,
            vec![PurchaseLine {
                expense: 0,
                description: "Recurring charge".into(),
                category: r.category,
                net: r.net,
                hst: r.hst,
                claimable: r.claimable,
            }],
            &self.ops.bank.clone(),
        )?;
        let next = next_month(&r.next_date, r.months.max(1))?;
        self.ops
            .recurring
            .iter_mut()
            .find(|r| r.id == id)
            .unwrap()
            .next_date = next;
        Ok(())
    }
    pub fn acquire_asset(&mut self, mut a: Asset, hst: i64, account: &str) -> Result<(), String> {
        valid_amount(a.cost)?;
        valid_date(&a.date)?;
        self.bank_valid(account)?;
        if a.name.trim().is_empty()
            || a.months == 0
            || a.residual < 0
            || a.residual > a.cost
            || hst < 0
        {
            return Err("Check asset name, cost, useful life, and residual value".into());
        }
        a.id = self.id();
        self.source_post(
            "Purchases",
            &a.date,
            &format!("ASSET-{}", a.id),
            &a.name,
            vec![
                ("Equipment".into(), a.cost),
                ("HST recoverable".into(), hst),
                (account.into(), -a.cost - hst),
            ],
        )?;
        self.log(format!("Asset acquired · {}", a.name));
        self.ops.assets.push(a);
        Ok(())
    }
    pub fn depreciate(&mut self, id: u64, through: &str) -> Result<(), String> {
        valid_date(through)?;
        let a = self
            .ops
            .assets
            .iter()
            .find(|a| a.id == id)
            .ok_or("Asset not found")?
            .clone();
        let mut count = 0;
        for n in 1..=a.months {
            let date = next_month(&a.date, n)?;
            if date.as_str() > through {
                break;
            }
            let month = date[..7].to_string();
            if a.posted_months.contains(&month) {
                continue;
            }
            let base = (a.cost - a.residual) / a.months as i64;
            let amount = if n == a.months {
                a.cost - a.residual - base * (a.months as i64 - 1)
            } else {
                base
            };
            if amount > 0 {
                self.source_post(
                    "General",
                    &date,
                    &format!("DEP-ASSET-{id}"),
                    &format!("Depreciation · {}", a.name),
                    vec![
                        ("Depreciation".into(), amount),
                        ("Accumulated depreciation".into(), -amount),
                    ],
                )?;
            }
            self.ops
                .assets
                .iter_mut()
                .find(|a| a.id == id)
                .unwrap()
                .posted_months
                .push(month);
            count += 1;
        }
        self.log(format!(
            "Asset {id} · {count} depreciation period(s) posted"
        ));
        Ok(())
    }
    pub fn propose_interest(&mut self, asof: &str) -> Result<usize, String> {
        valid_date(asof)?;
        if !self.ops.interest_enabled || !self.ops.interest_approved {
            return Ok(0);
        }
        let bps = cents(&self.settings.annual_rate)?;
        if !(0..=6000).contains(&bps) {
            return Err("Check the annual interest rate".into());
        }
        let mut count = 0;
        for i in self
            .invoices
            .clone()
            .into_iter()
            .filter(|i| i.status == "Posted" && !i.imported)
        {
            let rule = self.ops.interest_rules.iter().find(|r| r.invoice == i.id);
            let mode = rule.map(|r| r.mode.as_str()).unwrap_or("Default");
            if mode == "Never" || (mode != "Always" && i.date < self.settings.cutoff) {
                continue;
            }
            let grace = rule.map(|r| r.grace).unwrap_or(self.settings.grace as i64);
            let start = (NaiveDate::parse_from_str(&i.due, "%Y-%m-%d")
                .map_err(|_| "Invalid due date")?
                + Duration::days(grace.max(0)))
            .to_string();
            for n in 1..=1200 {
                let date = next_month(&start, n)?;
                if date.as_str() > asof {
                    break;
                }
                if self
                    .ops
                    .interest
                    .iter()
                    .any(|x| x.invoice == i.id && x.date == date)
                {
                    continue;
                }
                let principal = self.invoice_balance_at(&i, &date)
                    + self
                        .ops
                        .interest
                        .iter()
                        .filter(|x| x.invoice == i.id && x.date < date && x.status == "Posted")
                        .map(|x| {
                            x.amount
                                - self
                                    .ops
                                    .interest_payments
                                    .iter()
                                    .filter(|p| p.interest == x.id && p.date < date)
                                    .map(|p| p.amount)
                                    .sum::<i64>()
                        })
                        .sum::<i64>();
                if principal <= 0 {
                    continue;
                }
                let amount = ((principal as i128 * bps as i128 + 60000) / 120000) as i64;
                if amount == 0 {
                    continue;
                }
                let id = self.id();
                self.ops.interest.push(Interest {
                    id,
                    invoice: i.id,
                    date: date.clone(),
                    amount,
                    status: "Proposed".into(),
                    reason: String::new(),
                    paid: 0,
                    waived_date: String::new(),
                });
                if self.ops.interest_auto_post
                    && (self.settings.lock_date.is_empty() || date > self.settings.lock_date)
                {
                    self.post_interest(id)?
                }
                count += 1;
            }
        }
        if count > 0 {
            self.log(format!("Generated {count} monthly interest proposal(s)"))
        }
        Ok(count)
    }
    pub fn invoice_balance_at(&self, i: &Invoice, asof: &str) -> i64 {
        if i.status != "Posted" || i.date.as_str() > asof {
            return 0;
        }
        i.total()
            - self
                .payments
                .iter()
                .filter(|p| p.invoice == i.id && p.date.as_str() <= asof)
                .map(|p| p.amount)
                .sum::<i64>()
            - self
                .ops
                .deposit_allocations
                .iter()
                .chain(self.ops.credit_allocations.iter())
                .filter(|a| a.invoice == i.id && a.date.as_str() <= asof)
                .map(|a| a.amount)
                .sum::<i64>()
    }
    pub fn post_interest(&mut self, id: u64) -> Result<(), String> {
        let x = self
            .ops
            .interest
            .iter()
            .find(|x| x.id == id && x.status == "Proposed")
            .ok_or("Only proposed interest can be posted")?
            .clone();
        valid_amount(x.amount)?;
        self.source_post(
            "General",
            &x.date,
            &format!("INT-{id}"),
            &format!("Interest · invoice {}", x.invoice),
            vec![
                ("Accounts receivable".into(), x.amount),
                ("Interest revenue".into(), -x.amount),
            ],
        )?;
        self.ops
            .interest
            .iter_mut()
            .find(|x| x.id == id)
            .unwrap()
            .status = "Posted".into();
        self.log(format!("Interest INT-{id} posted · {}", money(x.amount)));
        Ok(())
    }
    pub fn waive_interest(&mut self, id: u64, reason: &str) -> Result<(), String> {
        if reason.trim().is_empty() {
            return Err("Enter a cancellation or waiver reason".into());
        }
        let x = self
            .ops
            .interest
            .iter()
            .find(|x| x.id == id)
            .ok_or("Charge not found")?
            .clone();
        if ["Waived", "Cancelled"].contains(&x.status.as_str()) || x.paid > 0 {
            return Err("Paid or already waived interest cannot be waived".into());
        }
        if x.status == "Posted" {
            self.source_post(
                "General",
                &today(),
                &format!("INT-{id}"),
                reason,
                vec![
                    ("Accounts receivable".into(), -x.amount),
                    ("Interest revenue".into(), x.amount),
                ],
            )?
        }
        let x = self.ops.interest.iter_mut().find(|x| x.id == id).unwrap();
        x.status = if x.status == "Posted" {
            "Waived"
        } else {
            "Cancelled"
        }
        .into();
        x.reason = reason.into();
        x.waived_date = today();
        self.log(format!("Interest INT-{id} cancelled/waived · {reason}"));
        Ok(())
    }
    pub fn pay_interest(
        &mut self,
        id: u64,
        amount: i64,
        account: &str,
        date: &str,
    ) -> Result<(), String> {
        valid_amount(amount)?;
        valid_date(date)?;
        self.bank_valid(account)?;
        let x = self
            .ops
            .interest
            .iter()
            .find(|x| x.id == id && x.status == "Posted")
            .ok_or("Posted interest not found")?
            .clone();
        if amount > x.amount - x.paid {
            return Err("Payment exceeds interest balance".into());
        }
        self.source_post(
            "Cash receipts",
            date,
            &format!("INT-{id}"),
            "Interest payment",
            vec![
                (account.into(), amount),
                ("Accounts receivable".into(), -amount),
            ],
        )?;
        self.ops
            .interest
            .iter_mut()
            .find(|x| x.id == id)
            .unwrap()
            .paid += amount;
        self.ops.interest_payments.push(InterestPayment {
            interest: id,
            date: date.into(),
            amount,
        });
        self.log(format!("Interest INT-{id} paid · {}", money(amount)));
        Ok(())
    }
    pub fn transfer(
        &mut self,
        from: &str,
        to: &str,
        amount: i64,
        date: &str,
        memo: &str,
    ) -> Result<(), String> {
        valid_amount(amount)?;
        valid_date(date)?;
        self.bank_valid(from)?;
        self.bank_valid(to)?;
        if from == to {
            return Err("Choose different source and destination accounts".into());
        }
        let id = self.id();
        self.source_post(
            "General",
            date,
            &format!("TRF-{id}"),
            memo,
            vec![(from.into(), -amount), (to.into(), amount)],
        )?;
        self.log(format!("Transfer {from} → {to} · {}", money(amount)));
        Ok(())
    }
    pub fn bank_entries(&self, account: &str, through: &str) -> Vec<(usize, String, String, i64)> {
        self.journal
            .iter()
            .enumerate()
            .filter(|(_, e)| e.date.as_str() <= through)
            .filter_map(|(n, e)| {
                let a = e
                    .splits
                    .iter()
                    .filter(|s| s.0 == account)
                    .map(|s| s.1)
                    .sum::<i64>();
                if a != 0 {
                    Some((
                        n,
                        e.date.clone(),
                        format!("{} · {}", e.reference, e.memo),
                        a,
                    ))
                } else {
                    None
                }
            })
            .collect()
    }
    pub fn import_bank(&mut self, rows: Vec<BankRow>) -> Result<usize, String> {
        let mut count = 0;
        for mut r in rows {
            valid_date(&r.date)?;
            self.bank_valid(&r.account)?;
            if r.amount == 0 {
                continue;
            }
            if self
                .ops
                .bank_rows
                .iter()
                .any(|old| old.account == r.account && old.fingerprint == r.fingerprint)
            {
                continue;
            }
            r.id = self.id();
            r.matched = None;
            self.ops.bank_rows.push(r);
            count += 1;
        }
        self.log(format!("Imported {count} bank CSV transaction(s)"));
        Ok(count)
    }
    pub fn match_bank(&mut self, row: u64, entry: usize) -> Result<(), String> {
        let r = self
            .ops
            .bank_rows
            .iter()
            .find(|r| r.id == row)
            .ok_or("Bank row not found")?
            .clone();
        if r.matched.is_some() {
            return Err("This bank transaction is already matched".into());
        }
        let e = self.journal.get(entry).ok_or("Journal entry not found")?;
        let amount = e
            .splits
            .iter()
            .filter(|s| s.0 == r.account)
            .map(|s| s.1)
            .sum::<i64>();
        if amount != r.amount {
            return Err("The ledger amount does not match this bank transaction".into());
        }
        if self
            .ops
            .bank_rows
            .iter()
            .any(|x| x.id != row && x.account == r.account && x.matched == Some(entry))
        {
            return Err("That ledger transaction is already matched".into());
        }
        if self
            .ops
            .reconciliations
            .iter()
            .any(|reconciliation| {
                !reconciliation.reversed
                    && reconciliation.account == r.account
                    && reconciliation.entries.contains(&entry)
            })
        {
            return Err("That ledger transaction is already reconciled".into());
        }
        self.ops
            .bank_rows
            .iter_mut()
            .find(|r| r.id == row)
            .unwrap()
            .matched = Some(entry);
        self.log(format!(
            "Bank row {row} matched to ledger entry {}",
            entry + 1
        ));
        Ok(())
    }
    pub fn unmatch_bank(&mut self, row: u64, reason: &str) -> Result<(), String> {
        if reason.trim().is_empty() {
            return Err("Enter a reason for removing this bank match".into());
        }
        let bank_row = self
            .ops
            .bank_rows
            .iter()
            .find(|candidate| candidate.id == row)
            .ok_or("Bank row not found")?
            .clone();
        let entry = bank_row.matched.ok_or("This bank row is not matched")?;
        if self.ops.reconciliations.iter().any(|reconciliation| {
            !reconciliation.reversed
                && reconciliation.account == bank_row.account
                && reconciliation.entries.contains(&entry)
        }) {
            return Err("Undo the reconciliation before removing this bank match".into());
        }
        self.ops
            .bank_rows
            .iter_mut()
            .find(|candidate| candidate.id == row)
            .unwrap()
            .matched = None;
        self.log(format!("Bank row {row} unmatched · {}", reason.trim()));
        Ok(())
    }
    pub fn categorize_bank(&mut self, row: u64, category: &str) -> Result<(), String> {
        let r = self
            .ops
            .bank_rows
            .iter()
            .find(|r| r.id == row)
            .ok_or("Bank row not found")?
            .clone();
        if r.matched.is_some() {
            return Err("This bank transaction is already matched".into());
        }
        if category == r.account
            || [
                "Accounts receivable",
                "Accounts payable",
                "HST payable",
                "HST recoverable",
            ]
            .contains(&category)
        {
            return Err("Use the payment, bill, or tax workflow for control accounts".into());
        }
        if !self
            .ops
            .accounts
            .iter()
            .any(|a| a.name == category && a.active)
        {
            return Err("Select an active category".into());
        }
        let idx = self.journal.len();
        self.source_post(
            "General",
            &r.date,
            &format!("BANK-{}", r.id),
            &r.description,
            vec![(r.account.clone(), r.amount), (category.into(), -r.amount)],
        )?;
        self.match_bank(row, idx)?;
        Ok(())
    }
    pub fn reconcile(
        &mut self,
        account: &str,
        date: &str,
        opening: i64,
        closing: i64,
        entries: Vec<usize>,
    ) -> Result<(), String> {
        valid_date(date)?;
        self.bank_valid(account)?;
        if let Some(prev) = self
            .ops
            .reconciliations
            .iter()
            .filter(|r| r.account == account && !r.reversed)
            .max_by(|a, b| a.date.cmp(&b.date))
        {
            if date <= prev.date.as_str() || opening != prev.closing {
                return Err("Start after the last reconciliation and use its closing balance as the opening balance".into());
            }
        }
        let unique = entries.into_iter().collect::<BTreeSet<_>>();
        let mut change = 0;
        for &n in &unique {
            if self
                .ops
                .reconciliations
                .iter()
                .any(|r| !r.reversed && r.account == account && r.entries.contains(&n))
            {
                return Err("A selected transaction is already reconciled".into());
            }
            let e = self.journal.get(n).ok_or("Transaction not found")?;
            if e.date.as_str() > date {
                return Err("Selected transaction is after the statement date".into());
            }
            change += e
                .splits
                .iter()
                .filter(|s| s.0 == account)
                .map(|s| s.1)
                .sum::<i64>();
        }
        if opening + change != closing {
            return Err(format!(
                "Statement difference is {}. Select the correct cleared entries before finishing.",
                money(closing - opening - change)
            ));
        }
        let id = self.id();
        self.ops.reconciliations.push(Reconciliation {
            id,
            account: account.into(),
            date: date.into(),
            opening,
            closing,
            entries: unique.into_iter().collect(),
            reversed: false,
            reversal_reason: String::new(),
            reversal_date: String::new(),
        });
        self.log(format!(
            "Reconciled {account} through {date} · {}",
            money(closing)
        ));
        Ok(())
    }
    pub fn reverse_reconciliation(&mut self, id: u64, reason: &str) -> Result<(), String> {
        let reason = reason.trim();
        if reason.is_empty() {
            return Err("Enter a reason for reversing this reconciliation".into());
        }
        let reconciliation = self
            .ops
            .reconciliations
            .iter()
            .find(|reconciliation| reconciliation.id == id)
            .ok_or("Reconciliation not found")?
            .clone();
        if reconciliation.reversed {
            return Err("This reconciliation has already been reversed".into());
        }
        if self.ops.reconciliations.iter().any(|later| {
            !later.reversed
                && later.account == reconciliation.account
                && later.date > reconciliation.date
        }) {
            return Err("Reverse later reconciliations for this account first".into());
        }
        let current = self
            .ops
            .reconciliations
            .iter_mut()
            .find(|reconciliation| reconciliation.id == id)
            .unwrap();
        current.reversed = true;
        current.reversal_reason = reason.into();
        current.reversal_date = today();
        self.log(format!(
            "Reconciliation {} for {} through {} reversed · {reason}",
            id, reconciliation.account, reconciliation.date
        ));
        Ok(())
    }
    pub fn tax_adjust(
        &mut self,
        line: &str,
        amount: i64,
        date: &str,
        reason: &str,
    ) -> Result<(), String> {
        valid_amount(amount)?;
        valid_date(date)?;
        if !["104", "107"].contains(&line) || reason.trim().is_empty() {
            return Err("Choose adjustment line 104 or 107 and enter a reason".into());
        }
        let id = self.id();
        let sign = if line == "104" { 1 } else { -1 };
        self.source_post(
            "Tax adjustments",
            date,
            &format!("HST-ADJ-{id}"),
            reason,
            vec![
                ("Tax adjustments".into(), sign * amount),
                ("HST payable".into(), -sign * amount),
            ],
        )?;
        self.ops.tax_adjustments.push(TaxAdjustment {
            id,
            date: date.into(),
            line: line.into(),
            amount,
            reason: reason.into(),
        });
        self.log(format!("HST line {line} adjustment · {reason}"));
        Ok(())
    }
    pub fn tax_summary(&self, f: &str, t: &str) -> TaxReturn {
        let (hst, itc, _) = self.hst_activity(f, t);
        let added = self
            .ops
            .tax_adjustments
            .iter()
            .filter(|a| a.date.as_str() >= f && a.date.as_str() <= t && a.line == "104")
            .map(|a| a.amount)
            .sum();
        let deducted = self
            .ops
            .tax_adjustments
            .iter()
            .filter(|a| a.date.as_str() >= f && a.date.as_str() <= t && a.line == "107")
            .map(|a| a.amount)
            .sum();
        TaxReturn {
            from: f.into(),
            to: t.into(),
            revenue: self.revenue(f, t)
                + self
                    .ops
                    .deposits
                    .iter()
                    .filter(|p| {
                        p.kind == "Prepayment" && p.date.as_str() >= f && p.date.as_str() <= t
                    })
                    .map(|p| p.prepaid_net)
                    .sum::<i64>()
                - self
                    .ops
                    .deposit_allocations
                    .iter()
                    .filter(|a| {
                        a.date.as_str() >= f
                            && a.date.as_str() <= t
                            && self
                                .ops
                                .deposits
                                .iter()
                                .any(|p| p.id == a.source && p.kind == "Prepayment")
                    })
                    .map(|a| a.amount - a.tax)
                    .sum::<i64>()
                - self
                    .ops
                    .refunds
                    .iter()
                    .filter(|r| {
                        r.kind == "Deposit"
                            && r.date.as_str() >= f
                            && r.date.as_str() <= t
                            && self
                                .ops
                                .deposits
                                .iter()
                                .any(|p| p.id == r.source && p.kind == "Prepayment")
                    })
                    .map(|r| r.amount - r.tax)
                    .sum::<i64>(),
            hst,
            itc,
            added,
            deducted,
            net: hst + added - itc - deducted,
            ..Default::default()
        }
    }
    pub fn tax_remit(
        &mut self,
        amount: i64,
        account: &str,
        date: &str,
        refund: bool,
        reason: &str,
    ) -> Result<(), String> {
        valid_amount(amount)?;
        valid_date(date)?;
        self.bank_valid(account)?;
        let sign = if refund { -1 } else { 1 };
        let id = self.id();
        self.source_post(
            "Tax remittances",
            date,
            &format!("HST-PAY-{id}"),
            reason,
            vec![
                ("HST payable".into(), sign * amount),
                (account.into(), -sign * amount),
            ],
        )?;
        self.log(format!(
            "HST remittance/refund {} · {reason}",
            money(amount)
        ));
        Ok(())
    }
    pub fn save_tax_return(&mut self, mut r: TaxReturn) -> Result<(), String> {
        valid_date(&r.from)?;
        valid_date(&r.to)?;
        if r.from > r.to {
            return Err("The return period must start on or before its end date".into());
        }
        if let Some(original_id) = r.amends {
            let original = self
                .ops
                .tax_returns
                .iter()
                .find(|old| old.id == original_id)
                .ok_or("Original return snapshot not found")?;
            if original.from != r.from || original.to != r.to {
                return Err("An amended return must keep the original reporting period".into());
            }
            if r.amendment_reason.trim().is_empty() {
                return Err("Enter a reason for this return amendment".into());
            }
            if self
                .ops
                .tax_returns
                .iter()
                .any(|old| old.amends == Some(original_id))
            {
                return Err("Amend the latest saved version of this return".into());
            }
        } else if self
            .ops
            .tax_returns
            .iter()
            .any(|old| old.from <= r.to && old.to >= r.from)
        {
            return Err("This period overlaps an already saved return".into());
        }
        r.id = self.id();
        r.filed_date = today();
        r.net = r.hst + r.added - r.itc - r.deducted - r.instalments - r.rebates;
        if let Some(original_id) = r.amends {
            self.log(format!(
                "HST return snapshot amended from {original_id} · {} to {} · {}",
                r.from,
                r.to,
                r.amendment_reason.trim()
            ));
        } else {
            self.log(format!("HST return snapshot saved {} to {}", r.from, r.to));
        }
        self.ops.tax_returns.push(r);
        Ok(())
    }
    pub fn trial_balance(&self, f: &str, t: &str) -> Vec<(String, String, i64)> {
        let mut names = self
            .ops
            .accounts
            .iter()
            .map(|a| (a.name.clone(), a.kind.clone()))
            .collect::<BTreeMap<_, _>>();
        for e in &self.journal {
            for (a, _) in &e.splits {
                names.entry(a.clone()).or_insert("Unclassified".into());
            }
        }
        names
            .into_iter()
            .map(|(a, k)| {
                let n = self.account(&a, f, t);
                (a, k, n)
            })
            .collect()
    }
    pub fn cash_flow(&self, f: &str, t: &str) -> (i64, i64, i64) {
        let mut op = 0;
        let mut inv = 0;
        let mut fin = 0;
        let cash = self
            .ops
            .accounts
            .iter()
            .filter(|a| a.cash)
            .map(|a| a.name.as_str())
            .collect::<BTreeSet<_>>();
        for e in self
            .journal
            .iter()
            .filter(|e| e.date.as_str() >= f && e.date.as_str() <= t)
        {
            let change = e
                .splits
                .iter()
                .filter(|s| cash.contains(s.0.as_str()))
                .map(|s| s.1)
                .sum::<i64>();
            if e.splits
                .iter()
                .any(|s| ["Equipment", "Accumulated depreciation"].contains(&s.0.as_str()))
            {
                inv += change
            } else if e.splits.iter().any(|s| {
                [
                    "Owner contributions",
                    "Owner draws",
                    "Loan payable",
                    "Opening balance equity",
                ]
                .contains(&s.0.as_str())
            }) {
                fin += change
            } else {
                op += change
            }
        }
        (op, inv, fin)
    }
    pub fn opening_balance(
        &mut self,
        account: &str,
        amount: i64,
        date: &str,
        memo: &str,
    ) -> Result<(), String> {
        valid_date(date)?;
        if amount == 0
            || [
                "Accounts receivable",
                "Accounts payable",
                "Opening balance equity",
            ]
            .contains(&account)
        {
            return Err(
                "Use customer/vendor opening workflows for receivable/payable balances".into(),
            );
        }
        self.source_post(
            "Opening balances",
            date,
            "OPENING",
            memo,
            vec![
                (account.into(), amount),
                ("Opening balance equity".into(), -amount),
            ],
        )?;
        self.log(format!("Opening balance {account} · {}", money(amount)));
        Ok(())
    }
    pub fn opening_customer(
        &mut self,
        customer: u64,
        amount: i64,
        date: &str,
        memo: &str,
    ) -> Result<(), String> {
        valid_amount(amount)?;
        valid_date(date)?;
        let c = self
            .customers
            .iter()
            .find(|c| c.id == customer && !c.vehicles.is_empty())
            .ok_or("Customer needs a vehicle")?;
        let _ = c;
        let id = self.id();
        let number = format!("OPEN-AR-{id}");
        self.source_post(
            "Opening balances",
            date,
            &number,
            memo,
            vec![
                ("Accounts receivable".into(), amount),
                ("Opening balance equity".into(), -amount),
            ],
        )?;
        self.invoices.push(Invoice {
            id,
            number,
            customer,
            vehicle: 0,
            mileage: String::new(),
            date: date.into(),
            due: date.into(),
            lines: vec![Line {
                description: memo.into(),
                category: "Opening balance".into(),
                qty: 1,
                price: amount,
                taxable: false,
                hours: 0,
                employee: String::new(),
                vehicle: None,
                service_package: None,
            }],
            discount: 0,
            rate: 0,
            note: memo.into(),
            status: "Posted".into(),
            imported: true,
            tax_override: None,
        });
        self.ops.imported_openings.push(id);
        self.log(format!("Customer opening receivable · {}", money(amount)));
        Ok(())
    }
}
