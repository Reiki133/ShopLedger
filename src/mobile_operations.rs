use crate::data::{Data, Invoice, money};
use crate::ui::reporting_ui::profit_summary;
use chrono::{Datelike, Days, Local, Months, NaiveDate};
use serde::Serialize;
use serde_json::{Value, json};
use std::cmp::Reverse;
use std::collections::BTreeMap;

const PAGE_SIZE: usize = 25;

#[derive(Serialize)]
struct Row {
    title: String,
    detail: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    target: Option<String>,
}

impl Row {
    fn new(title: impl Into<String>, detail: impl Into<String>) -> Self {
        Self {
            title: title.into(),
            detail: detail.into(),
            target: None,
        }
    }

    fn link(mut self, target: impl Into<String>) -> Self {
        self.target = Some(target.into());
        self
    }

    fn amount(title: impl Into<String>, cents: i64) -> Self {
        Self::new(title, money(cents))
    }
}

pub(crate) fn view(data: &Data, kind: &str, query: &str, offset: usize) -> Option<Value> {
    view_at(data, kind, query, offset, Local::now().date_naive())
}

fn view_at(data: &Data, kind: &str, query: &str, offset: usize, date: NaiveDate) -> Option<Value> {
    let today = date.to_string();
    let month_start = date.with_day(1)?.to_string();
    let (title, subtitle, rows) = match kind {
        "dashboard" => (
            "Overview",
            format!("Month to date: {month_start} to {today}"),
            dashboard(data, &month_start, &today),
        ),
        "employees" => (
            "Employees",
            format!("Month to date: {month_start} to {today}. Billed labour, not time worked."),
            employees(data, &month_start, &today),
        ),
        "billed-hours" | "unassigned-labour" => {
            let unassigned = kind == "unassigned-labour";
            (
                if unassigned {
                    "Unassigned labour"
                } else {
                    "Billed hours"
                },
                "Posted invoice labour across all dates. These are billed hours, not time worked."
                    .into(),
                billed_hours(data, unassigned),
            )
        }
        "operations" => (
            "Daily operations",
            "Read-only shop records. Imports, recovery and company management are desktop-only."
                .into(),
            vec![
                Row::new(
                    "Customer funds",
                    "Outstanding invoices, posted interest, available credits and deposits",
                )
                .link("customer-funds"),
                Row::new(
                    "Fixed assets",
                    "Acquisitions and posted depreciation periods",
                )
                .link("fixed-assets"),
                Row::new("Interest charges", "Recorded charges and proposals")
                    .link("interest-charges"),
                Row::new(
                    "Draft documents",
                    "Invoices and estimates not yet posted or issued",
                )
                .link("draft-documents"),
                Row::new(
                    "Open estimates",
                    "Active and accepted estimates without a linked invoice",
                )
                .link("open-estimates"),
            ],
        ),
        "customer-funds" => (
            "Customer funds",
            "Current subledger balances. Amount owed includes posted, unpaid interest.".into(),
            customer_funds(data),
        ),
        "fixed-assets" => (
            "Fixed assets",
            "Book depreciation records, not income-tax CCA.".into(),
            fixed_assets(data),
        ),
        "interest-charges" => (
            "Interest charges",
            "Existing proposals and charges only. No interest is calculated or posted here.".into(),
            interest_charges(data),
        ),
        "draft-documents" => (
            "Draft documents",
            "Draft invoices and estimates.".into(),
            document_queue(data, &today, true),
        ),
        "open-estimates" => (
            "Open estimates",
            format!("Active or accepted estimates on {today}."),
            document_queue(data, &today, false),
        ),
        "reports" => (
            "Reports",
            "Read-only financial reports and working papers.".into(),
            report_links(),
        ),
        "balance-sheet" => (
            "Balance sheet",
            format!("Posted ledger through {today}. Zero balances are omitted."),
            balance_sheet(data, &today),
        ),
        "trial-balance" => (
            "Trial balance",
            format!("Posted ledger through {today}. Zero balances are omitted."),
            trial_balance(data, &today),
        ),
        "cash-flow" => (
            "Cash flow",
            format!(
                "Month to date: {month_start} to {today}. Internal cash transfers net to zero."
            ),
            cash_flow(data, &month_start, &today),
        ),
        "customer-receipts" => (
            "Customer receipts",
            format!(
                "Month to date: {month_start} to {today}. Invoice payments and deposits received, before refunds. Interest receipts are not included."
            ),
            customer_receipts(data, &month_start, &today),
        ),
        "hst" | "hst-previous-quarter" => {
            let start = NaiveDate::from_ymd_opt(date.year(), (date.month0() / 3) * 3 + 1, 1)?;
            let previous = kind == "hst-previous-quarter";
            let (from, to) = if previous {
                (
                    start.checked_sub_months(Months::new(3))?,
                    start.checked_sub_days(Days::new(1))?,
                )
            } else {
                (start, date)
            };
            let label = if previous {
                "Previous calendar quarter"
            } else {
                "Calendar quarter to date"
            };
            (
                "GST/HST working paper",
                format!("{label}: {from} to {to}. Regular method. Not a filed return."),
                hst(data, &from.to_string(), &to.to_string(), previous),
            )
        }
        "hst-returns" => (
            "Saved GST/HST returns",
            "Saved snapshots, not confirmation of filing or payment.".into(),
            tax_returns(data),
        ),
        _ => {
            let (payables, suffix) = if let Some(s) = kind.strip_prefix("receivables-aging") {
                (false, s)
            } else {
                (true, kind.strip_prefix("payables-aging")?)
            };
            let bucket = if suffix.is_empty() {
                None
            } else {
                Some(
                    AGING
                        .iter()
                        .position(|(id, _)| Some(*id) == suffix.strip_prefix('-'))?,
                )
            };
            let (title, rows) = aging(data, date, payables, bucket);
            return Some(page(
                title,
                format!("Current unpaid balances. Aged by due date on {today}."),
                rows,
                query,
                offset,
            ));
        }
    };
    Some(page(title, subtitle, rows, query, offset))
}

