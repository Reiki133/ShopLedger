use chrono::{Duration, Local, NaiveDate};
use serde::{Deserialize, Serialize};
use std::{
    cell::Cell,
    ffi::{c_char, c_void, CStr, CString},
    path::{Path, PathBuf},
    ptr,
};

pub fn today() -> String {
    Local::now().format("%Y-%m-%d").to_string()
}
pub fn day(offset: i64) -> String {
    (Local::now().date_naive() + Duration::days(offset)).to_string()
}
pub fn money(n: i64) -> String {
    let sign = if n < 0 { "-" } else { "" };
    let a = n.unsigned_abs();
    let s = (a / 100).to_string();
    let mut out = String::new();
    for (i, c) in s.chars().enumerate() {
        if i > 0 && (s.len() - i) % 3 == 0 {
            out.push(',')
        }
        out.push(c)
    }
    format!("{}${}.{:02}", sign, out, a % 100)
}
pub fn cents(s: &str) -> Result<i64, String> {
    let clean = s.trim().replace(['$', ','], "");
    let neg = clean.starts_with('-');
    let clean = if neg { &clean[1..] } else { clean.as_str() };
    if clean.starts_with(['-', '+']) {
        return Err("Invalid amount".into());
    }
    let mut p = clean.split('.');
    let whole = p
        .next()
        .unwrap_or("")
        .parse::<i64>()
        .map_err(|_| "Enter an amount such as 60.00".to_string())?;
    let dec = p.next().unwrap_or("");
    if dec.len() > 2 || p.next().is_some() || !dec.chars().all(|c| c.is_ascii_digit()) {
        return Err("Use at most two decimal places".into());
    }
    let frac = format!("{dec:0<2}")
        .parse::<i64>()
        .map_err(|_| "Invalid amount")?;
    let n = whole
        .checked_mul(100)
        .and_then(|v| v.checked_add(frac))
        .ok_or("Amount is too large")?;
    if n > 100_000_000_000 {
        return Err("Amount is too large".into());
    }
    Ok(if neg { -n } else { n })
}
pub fn eval_amount(s: &str) -> Option<i64> {
    let clean: String = s.chars().filter(|c| !matches!(c, '$' | ',')).collect();
    let mut parser = AmountParser { chars: clean.chars().collect(), pos: 0 };
    let value = parser.expr(0)?;
    parser.skip_ws();
    if parser.pos != parser.chars.len() || !value.is_finite() {
        return None;
    }
    let cents = (value * 100.).round();
    if !cents.is_finite() || cents.abs() > 100_000_000_000. {
        return None;
    }
    Some(cents as i64)
}
struct AmountParser {
    chars: Vec<char>,
    pos: usize,
}
impl AmountParser {
    fn skip_ws(&mut self) {
        while self.chars.get(self.pos).is_some_and(|c| c.is_whitespace()) {
            self.pos += 1;
        }
    }
    fn peek(&mut self) -> Option<char> {
        self.skip_ws();
        self.chars.get(self.pos).copied()
    }
    fn expr(&mut self, depth: usize) -> Option<f64> {
        let mut value = self.term(depth)?;
        loop {
            match self.peek() {
                Some('+') => {
                    self.pos += 1;
                    value += self.term(depth)?;
                }
                Some('-') => {
                    self.pos += 1;
                    value -= self.term(depth)?;
                }
                _ => return Some(value),
            }
            if !value.is_finite() {
                return None;
            }
        }
    }
    fn term(&mut self, depth: usize) -> Option<f64> {
        let mut value = self.factor(depth)?;
        loop {
            match self.peek() {
                Some('*' | 'x' | 'X' | '×') => {
                    self.pos += 1;
                    value *= self.factor(depth)?;
                }
                Some('/') => {
                    self.pos += 1;
                    let divisor = self.factor(depth)?;
                    if divisor.abs() < 1e-12 {
                        return None;
                    }
                    value /= divisor;
                }
                _ => return Some(value),
            }
            if !value.is_finite() {
                return None;
            }
        }
    }
    fn factor(&mut self, depth: usize) -> Option<f64> {
        if depth > 64 {
            return None;
        }
        match self.peek()? {
            '+' => {
                self.pos += 1;
                self.factor(depth + 1)
            }
            '-' => {
                self.pos += 1;
                Some(-self.factor(depth + 1)?)
            }
            _ => self.power(depth),
        }
    }
    fn power(&mut self, depth: usize) -> Option<f64> {
        let base = self.atom(depth)?;
        if self.peek() != Some('^') {
            return Some(base);
        }
        self.pos += 1;
        // A signed factor on the right allows negative exponents and groups powers from the right.
        let exponent = self.factor(depth + 1)?;
        if exponent.fract() != 0. || exponent.abs() > 999. || (base == 0. && exponent < 0.) {
            return None;
        }
        let value = base.powi(exponent as i32);
        value.is_finite().then_some(value)
    }
    fn atom(&mut self, depth: usize) -> Option<f64> {
        match self.peek()? {
            '(' => {
                self.pos += 1;
                let value = self.expr(depth + 1)?;
                if self.peek()? == ')' {
                    self.pos += 1;
                    Some(value)
                } else {
                    None
                }
            }
            _ => self.number(),
        }
    }
    fn number(&mut self) -> Option<f64> {
        self.skip_ws();
        let start = self.pos;
        let mut seen_digit = false;
        let mut seen_dot = false;
        while let Some(c) = self.chars.get(self.pos).copied() {
            if c.is_ascii_digit() {
                seen_digit = true;
                self.pos += 1;
            } else if c == '.' && !seen_dot {
                seen_dot = true;
                self.pos += 1;
            } else {
                break;
            }
        }
        if !seen_digit {
            self.pos = start;
            return None;
        }
        let text: String = self.chars[start..self.pos].iter().collect();
        text.parse::<f64>().ok().filter(|v| v.is_finite())
    }
}
pub fn date_valid(s: &str) -> bool {
    NaiveDate::parse_from_str(s, "%Y-%m-%d").is_ok()
}
pub fn tax(n: i64, bps: i64) -> i64 {
    let product = n as i128 * bps as i128;
    let n = if product >= 0 {
        (product + 5000) / 10000
    } else {
        (product - 5000) / 10000
    };
    n.clamp(i64::MIN as i128, i64::MAX as i128) as i64
}
#[derive(Clone, Serialize, Deserialize, Default)]
pub struct Vehicle {
    pub name: String,
    pub vin: String,
    pub plate: String,
    pub mileage: String,
}
#[derive(Clone, Serialize, Deserialize, Default)]
pub struct Customer {
    pub id: u64,
    pub name: String,
    pub email: String,
    pub phone: String,
    pub address: String,
    #[serde(default)]
    pub payment_terms_id: Option<u64>,
    pub vehicles: Vec<Vehicle>,
}
#[derive(Clone, Serialize, Deserialize)]
pub struct Item {
    #[serde(default)]
    pub cost: i64,
    pub name: String,
    pub category: String,
    pub price: i64,
    pub hours: i64,
    pub taxable: bool,
}
#[derive(Clone, Serialize, Deserialize)]
pub struct Line {
    pub description: String,
    pub category: String,
    pub qty: i64,
    pub price: i64,
    pub taxable: bool,
    pub hours: i64,
    pub employee: String,
    #[serde(default)]
    pub vehicle: Option<usize>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub service_package: Option<ServicePackageRef>,
}
#[derive(Clone, Serialize, Deserialize)]
pub struct ServicePackageRef {
    pub id: Option<u64>,
    pub name: String,
}
impl Line {
    pub fn net(&self) -> i64 {
        self.price.checked_mul(self.qty).unwrap_or(i64::MAX)
    }
}
#[derive(Clone, Serialize, Deserialize)]
pub struct Invoice {
    pub id: u64,
    pub number: String,
    pub customer: u64,
    pub vehicle: usize,
    pub mileage: String,
    pub date: String,
    pub due: String,
    pub lines: Vec<Line>,
    pub discount: i64,
    pub rate: i64,
    pub note: String,
    pub status: String,
    pub imported: bool,
    #[serde(default)]
    pub tax_override: Option<i64>,
}
impl Invoice {
    pub fn subtotal(&self) -> i64 {
        (self.lines.iter().map(|l| l.net() as i128).sum::<i128>() - self.discount as i128)
            .clamp(i64::MIN as i128, i64::MAX as i128) as i64
    }
    pub fn hst(&self) -> i64 {
        if let Some(n) = self.tax_override {
            return n;
        }
        let taxable = self
            .lines
            .iter()
            .filter(|l| l.taxable)
            .map(|l| l.net() as i128)
            .sum::<i128>();
        let gross = self.lines.iter().map(|l| l.net() as i128).sum::<i128>();
        let discount = if gross > 0 {
            self.discount as i128 * taxable / gross
        } else {
            0
        };
        let base = (taxable - discount).clamp(i64::MIN as i128, i64::MAX as i128) as i64;
        tax(base, self.rate)
    }
    pub fn total(&self) -> i64 {
        self.subtotal().saturating_add(self.hst())
    }
    pub fn effective_vehicle(&self, line: &Line) -> usize {
        line.vehicle.unwrap_or(self.vehicle)
    }
    pub fn vehicle_indexes(&self) -> Vec<usize> {
        let mut out = vec![self.vehicle];
        for line in &self.lines {
            let index = self.effective_vehicle(line);
            if !out.contains(&index) {
                out.push(index);
            }
        }
        out
    }
    pub fn vehicle_total(&self, vehicle: usize) -> i64 {
        let mut weights = std::collections::BTreeMap::<usize, (i128, i128)>::new();
        for line in &self.lines {
            let weight = weights.entry(self.effective_vehicle(line)).or_default();
            let net = i128::from(line.net());
            weight.0 += net;
            if line.taxable { weight.1 += net; }
        }
        let gross: i128 = weights.values().map(|w| w.0).sum();
        let taxable: i128 = weights.values().map(|w| w.1).sum();
        let (mut net_so_far, mut taxable_so_far) = (0, 0);
        // Allocate rounding differences by vehicle order so the shares reconcile to the invoice.
        let share = |amount: i64, before: i128, weight: i128, total: i128| {
            if total > 0 { ((before + weight) * i128::from(amount) / total - before * i128::from(amount) / total) as i64 }
            else if vehicle == self.vehicle { amount } else { 0 }
        };
        for (index, (net, taxable_net)) in weights {
            if index == vehicle {
                return share(self.subtotal(), net_so_far, net, gross)
                    + share(self.hst(), taxable_so_far, if taxable > 0 { taxable_net } else { net }, if taxable > 0 { taxable } else { gross });
            }
            net_so_far += net;
            taxable_so_far += if taxable > 0 { taxable_net } else { net };
        }
        if self.lines.is_empty() && vehicle == self.vehicle { self.total() } else { 0 }
    }
}
#[derive(Clone, Serialize, Deserialize)]
pub struct Payment {
    pub id: u64,
    pub invoice: u64,
    pub date: String,
    pub method: String,
    pub amount: i64,
    pub reference: String,
}
#[derive(Clone, Serialize, Deserialize)]
pub struct Expense {
    pub id: u64,
    pub vendor: String,
    pub category: String,
    pub date: String,
    pub due: String,
    pub net: i64,
    pub hst: i64,
    pub claimable: i64,
    pub paid: bool,
    pub memo: String,
    pub voided: bool,
    #[serde(default)]
    pub customer: Option<u64>,
    #[serde(default)]
    pub vehicle: Option<usize>,
    #[serde(default)]
    pub invoice: Option<u64>,
}
#[derive(Clone, Serialize, Deserialize)]
pub struct Entry {
    #[serde(default)]
    pub journal: String,
    pub date: String,
    pub reference: String,
    pub memo: String,
    pub splits: Vec<(String, i64)>,
}
#[derive(Clone, Serialize, Deserialize)]
pub struct Audit {
    pub time: String,
    pub action: String,
}
#[derive(Clone, Serialize, Deserialize)]
pub struct Settings {
    pub shop: String,
    pub address: String,
    pub phone: String,
    pub email: String,
    pub hst_number: String,
    pub rate: i64,
    pub legal: String,
    pub annual_rate: String,
    pub grace: i32,
    pub cutoff: String,
    pub lock_date: String,
    pub cash_round: bool,
    #[serde(default = "default_backup_interval_hours")]
    pub backup_interval_hours: u32,
    #[serde(default = "default_backup_on_close")]
    pub backup_on_close: bool,
    #[serde(default = "default_backup_enabled")]
    pub backup_enabled: bool,
}
fn default_backup_interval_hours() -> u32 { 4 }
fn default_backup_on_close() -> bool { true }
fn default_backup_enabled() -> bool { true }
impl Default for Settings {
    fn default() -> Self {
        Self {
            shop: "Maple Street Auto".into(),
            address: "Ontario, Canada".into(),
            phone: String::new(),
            email: String::new(),
            hst_number: String::new(),
            rate: 1300,
            legal: String::new(),
            annual_rate: "18".into(),
            grace: 30,
            cutoff: "2027-01-01".into(),
            lock_date: String::new(),
            cash_round: false,
            backup_interval_hours: 4,
            backup_on_close: true,
            backup_enabled: true,
        }
    }
}
#[derive(Clone, Serialize, Deserialize)]
pub struct PriceChange {
    pub date: String,
    pub item: String,
    pub old_cost: i64,
    pub new_cost: i64,
    pub old_price: i64,
    pub new_price: i64,
}
#[derive(Clone, Serialize, Deserialize, Default)]
pub struct Data {
    #[serde(default)]
    pub ops: crate::ops::Operations,
    #[serde(default)]
    pub prices: Vec<PriceChange>,
    pub customers: Vec<Customer>,
    pub invoices: Vec<Invoice>,
    pub payments: Vec<Payment>,
    pub expenses: Vec<Expense>,
    pub catalog: Vec<Item>,
    pub journal: Vec<Entry>,
    pub audit: Vec<Audit>,
    pub settings: Settings,
    pub next: u64,
    pub demo: bool,
}
impl Data {
    pub fn id(&mut self) -> u64 {
        self.next += 1;
        self.next
    }
    pub fn log(&mut self, s: impl Into<String>) {
        self.audit.push(Audit {
            time: Local::now().format("%Y-%m-%d %H:%M:%S").to_string(),
            action: s.into(),
        })
    }
    pub fn post(
        &mut self,
        date: &str,
        reference: &str,
        memo: &str,
        splits: Vec<(String, i64)>,
    ) -> Result<(), String> {
        if !date_valid(date) {
            return Err("Enter a valid journal date".into());
        }
        if !self.settings.lock_date.is_empty()
            && date <= self.settings.lock_date.as_str()
            && !self.ops.allow_locked
        {
            return Err("This date is in a closed period. Confirm the period override to post, or use a current-period correction.".into());
        }
        if splits.iter().map(|s| s.1).sum::<i64>() != 0 {
            return Err("Journal entry must balance".into());
        }
        let journal = if splits.iter().any(|(name, _)| {
            self.ops.accounts.iter().any(|account| account.kind == "Revenue" && account.name == *name)
        }) {
            "Sales"
        } else if reference.starts_with("EXP") && !memo.starts_with("Bill paid") {
            "Purchases"
        } else if memo.starts_with("Payment") {
            "Cash receipts"
        } else {
            "General"
        };
        self.journal.push(Entry {
            journal: journal.into(),
            date: date.into(),
            reference: reference.into(),
            memo: memo.into(),
            splits,
        });
        Ok(())
    }
    pub fn customer(&self, id: u64) -> String {
        self.customers
            .iter()
            .find(|c| c.id == id)
            .map(|c| c.name.clone())
            .unwrap_or("Unknown customer".into())
    }
    pub fn vehicle_name(&self, i: &Invoice) -> String {
        self.linked_vehicle_name(Some(i.customer), Some(i.vehicle))
    }
    pub fn document_vehicles(&self, i: &Invoice, searchable: bool) -> String {
        self.customers
            .iter()
            .find(|c| c.id == i.customer)
            .map(|c| i.vehicle_indexes().into_iter().filter_map(|k| c.vehicles.get(k)).map(|v| {
                if searchable { format!("{} {} {}", v.name, v.plate, v.vin) } else { v.name.clone() }
            }).collect::<Vec<_>>().join(" / "))
            .unwrap_or_default()
    }
    pub fn line_description(&self, i: &Invoice, line: &Line) -> String {
        let index = i.effective_vehicle(line);
        if index != i.vehicle {
            let vehicle = self.linked_vehicle_name(Some(i.customer), Some(index));
            if !vehicle.is_empty() { return format!("{} ({vehicle})", line.description); }
        }
        line.description.clone()
    }

