use crate::data::{money, today, Data, Entry};
use crate::ops::{Account, BankRow, Reconciliation};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::{cmp::Reverse, collections::BTreeMap};

const PAGE_SIZE: usize = 25;

pub(crate) fn view(data: &Data, kind: &str, query: &str, offset: usize) -> Option<Value> {
    let query: Vec<_> = query.split_whitespace().map(str::to_lowercase).collect();
    let query = &query[..];
    match kind {
        "banking" => Some(banking(data, query, offset)),
        "accounts" => Some(accounts(data, query, offset)),
        "journals" => Some(journals(data, query, offset)),
        "ledger" => Some(ledger(data, None, query, offset)),
        _ => {
            if let Some(key) = kind.strip_prefix("account-ledger-") {
                let names = data.ops.accounts.iter().map(|a| a.name.as_str()).chain(
                    data.journal
                        .iter()
                        .flat_map(|e| e.splits.iter().map(|s| s.0.as_str())),
                );
                let name = names
                    .into_iter()
                    .find(|name| account_key(name) == key)
                    .or_else(|| {
                        bank_accounts(data)
                            .into_keys()
                            .find(|name| account_key(name) == key)
                    })?;
                return Some(ledger(data, Some(name), query, offset));
            }
            if let Some(key) = kind.strip_prefix("journal-entry-") {
                let (index, checksum) = key.split_once('-')?;
                let index = index.parse::<usize>().ok()?;
                let entry = data.journal.get(index)?;
                if entry_key(entry) != checksum {
                    return None;
                }
                return Some(journal_entry(data, entry, query, offset));
            }
            let (route, key) = ["bank-account-", "bank-statements-", "bank-reconciliations-"]
                .into_iter()
                .find_map(|route| kind.strip_prefix(route).map(|key| (route, key)))?;
            let name = bank_accounts(data)
                .into_keys()
                .find(|name| account_key(name) == key)?;
            let bank = BankView::new(data, name);
            Some(match route {
                "bank-account-" => bank.summary(query, offset),
                "bank-statements-" => bank.statements(query, offset),
                _ => bank.history(query, offset),
            })
        }
    }
}

struct Row<'a> {
    title: String,
    detail: String,
    target: Option<String>,
    entry: Option<(usize, &'a Entry)>,
}

impl<'a> Row<'a> {
    fn new(title: impl Into<String>, detail: impl Into<String>) -> Self {
        Self {
            title: title.into(),
            detail: detail.into(),
            target: None,
            entry: None,
        }
    }

    fn link(mut self, target: impl Into<String>) -> Self {
        self.target = Some(target.into());
        self
    }

    fn entry(mut self, index: usize, entry: &'a Entry) -> Self {
        self.entry = Some((index, entry));
        self
    }

    fn json(self) -> Value {
        let mut row = json!({"title": self.title});
        if !self.detail.is_empty() {
            row["detail"] = json!(self.detail);
        }
        if let Some(target) = self.target.or_else(|| {
            self.entry
                .map(|(index, entry)| format!("journal-entry-{index}-{}", entry_key(entry)))
        }) {
            row["target"] = json!(target);
        }
        row
    }
}

fn page<'a>(
    title: impl Into<String>,
    subtitle: impl Into<String>,
    rows: impl IntoIterator<Item = Row<'a>>,
    query: &[String],
    offset: usize,
) -> Value {
    let mut rows = rows
        .into_iter()
        .filter(|row| {
            if query.is_empty() {
                return true;
            }
            let text = format!("{}\n{}", row.title, row.detail).to_lowercase();
            query.iter().all(|word| text.contains(word))
        })
        .skip(offset);
    let shown: Vec<_> = rows.by_ref().take(PAGE_SIZE).map(Row::json).collect();
    let mut view = json!({"title": title.into(), "subtitle": subtitle.into(), "rows": shown});
    if rows.next().is_some() {
        view["next"] = json!(offset + PAGE_SIZE);
    }
    view
}

fn account_key(name: &str) -> String {
    // Account names are the ledger's key. A fixed-length digest keeps even long/Unicode names routable.
    format!("{:x}", Sha256::digest(name.as_bytes()))
}