fn page(
    title: impl Into<String>,
    subtitle: String,
    rows: Vec<Row>,
    query: &str,
    offset: usize,
) -> Value {
    let query = query.trim().to_lowercase();
    let mut matches = rows
        .into_iter()
        .filter(|row| {
            if query.is_empty() {
                return true;
            }
            let title = row.title.to_lowercase();
            let detail = row.detail.to_lowercase();
            query
                .split_whitespace()
                .all(|word| title.contains(word) || detail.contains(word))
        })
        .skip(offset);
    let rows: Vec<_> = matches.by_ref().take(PAGE_SIZE).collect();
    let mut page = json!({"title": title.into(), "subtitle": subtitle, "rows": rows});
    if matches.next().is_some() {
        page["next"] = json!(offset.saturating_add(PAGE_SIZE));
    }
    page
}

fn report_links() -> Vec<Row> {
    [
        (
            "Profit & Loss",
            "Posted income, costs and margins",
            "profit-loss",
        ),
        (
            "Receivables aging",
            "Open customer invoices grouped by days past due",
            "receivables-aging",
        ),
        (
            "Payables aging",
            "Open supplier bills grouped by days past due",
            "payables-aging",
        ),
        (
            "Balance sheet",
            "Assets, liabilities and equity through today",
            "balance-sheet",
        ),
        (
            "Trial balance",
            "Debit and credit balances through today",
            "trial-balance",
        ),
        (
            "Cash flow",
            "Posted cash and bank activity for the month to date",
            "cash-flow",
        ),
        (
            "Customer receipts",
            "Payments and deposits received this month by method",
            "customer-receipts",
        ),
        (
            "GST/HST working paper",
            "Current and previous calendar quarter",
            "hst",
        ),
        (
            "Saved GST/HST returns",
            "Saved return snapshots",
            "hst-returns",
        ),
    ]
    .into_iter()
    .map(|(title, detail, target)| Row::new(title, detail).link(target))
    .collect()
}