    pub fn valid_invoice_vehicles(&self, i: &Invoice) -> bool {
        self.customers.iter().any(|c| c.id == i.customer
            && i.vehicle < c.vehicles.len()
            && i.lines.iter().all(|l| l.vehicle.is_none_or(|v| v < c.vehicles.len())))
    }
    pub fn paid(&self, id: u64) -> i64 {
        self.payments
            .iter()
            .filter(|p| p.invoice == id)
            .map(|p| p.amount)
            .sum::<i64>()
            + self
                .ops
                .deposit_allocations
                .iter()
                .filter(|a| a.invoice == id)
                .map(|a| a.amount)
                .sum::<i64>()
            - self
                .ops
                .deposits
                .iter()
                .filter(|deposit| deposit.correction_invoice == Some(id))
                .map(|deposit| deposit.amount)
                .sum::<i64>()
    }
    pub fn balance(&self, i: &Invoice) -> i64 {
        if i.status == "Posted" {
            i.total() - self.paid(i.id) - self.credit_applied(i.id)
        } else {
            0
        }
    }
    pub fn status(&self, i: &Invoice) -> String {
        if self.is_estimate(i) {
            return self.estimate_status(i, &today());
        }
        if i.status != "Posted" {
            return i.status.clone();
        }
        let b = self.balance(i);
        if b <= 0 {
            if self.credit_applied(i.id) > 0 {
                "Credited".into()
            } else {
                "Paid".into()
            }
        } else if i.due < today() {
            "Overdue".into()
        } else if self.paid(i.id) > 0 {
            "Partial".into()
        } else {
            "Open".into()
        }
    }
    pub fn issue(&mut self, mut i: Invoice) -> Result<(), String> {
        if !date_valid(&i.date) || !date_valid(&i.due) {
            return Err("Use valid dates: YYYY-MM-DD".into());
        }
        if i.lines.len() > 1000
            || i.lines.iter().map(|l| l.net() as i128).sum::<i128>() > 100_000_000_000i128
            || !(0..=10000).contains(&i.rate)
        {
            return Err("Check invoice size, amounts, and tax rate".into());
        }
        if i.customer == 0 || i.lines.is_empty() {
            return Err("Choose a customer, vehicle, and at least one line".into());
        }
        if !self.valid_invoice_vehicles(&i) {
            return Err("Choose vehicles belonging to this customer".into());
        }
        if i.discount < 0 || i.subtotal() < 0 || i.lines.iter().any(|l| l.price < 0 || l.qty < 1) {
            return Err("Check quantities, prices, and discount".into());
        }
        if self.invoices.iter().any(|old| old.number == i.number) {
            return Err("This invoice number already exists".into());
        }
        if !["Posted", "Estimate", "Draft"].contains(&i.status.as_str()) {
            return Err("Invalid document status".into());
        }
        i.id = self.id();
        if i.status == "Posted" {
            let mut splits = vec![("Accounts receivable".into(), i.total())];
            splits.extend(
                self.invoice_revenue_splits(&i)?
                    .into_iter()
                    .map(|(account, amount)| (account, -amount)),
            );
            splits.push(("HST payable".into(), -i.hst()));
            self.post(
                &i.date,
                &i.number,
                &format!("Invoice · {}", self.customer(i.customer)),
                splits,
            )?;
        }
        if let Some(v) = self
            .customers
            .iter_mut()
            .find(|c| c.id == i.customer)
            .and_then(|c| c.vehicles.get_mut(i.vehicle))
        {
            if i.status == "Posted" && !i.mileage.is_empty() {
                v.mileage = i.mileage.clone()
            }
        }
        self.log(format!("{} {} saved", i.status, i.number));
        let id = i.id;
        let posted = i.status == "Posted";
        self.invoices.push(i);
        let saved = self.invoices.last().unwrap().clone();
        if !self.is_estimate(&saved) {
            self.record_invoice_event(
                &saved,
                if posted { "Posted" } else { "Draft saved" },
                "Document created",
            );
        }
        if posted {
            self.snapshot_invoice(id);
        } else if self
            .invoices
            .iter()
            .find(|i| i.id == id)
            .map(|i| self.is_estimate(i))
            .unwrap_or(false)
        {
            self.ensure_estimate_meta(id, false);
            self.snapshot_invoice(id);
        }
        Ok(())
    }
    #[cfg(test)]
    pub fn convert(&mut self, id: u64) -> Result<(), String> {
        let mileage = self
            .invoices
            .iter()
            .find(|i| i.id == id)
            .ok_or("Estimate not found")?
            .mileage
            .clone();
        let date = today();
        let due = crate::estimates::plus_days(&date, self.ops.default_terms);
        self.convert_estimate(id, &date, &due, &mileage)?;
        Ok(())
    }
    pub fn pay(
        &mut self,
        id: u64,
        amount: i64,
        method: &str,
        date: &str,
        reference: &str,
    ) -> Result<(), String> {
        let account = if method == "Cash" {
            "Cash on hand".to_string()
        } else {
            self.ops.bank.clone()
        };
        self.receive(id, amount, method, &account, date, reference)
    }
    pub fn void(&mut self, id: u64, reason: &str) -> Result<(), String> {
        if reason.trim().is_empty() {
            return Err("Enter a reason for the audit log".into());
        }
        let i = self
            .invoices
            .iter()
            .find(|i| i.id == id)
            .ok_or("Invoice not found")?
            .clone();
        if self.linked_invoice(id).is_some() {
            return Err("This estimate has a linked invoice. Correct or void the invoice, keeping the estimate history.".into());
        }
        if self.paid(id) > 0 || self.credit_applied(id) > 0 {
            return Err("This invoice has payments. Issue a credit memo and refund the resulting customer credit instead.".into());
        }
        if i.status == "Voided" {
            return Err("Already voided".into());
        }
        if i.status == "Posted" {
            let mut splits = vec![("Accounts receivable".into(), -i.total())];
            splits.extend(
                self.posted_invoice_revenue_splits(&i)?
                    .into_iter()
                    .map(|(account, amount)| (account, amount)),
            );
            splits.push(("HST payable".into(), i.hst()));
            self.post(
                &today(),
                &i.number,
                &format!("Reversal · {reason}"),
                splits,
            )?;
        }
        self.invoices
            .iter_mut()
            .find(|i| i.id == id)
            .unwrap()
            .status = "Voided".into();
        if !self.is_estimate(&i) {
            let voided = self
                .invoices
                .iter()
                .find(|invoice| invoice.id == id)
                .unwrap()
                .clone();
            self.record_invoice_event(&voided, "Voided", reason);
        }
        if self.is_estimate(&i) {
            self.ensure_estimate_meta(id, true);
            self.record_estimate_event(id, "Voided", reason);
        }
        if let Some(quote) = self.source_estimate(id) {
            self.record_estimate_event(
                quote,
                "Linked invoice voided",
                &format!("{}: {reason}", i.number),
            );
        }
        self.log(format!("Voided {}: {}", i.number, reason));
        Ok(())
    }
    pub fn expense(&mut self, mut e: Expense) -> Result<(), String> {
        if e.vendor.trim().is_empty()
            || e.net <= 0
            || e.hst < 0
            || !(0..=100).contains(&e.claimable)
            || !date_valid(&e.date)
            || !date_valid(&e.due)
        {
            return Err("Enter vendor, valid dates, and a positive amount".into());
        }
        e.id = self.id();
        let itc = e.hst * e.claimable / 100;
        self.post(
            &e.date,
            &format!("EXP-{}", e.id),
            &e.vendor,
            vec![
                (e.category.clone(), e.net + e.hst - itc),
                ("HST recoverable".into(), itc),
                (
                    if e.paid {
                        "Bank account".into()
                    } else {
                        "Accounts payable".into()
                    },
                    -e.net - e.hst,
                ),
            ],
        )?;
        self.log(format!("Expense · {} · {}", e.vendor, money(e.net + e.hst)));
        self.expenses.push(e);
        Ok(())
    }
    pub fn account(&self, name: &str, from: &str, to: &str) -> i64 {
        self.journal
            .iter()
            .filter(|e| e.date.as_str() >= from && e.date.as_str() <= to)
            .flat_map(|e| &e.splits)
            .filter(|s| s.0 == name)
            .map(|s| s.1)
            .sum()
    }
    /// Return support totals from source journals, so a bank remittance cannot reduce sales tax.
    pub fn hst_activity(&self, from: &str, to: &str) -> (i64, i64, usize) {
        let mut collected = 0;
        let mut credits = 0;
        let mut unclassified = 0;
        for e in self
            .journal
            .iter()
            .filter(|e| e.date.as_str() >= from && e.date.as_str() <= to)
        {
            for (a, n) in &e.splits {
                if e.journal == "Sales" && a == "HST payable" {
                    collected -= n;
                } else if e.journal == "Purchases" && a == "HST recoverable" {
                    credits += n;
                } else if (a == "HST payable" || a == "HST recoverable")
                    && !["Tax adjustments", "Tax remittances"].contains(&e.journal.as_str())
                {
                    unclassified += 1;
                }
            }
        }
        (collected, credits, unclassified)
    }
    pub fn demo() -> Self {
        let mut d = Data::default();
        d.next = 100;
        d.demo = true;
        let names = [
            ("Alex Morgan", "2018 Honda Civic", "BZKL 219"),
            ("Sarah Chen", "2021 Toyota RAV4", "CRTX 508"),
            ("James Wilson", "2016 Ford F-150", "BKPN 736"),
            ("Emma Thompson", "2020 Mazda CX-5", "CVLR 142"),
            ("Daniel Patel", "2019 Subaru Outback", "CSHT 604"),
            ("Olivia Martin", "2022 Hyundai Tucson", "DKMB 312"),
        ];
        for (n, v, p) in names {
            let id = d.id();
            d.customers.push(Customer {
                id,
                name: n.into(),
                email: format!(
                    "{}@example.com",
                    n.split(' ').next().unwrap().to_lowercase()
                ),
                phone: "(416) 555-0100".into(),
                address: "Ontario".into(),
                payment_terms_id: None,
                vehicles: vec![Vehicle {
                    name: v.into(),
                    plate: p.into(),
                    vin: String::new(),
                    mileage: "124,500".into(),
                }],
            })
        }
        d.catalog = vec![
            Item {
                cost: 0,
                name: "General labour".into(),
                category: "Labour".into(),
                price: 9500,
                hours: 100,
                taxable: true,
            },
            Item {
                cost: 0,
                name: "Oil change labour".into(),
                category: "Labour".into(),
                price: 1328,
                hours: 50,
                taxable: true,
            },
            Item {
                cost: 0,
                name: "Conventional oil & filter".into(),
                category: "Parts".into(),
                price: 3982,
                hours: 0,
                taxable: true,
            },
            Item {
                cost: 0,
                name: "Synthetic oil & filter".into(),
                category: "Parts".into(),
                price: 7079,
                hours: 0,
                taxable: true,
            },
            Item {
                cost: 0,
                name: "Tire mount & balance".into(),
                category: "Labour".into(),
                price: 8000,
                hours: 100,
                taxable: true,
            },
            Item {
                cost: 0,
                name: "Brake pads".into(),
                category: "Parts".into(),
                price: 14500,
                hours: 0,
                taxable: true,
            },
        ];
        let amounts = [
            38500, 8407, 62500, 5310, 112000, 21900, 48000, 87500, 64000, 39500, 52000, 71000,
            25000, 98000, 62000, 46000, 83000, 55000,
        ];
        for (k, net) in amounts.iter().enumerate() {
            let cust = d.customers[k % 6].id;
            let offset = if k < 6 {
                -(k as i64) * 9
            } else {
                -32 - (k as i64 - 6) * 13
            };
            let i = Invoice {
                id: 0,
                number: format!("INV-{:04}", 1048 - k),
                customer: cust,
                vehicle: 0,
                mileage: "124,500".into(),
                date: day(offset),
                due: day(offset),
                lines: vec![Line {
                    description: if k % 3 == 0 {
                        "Brake service & inspection"
                    } else if k % 3 == 1 {
                        "Oil & filter service"
                    } else {
                        "Scheduled maintenance"
                    }
                    .into(),
                    category: "Labour".into(),
                    qty: 1,
                    price: *net,
                    taxable: true,
                    hours: 150,
                    employee: "Jamie".into(),
                    vehicle: None,
                    service_package: None,
                }],
                discount: 0,
                rate: 1300,
                note: String::new(),
                status: "Posted".into(),
                imported: false,
                tax_override: None,
            };
            d.issue(i).unwrap();
            let inv = d.invoices.last().unwrap().clone();
            if k == 1 || k == 3 || k >= 6 {
                d.pay(
                    inv.id,
                    inv.total(),
                    if k % 2 == 0 { "Debit" } else { "E-transfer" },
                    &inv.date,
                    "",
                )
                .unwrap();
            } else if k == 0 {
                d.pay(inv.id, 10000, "Credit card", &inv.date, "").unwrap();
            }
        }
        for (v, n, offset, c) in [
            ("Ontario Auto Parts", 145000, -4, "Parts"),
            ("Shop property rent", 180000, -7, "Rent"),
            ("Northline Insurance", 32600, -15, "Insurance"),
            ("Ontario Auto Parts", 82500, -35, "Parts"),
            ("Utilities", 18500, -40, "Utilities"),
        ] {
            d.expense(Expense {
                id: 0,
                vendor: v.into(),
                category: c.into(),
                date: day(offset),
                due: day(12),
                net: n,
                hst: tax(n, 1300),
                claimable: 100,
                paid: true,
                memo: String::new(),
                voided: false, customer: None, vehicle: None, invoice: None,
            })
            .unwrap();
        }
        d
    }
}