fn entry_key(entry: &Entry) -> String {
    // Journal entries have no persisted ID. The slot is a lookup hint, not an identity:
    // a changed or moved entry must match this checksum before a previous link can open it.
    let mut hash = Sha256::new();
    for field in [&entry.date, &entry.reference, &entry.journal, &entry.memo] {
        hash.update((field.len() as u64).to_be_bytes());
        hash.update(field.as_bytes());
    }
    for (name, amount) in &entry.splits {
        hash.update((name.len() as u64).to_be_bytes());
        hash.update(name.as_bytes());
        hash.update(amount.to_be_bytes());
    }
    format!("{:x}", hash.finalize())
}

fn amount(cents: i128) -> String {
    if let Ok(cents) = i64::try_from(cents) {
        return money(cents);
    }
    let sign = if cents < 0 { "-" } else { "" };
    let cents = cents.unsigned_abs();
    format!("{sign}${}.{:02}", cents / 100, cents % 100)
}

fn entry_amount(entry: &Entry, account: &str) -> i128 {
    entry
        .splits
        .iter()
        .filter(|s| s.0 == account)
        .map(|s| i128::from(s.1))
        .sum()
}

fn accounts(data: &Data, query: &[String], offset: usize) -> Value {
    let mut chart = BTreeMap::new();
    for account in &data.ops.accounts {
        chart.insert(account.name.as_str(), (Some(account), 0i128));
    }
    for (name, cents) in data.journal.iter().flat_map(|entry| &entry.splits) {
        chart.entry(name.as_str()).or_default().1 += i128::from(*cents);
    }
    page(
        "Chart of accounts",
        "All posted dates. Debit positive, credit negative.",
        chart.into_iter().map(|(name, (account, balance))| {
            let classification = account.map_or_else(
                || "Ledger only (not in chart)".into(),
                |a| {
                    format!(
                        "{} / {} / {}",
                        a.kind,
                        a.reporting_class(),
                        if a.active { "Active" } else { "Inactive" }
                    )
                },
            );
            Row::new(
                name,
                format!("{classification}\nBalance: {}", amount(balance)),
            )
            .link(format!("account-ledger-{}", account_key(name)))
        }),
        query,
        offset,
    )
}

fn bank_accounts(data: &Data) -> BTreeMap<&str, Option<&Account>> {
    let mut names = BTreeMap::new();
    for a in &data.ops.accounts {
        if a.cash || data.bank_valid(&a.name).is_ok() {
            names.insert(a.name.as_str(), Some(a));
        }
    }
    // Preserve read access to statement history for inactive and legacy accounts.
    for name in data
        .ops
        .bank_rows
        .iter()
        .map(|r| r.account.as_str())
        .chain(data.ops.reconciliations.iter().map(|r| r.account.as_str()))
    {
        names
            .entry(name)
            .or_insert_with(|| data.ops.accounts.iter().find(|a| a.name == name));
    }
    names
}

fn banking(data: &Data, query: &[String], offset: usize) -> Value {
    let through = today();
    let mut balances = BTreeMap::<&str, i128>::new();
    for entry in data.journal.iter().filter(|entry| entry.date <= through) {
        for (name, cents) in &entry.splits {
            *balances.entry(name).or_default() += i128::from(*cents);
        }
    }
    page(
        "Banking & reconciliation",
        format!("Book balances through {through}"),
        bank_accounts(data).into_iter().map(|(name, account)| {
            let status = account.map_or("Historical account", |a| {
                if a.active {
                    "Active"
                } else {
                    "Inactive"
                }
            });
            Row::new(
                name,
                format!(
                    "{status}\nBook balance: {}",
                    amount(*balances.get(name).unwrap_or(&0))
                ),
            )
            .link(format!("bank-account-{}", account_key(name)))
        }),
        query,
        offset,
    )
}

struct BankView<'a> {
    data: &'a Data,
    name: &'a str,
    statements: Vec<&'a BankRow>,
    history: Vec<&'a Reconciliation>,
}

impl<'a> BankView<'a> {
    fn new(data: &'a Data, name: &'a str) -> Self {
        let mut statements: Vec<_> = data
            .ops
            .bank_rows
            .iter()
            .filter(|r| r.account == name)
            .collect();
        statements.sort_by_key(|r| Reverse((r.date.as_str(), r.id)));
        let mut history: Vec<_> = data
            .ops
            .reconciliations
            .iter()
            .filter(|r| r.account == name)
            .collect();
        history.sort_by_key(|r| Reverse((r.date.as_str(), r.id)));
        Self {
            data,
            name,
            statements,
            history,
        }
    }

