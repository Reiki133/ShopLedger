use crate::data::{Data, money, today};
use serde_json::{Value, json};

pub(crate) fn valid_kind(kind: &str) -> bool {
    !kind.is_empty()
        && kind.len() <= 128
        && kind
            .bytes()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == b'-')
}

pub(crate) fn view(data: &Data, kind: &str, query: &str, offset: usize) -> Option<Value> {
    let mut page = crate::mobile_directories::view(data, kind, query, offset)
        .or_else(|| crate::mobile_accounting::view(data, kind, query, offset))
        .or_else(|| crate::mobile_operations::view(data, kind, query, offset))
        .or_else(|| extra(data, kind, query, offset))?;
    if let Some(rows) = page.get_mut("rows").and_then(Value::as_array_mut) {
        rows.truncate(25);
        for row in rows {
            for (field, limit) in [("title", 200), ("detail", 3000)] {
                if let Some(text) = row.get(field).and_then(Value::as_str) {
                    row[field] = Value::String(text.chars().take(limit).collect());
                }
            }
            if row
                .get("target")
                .and_then(Value::as_str)
                .is_some_and(|target| !valid_kind(target))
            {
                row["target"] = Value::Null;
            }
        }
    }
    Some(page)
}

fn extra(data: &Data, kind: &str, query: &str, offset: usize) -> Option<Value> {
    let row = |title: &str, detail: String| json!({"title":title,"detail":detail});
    let (title, subtitle, rows) = if kind == "business-settings" {
        let mut rows = vec![
            row(
                "Company",
                format!(
                    "{}\n{}\n{}\n{}",
                    data.settings.shop,
                    data.settings.address,
                    data.settings.phone,
                    data.settings.email
                ),
            ),
            row(
                "Billing defaults",
                format!(
                    "Estimate validity: {} days\nCurrent tax rate: {:.2}%\nCash rounding: {}",
                    data.ops.estimate_valid_days,
                    data.tax_rate(&today()) as f64 / 100.,
                    if data.settings.cash_round {
                        "On"
                    } else {
                        "Off"
                    }
                ),
            ),
        ];
        for terms in &data.ops.payment_terms {
            rows.push(row(
                &terms.name,
                format!(
                    "Payment terms: {} days{}",
                    terms.net_days,
                    if terms.active { "" } else { " (inactive)" }
                ),
            ));
        }
        for message in &data.ops.invoice_messages {
            rows.push(row(&message.label, message.text.clone()));
        }
        (
            "Business settings".into(),
            "Read-only company and billing defaults. Host administration is not available remotely.",
            rows,
        )
    } else if let Some(id) = kind
        .strip_prefix("document-payments-")
        .and_then(|id| id.parse::<u64>().ok())
    {
        let invoice = data
            .invoices
            .iter()
            .find(|i| i.id == id && !data.is_estimate(i))?;
        let mut payments: Vec<_> = data.payments.iter().filter(|p| p.invoice == id).collect();
        payments.sort_by(|a, b| (&b.date, b.id).cmp(&(&a.date, a.id)));
        let rows = payments
            .into_iter()
            .map(|p| {
                row(
                    &p.method,
                    format!("{}\n{}\n{}", p.date, money(p.amount), p.reference),
                )
            })
            .collect();
        (
            format!("{} payments", invoice.number),
            "Recorded payments only. See document activity for other applications and adjustments.",
            rows,
        )
    } else if let Some(id) = kind
        .strip_prefix("document-activity-")
        .and_then(|id| id.parse::<u64>().ok())
    {
        let invoice = data.invoices.iter().find(|i| i.id == id)?;
        let mut events: Vec<_> = data
            .ops
            .invoice_events
            .iter()
            .filter(|e| e.invoice == id)
            .map(|e| (&e.time, &e.action, &e.reason, &e.snapshot))
            .collect();
        if data.is_estimate(invoice) {
            events.extend(
                data.ops
                    .estimate_events
                    .iter()
                    .filter(|e| e.estimate == id)
                    .map(|e| (&e.time, &e.action, &e.note, &e.snapshot)),
            );
        }
        events.sort_by(|a, b| a.0.cmp(b.0));
        let rows = events
            .into_iter()
            .rev()
            .map(|(time, action, reason, snapshot)| {
                row(
                    action,
                    format!("{time}\nSaved total: {}\n{reason}", money(snapshot.total())),
                )
            })
            .collect();
        (
            format!("{} activity", invoice.number),
            "Recorded document events and saved totals.",
            rows,
        )
    } else {
        return None;
    };
    let mut matches = rows
        .into_iter()
        .filter(|row| {
            query.is_empty()
                || ["title", "detail"].iter().any(|key| {
                    row[key]
                        .as_str()
                        .is_some_and(|text| text.to_lowercase().contains(query))
                })
        })
        .skip(offset);
    let rows: Vec<_> = matches.by_ref().take(25).collect();
    let next = matches.next().map(|_| offset + 25);
    Some(json!({"title":title,"subtitle":subtitle,"rows":rows,"next":next}))
}
