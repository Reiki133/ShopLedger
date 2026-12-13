use crate::{
    data::{money, today, Customer, Data, Invoice, Vehicle},
    ops::{Recurring, Vendor},
    statement::Statement,
};
use serde::Serialize;
use serde_json::{json, Value};
use std::{collections::HashSet, str::FromStr};

const PAGE_SIZE: usize = 25;

#[derive(Serialize)]
struct Row {
    title: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    detail: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    target: Option<String>,
}

impl Row {
    fn new(title: impl Into<String>, detail: String) -> Self {
        Self {
            title: title.into(),
            detail,
            target: None,
        }
    }

    fn link(mut self, target: String) -> Self {
        self.target = Some(target);
        self
    }
}

fn page(
    title: &str,
    subtitle: Option<String>,
    rows: impl IntoIterator<Item = Row>,
    query: &str,
    offset: usize,
) -> Value {
    let query = query.trim().to_lowercase();
    let mut rows: Vec<_> = rows
        .into_iter()
        .filter(|row| {
            query.is_empty()
                || row.title.to_lowercase().contains(&query)
                || row.detail.to_lowercase().contains(&query)
        })
        .skip(offset)
        .take(PAGE_SIZE + 1)
        .collect();
    let has_more = rows.len() > PAGE_SIZE;
    rows.truncate(PAGE_SIZE);
    let mut result = json!({"title": title, "rows": rows});
    if let Some(subtitle) = subtitle {
        result["subtitle"] = json!(subtitle);
    }
    if has_more {
        result["next"] = json!(offset.saturating_add(PAGE_SIZE));
    }
    result
}

fn number<T: FromStr>(part: &str) -> Option<T> {
    if !part.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    part.parse().ok()
}

pub(crate) fn view(data: &Data, kind: &str, query: &str, offset: usize) -> Option<Value> {
    let customer = |part: &str| {
        let id = number::<u64>(part)?;
        data.customers.iter().find(|c| c.id == id)
    };
    let supplier = |part: &str| {
        let id = number::<u64>(part)?;
        data.ops.vendors.iter().find(|v| v.id == id)
    };
    Some(match kind.split('-').collect::<Vec<_>>().as_slice() {
        ["customers"] => page("Customers", None, customers(data), query, offset),
        ["customer", id] => {
            let c = customer(id)?;
            page(
                &c.name,
                Some("Customer".into()),
                customer_card(data, c),
                query,
                offset,
            )
        }
        ["customer", "history", id] => {
            let c = customer(id)?;
            page(
                "Document history",
                Some(c.name.clone()),
                history(data, c.id, None),
                query,
                offset,
            )
        }
        ["customer", "statement", id] => {
            let c = customer(id)?;
            let to = today();
            let from = format!("{}-01", &to[..7]);
            let statement = Statement::new(data, c.id, None, &from, &to);
            let subtitle = format!("{} | {} to {}", c.name, statement.from, statement.to);
            page(
                "Customer statement",
                Some(subtitle),
                statement_rows(statement),
                "",
                offset,
            )
        }
        ["vehicles"] => page("Vehicles", None, vehicles(data), query, offset),
        ["vehicle", id, index] => {
            let c = customer(id)?;
            let index = number::<usize>(index)?;
            let v = c.vehicles.get(index)?;
            let profile =
                Row::new("Vehicle details", vehicle_detail(v)).link(format!("customer-{}", c.id));
            page(
                vehicle_title(v),
                Some(c.name.clone()),
                std::iter::once(profile).chain(history(data, c.id, Some(index))),
                query,
                offset,
            )
        }
        ["suppliers"] => page("Suppliers", None, suppliers(data), query, offset),
        ["supplier", id] => {
            let v = supplier(id)?;
            page(
                &v.name,
                Some("Supplier".into()),
                supplier_card(data, v),
                query,
                offset,
            )
        }
        ["supplier", "activity", id] => {
            let v = supplier(id)?;
            page(
                "Supplier activity",
                Some(v.name.clone()),
                supplier_activity(data, v),
                query,
                offset,
            )
        }
        ["recurring", "bills"] => page(
            "Recurring bills",
            None,
            recurring(data, None),
            query,
            offset,
        ),
        ["supplier", "recurring", id] => {
            let v = supplier(id)?;
            page(
                "Recurring bills",
                Some(v.name.clone()),
                recurring(data, Some(&v.name)),
                query,
                offset,
            )
        }
        ["items"] => page("Items and packages", None, items(data), query, offset),
        ["package", id] => {
            let id = number::<u64>(id)?;
            let package = data.ops.packages.iter().find(|p| p.id == id)?;
            let rows = package.lines.iter().map(|line| {
                Row::new(
                    &line.description,
                    format!(
                        "{}\n{} x {} = {} before tax\n{}",
                        line.category,
                        line.qty,
                        money(line.price),
                        money(line.net()),
                        tax_label(line.taxable)
                    ),
                )
            });
            page(
                &package.name,
                Some(package_target(package.target)),
                rows,
                query,
                offset,
            )
        }
        _ => return None,
    })
}