fn dashboard(data: &Data, from: &str, today: &str) -> Vec<Row> {
    let mut outstanding = 0;
    let mut overdue = 0;
    let mut open = 0;
    let mut drafts = 0;
    let mut estimates = 0;
    for inv in &data.invoices {
        let due = data.balance(inv);
        if due > 0 {
            outstanding += due;
            open += 1;
            if inv.due.as_str() < today && parse_date(&inv.due).is_some() {
                overdue += due;
            }
        }
        drafts += usize::from(inv.status == "Draft");
        estimates += usize::from(open_estimate(data, inv, today));
    }
    let payables = data
        .expenses
        .iter()
        .map(|bill| data.bill_balance(bill))
        .sum();
    let mut rows = vec![
        Row::new(
            "Outstanding invoices",
            format!(
                "{} across {open} open invoices\nPast due: {}",
                money(outstanding),
                money(overdue)
            ),
        )
        .link("receivables-aging"),
        Row::amount("Outstanding supplier bills", payables).link("payables-aging"),
        Row::amount("Revenue", data.revenue(from, today)).link("profit-loss"),
        Row::amount("Costs", data.costs(from, today)).link("profit-loss"),
    ];
    for row in profit_summary(data, from, today).rows {
        if [
            "Gross margin",
            "Operating margin",
            "Net profit",
            "Net margin",
        ]
        .contains(&row.label.as_str())
        {
            rows.push(Row::new(row.label, row.selected).link("profit-loss"));
        }
    }
    rows.extend([
        Row::new("Draft documents", drafts.to_string()).link("draft-documents"),
        Row::new("Open estimates", estimates.to_string()).link("open-estimates"),
        Row::new("Reports", "Financial statements and tax working papers").link("reports"),
    ]);
    rows
}

fn employees(data: &Data, from: &str, to: &str) -> Vec<Row> {
    let mut totals = data
        .ops
        .employees
        .iter()
        .map(|name| (name.trim(), 0_i64))
        .filter(|(name, _)| !name.is_empty())
        .collect::<BTreeMap<_, _>>();
    let mut unassigned = 0_i64;
    for invoice in
        labour_invoices(data).filter(|i| i.date.as_str() >= from && i.date.as_str() <= to)
    {
        for line in invoice
            .lines
            .iter()
            .filter(|line| line.category == "Labour")
        {
            let name = line.employee.trim();
            let hours = line.hours.saturating_mul(line.qty);
            let total = if name.is_empty() {
                &mut unassigned
            } else {
                totals.entry(name).or_default()
            };
            *total = total.saturating_add(hours);
        }
    }
    let mut rows = vec![
        Row::new(
            "Billed hours",
            "Find posted labour by employee, invoice or customer",
        )
        .link("billed-hours"),
        Row::new(
            "Unassigned labour",
            format!(
                "{} billed this month without an employee",
                hours(unassigned)
            ),
        )
        .link("unassigned-labour"),
    ];
    let mut roster: Vec<_> = totals.into_iter().collect();
    roster.sort_by_cached_key(|(name, _)| name.to_lowercase());
    rows.extend(
        roster
            .into_iter()
            .map(|(name, total)| Row::new(name, format!("{} billed this month", hours(total)))),
    );
    rows
}

fn hours(hundredths: i64) -> String {
    format!("{:.2} h", hundredths as f64 / 100.)
}

fn labour_invoices(data: &Data) -> impl Iterator<Item = &Invoice> {
    data.invoices.iter().filter(|i| i.status == "Posted")
}

fn billed_hours(data: &Data, unassigned_only: bool) -> Vec<Row> {
    let mut invoices: Vec<_> = labour_invoices(data).collect();
    invoices.sort_unstable_by_key(|i| Reverse((&i.date, i.id)));
    let mut rows = Vec::new();
    for invoice in invoices {
        let mut by_employee = BTreeMap::<_, (i64, usize)>::new();
        for line in invoice
            .lines
            .iter()
            .filter(|line| line.category == "Labour")
        {
            let name = line.employee.trim();
            if !unassigned_only || name.is_empty() {
                let total = by_employee.entry(name).or_default();
                total.0 = total.0.saturating_add(line.hours.saturating_mul(line.qty));
                total.1 += 1;
            }
        }
        for (name, (total, count)) in by_employee {
            let label = if name.is_empty() { "Unassigned" } else { name };
            rows.push(
                Row::new(
                    format!("{} / {label}", invoice.number),
                    format!(
                        "{} / {}\n{} billed across {count} labour line(s)",
                        invoice.date,
                        data.customer(invoice.customer),
                        hours(total),
                    ),
                )
                .link(format!("document-{}", invoice.id)),
            );
        }
    }
    rows
}