#[link(name = "sqlite3")]
unsafe extern "C" {
    fn sqlite3_open(filename: *const c_char, db: *mut *mut c_void) -> i32;
    fn sqlite3_close(db: *mut c_void) -> i32;
    fn sqlite3_open_v2(
        filename: *const c_char,
        db: *mut *mut c_void,
        flags: i32,
        vfs: *const c_char,
    ) -> i32;
    fn sqlite3_exec(
        db: *mut c_void,
        sql: *const c_char,
        callback: Option<
            unsafe extern "C" fn(*mut c_void, i32, *mut *mut c_char, *mut *mut c_char) -> i32,
        >,
        arg: *mut c_void,
        err: *mut *mut c_char,
    ) -> i32;
    fn sqlite3_errmsg(db: *mut c_void) -> *const c_char;
    fn sqlite3_backup_init(
        dest: *mut c_void,
        dest_name: *const c_char,
        source: *mut c_void,
        source_name: *const c_char,
    ) -> *mut c_void;
    fn sqlite3_backup_step(backup: *mut c_void, pages: i32) -> i32;
    fn sqlite3_backup_finish(backup: *mut c_void) -> i32;
}
pub struct Store {
    db: *mut c_void,
    pub path: PathBuf,
    revision: Cell<i64>,
    readonly: bool,
}
impl Store {
    pub fn open(path: PathBuf) -> Result<Self, String> {
        if let Some(p) = path.parent() {
            std::fs::create_dir_all(p).map_err(|e| e.to_string())?;
        }
        let c = CString::new(path.to_string_lossy().as_bytes()).map_err(|e| e.to_string())?;
        let mut db = ptr::null_mut();
        if unsafe { sqlite3_open(c.as_ptr(), &mut db) } != 0 {
            return Err("Could not open business database".into());
        }
        let s = Self {
            db,
            path,
            revision: Cell::new(0),
            readonly: false,
        };
        s.exec("PRAGMA journal_mode=DELETE; PRAGMA synchronous=FULL; CREATE TABLE IF NOT EXISTS business (id INTEGER PRIMARY KEY CHECK(id=1), version INTEGER NOT NULL, data TEXT NOT NULL);")?;
        let version = s.query("PRAGMA user_version")?.parse::<i64>().unwrap_or(1);
        if version > 2 {
            return Err(
                "This company was created by a newer version; upgrade before opening it".into(),
            );
        }
        if s.query("SELECT COUNT(*) FROM pragma_table_info('business') WHERE name='revision'")?
            == "0"
        {
            s.exec("ALTER TABLE business ADD COLUMN revision INTEGER NOT NULL DEFAULT 0;")?;
        }
        s.exec("PRAGMA user_version=2;")?;
        s.revision.set(
            s.query("SELECT revision FROM business WHERE id=1")?
                .parse()
                .unwrap_or(0),
        );
        Ok(s)
    }
    fn query(&self, sql: &str) -> Result<String, String> {
        unsafe extern "C" fn callback(
            p: *mut c_void,
            _: i32,
            values: *mut *mut c_char,
            _: *mut *mut c_char,
        ) -> i32 {
            if !(*values).is_null() {
                *(p as *mut String) = CStr::from_ptr(*values).to_string_lossy().into()
            }
            0
        }
        let c = CString::new(sql).map_err(|e| e.to_string())?;
        let mut out = String::new();
        if unsafe {
            sqlite3_exec(
                self.db,
                c.as_ptr(),
                Some(callback),
                &mut out as *mut _ as *mut c_void,
                ptr::null_mut(),
            )
        } != 0
        {
            return Err(unsafe { CStr::from_ptr(sqlite3_errmsg(self.db)) }
                .to_string_lossy()
                .into());
        }
        Ok(out)
    }
    pub(crate) fn open_readonly(path: &Path) -> Result<Self, String> {
        let c = CString::new(path.to_string_lossy().as_bytes()).map_err(|e| e.to_string())?;
        let mut db = ptr::null_mut();
        if unsafe { sqlite3_open_v2(c.as_ptr(), &mut db, 1, ptr::null()) } != 0 {
            if !db.is_null() {
                unsafe {
                    sqlite3_close(db);
                }
            }
            return Err("Cannot read that backup as a SQLite company file".into());
        }
        Ok(Self {
            db,
            path: path.into(),
            revision: Cell::new(0),
            readonly: true,
        })
    }
    pub fn read_backup(path: &Path) -> Result<Data, String> {
        let s = Self::open_readonly(path)?;
        let integrity = s.query("PRAGMA integrity_check")?;
        if integrity != "ok" {
            return Err(format!("Backup SQLite integrity check failed: {integrity}").into());
        }
        let mut d = s.load()?.ok_or("Backup has no company records")?;
        d.validate()?;
        d.normalize();
        Ok(d)
    }
    fn exec(&self, sql: &str) -> Result<(), String> {
        let c = CString::new(sql).map_err(|e| e.to_string())?;
        if unsafe { sqlite3_exec(self.db, c.as_ptr(), None, ptr::null_mut(), ptr::null_mut()) } != 0
        {
            Err(unsafe { CStr::from_ptr(sqlite3_errmsg(self.db)) }
                .to_string_lossy()
                .into())
        } else {
            Ok(())
        }
    }
    pub fn load(&self) -> Result<Option<Data>, String> {
        unsafe extern "C" fn cb(
            p: *mut c_void,
            _: i32,
            values: *mut *mut c_char,
            _: *mut *mut c_char,
        ) -> i32 {
            if !(*values).is_null() {
                *(p as *mut String) = CStr::from_ptr(*values).to_string_lossy().into()
            }
            0
        }
        let mut out = String::new();
        let sql = CString::new("SELECT data FROM business WHERE id=1").unwrap();
        if unsafe {
            sqlite3_exec(
                self.db,
                sql.as_ptr(),
                Some(cb),
                &mut out as *mut _ as *mut c_void,
                ptr::null_mut(),
            )
        } != 0
        {
            return Err("Could not read database".into());
        }
        if out.is_empty() {
            Ok(None)
        } else {
            serde_json::from_str::<Data>(&out)
                .map(|mut d| {
                    for e in &mut d.journal {
                        if e.journal.is_empty() {
                            e.journal = if e.splits.iter().any(|(name, _)| {
                                d.ops.accounts.iter().any(|account| account.kind == "Revenue" && account.name == *name)
                            }) {
                                "Sales"
                            } else if e.reference.starts_with("EXP")
                                && !e.memo.starts_with("Bill paid")
                            {
                                "Purchases"
                            } else if e.memo.starts_with("Payment") {
                                "Cash receipts"
                            } else {
                                "General"
                            }
                            .into();
                        }
                    }
                    Some(d)
                })
                .map_err(|e| format!("Database could not be read; original preserved: {e}"))
        }
    }
    pub(crate) fn load_if_changed(&self) -> Result<Option<Data>, String> {
        // Read the revision and books in the same SQLite snapshot.
        self.exec("BEGIN;")?;
        let result = (|| {
            let revision = self.query("SELECT revision FROM business WHERE id=1")?
                .parse::<i64>().map_err(|_| "Missing saved company revision")?;
            let changed = if revision == self.revision.get() {
                None
            } else {
                Some(self.load()?.ok_or("No saved company records found")?)
            };
            self.exec("COMMIT;")?;
            self.revision.set(revision);
            Ok(changed)
        })();
        if result.is_err() {
            let _ = self.exec("ROLLBACK;");
        }
        result
    }

