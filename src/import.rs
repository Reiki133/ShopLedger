use crate::{data::*, ops::*};
use std::collections::BTreeMap;
#[derive(Clone, Default)]
pub struct CsvTable {
    pub headers: Vec<String>,
    pub rows: Vec<Vec<String>>,
}
/// RFC 4180-style quoted fields, escaped quotes, CRLF, embedded newlines, and UTF-8 BOM.
pub fn parse_csv(text: &str) -> Result<CsvTable, String> {
    let text = text.trim_start_matches('\u{feff}');
    let mut rows = vec![];
    let mut row = vec![];
    let mut value = String::new();
    let mut quoted = false;
    let mut ended = false;
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        if quoted {
            if c == '"' {
                if chars.peek() == Some(&'"') {
                    chars.next();
                    value.push('"')
                } else {
                    quoted = false;
                    ended = true
                }
            } else {
                value.push(c)
            }
        } else {
            match c {
                '"' if value.is_empty() && !ended => quoted = true,
                ',' => {
                    row.push(std::mem::take(&mut value));
                    ended = false
                }
                '\n' => {
                    row.push(std::mem::take(&mut value));
                    if row.iter().any(|s| !s.trim().is_empty()) {
                        rows.push(std::mem::take(&mut row));
                    } else {
                        row.clear()
                    }
                    ended = false
                }
                '\r' if chars.peek() == Some(&'\n') => {}
                c if ended && !c.is_whitespace() => {
                    return Err("Unexpected text after a quoted CSV field".into())
                }
                c => value.push(c),
            }
        }
    }
    if quoted {
        return Err("CSV ends inside a quoted field".into());
    }
    if !value.is_empty() || !row.is_empty() {
        row.push(value);
        if row.iter().any(|s| !s.trim().is_empty()) {
            rows.push(row)
        }
    }
    if rows.is_empty() {
        return Err("The file has no header row".into());
    }
    let headers = rows.remove(0);
    if headers.len() < 2 {
        return Err("Expected comma-separated columns and a header row".into());
    }
    for (k, r) in rows.iter().enumerate() {
        if r.len() != headers.len() {
            return Err(format!(
                "CSV row {} has {} columns; expected {}",
                k + 2,
                r.len(),
                headers.len()
            ));
        }
    }
    Ok(CsvTable { headers, rows })
}
pub type Mapping = BTreeMap<String, usize>;
pub fn suggested(table: &CsvTable) -> Mapping {
    let aliases = [
        (
            "name",
            vec![
                "name",
                "display name",
                "customer",
                "customer name",
                "vendor",
                "supplier",
                "company",
            ],
        ),
        ("email", vec!["email", "email address"]),
        ("phone", vec!["phone", "phone number"]),
        ("address", vec!["address", "billing address", "street"]),
        (
            "vehicle",
            vec!["vehicle", "vehicle name", "year make model"],
        ),
        ("vin", vec!["vin"]),
        ("plate", vec!["plate", "license plate"]),
        ("mileage", vec!["mileage", "odometer"]),
        (
            "number",
            vec!["invoice no", "invoice number", "invoice", "num", "number"],
        ),
        ("date", vec!["date", "invoice date", "transaction date"]),
        ("due", vec!["due date", "due"]),
        ("net", vec!["net", "subtotal", "amount before tax"]),
        ("tax", vec!["tax", "hst", "tax amount", "sales tax"]),
        ("total", vec!["total", "amount", "gross"]),
        ("balance", vec!["balance", "open balance", "amount due"]),
        ("memo", vec!["memo", "description", "notes"]),
        ("price", vec!["sales price", "price", "rate", "unit price"]),
        ("cost", vec!["cost", "purchase cost"]),
        ("category", vec!["category", "type", "account type"]),
        ("account", vec!["account", "account name"]),
        ("method", vec!["payment method", "method"]),
        ("debit", vec!["debit", "withdrawals"]),
        ("credit", vec!["credit", "deposits"]),
    ];
    let mut m = Mapping::new();
    for (key, names) in aliases {
        if let Some(i) = table
            .headers
            .iter()
            .position(|h| names.contains(&h.trim().to_lowercase().trim_end_matches('.')))
        {
            m.insert(key.into(), i);
        }
    }
    m
}
fn cell<'a>(r: &'a [String], m: &Mapping, key: &str) -> &'a str {
    m.get(key)
        .and_then(|i| r.get(*i))
        .map(|s| s.trim())
        .unwrap_or("")
}
fn amount(r: &[String], m: &Mapping, key: &str) -> Result<i64, String> {
    let s = cell(r, m, key);
    if s.is_empty() {
        Ok(0)
    } else {
        let clean = s.trim();
        if clean.starts_with('(') && clean.ends_with(')') {
            Ok(-cents(&clean[1..clean.len() - 1])?)
        } else {
            cents(clean)
        }
    }
}
pub fn csv_date(s: &str, format: &str) -> Result<String, String> {
    chrono::NaiveDate::parse_from_str(s, format)
        .map(|d| d.to_string())
        .map_err(|_| format!("Date {s:?} does not match the selected date format"))
}
fn customer_for(
    d: &mut Data,
    name: &str,
    email: &str,
    vehicle: &str,
    vin: &str,
    plate: &str,
) -> Result<(u64, usize), String> {
    if name.is_empty() {
        return Err("Missing customer name".into());
    }
    let id = if let Some(c) = d
        .customers
        .iter()
        .find(|c| c.name.eq_ignore_ascii_case(name))
    {
        c.id
    } else {
        let id = d.id();
        d.customers.push(Customer {
            id,
            name: name.into(),
            email: email.into(),
            ..Default::default()
        });
        id
    };
    let c = d.customers.iter_mut().find(|c| c.id == id).unwrap();
    let name = if vehicle.is_empty() {
        "Imported vehicle — needs confirmation"
    } else {
        vehicle
    };
    let index = if let Some(k) = c.vehicles.iter().position(|v| {
        (!vin.is_empty() && v.vin == vin)
            || (!plate.is_empty() && v.plate == plate)
            || (v.name == name && vin.is_empty() && plate.is_empty())
    }) {
        k
    } else {
        c.vehicles.push(Vehicle {
            name: name.into(),
            vin: vin.into(),
            plate: plate.into(),
            mileage: String::new(),
        });
        c.vehicles.len() - 1
    };
    Ok((id, index))
}
#[derive(Clone, Default)]
pub struct ImportResult {
    pub added: usize,
    pub skipped: usize,
    pub warnings: Vec<String>,
    pub row_errors: Vec<String>,
}
fn batch_fingerprint(t: &CsvTable, kind: &str, cutoff: &str) -> String {
    let canonical = format!("{kind}|{cutoff}|{:?}|{:?}", t.headers, t.rows);
    let mut fingerprint = 14695981039346656037u64;
    for b in canonical.bytes() {
        fingerprint ^= b as u64;
        fingerprint = fingerprint.wrapping_mul(1099511628211);
    }
    format!("{kind}:{fingerprint:016x}")
}
pub fn preview_import_rows(
    d: &Data,
    t: &CsvTable,
    m: &Mapping,
    kind: &str,
    cutoff: &str,
    date_format: &str,
    bank: &str,
) -> Result<ImportResult, String> {
    if !date_valid(cutoff) {
        return Err("Enter a valid cutoff date".into());
    }
    let batch = batch_fingerprint(t, kind, cutoff);
    if d.ops.import_batches.contains(&batch) {
        return Err(
            "This exact import batch has already been committed; it will not be posted twice"
                .into(),
        );
    }
    let mut projected = d.clone();
    let mut outcome = ImportResult::default();
    for (index, row) in t.rows.iter().enumerate() {
        let mut candidate = projected.clone();
        let row_table = CsvTable {
            headers: t.headers.clone(),
            rows: vec![row.clone()],
        };
        match import_rows_unchecked(
            &mut candidate,
            &row_table,
            m,
            kind,
            cutoff,
            date_format,
            bank,
        ) {
            Ok(result) => {
                candidate.ops.import_batches.pop();
                projected = candidate;
                outcome.added += result.added;
                outcome.skipped += result.skipped;
                outcome.warnings.extend(result.warnings.into_iter().map(|warning| {
                    warning.replacen("Row 2:", &format!("Row {}:", index + 2), 1)
                }));
            }
            Err(error) => {
                let message = error
                    .split_once(": ")
                    .map(|(_, message)| message)
                    .unwrap_or(&error);
                outcome
                    .row_errors
                    .push(format!("Row {}: {message}", index + 2));
            }
        }
    }
    Ok(outcome)
}
pub fn import_rows(
    d: &mut Data,
    t: &CsvTable,
    m: &Mapping,
    kind: &str,
    cutoff: &str,
    date_format: &str,
    bank: &str,
) -> Result<ImportResult, String> {
    let preview = preview_import_rows(d, t, m, kind, cutoff, date_format, bank)?;
    if !preview.row_errors.is_empty() {
        let mut details = preview.row_errors;
        details.extend(preview.warnings);
        return Err(format!(
            "Preview found issues: {} rows can be added, {} duplicates skipped.\n{}",
            preview.added,
            preview.skipped,
            details.join("\n")
        ));
    }
    import_rows_unchecked(d, t, m, kind, cutoff, date_format, bank)
}
fn import_rows_unchecked(
    d: &mut Data,
    t: &CsvTable,
    m: &Mapping,
    kind: &str,
    cutoff: &str,
    date_format: &str,
    bank: &str,
) -> Result<ImportResult, String> {
    let batch = batch_fingerprint(t, kind, cutoff);
    if d.ops.import_batches.contains(&batch) {
        return Err(
            "This exact import batch has already been committed; it will not be posted twice"
                .into(),
        );
    }
    let mut outcome = ImportResult::default();
    if !date_valid(cutoff) {
        return Err("Enter a valid cutoff date".into());
    }
    let mut banks: Vec<BankRow> = vec![];
    for (index, r) in t.rows.iter().enumerate() {
        let process = (|| -> Result<(), String> {
            match kind {
                "Customers" => {
                    let name = cell(r, m, "name");
                    if name.is_empty() {
                        return Err("Map the customer name column".into());
                    }
                    let exists = d
                        .customers
                        .iter()
                        .any(|c| c.name.eq_ignore_ascii_case(name));
                    let (id, k) = customer_for(
                        d,
                        name,
                        cell(r, m, "email"),
                        cell(r, m, "vehicle"),
                        cell(r, m, "vin"),
                        cell(r, m, "plate"),
                    )?;
                    let c = d.customers.iter_mut().find(|c| c.id == id).unwrap();
                    if !exists {
                        c.phone = cell(r, m, "phone").into();
                        c.address = cell(r, m, "address").into();
                    }
                    if let Some(v) = c.vehicles.get_mut(k) {
                        if !cell(r, m, "mileage").is_empty() {
                            v.mileage = cell(r, m, "mileage").into()
                        }
                    }
                    if exists {
                        outcome.skipped += 1
                    } else {
                        outcome.added += 1
                    }
                    if cell(r, m, "vehicle").is_empty() {
                        outcome.warnings.push(format!("Row {}: vehicle details need confirmation; original text retained in history.",index+2))
                    }
                }
                "Items" => {
                    let name = cell(r, m, "name");
                    if name.is_empty() {
                        return Err("Map the item name column".into());
                    }
                    if d.catalog.iter().any(|i| i.name.eq_ignore_ascii_case(name)) {
                        outcome.skipped += 1;
                        return Ok(());
                    }
                    let price = amount(r, m, "price")?;
                    let cost = amount(r, m, "cost")?;
                    if price < 0 || cost < 0 {
                        return Err("Prices and costs cannot be negative".into());
                    }
                    let cat = cell(r, m, "category");
                    d.catalog.push(Item {
                        name: name.into(),
                        category: if cat.to_lowercase().contains("labour")
                            || cat.to_lowercase().contains("labor")
                        {
                            "Labour"
                        } else {
                            "Parts"
                        }
                        .into(),
                        price,
                        cost,
                        hours: 0,
                        taxable: true,
                    });
                    outcome.added += 1;
                    outcome.warnings.push(format!(
                        "Row {}: imported item defaults to taxable; review tax treatment.",
                        index + 2
                    ));
                }
                "Accounts" => {
                    let name = if cell(r, m, "account").is_empty() {
                        cell(r, m, "name")
                    } else {
                        cell(r, m, "account")
                    };
                    if name.is_empty() {
                        return Err("Map an account name column".into());
                    }
                    if d.ops.accounts.iter().any(|a| a.name == name) {
                        outcome.skipped += 1;
                        return Ok(());
                    }
                    let category = cell(r, m, "category").to_lowercase();
                    let (kind, cash) = if category.contains("bank") || category == "cash" {
                        ("Asset", true)
                    } else if category.contains("asset") {
                        ("Asset", false)
                    } else if category.contains("liability")
                        || category.contains("credit card")
                        || category.contains("payable")
                    {
                        ("Liability", false)
                    } else if category.contains("equity") {
                        ("Equity", false)
                    } else if category.contains("income") || category.contains("revenue") {
                        ("Revenue", false)
                    } else if category.contains("expense") || category.contains("cost of goods") {
                        ("Expense", false)
                    } else {
                        return Err("Account type must identify an asset, liability, equity, income, expense, or bank account".into());
                    };
                    d.ops.accounts.push(Account {
                        name: name.into(),
                        kind: kind.into(),
                        cash,
                        active: true,
                        reporting_class: if kind == "Revenue" {
                            "Revenue".into()
                        } else if kind == "Expense" {
                            "SG&A".into()
                        } else {
                            "Other".into()
                        },
                        sales_category: String::new(),
                    });
                    outcome.added += 1;
                }
                "Historical invoices" => {
                    let number = cell(r, m, "number");
                    if number.is_empty() {
                        return Err(
                            "Map invoice number, customer, date, and net/tax or total columns"
                                .into(),
                        );
                    }
                    let date = csv_date(cell(r, m, "date"), date_format)?;
                    if date.as_str() >= cutoff {
                        return Err("Historical invoices must be before the cutoff. Import an opening receivable separately for any unpaid balance.".into());
                    }
                    let net = if m.contains_key("net") {
                        amount(r, m, "net")?
                    } else {
                        amount(r, m, "total")? - amount(r, m, "tax")?
                    };
                    let hst = amount(r, m, "tax")?;
                    if net < 0 || hst < 0 {
                        return Err(
                            "Import credit notes through a separate reviewed migration".into()
                        );
                    }
                    if let Some(old) = d.invoices.iter().find(|i| i.number == number) {
                        if old.imported && old.subtotal() == net && old.hst() == hst {
                            outcome.skipped += 1;
                            return Ok(());
                        }
                        return Err("Invoice number already exists with different content; use one summary row per invoice".into());
                    }
                    let (customer, vehicle) = customer_for(
                        d,
                        cell(r, m, "name"),
                        cell(r, m, "email"),
                        cell(r, m, "vehicle"),
                        cell(r, m, "vin"),
                        cell(r, m, "plate"),
                    )?;
                    let id = d.id();
                    let memo = cell(r, m, "memo");
                    d.invoices.push(Invoice {
                        id,
                        number: number.into(),
                        customer,
                        vehicle,
                        mileage: cell(r, m, "mileage").into(),
                        date: date.clone(),
                        due: date,
                        lines: vec![Line {
                            description: if memo.is_empty() {
                                "Imported service history"
                            } else {
                                memo
                            }
                            .into(),
                            category: "History".into(),
                            qty: 1,
                            price: net,
                            taxable: hst > 0,
                            hours: 0,
                            employee: String::new(),
                            vehicle: None,
                            service_package: None,
                        }],
                        discount: 0,
                        rate: 1300,
                        note: memo.into(),
                        status: "History".into(),
                        imported: true,
                        tax_override: Some(hst),
                    });
                    outcome.added += 1;
                    if cell(r, m, "vehicle").is_empty() {
                        outcome.warnings.push(format!(
                            "Invoice {number}: original memo retained; vehicle needs confirmation"
                        ));
                    }
                }
                "Opening receivables" => {
                    let (customer, _) = customer_for(
                        d,
                        cell(r, m, "name"),
                        cell(r, m, "email"),
                        cell(r, m, "vehicle"),
                        cell(r, m, "vin"),
                        cell(r, m, "plate"),
                    )?;
                    let value = if m.contains_key("balance") {
                        amount(r, m, "balance")?
                    } else {
                        amount(r, m, "total")?
                    };
                    d.opening_customer(customer, value, cutoff, cell(r, m, "memo"))?;
                    outcome.added += 1;
                }
                "Opening payables" => {
                    let vendor = cell(r, m, "name");
                    let value = if m.contains_key("balance") {
                        amount(r, m, "balance")?
                    } else {
                        amount(r, m, "total")?
                    };
                    if vendor.is_empty() || value <= 0 {
                        return Err("Map vendor name and positive opening balance".into());
                    }
                    let id = d.id();
                    d.source_post(
                        "Opening balances",
                        cutoff,
                        &format!("OPEN-AP-{id}"),
                        vendor,
                        vec![
                            ("Opening balance equity".into(), value),
                            ("Accounts payable".into(), -value),
                        ],
                    )?;
                    d.expenses.push(Expense {
                        id,
                        vendor: vendor.into(),
                        category: "Opening balance equity".into(),
                        date: cutoff.into(),
                        due: cutoff.into(),
                        net: value,
                        hst: 0,
                        claimable: 0,
                        paid: false,
                        memo: "Imported opening payable".into(),
                        voided: false, customer: None, vehicle: None, invoice: None,
                    });
                    outcome.added += 1;
                }
                "Payments" => {
                    let number = cell(r, m, "number");
                    let i = d
                        .invoices
                        .iter()
                        .find(|i| {
                            (i.number == number
                                || d.ops
                                    .opening_sources
                                    .iter()
                                    .any(|(source, id)| source == number && *id == i.id))
                                && i.status == "Posted"
                        })
                        .ok_or(
                            "Payment invoice number must match a posted opening/current invoice",
                        )?
                        .clone();
                    let date = csv_date(cell(r, m, "date"), date_format)?;
                    if date.as_str() < cutoff {
                        return Err("Payments before cutoff belong in historical exports, not the new live ledger".into());
                    }
                    let value = amount(r, m, "total")?;
                    let method = if cell(r, m, "method").is_empty() {
                        "E-transfer"
                    } else {
                        cell(r, m, "method")
                    };
                    let reference = cell(r, m, "memo");
                    if d.payments.iter().any(|p| {
                        p.invoice == i.id
                            && p.date == date
                            && p.amount == value
                            && p.reference == reference
                    }) {
                        outcome.skipped += 1;
                        return Ok(());
                    }
                    d.receive(i.id, value, method, bank, &date, reference)?;
                    outcome.added += 1;
                }
                "Bank transactions" => {
                    let date = csv_date(cell(r, m, "date"), date_format)?;
                    let amount = if m.contains_key("total") {
                        amount(r, m, "total")?
                    } else {
                        amount(r, m, "credit")? - amount(r, m, "debit")?
                    };
                    let description = cell(r, m, "memo").to_string();
                    let occurrence = banks
                        .iter()
                        .filter(|row| {
                            row.date == date
                                && row.amount == amount
                                && row.description == description
                        })
                        .count()
                        + 1;
                    let fingerprint = format!("{}|{}|{}|{}", date, amount, description, occurrence);
                    banks.push(BankRow {
                        id: 0,
                        account: bank.into(),
                        date,
                        description,
                        amount,
                        fingerprint,
                        matched: None,
                    });
                }
                _ => return Err("Choose an import type".into()),
            }
            Ok(())
        })();
        if let Err(e) = process {
            return Err(format!("Row {}: {e}", index + 2));
        }
    }
    if kind == "Bank transactions" {
        outcome.added = d.import_bank(banks)?;
        outcome.skipped = t.rows.len() - outcome.added;
    }
    d.normalize();
    d.ops.import_batches.push(batch);
    d.log(format!(
        "CSV import · {kind} · {} added · {} skipped",
        outcome.added, outcome.skipped
    ));
    Ok(outcome)
}