fn customer_funds(data: &Data) -> Vec<Row> {
    let mut rows: Vec<_> = data
        .customers
        .iter()
        .filter_map(|c| {
            let (due, credit, deposit) = (
                data.customer_due(c.id),
                data.customer_credit(c.id),
                data.customer_deposit(c.id),
            );
            (due != 0 || credit != 0 || deposit != 0).then(|| {
                Row::new(
                    &c.name,
                    format!(
                        "Owed: {}\nAvailable credit: {}\nAvailable deposits: {}",
                        money(due),
                        money(credit),
                        money(deposit),
                    ),
                )
            })
        })
        .collect();
    rows.sort_by_cached_key(|r| r.title.to_lowercase());
    rows
}

fn fixed_assets(data: &Data) -> Vec<Row> {
    let mut assets: Vec<_> = data.ops.assets.iter().collect();
    assets.sort_unstable_by_key(|a| Reverse((&a.date, a.id)));
    assets.into_iter().map(|a| Row::new(&a.name, format!(
        "Acquired {} / cost {}\nResidual {} / {} months useful life\n{} depreciation period(s) posted",
        a.date, money(a.cost), money(a.residual), a.months, a.posted_months.len(),
    ))).collect()
}

fn interest_charges(data: &Data) -> Vec<Row> {
    let mut charges: Vec<_> = data.ops.interest.iter().collect();
    charges.sort_unstable_by_key(|i| Reverse((&i.date, i.id)));
    let invoices: BTreeMap<_, _> = data.invoices.iter().map(|i| (i.id, i)).collect();
    charges
        .into_iter()
        .map(|i| {
            let row = Row::new(
                format!("INT-{} / {}", i.id, i.status),
                format!(
                    "{} / {} charged / {} paid",
                    i.date,
                    money(i.amount),
                    money(i.paid)
                ),
            );
            if let Some(invoice) = invoices.get(&i.invoice) {
                let detail = format!(
                    "{}\n{} / {}",
                    row.detail,
                    invoice.number,
                    data.customer(invoice.customer)
                );
                Row::new(row.title, detail).link(format!("document-{}", invoice.id))
            } else {
                row
            }
        })
        .collect()
}

fn open_estimate(data: &Data, i: &Invoice, as_of: &str) -> bool {
    i.date.as_str() <= as_of
        && matches!(i.status.as_str(), "Estimate" | "Accepted")
        && matches!(
            data.estimate_status(i, as_of).as_str(),
            "Estimate" | "Accepted"
        )
}

fn document_queue(data: &Data, today: &str, drafts: bool) -> Vec<Row> {
    let mut invoices: Vec<_> = data
        .invoices
        .iter()
        .filter(|i| {
            if drafts {
                i.status == "Draft"
            } else {
                open_estimate(data, i, today)
            }
        })
        .collect();
    invoices.sort_unstable_by_key(|i| Reverse((&i.date, i.id)));
    invoices
        .into_iter()
        .map(|i| {
            let status = if drafts {
                if data.is_estimate(i) {
                    "Estimate draft".into()
                } else {
                    "Invoice draft".into()
                }
            } else {
                format!("{} / valid until {}", i.status, data.estimate_expiry(i))
            };
            Row::new(
                format!("{} / {}", i.number, data.customer(i.customer)),
                format!("{} / {}\n{status}", i.date, money(i.total()),),
            )
            .link(format!("document-{}", i.id))
        })
        .collect()
}

const AGING: [(&str, &str); 6] = [
    ("current", "Current"),
    ("1-30", "1-30 days"),
    ("31-60", "31-60 days"),
    ("61-90", "61-90 days"),
    ("over-90", "Over 90 days"),
    ("unknown", "Unknown due date"),
];

fn parse_date(date: &str) -> Option<NaiveDate> {
    NaiveDate::parse_from_str(date, "%Y-%m-%d").ok()
}

fn aging_bucket(due: &str, as_of: NaiveDate) -> usize {
    match parse_date(due).map(|due| (as_of - due).num_days()) {
        Some(..=0) => 0,
        Some(1..=30) => 1,
        Some(31..=60) => 2,
        Some(61..=90) => 3,
        Some(_) => 4,
        None => 5,
    }
}