    fn matched_entry(&self, row: &BankRow) -> Option<(usize, &'a Entry)> {
        // Persisted bank matches use journal slots. Validate both account and amount before linking.
        let index = row.matched?;
        let entry = self.data.journal.get(index)?;
        (row.amount != 0 && entry_amount(entry, self.name) == i128::from(row.amount))
            .then_some((index, entry))
    }

    fn summary(&self, query: &[String], offset: usize) -> Value {
        let key = account_key(self.name);
        let through = today();
        let balance = self
            .data
            .journal
            .iter()
            .filter(|e| e.date <= through)
            .map(|e| entry_amount(e, self.name))
            .sum();
        let to_review = self
            .statements
            .iter()
            .filter(|r| self.matched_entry(r).is_none())
            .count();
        let latest = self.history.iter().find(|r| !r.reversed).map_or_else(
            || "Not yet reconciled".into(),
            |r| {
                format!(
                    "Last reconciled: {}\nStatement closing balance: {}",
                    r.date,
                    money(r.closing)
                )
            },
        );
        page(
            self.name,
            format!("Book balance through {through}: {}", amount(balance)),
            [
                Row::new(
                    "Statement lines",
                    format!("{} imported / {to_review} to review", self.statements.len()),
                )
                .link(format!("bank-statements-{key}")),
                Row::new("Reconciliation summary", latest)
                    .link(format!("bank-reconciliations-{key}")),
                Row::new("Account ledger", "All posted splits")
                    .link(format!("account-ledger-{key}")),
            ],
            query,
            offset,
        )
    }

    fn statements(&self, query: &[String], offset: usize) -> Value {
        let mut reconciled = BTreeMap::new();
        for r in self.history.iter().copied().filter(|r| !r.reversed) {
            for &index in &r.entries {
                reconciled.entry(index).or_insert(r.date.as_str());
            }
        }
        page(
            "Statement lines",
            self.name,
            self.statements.iter().map(|row| {
                let matched = self.matched_entry(row);
                let status = match matched {
                    Some((i, e))
                        if reconciled
                            .get(&i)
                            .is_some_and(|date| e.date.as_str() <= *date) =>
                    {
                        "Reconciled"
                    }
                    Some(_) => "Matched",
                    None if row.matched.is_some() => "Match needs review",
                    None => "Unmatched",
                };
                let title = if row.description.trim().is_empty() {
                    "Statement line"
                } else {
                    &row.description
                };
                let result = Row::new(
                    title,
                    format!("{} / {}\n{status}", row.date, money(row.amount)),
                );
                if let Some((index, entry)) = matched {
                    result.entry(index, entry)
                } else {
                    result
                }
            }),
            query,
            offset,
        )
    }

    fn history(&self, query: &[String], offset: usize) -> Value {
        page(
            "Reconciliation history",
            self.name,
            self.history.iter().map(|r| {
                let status = if r.reversed { "Reversed" } else { "Reconciled" };
                let mut detail = format!(
                    "{status} / {} recorded entries\nOpening: {}\nClosing: {}",
                    r.entries.len(),
                    money(r.opening),
                    money(r.closing)
                );
                if r.reversed && !r.reversal_date.is_empty() {
                    detail.push_str(&format!("\nReversed on: {}", r.reversal_date));
                }
                if r.reversed && !r.reversal_reason.is_empty() {
                    detail.push_str(&format!("\nReason: {}", r.reversal_reason));
                }
                Row::new(&r.date, detail)
            }),
            query,
            offset,
        )
    }
}

fn ordered_entries(data: &Data) -> Vec<(usize, &Entry)> {
    let mut entries: Vec<_> = data.journal.iter().enumerate().collect();
    entries.sort_by_key(|(i, e)| Reverse((e.date.as_str(), *i)));
    entries
}

fn reference(e: &Entry) -> &str {
    if e.reference.trim().is_empty() {
        "Journal entry"
    } else {
        &e.reference
    }
}

fn entry_header(e: &Entry) -> String {
    let journal = if e.journal.is_empty() {
        "General"
    } else {
        &e.journal
    };
    if e.memo.is_empty() {
        format!("{} / {journal}", e.date)
    } else {
        format!("{} / {journal}\n{}", e.date, e.memo)
    }
}