fn fields<const N: usize>(entries: [(&str, &str); N]) -> String {
    entries
        .into_iter()
        .filter_map(|(label, value)| {
            let value = value.trim();
            (!value.is_empty()).then(|| format!("{label}: {value}"))
        })
        .collect::<Vec<_>>()
        .join("\n")
}

fn by_title(mut rows: Vec<Row>) -> Vec<Row> {
    rows.sort_by_cached_key(|row| row.title.to_lowercase());
    rows
}

fn vehicle_title(vehicle: &Vehicle) -> &str {
    if vehicle.name.trim().is_empty() {
        "Unnamed vehicle"
    } else {
        &vehicle.name
    }
}

fn vehicle_detail(v: &Vehicle) -> String {
    fields([
        ("Plate", &v.plate),
        ("VIN", &v.vin),
        ("Mileage", &v.mileage),
    ])
}

fn vehicle_row(c: &Customer, index: usize, v: &Vehicle, show_owner: bool) -> Row {
    let mut detail = vehicle_detail(v);
    if show_owner {
        detail = [fields([("Customer", &c.name)]), detail]
            .into_iter()
            .filter(|s| !s.is_empty())
            .collect::<Vec<_>>()
            .join("\n");
    }
    Row::new(vehicle_title(v), detail).link(format!("vehicle-{}-{index}", c.id))
}

fn vehicles(data: &Data) -> Vec<Row> {
    by_title(
        data.customers
            .iter()
            .flat_map(|c| {
                c.vehicles
                    .iter()
                    .enumerate()
                    .map(move |(index, v)| vehicle_row(c, index, v, true))
            })
            .collect(),
    )
}

fn customers(data: &Data) -> Vec<Row> {
    by_title(
        data.customers
            .iter()
            .map(|c| {
                let count = c.vehicles.len();
                Row::new(
                    &c.name,
                    fields([
                        ("Phone", &c.phone),
                        ("Email", &c.email),
                        ("Vehicles", &count.to_string()),
                    ]),
                )
                .link(format!("customer-{}", c.id))
            })
            .collect(),
    )
}

fn customer_card(data: &Data, c: &Customer) -> Vec<Row> {
    let terms = data.payment_terms(c.payment_terms_id.or(data.ops.default_customer_terms_id));
    let mut rows = vec![
        Row::new(
            "Contact",
            fields([
                ("Phone", &c.phone),
                ("Email", &c.email),
                ("Address", &c.address),
                ("Payment terms", terms.map_or("", |t| t.name.as_str())),
            ]),
        ),
        Row::new("Document history", "Invoices and estimates".into())
            .link(format!("customer-history-{}", c.id)),
        Row::new("Customer statement", "Current month through today".into())
            .link(format!("customer-statement-{}", c.id)),
    ];
    rows.extend(
        c.vehicles
            .iter()
            .enumerate()
            .map(|(index, v)| vehicle_row(c, index, v, false)),
    );
    rows
}

