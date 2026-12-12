use crate::data::{money, Data, Invoice};

pub const HEADERS: [&str; 5] = ["Date", "Item / activity", "Original amount", "Payments / credits", "Balance due"];
pub const ACTIVITY_NOTES: [&str; 2] = [
    "Payments / credits include adjustments and earlier activity on listed items.",
    "Negative payments / credits increase the balance.",
];

pub struct Statement {
    pub customer: u64,
    pub vehicle: Option<usize>,
    pub from: String,
    pub to: String,
    pub opening: i64,
    pub closing: i64,
    pub items: Vec<Item>,
}

pub struct Item {
    pub reference: String,
    pub date: String,
    pub kind: &'static str,
    pub charge: i64,
    pub applications: Vec<Application>,
}

pub struct Application {
    pub date: String,
    pub description: String,
    // Positive amounts reduce the receivable. Releases and increases are negative.
    pub amount: i64,
}

impl Application {
    pub fn cells(&self) -> [String; 5] {
        [self.date.clone(), self.description.clone(), String::new(), money(self.amount), String::new()]
    }
}

impl Item {
    fn apply(&mut self, date: &str, description: String, amount: i64) {
        self.applications.push(Application { date: date.into(), description, amount });
    }

    pub fn applied(&self) -> i64 {
        self.applications.iter().map(|a| a.amount).sum()
    }

    pub fn remaining(&self) -> i64 {
        self.charge - self.applied()
    }

    pub fn summary_cells(&self) -> [String; 5] {
        [self.date.clone(), format!("{} {}", self.kind, self.reference), money(self.charge),
            money(self.applied()), money(self.remaining())]
    }
}

impl Statement {
    pub fn new(data: &Data, customer: u64, vehicle: Option<usize>, from: &str, to: &str) -> Self {
        let mut statement = Self {
            customer, vehicle, from: from.into(), to: to.into(), opening: 0, closing: 0, items: vec![],
        };
        let mut include = |mut item: Item| {
            if item.date.as_str() > to {
                return;
            }
            item.applications.retain(|a| !a.date.is_empty() && a.date.as_str() <= to);
            item.applications.sort_by(|a, b| a.date.cmp(&b.date));
            if item.date.as_str() < from {
                statement.opening += item.charge - item.applications.iter()
                    .filter(|a| a.date.as_str() < from).map(|a| a.amount).sum::<i64>();
            }
            let remaining = item.remaining();
            statement.closing += remaining;
            if remaining != 0 || item.date.as_str() >= from
                || item.applications.iter().any(|a| a.date.as_str() >= from)
            {
                statement.items.push(item);
            }
        };
        let matches = |i: &Invoice| i.customer == customer && vehicle.is_none_or(|v| i.vehicle_indexes().contains(&v));
        for invoice in data.invoices.iter().filter(|i| !data.is_estimate(i)) {
            if let Some(item) = invoice_item(data, invoice, &matches) {
                include(item);
            }
            if !matches(invoice) {
                continue;
            }
            for charge in data.ops.interest.iter().filter(|c| c.invoice == invoice.id
                && matches!(c.status.as_str(), "Posted" | "Waived"))
            {
                let mut item = Item { reference: format!("INT-{}", charge.id), date: charge.date.clone(),
                    kind: "Interest", charge: charge.amount, applications: vec![] };
                if charge.status == "Waived" {
                    item.apply(&charge.waived_date, "Interest waived".into(), charge.amount);
                }
                for p in data.ops.interest_payments.iter().filter(|p| p.interest == charge.id) {
                    item.apply(&p.date, "Interest payment".into(), p.amount);
                }
                include(item);
            }
        }
        statement.items.sort_by(|a, b| a.date.cmp(&b.date).then_with(|| a.reference.cmp(&b.reference)));
        statement
    }
}