fn split_amount(cents: i64) -> String {
    let cents = i128::from(cents);
    if cents < 0 {
        format!("Credit {}", amount(-cents))
    } else if cents > 0 {
        format!("Debit {}", amount(cents))
    } else {
        "Amount $0.00".into()
    }
}

fn journals(data: &Data, query: &[String], offset: usize) -> Value {
    let nav = Row::new("General ledger", "Browse individual posted splits").link("ledger");
    page(
        "Journals & ledger",
        "Posted entries, newest first. Search by journal, date, reference, or memo.",
        std::iter::once(nav).chain(ordered_entries(data).into_iter().map(|(index, e)| {
            let (debits, credits) = e.splits.iter().fold((0, 0), |(d, c), &(_, cents)| {
                let cents = i128::from(cents);
                (d + cents.max(0), c - cents.min(0))
            });
            Row::new(
                reference(e),
                format!(
                    "{}\nDebits: {} / Credits: {}",
                    entry_header(e),
                    amount(debits),
                    amount(credits)
                ),
            )
            .entry(index, e)
        })),
        query,
        offset,
    )
}

fn ledger(data: &Data, account: Option<&str>, query: &[String], offset: usize) -> Value {
    let (title, subtitle) = match account {
        None => (
            "General ledger".into(),
            "Posted splits, newest first".into(),
        ),
        Some(name) => {
            let balance = data.journal.iter().map(|e| entry_amount(e, name)).sum();
            (
                format!("{name} ledger"),
                format!(
                    "Balance across all posted dates: {}. Debit positive, credit negative.",
                    amount(balance)
                ),
            )
        }
    };
    page(
        title,
        subtitle,
        ordered_entries(data).into_iter().flat_map(|(index, e)| {
            e.splits
                .iter()
                .filter(move |(name, _)| account.is_none_or(|a| a == name))
                .map(move |(name, cents)| {
                    Row::new(
                        format!("{} / {name}", reference(e)),
                        format!("{}\n{}", entry_header(e), split_amount(*cents)),
                    )
                    .entry(index, e)
                })
        }),
        query,
        offset,
    )
}

fn journal_entry(data: &Data, entry: &Entry, query: &[String], offset: usize) -> Value {
    let source = source_link(data, entry);
    page(
        reference(entry),
        entry_header(entry),
        source
            .into_iter()
            .chain(entry.splits.iter().map(|(name, cents)| {
                Row::new(name, split_amount(*cents))
                    .link(format!("account-ledger-{}", account_key(name)))
            })),
        query,
        offset,
    )
}