fn aging(
    data: &Data,
    as_of: NaiveDate,
    payables: bool,
    selected: Option<usize>,
) -> (String, Vec<Row>) {
    let (title, kind) = if payables {
        ("Payables aging", "payables-aging")
    } else {
        ("Receivables aging", "receivables-aging")
    };
    let mut items = Vec::new();
    if payables {
        for bill in &data.expenses {
            let balance = data.bill_balance(bill);
            if balance > 0 {
                items.push((bill.due.as_str(), bill.id, balance, bill.vendor.clone()));
            }
        }
    } else {
        for invoice in &data.invoices {
            let balance = data.balance(invoice);
            if balance > 0 {
                items.push((
                    invoice.due.as_str(),
                    invoice.id,
                    balance,
                    format!("{} / {}", invoice.number, data.customer(invoice.customer)),
                ));
            }
        }
    }
    if let Some(index) = selected {
        items.sort_unstable_by_key(|&(due, id, ..)| (due, id));
        let rows = items
            .into_iter()
            .filter(|(due, ..)| aging_bucket(due, as_of) == index)
            .map(|(due, id, balance, name)| {
                let title = if payables {
                    format!("EXP-{id} / {name}")
                } else {
                    name
                };
                let due = if parse_date(due).is_some() {
                    due
                } else {
                    "Unknown"
                };
                let prefix = if payables { "bill" } else { "document" };
                Row::new(title, format!("Due: {due}\nRemaining: {}", money(balance)))
                    .link(format!("{prefix}-{id}"))
            })
            .collect();
        (format!("{title}: {}", AGING[index].1), rows)
    } else {
        let mut totals = [(0_i64, 0_usize); AGING.len()];
        for (due, _, balance, _) in items {
            let sum = &mut totals[aging_bucket(due, as_of)];
            sum.0 += balance;
            sum.1 += 1;
        }
        let mut rows = vec![
            Row::amount("Total outstanding", totals.iter().map(|(n, _)| n).sum()),
            Row::amount("Total past due", totals[1..5].iter().map(|(n, _)| n).sum()),
        ];
        let unit = if payables { "bill(s)" } else { "invoice(s)" };
        rows.extend(
            AGING
                .into_iter()
                .zip(totals)
                .filter(|((id, _), (_, count))| *id != "unknown" || *count > 0)
                .map(|((id, label), (total, count))| {
                    Row::new(label, format!("{} across {count} {unit}", money(total)))
                        .link(format!("{kind}-{id}"))
                }),
        );
        (title.into(), rows)
    }
}

fn balance_sheet(data: &Data, to: &str) -> Vec<Row> {
    let i = data.trial_balance("0000", to);
    let mut groups = [Vec::new(), Vec::new(), Vec::new()];
    let mut totals = [0; 3];
    for (name, kind, balance) in i.into_iter().filter(|(_, _, n)| *n != 0) {
        let (index, balance) = match kind.as_str() {
            "Asset" | "Contra asset" => (0, balance),
            "Liability" => (1, -balance),
            "Equity" => (2, -balance),
            _ => continue,
        };
        totals[index] += balance;
        groups[index].push(Row::new(name, format!("{kind} / {}", money(balance))));
    }
    let profit = data.revenue("0000", to) - data.costs("0000", to);
    totals[2] += profit;
    let [assets, liabilities, equity] = totals;
    let mut rows = vec![
        Row::amount("Total assets", assets),
        Row::amount("Total liabilities", liabilities),
        Row::amount("Total equity", equity),
        Row::amount("Total liabilities and equity", liabilities + equity),
        Row::amount("Balance difference", assets - liabilities - equity),
        Row::amount("Accumulated profit / loss", profit),
    ];
    rows.extend(groups.into_iter().flatten());
    rows
}

fn trial_balance(data: &Data, to: &str) -> Vec<Row> {
    let mut debit = 0;
    let mut credit = 0;
    let accounts: Vec<_> = data
        .trial_balance("0000", to)
        .into_iter()
        .filter(|(_, _, n)| *n != 0)
        .map(|(name, kind, n)| {
            let direction = if n > 0 {
                debit += n;
                "Debit"
            } else {
                credit -= n;
                "Credit"
            };
            Row::new(name, format!("{kind}\n{direction}: {}", money(n.abs())))
        })
        .collect();
    let mut rows = vec![
        Row::amount("Total debits", debit),
        Row::amount("Total credits", credit),
        Row::amount("Difference", debit - credit),
    ];
    rows.extend(accounts);
    rows
}