    pub fn save(&self, d: &Data) -> Result<(), String> {
        if self.readonly {
            return Err("This file is open read-only".into());
        }
        d.validate()?;
        let json = serde_json::to_string(d)
            .map_err(|e| e.to_string())?
            .replace('\'', "''");
        self.exec("BEGIN IMMEDIATE;")?;
        let result = (|| -> Result<(), String> {
            let current = self
                .query("SELECT revision FROM business WHERE id=1")?
                .parse::<i64>()
                .unwrap_or(0);
            if current != self.revision.get() {
                return Err("Another window changed this company. Reopen the company before entering more transactions; your changes have not overwritten its books.".into());
            }
            self.exec(&format!("INSERT INTO business(id,version,data,revision) VALUES(1,2,'{json}',{}) ON CONFLICT(id) DO UPDATE SET version=2,data=excluded.data,revision=excluded.revision; COMMIT;",current+1))?;
            self.revision.set(current + 1);
            Ok(())
        })();
        if result.is_err() {
            let _ = self.exec("ROLLBACK;");
        }
        result
    }
    pub fn backup(&self) -> Result<PathBuf, String> {
        let folder = self.path.parent().unwrap().join("backups");
        self.backup_in(&folder)
    }
    pub fn backup_in(&self, folder: &Path) -> Result<PathBuf, String> {
        self.backup_impl(folder, None)
    }