// Resolve only source types this mobile surface supports; never serialize generic stored records.
fn source_link(data: &Data, entry: &Entry) -> Option<Row<'static>> {
    if entry.reference.trim().is_empty() {
        return None;
    }
    let correction = data.invoice_correction_source(&entry.reference);
    let mut invoices = data
        .invoices
        .iter()
        .filter(|i| correction.map_or(i.number == entry.reference, |c| i.id == c.invoice));
    if let Some(invoice) = invoices.next() {
        return invoices.next().is_none().then(|| {
            Row::new("Source document", &invoice.number).link(format!("document-{}", invoice.id))
        });
    }
    if correction.is_some() {
        return None;
    }
    let id = entry.reference.strip_prefix("EXP-")?.parse::<u64>().ok()?;
    let bill = data.expenses.iter().find(|e| e.id == id)?;
    Some(Row::new("Source bill", &bill.vendor).link(format!("bill-{id}")))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(reference: &str, account: &str) -> Entry {
        Entry {
            journal: "General".into(),
            date: "2025-04-01".into(),
            reference: reference.into(),
            memo: "Opening deposit".into(),
            splits: vec![
                (account.into(), 200),
                (account.into(), 300),
                ("Equity".into(), -500),
            ],
        }
    }

    fn open(data: &Data, row: &Value) -> Value {
        view(data, row["target"].as_str().unwrap(), "", 0).unwrap()
    }

    #[test]
    fn chart_handles_long_names_and_keeps_each_posted_split() {
        let name = "Old operating account".repeat(20);
        let mut data = Data::default();
        data.journal.push(entry("OPEN", &name));

        let chart = view(&data, "accounts", "OLD OPERATING", 0).unwrap();
        let account = &chart["rows"][0];
        assert_eq!(account["title"], name);
        assert!(account["detail"]
            .as_str()
            .unwrap()
            .contains("Balance: $5.00"));
        assert!(account["target"].as_str().unwrap().len() <= 128);
        let ledger = open(&data, account);
        assert_eq!(ledger["rows"].as_array().unwrap().len(), 2);
        assert!(ledger["rows"][0]["detail"]
            .as_str()
            .unwrap()
            .contains("Debit $2.00"));
        assert!(ledger["rows"][1]["detail"]
            .as_str()
            .unwrap()
            .contains("Debit $3.00"));
        let transaction = open(&data, &ledger["rows"][0]);
        assert_eq!(transaction["rows"][2]["detail"], "Credit $5.00");
    }

    #[test]
    fn banking_revalidates_matches_and_excludes_reversals_from_summary() {
        let mut data = Data::default();
        data.settings.shop = "HOST_CONFIG_SENTINEL".into();
        data.journal.push(entry("OPEN", "Checking"));
        data.ops.bank_rows = vec![
            BankRow {
                id: 1,
                account: "Checking".into(),
                description: "Valid".into(),
                date: "2025-04-03".into(),
                amount: 500,
                fingerprint: "HIDDEN_FINGERPRINT".into(),
                matched: Some(0),
            },
            BankRow {
                id: 2,
                account: "Checking".into(),
                description: "Stale".into(),
                date: "2025-04-02".into(),
                amount: 400,
                matched: Some(0),
                ..BankRow::default()
            },
        ];
        data.ops.reconciliations = vec![
            Reconciliation {
                id: 3,
                account: "Checking".into(),
                date: "2025-04-30".into(),
                closing: 500,
                entries: vec![0],
                ..Reconciliation::default()
            },
            Reconciliation {
                id: 4,
                account: "Checking".into(),
                date: "2025-05-31".into(),
                reversed: true,
                reversal_reason: "Wrong statement".into(),
                ..Reconciliation::default()
            },
        ];
        let banking = view(&data, "banking", "checking", 0).unwrap();
        let summary = open(&data, &banking["rows"][0]);
        assert_eq!(summary["rows"][0]["detail"], "2 imported / 1 to review");
        assert!(summary["rows"][1]["detail"]
            .as_str()
            .unwrap()
            .contains("2025-04-30"));
        let statement = open(&data, &summary["rows"][0]);
        assert!(statement["rows"][0]["detail"]
            .as_str()
            .unwrap()
            .ends_with("Reconciled"));
        assert_eq!(open(&data, &statement["rows"][0])["title"], "OPEN");
        assert!(statement["rows"][1]["detail"]
            .as_str()
            .unwrap()
            .ends_with("Match needs review"));
        assert!(statement["rows"][1].get("target").is_none());
        assert!(!statement.to_string().contains("HIDDEN_FINGERPRINT"));
        assert!(!summary.to_string().contains("HOST_CONFIG_SENTINEL"));
        let history = open(&data, &summary["rows"][1]);
        assert!(history["rows"][0]["detail"]
            .as_str()
            .unwrap()
            .contains("Reason: Wrong statement"));
    }

    #[test]
    fn journals_filter_before_paging_and_reject_stale_slots() {
        let mut data = Data::default();
        for i in 0..30 {
            data.journal.push(entry(&format!("Entry {i}"), "Checking"));
        }
        data.journal.push(Entry {
            memo: "Excluded".into(),
            ..entry("Other", "Checking")
        });
        let first = view(&data, "journals", "OPENING deposit", 0).unwrap();
        let second = view(&data, "journals", "OPENING deposit", 25).unwrap();
        assert_eq!(first["rows"].as_array().unwrap().len(), 25);
        assert_eq!(first["next"], 25);
        assert_eq!(first["rows"][0]["title"], "Entry 29");
        assert_eq!(second["rows"].as_array().unwrap().len(), 5);
        assert_eq!(second["rows"][0]["title"], "Entry 4");
        assert!(second.get("next").is_none());

        let target = first["rows"][0]["target"].as_str().unwrap();
        assert_eq!(view(&data, target, "", 0).unwrap()["title"], "Entry 29");
        data.journal.swap(29, 30);
        assert!(view(&data, target, "", 0).is_none());
        assert!(view(&data, "not-accounting", "", 0).is_none());
    }
}