fn history(data: &Data, customer: u64, vehicle: Option<usize>) -> impl Iterator<Item = Row> + '_ {
    let applies = move |i: &Invoice| {
        vehicle.is_none_or(|v| {
            if i.lines.is_empty() {
                i.vehicle == v
            } else {
                i.lines.iter().any(|l| i.effective_vehicle(l) == v)
            }
        })
    };
    let mut documents: Vec<_> = data
        .invoices
        .iter()
        .filter(|i| i.customer == customer && applies(i))
        .collect();
    documents.sort_by(|a, b| {
        b.date
            .cmp(&a.date)
            .then_with(|| b.number.cmp(&a.number))
            .then_with(|| b.id.cmp(&a.id))
    });
    documents.into_iter().map(move |i| {
        let kind = if data.is_estimate(i) {
            "Estimate"
        } else {
            "Invoice"
        };
        let total = vehicle.map_or_else(|| i.total(), |v| i.vehicle_total(v));
        let total_label = if vehicle.is_some() {
            "Vehicle total"
        } else {
            "Total"
        };
        let names = if vehicle.is_none() {
            data.document_vehicles(i, false)
        } else {
            String::new()
        };
        let mut detail = fields([
            ("Date", &i.date),
            ("Status", &data.status(i)),
            (total_label, &money(total)),
            ("Vehicles", &names),
        ]);
        if let Some(v) = vehicle {
            let mut descriptions = i
                .lines
                .iter()
                .filter(|l| i.effective_vehicle(l) == v)
                .map(|l| l.description.trim())
                .filter(|s| !s.is_empty());
            for description in descriptions.by_ref().take(5) {
                detail.push('\n');
                detail.extend(description.chars().take(200));
            }
            if descriptions.next().is_some() {
                detail.push_str("\nOpen document for more lines");
            }
        }
        Row::new(format!("{kind} {}", i.number), detail).link(format!("document-{}", i.id))
    })
}

fn statement_rows(statement: Statement) -> impl Iterator<Item = Row> {
    let summary = Row::new(
        "Statement summary",
        format!(
            "Period: {} to {}\nOpening balance: {}\nClosing balance: {}\n{}",
            statement.from,
            statement.to,
            money(statement.opening),
            money(statement.closing),
            crate::statement::ACTIVITY_NOTES.join("\n"),
        ),
    );
    std::iter::once(summary).chain(statement.items.into_iter().map(|item| {
        let [date, title, charge, applied, remaining] = item.summary_cells();
        let mut detail = format!("{date}\nOriginal amount: {charge}\nPayments / credits: {applied}\nBalance due: {remaining}");
        for a in item.applications {
            detail.push_str(&format!("\n{} | {} | {}", a.date, a.description, money(a.amount)));
        }
        Row::new(title, detail)
    }))
}

fn suppliers(data: &Data) -> Vec<Row> {
    by_title(
        data.ops
            .vendors
            .iter()
            .map(|v| {
                Row::new(
                    &v.name,
                    fields([
                        ("Phone", &v.phone),
                        ("Email", &v.email),
                        ("Category", &v.category),
                    ]),
                )
                .link(format!("supplier-{}", v.id))
            })
            .collect(),
    )
}

fn supplier_card(data: &Data, v: &Vendor) -> Vec<Row> {
    let terms = data.payment_terms(v.payment_terms_id.or(data.ops.default_vendor_terms_id));
    let balance = data
        .expenses
        .iter()
        .filter(|e| e.vendor == v.name)
        .map(|e| data.bill_balance(e))
        .fold(0_i64, i64::saturating_add);
    let credits = data
        .ops
        .vendor_credits
        .iter()
        .filter(|c| c.vendor == v.name)
        .map(|c| data.vendor_credit_available(c.id))
        .fold(0_i64, i64::saturating_add);
    vec![
        Row::new(
            "Contact",
            fields([
                ("Phone", &v.phone),
                ("Email", &v.email),
                ("Address", &v.address),
                ("Category", &v.category),
                ("Payment terms", terms.map_or("", |t| t.name.as_str())),
            ]),
        ),
        Row::new(
            "Account",
            format!(
                "Bills owing: {}\nCredits available: {}",
                money(balance),
                money(credits)
            ),
        ),
        Row::new(
            "Supplier activity",
            "Bills, payments and supplier credits".into(),
        )
        .link(format!("supplier-activity-{}", v.id)),
        Row::new("Recurring bills", String::new()).link(format!("supplier-recurring-{}", v.id)),
    ]
}