    pub(crate) fn checked_backup_in(
        &self,
        folder: &Path,
        verify: fn(&Path, &Path) -> Result<(), String>,
    ) -> Result<PathBuf, String> {
        self.backup_impl(folder, Some(verify))
    }

    fn backup_impl(
        &self,
        folder: &Path,
        verify: Option<fn(&Path, &Path) -> Result<(), String>>,
    ) -> Result<PathBuf, String> {
        std::fs::create_dir_all(folder).map_err(|e| e.to_string())?;
        let p = folder.join(format!(
            "shopledger-{}.sqlite",
            Local::now().format("%Y-%m-%d-%H%M%S-%f")
        ));
        let staging = p.with_extension("pending");
        let mut builder = std::fs::DirBuilder::new();
        #[cfg(unix)]
        {
            use std::os::unix::fs::DirBuilderExt;
            builder.mode(0o700);
        }
        builder.create(&staging).map_err(|e| e.to_string())?;
        let staged_db = staging.join("books.sqlite");
        let receipts = self.path.parent().unwrap().join("receipts");
        let target = staging.join("receipts");
        let mut published_receipts = false;
        let mut published_db = false;
        let result = (|| {
            self.snapshot_database(&staged_db)?;
            if receipts.is_dir() {
                builder.create(&target).map_err(|e| e.to_string())?;
                for entry in std::fs::read_dir(&receipts).map_err(|e| e.to_string())? {
                    let entry = entry.map_err(|e| e.to_string())?;
                    if entry.file_type().map_err(|e| e.to_string())?.is_file() {
                        let copy = target.join(entry.file_name());
                        std::fs::copy(entry.path(), &copy)
                            .map_err(|e| e.to_string())?;
                        if verify.is_some() {
                            sync_backup_file(&copy)?;
                        }
                    }
                }
            }
            if let Some(verify) = verify {
                verify(&staged_db, &target)?;
                sync_backup_file(&staged_db)?;
                #[cfg(unix)]
                if target.is_dir() {
                    std::fs::File::open(&target)
                        .and_then(|dir| dir.sync_all())
                        .map_err(|e| e.to_string())?;
                }
            }
            if target.is_dir() {
                std::fs::rename(&target, p.with_extension("receipts")).map_err(|e| e.to_string())?;
                published_receipts = true;
            }
            // Publish the database last so the restore screen never sees an unfinished copy.
            std::fs::rename(&staged_db, &p).map_err(|e| e.to_string())?;
            published_db = true;
            #[cfg(unix)]
            if verify.is_some() {
                std::fs::File::open(folder)
                    .and_then(|dir| dir.sync_all())
                    .map_err(|e| e.to_string())?;
                if let Some(parent) = folder.parent() {
                    std::fs::File::open(parent)
                        .and_then(|dir| dir.sync_all())
                        .map_err(|e| e.to_string())?;
                }
            }
            Ok(p.clone())
        })();
        if result.is_err() {
            if published_db {
                let _ = std::fs::remove_file(&p);
            }
            if published_receipts {
                let _ = std::fs::remove_dir_all(p.with_extension("receipts"));
            }
        }
        let _ = std::fs::remove_dir_all(staging);
        result
    }