fn cash_flow(data: &Data, from: &str, to: &str) -> Vec<Row> {
    let (operating, investing, financing) = data.cash_flow(from, to);
    vec![
        Row::amount("Net cash movement", operating + investing + financing),
        Row::amount("Operating", operating),
        Row::amount("Investing", investing),
        Row::amount("Financing", financing),
    ]
}

fn customer_receipts(data: &Data, from: &str, to: &str) -> Vec<Row> {
    let in_period = |date: &str| from <= date && date <= to;
    let mut methods = BTreeMap::<&str, i64>::new();
    for p in data.payments.iter().filter(|p| in_period(&p.date)) {
        *methods.entry(p.method.trim()).or_default() += data.received(p);
    }
    // Correction deposits reclassify existing funds without receiving cash.
    for p in data
        .ops
        .deposits
        .iter()
        .filter(|p| p.correction_invoice.is_none() && in_period(&p.date))
    {
        *methods.entry(p.method.trim()).or_default() += p.amount;
    }
    let mut rows = vec![Row::amount(
        "Total invoice payments and deposits received",
        methods.values().sum(),
    )];
    rows.extend(methods.into_iter().map(|(method, n)| {
        Row::amount(
            if method.is_empty() {
                "Unknown method"
            } else {
                method
            },
            n,
        )
    }));
    rows
}

fn hst(data: &Data, from: &str, to: &str, previous: bool) -> Vec<Row> {
    let r = data.tax_summary(from, to);
    let (_, _, unclassified) = data.hst_activity(from, to);
    let mut rows = vec![Row::amount(
        "109 / Net tax before instalments and rebates",
        r.net,
    )];
    if unclassified > 0 {
        rows.push(Row::new(
            "Unclassified HST postings",
            format!(
                "{unclassified} posting(s) need review and are excluded from source-journal totals."
            ),
        ));
    }
    rows.extend(
        [
            ("101 / Sales and other revenue", r.revenue),
            ("103 / GST/HST collected or collectible", r.hst),
            ("104 / Adjustments added", r.added),
            ("105 / Total GST/HST and adjustments", r.hst + r.added),
            ("106 / Eligible input tax credits", r.itc),
            ("107 / Adjustments deducted", r.deducted),
            (
                "108 / Input tax credits and adjustments",
                r.itc + r.deducted,
            ),
        ]
        .into_iter()
        .map(|(label, n)| Row::amount(label, n)),
    );
    rows.push(if previous {
        Row::new("Current quarter", "Review the calendar quarter to date").link("hst")
    } else {
        Row::new("Previous quarter", "Review the previous calendar quarter")
            .link("hst-previous-quarter")
    });
    rows.push(
        Row::new("Saved return snapshots", "Review previously saved figures").link("hst-returns"),
    );
    rows
}