fn supplier_activity<'a>(data: &'a Data, v: &Vendor) -> impl Iterator<Item = Row> + 'a {
    // Bills and recurring templates use the supplier name, not its directory ID.
    let bills: Vec<_> = data
        .expenses
        .iter()
        .filter(|e| e.vendor == v.name)
        .collect();
    let bill_ids: HashSet<_> = bills.iter().map(|e| e.id).collect();
    let as_of = today();
    let mut activity: Vec<_> = bills
        .into_iter()
        .map(|e| {
            let balance = data.bill_balance(e);
            let status = if e.voided {
                "Voided"
            } else if e.paid {
                "Paid"
            } else if balance == 0 {
                "Settled"
            } else if !e.due.is_empty() && e.due < as_of {
                "Overdue"
            } else {
                "Open"
            };
            (
                &e.date,
                Row::new(
                    format!("Bill EXP-{}", e.id),
                    fields([
                        ("Date", &e.date),
                        ("Due", &e.due),
                        ("Memo", &e.memo),
                        ("Category", &e.category),
                        ("Total", &money(e.net.saturating_add(e.hst))),
                        ("Owing", &money(balance)),
                        ("Status", status),
                    ]),
                )
                .link(format!("bill-{}", e.id)),
            )
        })
        .collect();
    activity.extend(
        data.ops
            .bill_payments
            .iter()
            .filter(|p| bill_ids.contains(&p.expense))
            .map(|p| {
                (
                    &p.date,
                    Row::new(
                        format!("Payment for EXP-{}", p.expense),
                        format!("{}\nAmount: {}", p.date, money(p.amount)),
                    )
                    .link(format!("bill-{}", p.expense)),
                )
            }),
    );
    activity.extend(
        data.ops
            .vendor_credits
            .iter()
            .filter(|c| c.vendor == v.name)
            .map(|c| {
                let mut row = Row::new(
                    format!("Supplier credit VCR-{}", c.id),
                    fields([
                        ("Date", &c.date),
                        ("Reason", &c.reason),
                        ("Total", &money(c.net.saturating_add(c.hst))),
                        ("Available", &money(data.vendor_credit_available(c.id))),
                        ("Refunded", &money(c.refunded)),
                    ]),
                );
                if bill_ids.contains(&c.expense) {
                    row = row.link(format!("bill-{}", c.expense));
                }
                (&c.date, row)
            }),
    );
    activity.extend(
        data.ops
            .vendor_allocations
            .iter()
            .filter(|a| bill_ids.contains(&a.invoice))
            .map(|a| {
                let action = if a.amount < 0 { "released" } else { "applied" };
                (
                    &a.date,
                    Row::new(
                        format!("Credit VCR-{} {action}", a.source),
                        format!(
                            "{}\nBill: EXP-{}\nAmount: {}",
                            a.date,
                            a.invoice,
                            money(a.amount)
                        ),
                    )
                    .link(format!("bill-{}", a.invoice)),
                )
            }),
    );
    activity.sort_by(|a, b| b.0.cmp(a.0));
    activity.into_iter().map(|(_, row)| row)
}

fn recurring<'a>(data: &'a Data, vendor: Option<&str>) -> impl Iterator<Item = Row> + 'a {
    let mut templates: Vec<_> = data
        .ops
        .recurring
        .iter()
        .filter(|r| vendor.is_none_or(|name| r.vendor == name))
        .collect();
    templates.sort_by(|a, b| a.next_date.cmp(&b.next_date).then_with(|| a.id.cmp(&b.id)));
    templates.into_iter().map(move |r| recurring_row(data, r))
}

fn recurring_row(data: &Data, r: &Recurring) -> Row {
    let status = if !r.enabled {
        "Disabled"
    } else if r.automatic {
        "Automatic"
    } else {
        "Manual"
    };
    Row::new(
        &r.vendor,
        fields([
            ("Account", &r.category),
            ("Status", status),
            ("Next bill", &r.next_date),
            ("Interval", &format!("{} month(s)", r.months)),
            ("Renewal", &r.renewal),
            ("Total", &money(r.net.saturating_add(r.hst))),
            ("Customer", &data.linked_customer_name(r.customer)),
            ("Vehicle", &data.linked_vehicle_name(r.customer, r.vehicle)),
        ]),
    )
}

fn tax_label(taxable: bool) -> &'static str {
    if taxable {
        "Taxable"
    } else {
        "Not taxable"
    }
}

fn package_target(target: i64) -> String {
    format!("Target including tax: {}", money(target))
}