    fn snapshot_database(&self, path: &Path) -> Result<(), String> {
        let mut options = std::fs::OpenOptions::new();
        options.write(true).create_new(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            options.mode(0o600);
        }
        options.open(path).map_err(|e| e.to_string())?;
        let path_c = CString::new(path.to_string_lossy().as_bytes()).map_err(|e| e.to_string())?;
        let mut db = ptr::null_mut();
        if unsafe { sqlite3_open_v2(path_c.as_ptr(), &mut db, 2, ptr::null()) } != 0 {
            if !db.is_null() {
                unsafe { sqlite3_close(db) };
            }
            return Err("Could not open the backup database".into());
        }
        let dest = Self {
            db,
            path: path.into(),
            revision: Cell::new(0),
            readonly: false,
        };
        let backup =
            unsafe { sqlite3_backup_init(dest.db, c"main".as_ptr(), self.db, c"main".as_ptr()) };
        if backup.is_null() {
            return Err("Could not initialize the SQLite snapshot".into());
        }
        let status = unsafe { sqlite3_backup_step(backup, -1) };
        let finish = unsafe { sqlite3_backup_finish(backup) };
        const SQLITE_DONE: i32 = 101;
        if status != SQLITE_DONE || finish != 0 {
            return Err(format!(
                "Could not snapshot the company database (SQLite {status}/{finish})"
            ));
        }
        // A standalone restore file must not depend on a WAL sidecar.
        if dest.query("PRAGMA journal_mode=DELETE")? != "delete" {
            return Err("Could not make the backup database standalone".into());
        }
        Ok(())
    }
}
fn sync_backup_file(path: &Path) -> Result<(), String> {
    std::fs::OpenOptions::new()
        .read(true)
        .write(cfg!(windows))
        .open(path)
        .and_then(|file| file.sync_all())
        .map_err(|error| error.to_string())
}

