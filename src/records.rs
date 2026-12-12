use crate::data::*;
use serde_json::Value;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Target {
    Document(u64),
    Customer(u64),
    Vehicle(u64, usize),
    Expense(u64),
    Catalog(usize),
    Journal(usize),
    Stored(String, String),
}
#[derive(Clone)]
pub struct Record {
    pub kind: String,
    pub title: String,
    pub summary: String,
    pub text: String,
    pub value: Value,
    pub target: Target,
}
pub const CATEGORIES: &[&str] = &[
    "Invoices",
    "Estimates",
    "Customers & vehicles",
    "Purchases & suppliers",
    "Payments & customer funds",
    "Items & pricing",
    "Banking & journals",
    "Assets & renewals",
    "Tax & reports",
    "History & audit",
    "Company settings",
    "Other records",
];
pub fn category(record: &Record) -> &'static str {
    match &record.target {
        Target::Document(_) => {
            if record.kind == "Estimate" {
                "Estimates"
            } else {
                "Invoices"
            }
        }
        Target::Customer(_) | Target::Vehicle(..) => "Customers & vehicles",
        Target::Expense(_) => "Purchases & suppliers",
        Target::Catalog(_) => "Items & pricing",
        Target::Journal(_) => "Banking & journals",
        Target::Stored(group, _) => match group.as_str() {
            "payments"
            | "ops.credits"
            | "ops.credit_allocations"
            | "ops.deposits"
            | "ops.deposit_allocations"
            | "ops.refunds"
            | "ops.cash_rounding"
            | "ops.interest"
            | "ops.interest_payments" => "Payments & customer funds",
            "ops.vendors"
            | "ops.purchase_lines"
            | "ops.bill_payments"
            | "ops.vendor_credits"
            | "ops.vendor_allocations"
            | "ops.attachments" => "Purchases & suppliers",
            "prices" | "ops.packages" => "Items & pricing",
            "ops.accounts" | "ops.bank_rows" | "ops.reconciliations" => "Banking & journals",
            "ops.assets" | "ops.recurring" => "Assets & renewals",
            "ops.tax_returns" | "ops.tax_adjustments" | "ops.saved_reports" => "Tax & reports",
            "audit"
            | "ops.snapshots"
            | "ops.invoice_corrections"
            | "ops.estimate_events"
            | "ops.estimate_meta"
            | "ops.import_batches"
            | "ops.imported_openings"
            | "ops.opening_sources" => "History & audit",
            "settings" | "ops.document_style" | "ops.rates" | "ops.interest_rules" => {
                "Company settings"
            }
            _ => "Other records",
        },
    }
}
pub fn label(s: &str) -> String {
    s.replace('_', " ")
        .split_whitespace()
        .map(|word| {
            let mut c = word.chars();
            c.next()
                .map(|f| f.to_uppercase().collect::<String>() + c.as_str())
                .unwrap_or_default()
        })
        .collect::<Vec<_>>()
        .join(" ")
}
pub fn fields(value: &Value, prefix: &str, out: &mut Vec<(String, String)>) {
    match value {
        Value::Object(map) => {
            for (key, v) in map {
                let name = if prefix.is_empty() {
                    label(key)
                } else {
                    format!("{prefix} · {}", label(key))
                };
                if key == "logo" {
                    if v.as_array().map(|a| !a.is_empty()).unwrap_or(false) {
                        out.push((name, "Embedded company logo".into()));
                    }
                } else {
                    fields(v, &name, out);
                }
            }
        }
        Value::Array(values) => {
            for (n, v) in values.iter().enumerate() {
                fields(v, &format!("{prefix} · {}", n + 1), out);
            }
        }
        Value::Null => {}
        Value::String(s) if s.is_empty() => {}
        Value::String(s) => out.push((prefix.into(), s.clone())),
        Value::Number(n) => {
            let key = prefix.rsplit('·').next().unwrap_or(prefix).trim();
            let cash = [
                "Amount",
                "Net",
                "Hst",
                "Itc",
                "Tax",
                "Price",
                "Cost",
                "Residual",
                "Discount",
                "Opening",
                "Closing",
                "Paid",
                "Applied",
                "Refunded",
                "Actual",
                "Difference",
                "Target",
                "Revenue",
                "Added",
                "Deducted",
                "Instalments",
                "Rebates",
                "Prepaid net",
                "Prepaid hst",
                "Total",
            ]
            .iter()
            .any(|s| key.eq_ignore_ascii_case(s));
            out.push((
                prefix.into(),
                if cash {
                    n.as_i64()
                        .map(|n| format!("{} ({n} cents)", money(n)))
                        .unwrap_or(n.to_string())
                } else {
                    n.to_string()
                },
            ));
        }
        Value::Bool(v) => out.push((prefix.into(), if *v { "Yes" } else { "No" }.into())),
    }
}
pub fn matches(query: &str, text: &str) -> bool {
    if query.trim().is_empty() {
        return true;
    }
    let text = text.to_lowercase();
    query.split_whitespace().all(|word| {
        let word = word.to_lowercase();
        if !word.contains(['*', '?']) {
            let compact = |s: &str| {
                s.chars()
                    .filter(|c| c.is_alphanumeric())
                    .collect::<String>()
            };
            text.contains(&word)
                || (!compact(&word).is_empty() && compact(&text).contains(&compact(&word)))
        } else {
            let mut row = vec![false; text.chars().count() + 1];
            row[0] = true;
            let chars = text.chars().collect::<Vec<_>>();
            for ch in format!("*{word}*").chars() {
                let mut next = vec![false; row.len()];
                if ch == '*' {
                    next[0] = row[0];
                }
                for j in 1..=chars.len() {
                    next[j] = if ch == '*' {
                        row[j] || next[j - 1]
                    } else {
                        row[j - 1] && (ch == '?' || ch == chars[j - 1])
                    };
                }
                row = next;
            }
            row[chars.len()]
        }
    })
}
fn stored_key(group: &str, v: &Value, index: usize) -> String {
    if let Some(id) = v["id"].as_u64() {
        return format!("id:{id}");
    }
    let key = match group {
        "snapshots" | "interest_rules" | "estimate_meta" => "invoice",
        "saved_reports" | "accounts" => "name",
        "rates" => "date",
        _ => "",
    };
    if !key.is_empty() && !v[key].is_null() {
        return format!("{key}:{}", v[key]);
    }
    if group == "estimate_meta" {
        return format!("estimate:{}", v["estimate"]);
    }
    format!("index:{index}")
}
fn related(d: &Data, value: &Value) -> String {
    let mut names = vec![];
    if let Some(id) = value.get("invoice").and_then(Value::as_u64) {
        if let Some(i) = d.invoices.iter().find(|i| i.id == id) {
            names.push(format!(
                "{} {} {}",
                i.number,
                d.customer(i.customer),
                d.vehicle_name(i)
            ));
        }
    }
    if let Some(id) = value.get("customer").and_then(Value::as_u64) {
        names.push(d.customer(id));
    }
    if let Some(id) = value.get("expense").and_then(Value::as_u64) {
        if let Some(e) = d.expenses.iter().find(|e| e.id == id) {
            names.push(format!("EXP-{id} {}", e.vendor));
        }
    }
    names.join(" · ")
}
pub fn all(d: &Data) -> Vec<Record> {
    let root = serde_json::to_value(d).unwrap_or_default();
    let mut records = vec![];
    let mut add = |kind: String,
                   title: String,
                   summary: String,
                   value: Value,
                   target: Target,
                   extra: String| {
        let mut f = vec![];
        fields(&value, "", &mut f);
        let text = format!(
            "{kind} {title} {summary} {extra} {}",
            f.iter()
                .map(|(k, v)| format!("{k} {v}"))
                .collect::<Vec<_>>()
                .join(" ")
        );
        records.push(Record {
            kind,
            title,
            summary,
            text,
            value,
            target,
        });
    };
    for (group, values) in root.as_object().into_iter().flatten() {
        if group == "ops" || group == "settings" {
            continue;
        }
        if let Some(values) = values.as_array() {
            for (n, v) in values.iter().enumerate() {
                let id = v.get("id").and_then(Value::as_u64).unwrap_or(0);
                let (kind, title, target, extra) = match group.as_str() {
                    "invoices" => {
                        let Some(i) = d.invoices.get(n) else { continue };
                        (
                            if d.is_estimate(i) {
                                "Estimate"
                            } else {
                                "Invoice"
                            }
                            .into(),
                            i.number.clone(),
                            Target::Document(i.id),
                            format!(
                                "{} {} subtotal {} HST {} total {} {}",
                                d.customer(i.customer),
                                d.document_vehicles(i, true),
                                money(i.subtotal()),
                                money(i.hst()),
                                money(i.total()),
                                d.status(i)
                            ),
                        )
                    }
                    "customers" => (
                        "Customer".into(),
                        d.customer(id),
                        Target::Customer(id),
                        String::new(),
                    ),
                    "expenses" => (
                        "Purchase".into(),
                        format!("EXP-{id} · {}", v["vendor"].as_str().unwrap_or("")),
                        Target::Expense(id),
                        money(d.expenses[n].net + d.expenses[n].hst),
                    ),
                    "catalog" => (
                        "Item".into(),
                        v["name"].as_str().unwrap_or("Item").into(),
                        Target::Catalog(n),
                        String::new(),
                    ),
                    "journal" => (
                        "Journal transaction".into(),
                        v["reference"].as_str().unwrap_or("Entry").into(),
                        Target::Journal(n),
                        d.journal[n]
                            .splits
                            .iter()
                            .map(|(a, n)| format!("{a} {}", money(*n)))
                            .collect::<Vec<_>>()
                            .join(" "),
                    ),
                    "payments" => (
                        "Customer payment".into(),
                        format!("Payment {id}"),
                        Target::Stored(group.clone(), stored_key(group, v, n)),
                        related(d, v),
                    ),
                    "audit" => (
                        "Audit event".into(),
                        v["action"].as_str().unwrap_or("Audit event").into(),
                        Target::Stored(group.clone(), stored_key(group, v, n)),
                        String::new(),
                    ),
                    _ => (
                        label(group),
                        v["item"]
                            .as_str()
                            .or(v["name"].as_str())
                            .unwrap_or(group)
                            .into(),
                        Target::Stored(group.clone(), stored_key(group, v, n)),
                        related(d, v),
                    ),
                };
                let summary = [
                    v["date"].as_str(),
                    v["time"].as_str(),
                    v["memo"].as_str(),
                    v["category"].as_str(),
                    v["method"].as_str(),
                ]
                .into_iter()
                .flatten()
                .collect::<Vec<_>>()
                .join(" · ");
                add(kind, title, summary, v.clone(), target, extra);
                if group == "customers" {
                    if let Some(c) = d.customers.get(n) {
                        for (index, vehicle) in c.vehicles.iter().enumerate() {
                            add(
                                "Vehicle".into(),
                                vehicle.name.clone(),
                                c.name.clone(),
                                serde_json::to_value(vehicle).unwrap(),
                                Target::Vehicle(c.id, index),
                                c.name.clone(),
                            );
                        }
                    }
                }
            }
        }
    }
    if let Some(ops) = root["ops"].as_object() {
        for (group, values) in ops {
            if group == "allow_locked" {
                continue;
            }
            let values: Vec<Value> = if let Some(a) = values.as_array() {
                a.clone()
            } else if values.is_object() {
                vec![values.clone()]
            } else {
                continue;
            };
            for (n, v) in values.into_iter().enumerate() {
                if group == "invoice_corrections" {
                    let title = format!(
                        "{} · {}",
                        v["credit_memo"].as_str().unwrap_or("Correction"),
                        v["before"]["number"].as_str().unwrap_or("Invoice")
                    );
                    let summary = format!(
                        "{} · Replacement {}",
                        v["date"].as_str().unwrap_or_default(),
                        v["replacement"].as_str().unwrap_or_default()
                    );
                    let target = Target::Stored(format!("ops.{group}"), stored_key(group, &v, n));
                    let extra = related(d, &v);
                    add("Invoice correction".into(), title, summary, v, target, extra);
                    continue;
                }
                let id = v["id"].as_u64();
                let name = v["name"]
                    .as_str()
                    .or(v["reference"].as_str())
                    .or(v["vendor"].as_str())
                    .or(v["reason"].as_str())
                    .or(v["file"].as_str())
                    .or(v["description"].as_str())
                    .unwrap_or("");
                let kind = label(group);
                let title = format!(
                    "{}{}{}",
                    kind,
                    id.map(|id| format!(" #{id}")).unwrap_or_default(),
                    if name.is_empty() {
                        String::new()
                    } else {
                        format!(" · {name}")
                    }
                );
                let summary = [
                    v["date"].as_str(),
                    v["status"].as_str(),
                    v["account"].as_str(),
                ]
                .into_iter()
                .flatten()
                .collect::<Vec<_>>()
                .join(" · ");
                add(
                    kind,
                    title,
                    summary,
                    v.clone(),
                    Target::Stored(format!("ops.{group}"), stored_key(group, &v, n)),
                    related(d, &v),
                );
            }
        }
    }
    add(
        "Settings".into(),
        "Company settings".into(),
        d.settings.shop.clone(),
        root["settings"].clone(),
        Target::Stored("settings".into(), "settings".into()),
        String::new(),
    );
    let priority = |r: &Record| match r.kind.as_str() {
        "Invoice" | "Estimate" => 0,
        "Customer" => 1,
        "Vehicle" => 2,
        "Purchase" => 3,
        "Customer payment" => 4,
        "Vendors" => 5,
        "Item" => 6,
        "Journal transaction" => 7,
        "Audit event" => 99,
        _ => 8,
    };
    records.sort_by(|a, b| {
        priority(a)
            .cmp(&priority(b))
            .then_with(|| b.value["date"].as_str().cmp(&a.value["date"].as_str()))
    });
    records
}
pub fn source(d: &Data, index: usize) -> Option<Target> {
    let entry = d.journal.get(index)?;
    if let Some(correction) = d.invoice_correction_source(&entry.reference) {
        return Some(Target::Stored(
            "ops.invoice_corrections".into(), format!("id:{}", correction.id),
        ));
    }
    if let Some(i) = d.invoices.iter().find(|i| i.number == entry.reference) {
        return Some(Target::Document(i.id));
    }
    if let Some(id) = entry
        .reference
        .strip_prefix("EXP-")
        .and_then(|n| n.parse::<u64>().ok())
    {
        if d.expenses.iter().any(|e| e.id == id) {
            return Some(Target::Expense(id));
        }
    }
    for (prefix, group) in [
        ("DEP-ASSET-", "assets"),
        ("ASSET-", "assets"),
        ("DEP-", "deposits"),
        ("PRE-", "deposits"),
        ("CR-", "credits"),
        ("VCR-", "vendor_credits"),
        ("REF-", "refunds"),
        ("INT-", "interest"),
        ("BANK-", "bank_rows"),
        ("HST-ADJ-", "tax_adjustments"),
    ] {
        if let Some(id) = entry
            .reference
            .strip_prefix(prefix)
            .and_then(|n| n.parse::<u64>().ok())
        {
            let root = serde_json::to_value(&d.ops).ok()?;
            if let Some(index) = root[group]
                .as_array()?
                .iter()
                .position(|v| v["id"].as_u64() == Some(id))
            {
                return Some(Target::Stored(
                    format!("ops.{group}"),
                    stored_key(group, &root[group][index], index),
                ));
            }
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ops::*;
    #[test]
    fn search_covers_every_saved_collection_and_formats_money() {
        let mut d = Data::default();
        d.customers.push(Customer {
            id: 1,
            name: "Morgan Test".into(),
            phone: "(416) 555-0199".into(),
            vehicles: vec![Vehicle {
                name: "2020 Search Truck".into(),
                plate: "ABCD 123".into(),
                vin: "VIN-TARGET".into(),
                ..Default::default()
            }],
            ..Default::default()
        });
        d.ops.vendors.push(Vendor {
            id: 2,
            name: "Unique Supplier".into(),
            ..Default::default()
        });
        d.ops.assets.push(Asset {
            id: 3,
            name: "Alignment lift special".into(),
            cost: 155050,
            ..Default::default()
        });
        d.ops.bank_rows.push(BankRow {
            id: 4,
            description: "Bank memo distinct".into(),
            amount: -12550,
            ..Default::default()
        });
        d.journal.push(Entry {
            date: "2001-01-01".into(),
            journal: "General".into(),
            reference: "OLD-TRANSFER".into(),
            memo: "Old memo".into(),
            splits: vec![
                ("Bank account".into(), 12550),
                ("Owner contributions".into(), -12550),
            ],
        });
        d.audit.push(Audit {
            time: "2001-01-01 01:00:00".into(),
            action: "Special historical audit phrase".into(),
        });
        d.ops.recurring.push(Recurring {
            vendor: "Rental renewal unique".into(),
            ..Default::default()
        });
        d.settings.legal = "Exact settings phrase".into();
        let rows = all(&d);
        for (query, target) in [
            ("4165550199", Target::Customer(1)),
            ("ABCD123", Target::Vehicle(1, 0)),
            (
                "Unique Supplier",
                Target::Stored("ops.vendors".into(), "id:2".into()),
            ),
            (
                "1,550.50",
                Target::Stored("ops.assets".into(), "id:3".into()),
            ),
            (
                "Bank memo distinct",
                Target::Stored("ops.bank_rows".into(), "id:4".into()),
            ),
            (
                "historical audit",
                Target::Stored("audit".into(), "index:0".into()),
            ),
            (
                "Exact settings phrase",
                Target::Stored("settings".into(), "settings".into()),
            ),
        ] {
            assert!(
                rows.iter()
                    .any(|r| r.target == target && matches(query, &r.text)),
                "Missing {query}"
            );
        }
        assert!(matches(
            "b?nk *distinct",
            &rows
                .iter()
                .find(|r| r.target == Target::Stored("ops.bank_rows".into(), "id:4".into()))
                .unwrap()
                .text
        ));
        assert!(rows
            .iter()
            .any(|r| r.target == Target::Journal(0) && matches("2001 OLD-TRANSFER", &r.text)));
        // Every serialized collection is represented, not only invoice/customer tables.
        let value = serde_json::to_value(&d).unwrap();
        for (group, v) in value["ops"].as_object().unwrap() {
            if v.as_array().map(|a| !a.is_empty()).unwrap_or(false) {
                assert!(
                    rows.iter().any(
                        |r| matches!(&r.target,Target::Stored(g,_) if g==&format!("ops.{group}"))
                    ),
                    "Unindexed {group}"
                );
            }
        }
    }
    #[test]
    fn journal_sources_cover_purchases_credits_deposits_assets_and_manual_entries() {
        let mut d = Data::default();
        d.expenses.push(Expense {
            id: 2,
            vendor: "Parts supplier".into(),
            category: "Parts".into(),
            date: today(),
            due: today(),
            net: 10000,
            hst: 1300,
            claimable: 100,
            paid: false,
            memo: String::new(),
            voided: false, customer: None, vehicle: None, invoice: None,
        });
        d.ops.deposits.push(Deposit {
            id: 3,
            ..Default::default()
        });
        d.ops.credits.push(Credit {
            id: 4,
            ..Default::default()
        });
        d.ops.assets.push(Asset {
            id: 5,
            ..Default::default()
        });
        for reference in ["EXP-2", "DEP-3", "PRE-3", "CR-4", "DEP-ASSET-5", "MANUAL-6"] {
            d.journal.push(Entry {
                date: today(),
                journal: "General".into(),
                reference: reference.into(),
                memo: String::new(),
                splits: vec![],
            });
        }
        assert_eq!(source(&d, 0), Some(Target::Expense(2)));
        assert_eq!(
            source(&d, 1),
            Some(Target::Stored("ops.deposits".into(), "id:3".into()))
        );
        assert_eq!(source(&d, 2), source(&d, 1));
        assert_eq!(
            source(&d, 3),
            Some(Target::Stored("ops.credits".into(), "id:4".into()))
        );
        assert_eq!(
            source(&d, 4),
            Some(Target::Stored("ops.assets".into(), "id:5".into()))
        );
        assert_eq!(source(&d, 5), None); // It still opens its full journal entry.
    }
    #[test]
    fn mutable_quote_snapshot_positions_do_not_change_search_targets() {
        let mut d = Data::default();
        d.ops.snapshots = vec![
            PrintSnapshot {
                invoice: 7,
                ..Default::default()
            },
            PrintSnapshot {
                invoice: 8,
                ..Default::default()
            },
        ];
        let target = all(&d)
            .into_iter()
            .find(|r| {
                matches!(&r.target,Target::Stored(g,_) if g=="ops.snapshots")
                    && r.value["invoice"] == 8
            })
            .unwrap()
            .target;
        d.ops.snapshots.remove(0);
        assert!(all(&d)
            .iter()
            .any(|r| r.target == target && r.value["invoice"] == 8));
    }
}