fn invoice_item(data: &Data, invoice: &Invoice, matches: &impl Fn(&Invoice) -> bool) -> Option<Item> {
    let void = (invoice.status == "Voided").then(|| data.journal.iter().rev().find(|e|
        e.reference == invoice.number && e.memo.starts_with("Reversal · ")
            && e.splits.iter().any(|(account, amount)| account == "Accounts receivable" && *amount == -invoice.total())
    )).flatten();
    if invoice.status != "Posted" && void.is_none() {
        return None;
    }
    let corrections = data.ops.invoice_corrections.iter().filter(|c| c.invoice == invoice.id).collect::<Vec<_>>();
    let original = corrections.first().map_or(invoice, |c| &c.before);
    let starts_here = matches(original);
    let first_transfer = corrections.iter().find(|c| matches(&c.after));
    let (date, charge) = if starts_here {
        (original.date.clone(), original.total())
    } else {
        let transfer = first_transfer?;
        (transfer.date.clone(), transfer.after.total())
    };
    let owner_at = |date: &str| corrections.iter().rev().find(|c| c.date.as_str() <= date)
        .map_or(original, |c| &c.after);
    let mut item = Item { reference: original.number.clone(), date,
        kind: if data.ops.imported_openings.contains(&invoice.id) { "Opening item" } else { "Invoice" },
        charge, applications: vec![] };
    let mut funds = vec![];
    for p in data.payments.iter().filter(|p| p.invoice == invoice.id) {
        let description = if p.reference.trim().is_empty() { format!("Payment ({})", p.method) }
            else { format!("Payment ({}) / {}", p.method, p.reference) };
        funds.push((p.date.as_str(), description, p.amount));
    }
    for (kind, prefix, allocations) in [
        ("Deposit", "DEP", &data.ops.deposit_allocations), ("Credit", "CR", &data.ops.credit_allocations),
    ] {
        for a in allocations.iter().filter(|a| a.invoice == invoice.id) {
            let action = if a.amount < 0 { "released" } else { "applied" };
            funds.push((a.date.as_str(), format!("{kind} {action} {prefix}-{}", a.source), a.amount));
        }
    }
    for deposit in data.ops.deposits.iter().filter(|d| d.correction_invoice == Some(invoice.id)) {
        funds.push((deposit.date.as_str(), format!("Overpayment moved to deposit DEP-{}", deposit.id), -deposit.amount));
    }
    for correction in &corrections {
        let before = matches(&correction.before);
        let after = matches(&correction.after);
        let memo = format!("Invoice correction {} / {}", correction.credit_memo, correction.replacement);
        if before && after {
            item.apply(&correction.date, memo, correction.before.total() - correction.after.total());
        } else if before || after {
            let applied = funds.iter().filter(|(date, _, _)| *date < correction.date.as_str()).map(|(_, _, amount)| *amount).sum::<i64>();
            if before {
                item.apply(&correction.date, memo, correction.before.total() - applied);
            } else if !starts_here && first_transfer.is_some_and(|c| c.id == correction.id) {
                item.apply(&correction.date, "Prior applications carried forward".into(), applied);
            } else {
                item.apply(&correction.date, memo, applied - correction.after.total());
            }
        }
    }
    for (date, description, amount) in funds {
        if matches(owner_at(date)) {
            item.apply(date, description, amount);
        }
    }
    if let Some(entry) = void.filter(|_| matches(invoice)) {
        item.apply(&entry.date, "Invoice voided".into(), invoice.total());
    }
    Some(item)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{data::{Line, Payment}, ops::{Allocation, InvoiceCorrection}};

    fn invoice(id: u64, date: &str, amount: i64) -> Invoice {
        Invoice {
            id, customer: 1, vehicle: 0, date: date.into(), number: format!("INV-{id}"),
            status: "Posted".into(), lines: vec![Line { qty: 1, price: amount, description: "Service".into(),
                category: "Labour".into(), taxable: false, hours: 0, employee: String::new(), vehicle: None, service_package: None }],
            mileage: String::new(), due: date.into(), discount: 0, rate: 0, note: String::new(), imported: false, tax_override: None,
        }
    }

    #[test]
    fn statement_carries_open_items_and_dates_each_application_through_cutoff() {
        let mut data = Data::default();
        data.invoices = vec![invoice(1, "2026-01-01", 10_000), invoice(2, "2026-03-01", 3500)];
        for (date, amount) in [("2026-01-10", 1000), ("2026-02-04", 2000), ("2026-03-01", 3000)] {
            data.payments.push(Payment { id: data.payments.len() as u64, invoice: 1, date: date.into(), amount,
                method: "Cheque".into(), reference: String::new() });
        }
        data.ops.credit_allocations.push(Allocation { invoice: 1, source: 4, date: "2026-02-03".into(), amount: 500, ..Default::default() });
        let statement = Statement::new(&data, 1, Some(0), "2026-02-01", "2026-02-28");
        assert_eq!((statement.opening, statement.closing), (9000, 6500));
        assert_eq!(statement.items.len(), 1);
        let item = &statement.items[0];
        assert_eq!((item.charge, item.applied(), item.remaining()), (10_000, 3500, 6500));
        assert_eq!(item.applications.iter().map(|a| a.date.as_str()).collect::<Vec<_>>(),
            ["2026-01-10", "2026-02-03", "2026-02-04"]);
        assert_eq!(item.summary_cells(), ["2026-01-01", "Invoice INV-1", "$100.00", "$35.00", "$65.00"]);
        assert_eq!(item.applications[1].cells(), ["2026-02-03", "Credit applied CR-4", "", "$5.00", ""]);
        assert!(Statement::new(&data, 1, Some(1), "2026-02-01", "2026-02-28").items.is_empty());
    }

    #[test]
    fn correction_changes_the_balance_only_from_its_posting_date() {
        let mut data = Data::default();
        let original = invoice(1, "2026-01-01", 10_000);
        let mut revised = invoice(1, "2026-01-01", 7500);
        revised.customer = 2;
        data.invoices.push(revised.clone());
        data.ops.invoice_corrections.push(InvoiceCorrection {
            id: 10, invoice: 1, date: "2026-02-02".into(), before: original, after: revised,
            credit_memo: "CM-10".into(), replacement: "COR-10".into(),
            reason: String::new(), reversed_reference: "INV-1".into(), fund_adjustments: vec![],
        });
        assert_eq!(Statement::new(&data, 1, None, "2026-01-01", "2026-01-31").closing, 10_000);
        let prior = Statement::new(&data, 1, None, "2026-02-01", "2026-02-28");
        assert_eq!((prior.opening, prior.closing), (10_000, 0));
        let next = Statement::new(&data, 2, None, "2026-02-01", "2026-02-28");
        assert_eq!((next.opening, next.closing), (0, 7500));
        assert_eq!(next.items[0].date, "2026-02-02");
    }
}