fn tax_returns(data: &Data) -> Vec<Row> {
    let mut returns: Vec<_> = data.ops.tax_returns.iter().collect();
    returns.sort_unstable_by_key(|r| Reverse((&r.to, r.id)));
    returns
        .into_iter()
        .map(|r| {
            Row::new(
                format!("{} to {} / Return {}", r.from, r.to, r.id),
                format!(
                    "Saved {}{}\nNet tax: {}\nInstalments: {} / Rebates: {}",
                    r.filed_date,
                    r.amends
                        .map(|id| format!(" / Amends return {id}"))
                        .unwrap_or_default(),
                    money(r.net),
                    money(r.instalments),
                    money(r.rebates),
                ),
            )
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::data::{Entry, Expense, Line, Payment};
    use crate::ops::{BillPayment, CashRounding, Deposit};

    fn project(data: &Data, kind: &str, query: &str, offset: usize) -> Value {
        view_at(
            data,
            kind,
            query,
            offset,
            NaiveDate::from_ymd_opt(2026, 1, 20).unwrap(),
        )
        .unwrap()
    }

    fn amount(view: &Value, title: &str) -> String {
        view["rows"]
            .as_array()
            .unwrap()
            .iter()
            .find(|r| r["title"] == title)
            .unwrap()["detail"]
            .as_str()
            .unwrap()
            .into()
    }

    fn invoice(id: u64, due: &str, status: &str) -> Invoice {
        Invoice {
            id,
            number: format!("INV-{id}"),
            customer: 1,
            vehicle: 0,
            mileage: String::new(),
            date: "2026-01-01".into(),
            due: due.into(),
            lines: vec![Line {
                description: "Service".into(),
                category: "Labour".into(),
                qty: 2,
                price: 5000,
                taxable: false,
                hours: 125,
                employee: "Avery".into(),
                vehicle: None,
                service_package: None,
            }],
            discount: 0,
            rate: 0,
            note: String::new(),
            status: status.into(),
            imported: false,
            tax_override: None,
        }
    }

    #[test]
    fn search_precedes_pagination_and_has_no_empty_trailing_page() {
        let mut data = Data::default();
        for id in 1..=53 {
            let mut i = invoice(id, "2026-01-21", "Posted");
            if id % 2 == 0 {
                i.lines[0].employee = "Sam".into();
            }
            data.invoices.push(i);
        }
        let first = project(&data, "billed-hours", " AVery  unknown ", 0);
        let rows = first["rows"].as_array().unwrap();
        assert_eq!(rows.len(), 25);
        assert_eq!(rows[0]["target"], "document-53");
        assert_eq!(first["next"], 25);
        let last = project(&data, "billed-hours", "avery unknown", 25);
        assert_eq!(last["rows"].as_array().unwrap().len(), 2);
        assert_eq!(last["rows"][1]["target"], "document-1");
        assert!(last.get("next").is_none());
        assert!(
            project(&data, "billed-hours", "avery unknown", usize::MAX)["rows"]
                .as_array()
                .unwrap()
                .is_empty()
        );
        assert!(view(&data, "receivables-aging-bogus", "", 0).is_none());
    }

    #[test]
    fn employees_count_only_posted_labour_and_keep_unassigned_drilldown() {
        let mut data = Data::default();
        data.ops.employees = vec!["Avery".into(), "Sam".into()];
        data.ops.employee_profiles.insert("Avery".into(), crate::ops::EmployeeProfile {
            address: "123 Private Test Street".into(),
            ..Default::default()
        });
        let mut work = invoice(1, "2026-01-21", "Posted");
        let mut unassigned = work.lines[0].clone();
        unassigned.employee = " ".into();
        unassigned.hours = 50;
        let mut part = work.lines[0].clone();
        part.category = "Parts".into();
        work.lines.extend([unassigned, part]);
        data.invoices = vec![work, invoice(2, "2026-01-21", "Draft")];
        let roster = project(&data, "employees", "", 0);
        assert_eq!(amount(&roster, "Avery"), "2.50 h billed this month");
        assert_eq!(amount(&roster, "Sam"), "0.00 h billed this month");
        assert!(!roster.to_string().contains("123 Private Test Street"));
        let queue = project(&data, "unassigned-labour", "", 0);
        assert_eq!(queue["rows"].as_array().unwrap().len(), 1);
        assert_eq!(queue["rows"][0]["target"], "document-1");
        assert!(amount(&queue, "INV-1 / Unassigned").contains("1.00 h"));
    }

    #[test]
    fn aging_uses_remaining_balances_and_routes_to_the_right_records() {
        let mut data = Data::default();
        data.invoices = vec![
            invoice(1, "2025-12-21", "Posted"),
            invoice(2, "2026-01-20", "Posted"),
            invoice(3, "", "Posted"),
            invoice(4, "2025-12-20", "Draft"),
        ];
        data.payments.push(Payment {
            id: 10,
            invoice: 1,
            date: "2026-01-02".into(),
            method: "Debit".into(),
            amount: 2900,
            reference: String::new(),
        });
        data.expenses.push(Expense {
            id: 20,
            vendor: "Shop Supply".into(),
            category: "Supplies".into(),
            date: "2025-10-01".into(),
            due: "2025-10-21".into(),
            net: 5000,
            hst: 650,
            claimable: 100,
            paid: false,
            memo: String::new(),
            voided: false,
            customer: None,
            vehicle: None,
            invoice: None,
        });
        data.ops.bill_payments.push(BillPayment {
            id: 21,
            expense: 20,
            amount: 565,
            ..Default::default()
        });
        let view = project(&data, "receivables-aging", "", 0);
        assert_eq!(amount(&view, "Total outstanding"), "$271.00");
        assert_eq!(amount(&view, "Total past due"), "$71.00");
        assert_eq!(
            project(&data, "receivables-aging-1-30", "", 0)["rows"][0]["target"],
            "document-1"
        );
        assert_eq!(
            project(&data, "receivables-aging-unknown", "", 0)["rows"][0]["target"],
            "document-3"
        );
        let supplier = project(&data, "payables-aging-over-90", "", 0);
        assert_eq!(supplier["rows"][0]["target"], "bill-20");
        assert_eq!(
            amount(&supplier, "EXP-20 / Shop Supply"),
            "Due: 2025-10-21\nRemaining: $50.85"
        );
    }

    #[test]
    fn posted_statements_and_tax_working_paper_reuse_the_ledger() {
        let mut data = Data::default();
        let entry = |date: &str, journal: &str, splits: &[(&str, i64)]| Entry {
            date: date.into(),
            journal: journal.into(),
            reference: String::new(),
            memo: String::new(),
            splits: splits
                .iter()
                .map(|(account, n)| (account.to_string(), *n))
                .collect(),
        };
        data.journal = vec![
            entry(
                "2026-01-03",
                "Sales",
                &[
                    ("Bank account", 11_300),
                    ("Parts revenue", -10_000),
                    ("HST payable", -1300),
                ],
            ),
            entry(
                "2026-01-04",
                "Tax remittances",
                &[("HST payable", 1000), ("Bank account", -1000)],
            ),
            entry(
                "2026-01-05",
                "General",
                &[("HST payable", 100), ("Bank account", -100)],
            ),
            entry(
                "2026-02-01",
                "Sales",
                &[
                    ("Bank account", 11_300),
                    ("Parts revenue", -10_000),
                    ("HST payable", -1300),
                ],
            ),
        ];
        let sheet = project(&data, "balance-sheet", "", 0);
        assert_eq!(amount(&sheet, "Total assets"), "$102.00");
        assert_eq!(amount(&sheet, "Total liabilities"), "$2.00");
        assert_eq!(amount(&sheet, "Accumulated profit / loss"), "$100.00");
        assert_eq!(amount(&sheet, "Balance difference"), "$0.00");
        assert_eq!(
            amount(&project(&data, "trial-balance", "", 0), "Difference"),
            "$0.00"
        );
        assert_eq!(
            amount(&project(&data, "cash-flow", "", 0), "Net cash movement"),
            "$102.00"
        );
        let tax = project(&data, "hst", "", 0);
        assert_eq!(
            amount(&tax, "109 / Net tax before instalments and rebates"),
            "$13.00"
        );
        assert!(amount(&tax, "Unclassified HST postings").starts_with("1 posting"));
        assert!(
            project(&data, "hst-previous-quarter", "", 0)["subtitle"]
                .as_str()
                .unwrap()
                .contains("2025-10-01 to 2025-12-31")
        );
        let overview = project(&data, "dashboard", "", 0);
        assert_eq!(amount(&overview, "Revenue"), "$100.00");
        assert_eq!(amount(&overview, "Net profit"), "$100.00");
    }

    #[test]
    fn receipts_use_actual_cash_and_exclude_reclassifications() {
        let mut data = Data::default();
        data.payments.push(Payment {
            id: 1,
            invoice: 1,
            date: "2026-01-10".into(),
            method: "Cash".into(),
            amount: 704,
            reference: String::new(),
        });
        data.ops.cash_rounding.push(CashRounding {
            payment: 1,
            actual: 705,
            difference: 1,
        });
        data.ops.deposits.extend([
            Deposit {
                date: "2026-01-10".into(),
                method: "E-transfer".into(),
                amount: 200,
                ..Default::default()
            },
            Deposit {
                date: "2026-01-11".into(),
                method: "Cash".into(),
                correction_invoice: Some(1),
                amount: 300,
                ..Default::default()
            },
        ]);
        assert_eq!(
            amount(
                &project(&data, "customer-receipts", "", 0),
                "Total invoice payments and deposits received"
            ),
            "$9.05"
        );
    }
}