fn items(data: &Data) -> Vec<Row> {
    let catalog = data.catalog.iter().map(|i| {
        let hours = (i.hours != 0)
            .then(|| format!("{:.2}", i.hours as f64 / 100.0))
            .unwrap_or_default();
        Row::new(
            &i.name,
            fields([
                ("Category", &i.category),
                ("Price before tax", &money(i.price)),
                ("Cost", &money(i.cost)),
                ("Hours", &hours),
                ("Tax", tax_label(i.taxable)),
            ]),
        )
    });
    let packages = data.ops.packages.iter().map(|p| {
        Row::new(
            &p.name,
            format!("Service package\n{}", package_target(p.target)),
        )
        .link(format!("package-{}", p.id))
    });
    by_title(catalog.chain(packages).collect())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        data::{Expense, Item, Line, Payment},
        ops::{Allocation, BillPayment, Package, VendorCredit},
    };

    fn line(description: &str, price: i64, vehicle: Option<usize>) -> Line {
        Line {
            description: description.into(),
            category: "Labour".into(),
            qty: 1,
            price,
            taxable: false,
            hours: 0,
            employee: "private-test-name".into(),
            vehicle,
            service_package: None,
        }
    }

    fn invoice(id: u64, date: &str, status: &str, lines: Vec<Line>) -> Invoice {
        Invoice {
            id,
            number: format!("DOC-{id}"),
            customer: 1,
            vehicle: 0,
            mileage: String::new(),
            date: date.into(),
            due: date.into(),
            lines,
            discount: 0,
            rate: 0,
            note: String::new(),
            status: status.into(),
            imported: false,
            tax_override: None,
        }
    }

    fn get(data: &Data, kind: &str) -> Value {
        view(data, kind, "", 0).unwrap()
    }

    #[test]
    fn customer_search_and_pagination_filter_before_offset() {
        let mut data = Data::default();
        data.customers = (1..=31)
            .rev()
            .map(|id| Customer {
                id,
                name: format!("Customer {id:02}"),
                email: if id == 3 {
                    "other@example.test".into()
                } else {
                    "shopper@example.test".into()
                },
                ..Customer::default()
            })
            .collect();
        let first = view(&data, "customers", " SHOPPER ", 0).unwrap();
        assert_eq!(first["next"], 25);
        assert_eq!(first["rows"].as_array().unwrap().len(), 25);
        assert_eq!(first["rows"][0]["target"], "customer-1");
        assert_eq!(first["rows"][2]["target"], "customer-4");
        let last = view(&data, "customers", "shopper", 25).unwrap();
        assert_eq!(last["rows"].as_array().unwrap().len(), 5);
        assert_eq!(last["rows"][0]["target"], "customer-27");
        assert!(last.get("next").is_none());
        assert_eq!(
            view(&data, "customers", "", usize::MAX).unwrap()["rows"],
            json!([])
        );
        for kind in [
            "Customers",
            "customer-+1",
            "customer-1-extra",
            "customer-100",
            "vehicle-1-0",
        ] {
            assert!(view(&data, kind, "", 0).is_none(), "{kind}");
        }
    }

    #[test]
    fn vehicle_history_follows_line_assignment_and_shares_totals() {
        let mut data = Data::default();
        data.customers.push(Customer {
            id: 1,
            name: "Owner".into(),
            vehicles: vec![
                Vehicle {
                    name: "Truck".into(),
                    ..Vehicle::default()
                },
                Vehicle {
                    name: "Van".into(),
                    plate: "V123".into(),
                    ..Vehicle::default()
                },
            ],
            ..Customer::default()
        });
        data.invoices.push(invoice(
            8,
            "2026-01-01",
            "Posted",
            vec![
                line("Truck work", 5000, None),
                line("Van service", 2000, Some(1)),
            ],
        ));
        data.invoices.push(invoice(
            9,
            "2026-02-01",
            "Estimate",
            vec![line("Only on van", 1000, Some(1))],
        ));
        assert_eq!(get(&data, "customer-1")["rows"][4]["target"], "vehicle-1-1");
        assert_eq!(
            view(&data, "vehicles", "v123", 0).unwrap()["rows"][0]["target"],
            "vehicle-1-1"
        );
        let van = get(&data, "vehicle-1-1");
        assert_eq!(van["rows"][1]["target"], "document-9");
        let details = van["rows"][2]["detail"].as_str().unwrap();
        assert!(details.contains("Vehicle total: $20.00\nVan service"));
        assert!(!details.contains("Truck work"));
        assert!(!details.contains("private-test-name"));
        let truck = get(&data, "vehicle-1-0");
        assert_eq!(truck["rows"].as_array().unwrap().len(), 2);
        assert_eq!(truck["rows"][1]["target"], "document-8");
        assert_eq!(
            get(&data, "customer-history-1")["rows"]
                .as_array()
                .unwrap()
                .len(),
            2
        );
    }

    #[test]
    fn statement_displays_dated_applications_but_not_future_payments() {
        let mut data = Data::default();
        data.invoices.push(invoice(
            4,
            "2026-01-10",
            "Posted",
            vec![line("Service", 10000, None)],
        ));
        data.invoices.push(invoice(
            7,
            "2026-02-10",
            "Draft",
            vec![line("Draft", 9000, None)],
        ));
        for (id, date, amount) in [
            (5, "2026-01-15", 1000),
            (6, "2026-02-10", 2000),
            (8, "2026-02-20", 3000),
        ] {
            data.payments.push(Payment {
                id,
                invoice: 4,
                date: date.into(),
                method: "Cash".into(),
                amount,
                reference: String::new(),
            });
        }
        let statement = Statement::new(&data, 1, None, "2026-02-01", "2026-02-12");
        let value = page("Statement", None, statement_rows(statement), "", 0);
        let rows = value["rows"].as_array().unwrap();
        assert_eq!(rows.len(), 2);
        assert!(rows[0]["detail"]
            .as_str()
            .unwrap()
            .contains("Opening balance: $90.00\nClosing balance: $70.00"));
        let detail = rows[1]["detail"].as_str().unwrap();
        assert!(detail.contains("2026-02-10 | Payment (Cash) | $20.00"));
        assert!(!detail.contains("2026-02-20"));
    }

    #[test]
    fn supplier_activity_uses_linked_records_and_recurring_is_supplier_scoped() {
        let mut data = Data::default();
        data.ops.vendors.push(Vendor {
            id: 1,
            name: "Supplier".into(),
            ..Vendor::default()
        });
        for (id, vendor) in [(10, "Supplier"), (11, "Supplier Two")] {
            data.expenses.push(Expense {
                id,
                vendor: vendor.into(),
                category: "Parts".into(),
                date: "2026-01-01".into(),
                due: "2026-02-01".into(),
                net: 10000,
                hst: 0,
                claimable: 0,
                paid: false,
                memo: String::new(),
                voided: false,
                customer: None,
                vehicle: None,
                invoice: None,
            });
            data.ops.bill_payments.push(BillPayment {
                expense: id,
                date: "2026-01-02".into(),
                amount: 2500,
                ..BillPayment::default()
            });
            data.ops.recurring.push(Recurring {
                id,
                vendor: vendor.into(),
                months: 1,
                enabled: true,
                ..Recurring::default()
            });
        }
        data.ops.vendor_credits.push(VendorCredit {
            id: 12,
            vendor: "Supplier".into(),
            date: "2026-01-03".into(),
            net: 2000,
            ..VendorCredit::default()
        });
        data.ops.vendor_allocations.push(Allocation {
            source: 12,
            invoice: 10,
            amount: 1000,
            date: "2026-01-04".into(),
            ..Allocation::default()
        });
        data.log("Supplier unrelated internal audit line");
        let card = get(&data, "supplier-1");
        assert_eq!(
            card["rows"][1]["detail"],
            "Bills owing: $65.00\nCredits available: $10.00"
        );
        let activity = get(&data, "supplier-activity-1");
        let rows = activity["rows"].as_array().unwrap();
        assert_eq!(rows.len(), 4);
        assert_eq!(rows[0]["title"], "Credit VCR-12 applied");
        assert_eq!(rows[0]["target"], "bill-10");
        assert!(rows[1].get("target").is_none());
        assert_eq!(
            get(&data, "supplier-recurring-1")["rows"]
                .as_array()
                .unwrap()
                .len(),
            1
        );
        assert_eq!(
            get(&data, "recurring-bills")["rows"]
                .as_array()
                .unwrap()
                .len(),
            2
        );
    }

    #[test]
    fn catalog_lists_packages_and_keeps_only_allowed_line_fields() {
        let mut data = Data::default();
        data.catalog.push(Item {
            name: "Filter".into(),
            category: "Parts".into(),
            price: 2000,
            cost: 1000,
            hours: 0,
            taxable: true,
        });
        data.ops.packages.push(Package {
            id: 1,
            name: "Oil change".into(),
            target: 5000,
            lines: vec![line("Replace oil", 2000, None)],
        });
        let rows = get(&data, "items")["rows"].as_array().unwrap().clone();
        assert_eq!(rows.len(), 2);
        assert_eq!(rows[1]["target"], "package-1");
        let package = get(&data, "package-1");
        assert_eq!(package["subtitle"], "Target including tax: $50.00");
        assert_eq!(package["rows"][0]["title"], "Replace oil");
        assert!(!package.to_string().contains("private-test-name"));
    }
}