impl Drop for Store {
    fn drop(&mut self) {
        unsafe {
            sqlite3_close(self.db);
        }
    }
}
pub fn export(d: &Data, dir: &Path) -> Result<(), String> {
    std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    fn csv(path: PathBuf, rows: Vec<Vec<String>>) -> Result<(), String> {
        let text = rows
            .into_iter()
            .map(|row| {
                row.into_iter()
                    .map(|s| format!("\"{}\"", s.replace('"', "\"\"")))
                    .collect::<Vec<_>>()
                    .join(",")
            })
            .collect::<Vec<_>>()
            .join("\r\n");
        std::fs::write(path, text).map_err(|e| e.to_string())
    }
    let mut rows = vec![vec![
        "Number",
        "Date",
        "Customer",
        "Vehicle",
        "Status",
        "Subtotal cents",
        "HST cents",
        "Total cents",
        "Balance cents",
    ]
    .into_iter()
    .map(String::from)
    .collect()];
    for i in &d.invoices {
        rows.push(vec![
            i.number.clone(),
            i.date.clone(),
            d.customer(i.customer),
            d.vehicle_name(i),
            d.status(i),
            i.subtotal().to_string(),
            i.hst().to_string(),
            i.total().to_string(),
            d.balance(i).to_string(),
        ])
    }
    csv(dir.join("invoices.csv"), rows)?;
    let mut rows = vec![vec![
        "Date",
        "Reference",
        "Memo",
        "Account",
        "Debit cents",
        "Credit cents",
    ]
    .into_iter()
    .map(String::from)
    .collect()];
    for e in &d.journal {
        for (a, n) in &e.splits {
            rows.push(vec![
                e.date.clone(),
                e.reference.clone(),
                e.memo.clone(),
                a.clone(),
                n.max(&0).to_string(),
                (-n).max(0).to_string(),
            ])
        }
    }
    csv(dir.join("journal.csv"), rows)?;
    let mut rows = vec![vec![
        "Customer", "Email", "Phone", "Address", "Vehicle", "VIN", "Plate", "Mileage",
    ]
    .into_iter()
    .map(String::from)
    .collect()];
    for c in &d.customers {
        for v in &c.vehicles {
            rows.push(vec![
                c.name.clone(),
                c.email.clone(),
                c.phone.clone(),
                c.address.clone(),
                v.name.clone(),
                v.vin.clone(),
                v.plate.clone(),
                v.mileage.clone(),
            ])
        }
    }
    csv(dir.join("customers-vehicles.csv"), rows)?;
    let mut rows = vec![
        vec!["Date", "Invoice ID", "Method", "Amount cents", "Reference"]
            .into_iter()
            .map(String::from)
            .collect(),
    ];
    for p in &d.payments {
        rows.push(vec![
            p.date.clone(),
            p.invoice.to_string(),
            p.method.clone(),
            p.amount.to_string(),
            p.reference.clone(),
        ])
    }
    csv(dir.join("payments.csv"), rows)?;
    let mut rows = vec![vec![
        "Date",
        "Vendor",
        "Category",
        "Net cents",
        "HST cents",
        "Claimable percent",
        "Paid",
        "Memo",
    ]
    .into_iter()
    .map(String::from)
    .collect()];
    for e in &d.expenses {
        rows.push(vec![
            e.date.clone(),
            e.vendor.clone(),
            e.category.clone(),
            e.net.to_string(),
            e.hst.to_string(),
            e.claimable.to_string(),
            e.paid.to_string(),
            e.memo.clone(),
        ])
    }
    csv(dir.join("expenses.csv"), rows)?;
    let mut lines = vec![vec![
        "Invoice",
        "Description",
        "Category",
        "Quantity",
        "Unit price cents",
        "Taxable",
        "Hidden hours x100",
        "Employee",
    ]
    .into_iter()
    .map(String::from)
    .collect()];
    for i in &d.invoices {
        for l in &i.lines {
            lines.push(vec![
                i.number.clone(),
                l.description.clone(),
                l.category.clone(),
                l.qty.to_string(),
                l.price.to_string(),
                l.taxable.to_string(),
                l.hours.to_string(),
                l.employee.clone(),
            ]);
        }
    }
    csv(dir.join("invoice-lines.csv"), lines)?;
    let mut rows = vec![vec![
        "Item",
        "Category",
        "Price cents",
        "Supplier cost cents",
        "Hours x100",
        "Taxable",
    ]
    .into_iter()
    .map(String::from)
    .collect()];
    for i in &d.catalog {
        rows.push(vec![
            i.name.clone(),
            i.category.clone(),
            i.price.to_string(),
            i.cost.to_string(),
            i.hours.to_string(),
            i.taxable.to_string(),
        ]);
    }
    csv(dir.join("catalog.csv"), rows)?;
    let mut rows = vec![vec![
        "Date",
        "Item",
        "Old cost cents",
        "New cost cents",
        "Old price cents",
        "New price cents",
    ]
    .into_iter()
    .map(String::from)
    .collect()];
    for p in &d.prices {
        rows.push(vec![
            p.date.clone(),
            p.item.clone(),
            p.old_cost.to_string(),
            p.new_cost.to_string(),
            p.old_price.to_string(),
            p.new_price.to_string(),
        ]);
    }
    csv(dir.join("price-history.csv"), rows)?;
    let mut rows = vec![vec!["Timestamp", "Action"]
        .into_iter()
        .map(String::from)
        .collect()];
    for a in &d.audit {
        rows.push(vec![a.time.clone(), a.action.clone()]);
    }
    csv(dir.join("audit.csv"), rows)?;
    for journal in ["Sales", "Purchases", "Cash receipts", "General"] {
        let mut rows = vec![vec![
            "Date",
            "Reference",
            "Memo",
            "Account",
            "Debit cents",
            "Credit cents",
        ]
        .into_iter()
        .map(String::from)
        .collect()];
        for e in d.journal.iter().filter(|e| e.journal == journal) {
            for (a, n) in &e.splits {
                rows.push(vec![
                    e.date.clone(),
                    e.reference.clone(),
                    e.memo.clone(),
                    a.clone(),
                    (*n).max(0).to_string(),
                    (-n).max(0).to_string(),
                ]);
            }
        }
        csv(
            dir.join(format!(
                "{}-journal.csv",
                journal.to_lowercase().replace(' ', "-")
            )),
            rows,
        )?;
    }
    let operations = serde_json::to_value(&d.ops).map_err(|e| e.to_string())?;
    if let Some(sections) = operations.as_object() {
        for (name, value) in sections {
            if let Some(items) = value.as_array() {
                let mut keys = std::collections::BTreeSet::new();
                for item in items {
                    if let Some(object) = item.as_object() {
                        keys.extend(object.keys().cloned());
                    }
                }
                let headers = keys.into_iter().collect::<Vec<_>>();
                let mut rows = vec![headers.clone()];
                for item in items {
                    rows.push(
                        headers
                            .iter()
                            .map(|key| {
                                let value = &item[key];
                                value
                                    .as_str()
                                    .map(String::from)
                                    .unwrap_or_else(|| value.to_string())
                            })
                            .collect(),
                    );
                }
                csv(dir.join(format!("operations-{name}.csv")), rows)?;
            }
        }
    }
    let settings = serde_json::to_value(&d.settings).map_err(|e| e.to_string())?;
    let mut rows = vec![vec!["Setting".into(), "Value".into()]];
    if let Some(settings) = settings.as_object() {
        for (k, v) in settings {
            rows.push(vec![
                k.clone(),
                v.as_str()
                    .map(String::from)
                    .unwrap_or_else(|| v.to_string()),
            ]);
        }
    }
    csv(dir.join("settings.csv"), rows)?;
    std::fs::write(
        dir.join("complete-business.json"),
        serde_json::to_vec_pretty(d).map_err(|e| e.to_string())?,
    )
    .map_err(|e| e.to_string())?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    fn books() -> Data {
        let mut d = Data::default();
        d.customers.push(Customer {
            id: 1,
            name: "Test Customer".into(),
            vehicles: vec![Vehicle {
                name: "2019 Test Vehicle".into(),
                ..Vehicle::default()
            }],
            ..Customer::default()
        });
        d.next = 1;
        d
    }
    fn sale(number: &str, price: i64) -> Invoice {
        Invoice {
            id: 0,
            number: number.into(),
            customer: 1,
            vehicle: 0,
            mileage: "100001".into(),
            date: today(),
            due: today(),
            lines: vec![Line {
                description: "Service".into(),
                category: "Labour".into(),
                qty: 1,
                price,
                taxable: true,
                hours: 50,
                employee: "Technician".into(),
                vehicle: None,
                service_package: None,
            }],
            discount: 0,
            rate: 1300,
            note: String::new(),
            status: "Posted".into(),
            imported: false,
            tax_override: None,
        }
    }
    #[test]
    fn integer_money_rejects_fractional_cents() {
        assert_eq!(cents("$1,234.56").unwrap(), 123456);
        assert_eq!(cents("0.1").unwrap(), 10);
        assert_eq!(cents("-10.05").unwrap(), -1005);
        assert!(cents("1.005").is_err());
        assert!(cents("NaN").is_err());
        assert!(cents("99999999999999999999999").is_err());
    }
    #[test]
    fn eval_amount_handles_arithmetic_expressions() {
        assert_eq!(eval_amount("1+1"), Some(200));
        assert_eq!(eval_amount("2*3.50"), Some(700));
        assert_eq!(eval_amount("(10-4)/2"), Some(300));
        assert_eq!(eval_amount("10/0"), None);
        assert_eq!(eval_amount("abc"), None);
        assert_eq!(eval_amount("-5+5"), Some(0));
        assert_eq!(eval_amount("1.5*2"), Some(300));
        assert_eq!(eval_amount("$1,000 + 2.5 x 4"), Some(101000));
        assert_eq!(eval_amount(".5*2"), Some(100));
        assert_eq!(eval_amount("1."), Some(100));
        assert_eq!(eval_amount(""), None);
        assert_eq!(eval_amount("1+"), None);
        assert_eq!(eval_amount("(1+2"), None);
        assert_eq!(eval_amount("1.2.3"), None);
        assert_eq!(eval_amount("99999999999*99999999999"), None);
    }
    #[test]
    fn amount_powers_follow_precedence_and_reject_invalid_exponents() {
        for (expression, cents) in [
            ("2 + 3^2 * 4", 3800), ("2^3^2", 51200), ("-2^2", -400),
            ("(-2)^2", 400), ("2^-2", 25), ("1.5^(1+1)", 225),
        ] {
            assert_eq!(eval_amount(expression), Some(cents), "{expression}");
        }
        for expression in ["2^", "2^^3", "4^0.5", "0^-1", "2^1000", "10^999"] {
            assert_eq!(eval_amount(expression), None, "{expression}");
        }
    }
    #[test]
    fn sales_and_receipts_post_separately_and_balance() {
        let mut d = books();
        d.issue(sale("INV-1", 10000)).unwrap();
        let i = d.invoices[0].clone();
        assert_eq!(i.total(), 11300);
        assert_eq!(d.account("HST payable", "0000", "9999"), -1300);
        assert_eq!(d.journal[0].journal, "Sales");
        d.pay(i.id, 5000, "Debit", &today(), "receipt 1").unwrap();
        assert_eq!(d.balance(&i), 6300);
        assert_eq!(d.journal[1].journal, "Cash receipts");
        assert!(d.pay(i.id, 6301, "Cash", &today(), "").is_err());
        d.pay(i.id, 6300, "Cash", &today(), "").unwrap();
        assert_eq!(d.balance(&i), 0);
        assert_eq!(d.account("Accounts receivable", "0000", "9999"), 0);
        assert!(d
            .journal
            .iter()
            .all(|e| e.splits.iter().map(|s| s.1).sum::<i64>() == 0));
    }
    #[test]
    fn estimates_are_nonposting_until_converted_once() {
        let mut d = books();
        let mut i = sale("EST-1", 5310);
        i.status = "Estimate".into();
        d.issue(i).unwrap();
        assert!(d.journal.is_empty());
        let id = d.invoices[0].id;
        d.convert(id).unwrap();
        assert_eq!(d.invoices[0].total(), 6000);
        assert_eq!(d.journal.len(), 1);
        let linked = d.linked_invoice(id).unwrap();
        assert_eq!(d.invoices[0].status, "Converted");
        assert_ne!(linked, id);
        d.convert(id).unwrap();
        assert_eq!(d.journal.len(), 1);
        assert_eq!(d.invoices.len(), 2);
    }
    #[test]
    fn receipt_reversal_restores_receivable_and_preserves_original() {
        let mut data = books();
        data.issue(sale("INV-REVERSE", 10_000)).unwrap();
        let invoice = data.invoices.last().unwrap().clone();
        let total = invoice.total();
        data.receive(invoice.id, total, "Cash", "Cash on hand", "2026-06-10", "Receipt").unwrap();
        let index = data.journal.len() - 1;
        let original = data.journal[index].splits.clone();
        assert_eq!(data.balance(&invoice), 0);
        assert!(data.reverse_journal(index, "2026-06-09", "Wrong receipt").is_err());
        let reversal = data.reverse_journal(index, "2026-06-11", "Wrong receipt").unwrap();
        assert_eq!(data.balance(&invoice), total);
        assert_eq!(data.journal[index].splits, original);
        assert_eq!(data.journal[reversal].splits, original.into_iter().map(|(account, amount)| (account, -amount)).collect::<Vec<_>>());
        assert!(data.reverse_journal(index, "2026-06-11", "Duplicate").is_err());
    }

    #[test]
    fn void_reverses_without_erasing_and_paid_void_is_blocked() {
        let mut d = books();
        d.issue(sale("INV-1", 8407)).unwrap();
        let id = d.invoices[0].id;
        assert!(d.void(id, "").is_err());
        d.void(id, "Duplicate").unwrap();
        assert_eq!(d.invoices.len(), 1);
        assert_eq!(d.invoices[0].status, "Voided");
        assert_eq!(d.account("Service revenue", "0000", "9999"), 0);
        assert_eq!(d.account("HST payable", "0000", "9999"), 0);
        d.issue(sale("INV-2", 10000)).unwrap();
        let id = d.invoices[1].id;
        d.pay(id, 100, "Cash", &today(), "").unwrap();
        assert!(d.void(id, "Wrong job").is_err());
    }
    #[test]
    fn purchases_keep_nonclaimable_hst_in_costs() {
        let mut d = books();
        d.expense(Expense {
            id: 0,
            vendor: "Vendor".into(),
            category: "Meals".into(),
            date: today(),
            due: today(),
            net: 10000,
            hst: 1300,
            claimable: 50,
            paid: false,
            memo: String::new(),
            voided: false, customer: None, vehicle: None, invoice: None,
        })
        .unwrap();
        assert_eq!(d.account("HST recoverable", "0000", "9999"), 650);
        assert_eq!(d.account("Meals", "0000", "9999"), 10650);
        assert_eq!(d.account("Accounts payable", "0000", "9999"), -11300);
        assert_eq!(d.journal[0].journal, "Purchases");
    }
    #[test]
    fn mixed_tax_discount_and_duplicate_numbers() {
        let mut d = books();
        let mut i = sale("INV-1", 10000);
        let mut free = i.lines[0].clone();
        free.taxable = false;
        free.price = 10000;
        i.lines.push(free);
        i.discount = 2000;
        assert_eq!(i.subtotal(), 18000);
        assert_eq!(i.hst(), 1170);
        d.issue(i.clone()).unwrap();
        assert!(d.issue(i).is_err());
    }
    #[test]
    fn hst_report_excludes_remittances_and_flags_manual_postings() {
        let mut d = books();
        d.issue(sale("INV-1", 10000)).unwrap();
        d.post(
            &today(),
            "MANUAL",
            "HST remittance",
            vec![("HST payable".into(), 1300), ("Bank account".into(), -1300)],
        )
        .unwrap();
        assert_eq!(d.account("HST payable", "0000", "9999"), 0);
        assert_eq!(d.hst_activity("0000", "9999"), (1300, 0, 1));
    }
    #[test]
    fn load_if_changed_picks_up_another_writers_saved_invoice() {
        let dir = std::env::temp_dir().join(format!(
            "shopledger-refresh-test-{}-{}",
            std::process::id(),
            Local::now().timestamp_nanos_opt().unwrap()
        ));
        let path = dir.join("live.sqlite");
        let desktop = Store::open(path.clone()).unwrap();
        desktop.save(&books()).unwrap();
        assert!(desktop.load_if_changed().unwrap().is_none());

        let host = Store::open(path.clone()).unwrap();
        let mut remote = host.load().unwrap().unwrap();
        remote.issue(sale("INV-REMOTE", 10000)).unwrap();
        host.save(&remote).unwrap();
        drop(host);

        let loaded = desktop
            .load_if_changed()
            .unwrap()
            .expect("the saved remote invoice should be detected");
        assert!(loaded.invoices.iter().any(|i| i.number == "INV-REMOTE"));
        assert!(desktop.load_if_changed().unwrap().is_none());
        drop(desktop);
        std::fs::remove_dir_all(dir).unwrap();
    }
    #[test]
    fn corrupt_backup_is_rejected_by_integrity_validation() {
        let dir = std::env::temp_dir().join(format!(
            "shopledger-corrupt-backup-test-{}-{}",
            std::process::id(),
            Local::now().timestamp_nanos_opt().unwrap()
        ));
        std::fs::create_dir_all(&dir).unwrap();
        let store = Store::open(dir.join("live.sqlite")).unwrap();
        store.save(&books()).unwrap();
        let backup = store.backup_in(&dir.join("backups")).unwrap();
        let mut bytes = std::fs::read(&backup).unwrap();
        bytes.truncate(bytes.len() / 2);
        std::fs::write(&backup, bytes).unwrap();
        assert!(Store::read_backup(&backup).is_err());
        std::fs::remove_dir_all(dir).unwrap();
    }
    #[test]
    fn backup_contains_committed_data_from_uncheckpointed_wal() {
        let dir = std::env::temp_dir().join(format!(
            "shopledger-wal-test-{}-{}",
            std::process::id(),
            Local::now().timestamp_nanos_opt().unwrap()
        ));
        let path = dir.join("live.sqlite");
        let store = Store::open(path.clone()).unwrap();
        let mut data = books();
        data.settings.shop = "Before WAL".into();
        store.save(&data).unwrap();
        assert_eq!(store.query("PRAGMA journal_mode=WAL").unwrap(), "wal");
        store.exec("PRAGMA wal_autocheckpoint=0").unwrap();
        data.settings.shop = "Committed in WAL".into();
        store.save(&data).unwrap();
        assert!(dir.join("live.sqlite-wal").metadata().unwrap().len() > 0);

        let backup_dir = dir.join("selected destination");
        let backup = store.backup_in(&backup_dir).unwrap();
        assert_eq!(
            Store::read_backup(&backup).unwrap().settings.shop,
            "Committed in WAL"
        );
        assert_eq!(std::fs::read_dir(&backup_dir).unwrap().count(), 1);

        drop(store);
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn sqlite_backup_exports_and_unicode_pdf_roundtrip() {
        let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("test-output");
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join(format!(
            "test-{}.sqlite",
            Local::now().timestamp_nanos_opt().unwrap()
        ));
        let s = Store::open(path).unwrap();
        let mut d = books();
        d.issue(sale("INV-1", 8407)).unwrap();
        d.settings.legal = "Terms: café – payment due on receipt.\nExact footer text.".into();
        s.save(&d).unwrap();
        let loaded = s.load().unwrap().unwrap();
        assert_eq!(loaded.invoices[0].total(), 9500);
        assert_eq!(loaded.settings.legal, d.settings.legal);
        assert!(s.backup().unwrap().exists());
        export(&loaded, &dir.join("exports")).unwrap();
        assert!(dir.join("exports/journal.csv").exists());
        crate::pdf::invoice(&loaded, &loaded.invoices[0], &dir.join("invoice.pdf")).unwrap();
        assert!(std::fs::read(dir.join("invoice.pdf"))
            .unwrap()
            .starts_with(b"%PDF-1.4"));
    }
}
