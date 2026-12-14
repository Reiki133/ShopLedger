use super::*;
use crate::records::{self, Target};
use operations_ui::WorkView;
use std::collections::HashMap;
#[derive(Clone)]
pub(super) struct SearchGroups {
    pub selected: String,
    closed: std::collections::BTreeSet<String>,
    shown: std::collections::BTreeMap<String, usize>,
}
impl Default for SearchGroups {
    fn default() -> Self {
        Self {
            selected: String::new(),
            closed: ["History & audit".into(), "Company settings".into()]
                .into_iter()
                .collect(),
            shown: Default::default(),
        }
    }
}
struct Tab {
    id: u64,
    current: View,
    back: Vec<View>,
    forward: Vec<View>,
}
#[derive(Default)]
pub(super) struct Navigation {
    tabs: Vec<Tab>,
    active: usize,
    next: u64,
    close: Option<usize>,
    index: Vec<records::Record>,
    index_dirty: bool,
    result_limit: usize,
    companies: HashMap<String, (Vec<Tab>, usize)>,
}
fn page_name(page: usize) -> &'static str {
    [
        "Overview",
        "Invoices & estimates",
        "Customers & vehicles",
        "Items & packages",
        "Suppliers & bills",
        "Banking",
        "Reports & HST",
        "Journals & ledger",
        "Settings & data",
        "Daily operations",
        "All records",
        "Record details",
        "Chart of accounts",
        "Employees",
    ]
    .get(page)
    .copied()
    .unwrap_or("Workspace")
}
fn editing(view: &View) -> bool {
    [
        "invoice",
        "customer",
        "expense",
        "item",
        "new_package",
        "journal",
        "wages",
        "vendor",
        "recurring",
        "asset",
        "money",
        "transfer",
        "branding",
        "email",
        "tax_adjust",
        "interest_edit",
        "bank_match",
        "companies",
        "convert_estimate",
        "renew_estimate",
    ]
    .contains(&view.dialog.as_str())
}
fn tab_title(view: &View) -> String {
    if view.dialog == "invoice" {
        return if view.estimate {
            "Estimate draft"
        } else {
            "Invoice draft"
        }
        .into();
    }
    if view.dialog == "detail" {
        return format!("Document #{}", view.selected);
    }
    if !view.dialog.is_empty() {
        return records::label(&view.dialog);
    }
    if view.page == 11 {
        if let Some(target) = &view.record {
            return match target {
                Target::Document(_) => "Invoice / estimate",
                Target::Customer(_) => "Customer",
                Target::Vehicle(..) => "Vehicle",
                Target::Expense(_) => "Purchase",
                Target::Catalog(_) => "Catalog item",
                Target::Journal(_) => "Journal transaction",
                Target::Stored(..) => "Record details",
            }
            .into();
        }
    }
    page_name(view.page).into()
}
impl ShopApp {
    fn grouped_search_results(&mut self, ui: &mut Ui, indices: &[usize], query: &str) {
        let mut groups = std::collections::BTreeMap::<&str, Vec<usize>>::new();
        for &index in indices {
            groups
                .entry(records::category(&self.nav.index[index]))
                .or_default()
                .push(index);
        }
        ui.label(format!(
            "{} matching records in {} categories",
            indices.len(),
            groups.len()
        ));
        card().inner_margin(12).show(ui, |ui| {
            muted(ui, "BROWSE CATEGORIES");
            ui.horizontal_wrapped(|ui| {
                if ui
                    .selectable_label(
                        self.search_groups.selected.is_empty(),
                        RichText::new(format!("All categories ({})", indices.len())).color(
                            if self.search_groups.selected.is_empty() {
                                ink()
                            } else {
                                ink()
                            },
                        ),
                    )
                    .clicked()
                {
                    self.search_groups.selected.clear();
                }
                for &category in records::CATEGORIES {
                    if let Some(rows) = groups.get(category) {
                        if ui
                            .selectable_label(
                                self.search_groups.selected == category,
                                RichText::new(format!("{category} ({})", rows.len())).color(
                                    if self.search_groups.selected == category {
                                        ink()
                                    } else {
                                        ink()
                                    },
                                ),
                            )
                            .clicked()
                        {
                            self.search_groups.selected = category.into();
                            self.search_groups.closed.remove(category);
                        }
                    }
                }
            });
            ui.horizontal(|ui| {
                if ui.button("Expand all").clicked() {
                    self.search_groups.closed.clear();
                }
                if ui.button("Collapse all").clicked() {
                    self.search_groups.closed =
                        records::CATEGORIES.iter().map(|s| s.to_string()).collect();
                }
                if !self.search_groups.selected.is_empty() {
                    muted(ui, &format!("Showing {}", self.search_groups.selected));
                }
            });
        });
        ui.add_space(12.);
        let mut visible = 0;
        for &category in records::CATEGORIES {
            if !self.search_groups.selected.is_empty() && self.search_groups.selected != category {
                continue;
            }
            let Some(rows) = groups.get(category) else {
                continue;
            };
            visible += rows.len();
            let open = !self.search_groups.closed.contains(category);
            card().inner_margin(14).show(ui, |ui| {
                let heading = format!(
                    "{} {category} · {}",
                    if open { "▾" } else { "▸" },
                    rows.len()
                );
                if ui
                    .add_sized(
                        [ui.available_width(), 36.],
                        Button::new(RichText::new(heading).size(18.).strong()).frame(false),
                    )
                    .clicked()
                {
                    if open {
                        self.search_groups.closed.insert(category.into());
                    } else {
                        self.search_groups.closed.remove(category);
                    }
                }
                if !open {
                    return;
                }
                table_export(ui, category, || {
                    let mut export = vec![headers(["Type", "Record", "Summary"])];
                    export.extend(rows.iter().map(|&index| {
                        let r = &self.nav.index[index];
                        vec![r.kind.clone(), r.title.clone(), r.summary.clone()]
                    }));
                    export
                });
                let limit = self
                    .search_groups
                    .shown
                    .get(category)
                    .copied()
                    .unwrap_or(10);
                let records = rows
                    .iter()
                    .take(limit)
                    .map(|&n| self.nav.index[n].clone())
                    .collect::<Vec<_>>();
                for record in records {
                    self.grouped_result_row(ui, &record, query);
                }
                if rows.len() > limit
                    && ui
                        .button(format!(
                            "Show 10 more in {category} ({} remaining)",
                            rows.len() - limit
                        ))
                        .clicked()
                {
                    self.search_groups.shown.insert(category.into(), limit + 10);
                }
            });
            ui.add_space(10.);
        }
        if visible == 0 {
            ui.label("No records match this category and search.");
            if !self.search_groups.selected.is_empty() && ui.button("Show all categories").clicked()
            {
                self.search_groups.selected.clear();
            }
        }
    }
    fn grouped_result_row(&mut self, ui: &mut Ui, record: &records::Record, query: &str) {
        self.search_result_row(ui, record, query, 2);
        ui.separator();
    }

    fn search_result_row(&mut self, ui: &mut Ui, record: &records::Record, query: &str, snippet_limit: usize) {
        let mut open = None;
        ui.horizontal_wrapped(|ui| {
            badge(ui, &record.kind);
            if ui.link(RichText::new(&record.title).strong()).clicked() {
                open = Some((record.target.clone(), false));
            }
            if ui.small_button("Open in new tab").clicked() {
                open = Some((record.target.clone(), true));
            }
        });
        let details = match record.target {
            Target::Document(id) => self.d.invoices.iter().find(|i| i.id == id).map(|i| {
                let estimate = self.d.is_estimate(i);
                let mut identity = vec![("Date", i.date.clone()), ("Status", self.d.status(i))];
                if estimate {
                    identity.push(("Valid through", self.d.estimate_expiry(i)));
                } else {
                    identity.push(("Due date", i.due.clone()));
                }
                let mut amounts = vec![("Subtotal", money(i.subtotal())), ("HST", money(i.hst())), ("Total", money(i.total()))];
                if !estimate && i.status == "Posted" {
                    amounts.push(("Balance due", money(self.d.balance(i))));
                }
                (identity, amounts)
            }),
            Target::Expense(id) => self.d.expenses.iter().find(|e| e.id == id).map(|e| {
                 (vec![("Date", e.date.clone()), ("Due date", e.due.clone()),
                    ("Category", e.category.clone())],
                 vec![("Subtotal", money(e.net)), ("HST", money(e.hst)), ("Total", money(e.net + e.hst)),
                    ("Balance due", money(self.d.bill_balance(e)))])
            }),
            Target::Customer(id) => self.d.customers.iter().find(|c| c.id == id).map(|c| {
                 (vec![("Phone", c.phone.clone()), ("Email", c.email.clone())], vec![])
            }),
            Target::Vehicle(id, index) => self.d.customers.iter().find(|c| c.id == id).and_then(|c| {
                 c.vehicles.get(index).map(|v| (vec![("Plate", v.plate.clone()),
                    ("VIN", v.vin.clone()), ("Mileage", v.mileage.clone())], vec![]))
            }),
            _ => None,
        };
        let mut related = Vec::new();
        let invoice = match record.target {
            Target::Document(id) => self.d.invoices.iter().find(|i| i.id == id),
            _ => None,
        };
        let mut customer = None;
        let mut vehicles = Vec::new();
        match record.target {
            Target::Document(_) => if let Some(i) = invoice {
                customer = Some(i.customer);
                vehicles = i.vehicle_indexes();
            },
            Target::Customer(id) => if let Some(c) = self.d.customers.iter().find(|c| c.id == id) {
                related.extend(c.vehicles.iter().enumerate().map(|(index, v)| {
                    (format!("Vehicle: {}", v.name), Some(Target::Vehicle(id, index)))
                }));
            },
            Target::Vehicle(id, _) => customer = Some(id),
            Target::Expense(id) => if let Some(e) = self.d.expenses.iter().find(|e| e.id == id) {
                let supplier = self.d.ops.vendors.iter().find(|v| v.name == e.vendor)
                    .map(|v| Target::Stored("ops.vendors".into(), format!("id:{}", v.id)));
                related.push((format!("Supplier: {}", e.vendor), supplier));
                customer = e.customer;
                vehicles.extend(e.vehicle);
            },
            _ => {}
        }
        if let Some(id) = customer {
            if let Some(c) = self.d.customers.iter().find(|c| c.id == id) {
                related.push((format!("Customer: {}", c.name), Some(Target::Customer(id))));
                related.extend(vehicles.into_iter().filter_map(|index| c.vehicles.get(index).map(|v| {
                    (format!("Vehicle: {}", v.name), Some(Target::Vehicle(id, index)))
                })));
            }
        }
        if !related.is_empty() {
            let show_links = |ui: &mut Ui| {
                ui.horizontal_wrapped(|ui| {
                    for (label, target) in related {
                        if let Some(target) = target {
                            if customer_link(ui, &label, 14.).on_hover_text("Open card").clicked() {
                                open = Some((target, false));
                            }
                        } else {
                            ui.label(label);
                        }
                    }
                });
            };
            if let Target::Customer(id) = record.target {
                ui.indent(("search_customer_vehicles", id), show_links);
            } else {
                show_links(ui);
            }
        }
        if let Some((identity, amounts)) = &details {
            for line in [identity, amounts] {
                if !line.is_empty() {
                    ui.horizontal_wrapped(|ui| {
                        for (label, value) in line.iter().filter(|(_, value)| !value.trim().is_empty()) {
                            let text = RichText::new(format!("{label}: {value}"));
                            ui.label(if matches!(*label, "Total" | "Balance due") { text.strong() } else { text });
                        }
                    });
                }
            }
        } else if !record.summary.is_empty() {
            muted(ui, &record.summary);
        }
        if let Some(i) = invoice {
            if !i.note.trim().is_empty() {
                ui.label(format!("Customer notes: {}", i.note.trim()));
            }
            let show_line = |ui: &mut Ui, line: &Line| {
                let description = self.d.line_description(i, line);
                ui.label(format!("{description} · Qty {} × {} = {}",
                    line.qty, money(line.price), money(line.net())));
            };
            if !i.lines.is_empty() {
                ui.label(RichText::new("Invoice lines").strong());
                for line in &i.lines { show_line(ui, line); }
            }
        }
        if let Some((target, new_tab)) = open {
            self.open_search_target(target, new_tab);
            return;
        }
        if invoice.is_some() || (details.is_some() && query.trim().is_empty()) {
            return;
        }
        let mut fields = vec![];
        records::fields(&record.value, "", &mut fields);
        let snippet = fields
            .iter()
            .filter(|(k, v)| {
                !k.ends_with("Id")
                    && (query.is_empty() || records::matches(query, &format!("{k} {v}")))
            })
            .take(snippet_limit)
            .map(|(k, v)| format!("{k}: {}", v.chars().take(130).collect::<String>()))
            .collect::<Vec<_>>()
            .join(" · ");
        if !snippet.is_empty() {
            ui.label(snippet);
        }
    }
    fn friendly_tab_title(&self, view: &View) -> String {
        let id = if view.dialog == "detail" {
            Some(view.selected)
        } else {
            match view.record {
                Some(Target::Document(id)) if view.page == 11 => Some(id),
                _ => None,
            }
        };
        if let Some(id) = id {
            if let Some(i) = self.d.invoices.iter().find(|i| i.id == id) {
                return i.number.clone();
            }
        }
        if view.page == 11 {
            match view.record {
                Some(Target::Customer(id)) | Some(Target::Vehicle(id, _)) => {
                    return self.d.customer(id)
                }
                Some(Target::Expense(id)) => return format!("EXP-{id}"),
                Some(Target::Journal(n)) => {
                    if let Some(e) = self.d.journal.get(n) {
                        return format!("{} · journal", e.reference);
                    }
                }
                _ => {}
            }
        }
        tab_title(view)
    }
    pub(super) fn invalidate_record_search(&mut self) {
        self.nav.index_dirty = true;
    }
    fn refresh_record_search(&mut self) {
        if self.nav.index_dirty || self.nav.index.is_empty() {
            self.nav.index = records::all(&self.d);
            self.nav.index_dirty = false;
        }
    }
    pub(super) fn page_search_bar(&mut self, ui: &mut Ui) {
        let page = self.page.min(self.page_queries.len() - 1);
        let tab = self.active_tab_id();
        ui.horizontal(|ui| {
            let query = &mut self.page_queries[page];
            ui.label(
                RichText::new(if page == 10 {
                    "Filter search results".into()
                } else if page == 11 {
                    "Find in this record".into()
                } else {
                    format!("Search {}", page_name(page))
                })
                .size(12.)
                .color(muted_color()),
            );
            ui.add(
                TextEdit::singleline(query)
                    .id_salt(("page_search", tab, page))
                    .desired_width(310.)
                    .min_size(vec2(160., 34.))
                    .hint_text("Filter this page only…"),
            );
            if !query.is_empty() && ui.small_button("Clear").clicked() {
                query.clear();
            }
            muted(ui, "* and ? wildcards");
        });
        self.search = self.page_queries[page].clone();
        ui.add_space(12.);
    }
    pub(super) fn local_results_page(&self) -> bool {
        !self.search.trim().is_empty() && [0, 3, 5, 6, 8, 9].contains(&self.page)
    }
    fn in_workspace(&self, r: &records::Record) -> bool {
        match self.page {
            0 | 10 => true,
            1 => matches!(r.target, Target::Document(_)),
            2 => matches!(r.target, Target::Customer(_) | Target::Vehicle(..)),
            3 => {
                matches!(r.target, Target::Catalog(_))
                    || matches!(&r.target,Target::Stored(g,_) if ["ops.packages","prices"].contains(&g.as_str()))
            }
            4 => {
                matches!(r.target, Target::Expense(_))
                    || matches!(&r.target,Target::Stored(g,_) if ["ops.vendors","ops.purchase_lines","ops.bill_payments","ops.vendor_credits","ops.attachments","ops.recurring"].contains(&g.as_str()))
            }
            5 => {
                matches!(r.target, Target::Journal(_))
                    || matches!(&r.target,Target::Stored(g,_) if ["ops.bank_rows","ops.reconciliations","ops.accounts"].contains(&g.as_str()))
            }
            6 => {
                matches!(&r.target,Target::Stored(g,_) if ["ops.saved_reports","ops.tax_returns","ops.tax_adjustments","ops.accounts"].contains(&g.as_str()))
                    || matches!(r.target, Target::Journal(_))
            }
            7 => {
                matches!(r.target, Target::Journal(_))
                    || matches!(&r.target,Target::Stored(g,_) if g=="audit")
            }
            8 => {
                r.kind == "Settings"
                    || matches!(&r.target,Target::Stored(g,_) if ["ops.document_style","ops.accounts","ops.rates"].contains(&g.as_str()))
            }
            9 => matches!(r.target, Target::Stored(..)),
            _ => true,
        }
    }
    pub(super) fn record_search_results(&mut self, ui: &mut Ui, global: bool) {
        self.refresh_record_search();
        ui.label(
            RichText::new(if global {
                "Search all records"
            } else {
                page_name(self.page)
            })
            .size(27.)
            .strong(),
        );
        muted(
            ui,
            if global {
                "Across this company, including archived and voided records, all dates and all record types."
            } else {
                "Matching records in this workspace. Clear the page search to return to the full workspace."
            },
        );
        let query = if global {
            self.global_query.clone()
        } else {
            self.search.clone()
        };
        let kinds = self
            .nav
            .index
            .iter()
            .filter(|r| global || self.in_workspace(r))
            .map(|r| r.kind.clone())
            .collect::<std::collections::BTreeSet<_>>();
        if global {
            ComboBox::from_id_salt("search_record_type")
                .selected_text(&self.search_kind)
                .show_ui(ui, |ui| {
                    ui.selectable_value(&mut self.search_kind, "All types".into(), "All types");
                    for kind in kinds {
                        ui.selectable_value(&mut self.search_kind, kind.clone(), kind);
                    }
                });
        }
        let customer_rows = self.nav.index.iter().enumerate().filter_map(|(index, record)| {
            match record.target {
                Target::Customer(id) => Some((id, index)),
                _ => None,
            }
        }).collect::<std::collections::HashMap<_, _>>();
        let mut seen = std::collections::HashSet::new();
        let indices = self
            .nav
            .index
            .iter()
            .enumerate()
            .filter(|(_, r)| {
                (global || self.in_workspace(r))
                    && (!global || self.search_kind == "All types" || self.search_kind == r.kind)
                    && records::matches(&query, &r.text)
                    && (!global || records::matches(&self.search, &r.text))
            })
            .map(|(n, record)| match record.target {
                Target::Vehicle(id, _) => customer_rows.get(&id).copied().unwrap_or(n),
                _ => n,
            })
            .filter(|n| seen.insert(*n))
            .collect::<Vec<_>>();
        if global {
            self.grouped_search_results(ui, &indices, &query);
            return;
        }
        let limit = self.nav.result_limit.max(100);
        ui.label(format!(
            "{} matching records{}",
            indices.len(),
            if indices.len() > limit {
                format!(" · showing first {limit}")
            } else {
                String::new()
            }
        ));
        if query.trim().is_empty() && global {
            muted(ui,"Type a name, phone, VIN, plate, amount, reference or memo in Search all records at the top.");
        }
        ui.add_space(12.);
        let results = indices
            .iter()
            .take(limit)
            .map(|&n| self.nav.index[n].clone())
            .collect::<Vec<_>>();
        for record in results {
            card().inner_margin(12).show(ui, |ui| self.search_result_row(ui, &record, &query, 3));
            ui.add_space(8.);
        }
        if indices.len() > limit && ui.button("Show 100 more records").clicked() {
            self.nav.result_limit = limit + 100;
        }
        if indices.is_empty() {
            ui.label("No records match. Try fewer words or clear the type filter.");
        }
    }
    pub(super) fn open_record(&mut self, target: Target, new_tab: bool) {
        self.pending_workspace_close = false;
        self.pending_workspace_close_dialog.clear();
        if new_tab {
            self.new_tab(false);
        } else {
            self.sync_navigation();
        }
        self.page = 11;
        self.record = Some(target.clone());
        self.dialog.clear();
        self.page_queries[11].clear();
        self.search.clear();
        match target {
            Target::Document(id) => self.view_invoice(id),
            Target::Vehicle(..) => self.dialog = "vehicle_card".into(),
            _ => {}
        }
    }
    pub(super) fn open_journal_source(&mut self, index: usize) {
        let target = records::source(&self.d, index).unwrap_or(Target::Journal(index));
        self.open_record(target, false);
    }
    pub(super) fn record_detail(&mut self, ui: &mut Ui) {
        self.refresh_record_search();
        let Some(target) = self.record.clone() else {
            ui.label("Choose a record from search or a journal.");
            return;
        };
        let Some(record) = self.nav.index.iter().find(|r| r.target == target).cloned() else {
            ui.label("This record is no longer available. Use Back to return to the list.");
            return;
        };
        ui.label(RichText::new(&record.title).size(27.).strong());
        ui.horizontal(|ui| {
            badge(ui, &record.kind);
            muted(ui, &record.summary);
            if ui.button("Open in new tab").clicked() {
                self.open_record(target.clone(), true);
            }
        });
        ui.add_space(10.);
        match target.clone() {
            Target::Document(id) => {
                if primary(ui, "Open document & actions").clicked() {
                    self.view_invoice(id);
                }
            }
            Target::Customer(id) | Target::Vehicle(id, _) => {
                if let Some(c) = self.d.customers.iter().find(|c| c.id == id).cloned() {
                    ui.horizontal_wrapped(|ui| {
                        if ui.button("Edit customer & vehicles").clicked() {
                            self.customer = c.clone();
                            self.dialog = "customer".into();
                        }
                        if ui.button("Service history").clicked() {
                            self.customer = c.clone();
                            self.dialog = "history".into();
                        }
                        if ui.button("Customer estimates").clicked() {
                            self.show_customer_documents(id, true);
                        }
                    });
                }
            }
            Target::Expense(id) => {
                if primary(ui, "Open purchase, receipts & payments").clicked() {
                    self.work.target = id;
                    self.dialog = "purchase_detail".into();
                }
            }
            Target::Catalog(index) => {
                if ui.button("Edit item & price").clicked() {
                    if let Some(item) = self.d.catalog.get(index).cloned() {
                        self.item = item;
                        self.item_price = format!("{:.2}", self.item.price as f64 / 100.);
                        self.item_cost = format!("{:.2}", self.item.cost as f64 / 100.);
                        self.dialog = "item".into();
                    }
                }
            }
            Target::Journal(index) => {
                if let Some(reference) = self.d.journal.get(index).map(|entry| &entry.reference)
                    .filter(|reference| self.d.ops.wages.iter().any(|row| &row.reference == *reference)).cloned()
                {
                    if ui.button("Edit wages").clicked() { self.edit_wages(&reference); }
                }
                if let Some(source) = records::source(&self.d, index) {
                    if primary(ui, "Open source transaction →").clicked() {
                        self.open_record(source, false);
                    }
                }
                if let Some(entry) = self.d.journal.get(index) {
                    card().show(ui, |ui| {
                        ui.label(format!(
                            "{} · {} · {}",
                            entry.date, entry.journal, entry.memo
                        ));
                        table_export(ui, "entry-splits", || {
                            let mut rows = vec![headers(["Date", "Reference", "Account", "Debit", "Credit"])];
                            rows.extend(entry.splits.iter().map(|(name, amount)| vec![entry.date.clone(),
                                entry.reference.clone(), name.clone(), decimal((*amount).max(0)), decimal(amount.saturating_neg().max(0))]));
                            rows
                        });
                        Grid::new("entry_splits").num_columns(3).show(ui, |ui| {
                            for h in ["ACCOUNT", "DEBIT", "CREDIT"] {
                                muted(ui, h);
                            }
                            ui.end_row();
                            for (account, amount) in &entry.splits {
                                ui.label(account);
                                ui.label(if *amount >= 0 {
                                    money(*amount)
                                } else {
                                    String::new()
                                });
                                ui.label(if *amount < 0 {
                                    money(-*amount)
                                } else {
                                    String::new()
                                });
                                ui.end_row();
                            }
                        });
                    });
                }
                self.journal_reversal_panel(ui, index);
            }
            _ => {}
        }
        // Every stored object remains readable; operational records also link to their parties/sources.
        ui.horizontal_wrapped(|ui| {
            for (field, label) in [
                ("invoice", "Related invoice"),
                ("estimate", "Related estimate"),
                ("customer", "Related customer"),
                ("expense", "Related purchase"),
            ] {
                if let Some(id) = record.value[field].as_u64() {
                    let target = match field {
                        "customer" => Target::Customer(id),
                        "expense" => Target::Expense(id),
                        _ => Target::Document(id),
                    };
                    if ui.button(label).clicked() {
                        self.open_record(target, false);
                    }
                }
            }
        });
        ui.add_space(14.);
        let mut fields = vec![];
        records::fields(&record.value, "", &mut fields);
        fields.retain(|(k, v)| records::matches(&self.search, &format!("{k} {v}")));
        card().show(ui, |ui| {
            table_export(ui, "record-fields", || {
                let mut rows = vec![headers(["Field", "Value"])];
                rows.extend(fields.iter().map(|(k, v)| vec![k.clone(), v.clone()]));
                rows
            });
            Grid::new("record_fields")
                .num_columns(2)
                .spacing([24., 10.])
                .striped(true)
                .show(ui, |ui| {
                    for (k, v) in &fields {
                        muted(ui, k);
                        ui.add(Label::new(v).wrap());
                        ui.end_row();
                    }
                });
        });
    }
    pub(super) fn ensure_navigation(&mut self) {
        if self.nav.tabs.is_empty() {
            let current = self.capture_view();
            self.nav.next += 1;
            self.nav.tabs.push(Tab {
                id: self.nav.next,
                current,
                back: vec![],
                forward: vec![],
            });
            self.nav.active = 0;
        }
    }
    pub(super) fn active_tab_id(&self) -> u64 {
        self.nav
            .tabs
            .get(self.nav.active)
            .map(|t| t.id)
            .unwrap_or(0)
    }
    pub(super) fn sync_navigation(&mut self) {
        self.ensure_navigation();
        let current = self.capture_view();
        let tab = &mut self.nav.tabs[self.nav.active];
        if current.route != tab.current.route {
            tab.back.push(tab.current.clone());
            if tab.back.len() > 100 {
                tab.back.remove(0);
            }
            tab.forward.clear();
        }
        tab.current = current;
    }
    fn save_current_tab(&mut self) {
        self.sync_navigation();
    }
    fn switch_tab(&mut self, index: usize) {
        if index >= self.nav.tabs.len() || index == self.nav.active {
            return;
        }
        self.save_current_tab();
        self.nav.active = index;
        let view = self.nav.tabs[index].current.clone();
        self.restore_view(&view);
    }
    fn new_tab(&mut self, duplicate: bool) {
        self.pending_workspace_close = false;
        self.pending_workspace_close_dialog.clear();
        self.save_current_tab();
        let mut current = self.capture_view();
        if !duplicate {
            current.work = WorkState::default().view();
            current.page = 0;
            current.dialog.clear();
            current.record = None;
            current.flow = Default::default();
            current.search_groups = Default::default();
            current.filter = "All invoices".into();
            current.search_kind = "All types".into();
            current.brand = self.d.ops.document_style.clone();
            current.settings = self.d.settings.clone();
            current.global_query.clear();
            current.search.clear();
            current.page_queries = Default::default();
            current.route = format!("0||{}|{}|None", current.selected, self.work.target);
        }
        self.nav.next += 1;
        self.nav.tabs.push(Tab {
            id: self.nav.next,
            current: current.clone(),
            back: vec![],
            forward: vec![],
        });
        self.nav.active = self.nav.tabs.len() - 1;
        self.restore_view(&current);
        if !duplicate {
            self.work.account = self.d.ops.bank.clone();
        }
        self.nav.tabs[self.nav.active].current = self.capture_view();
    }
    pub(super) fn history_step(&mut self, forward: bool) {
        self.save_current_tab();
        let tab = &mut self.nav.tabs[self.nav.active];
        let next = if forward {
            tab.forward.pop()
        } else {
            tab.back.pop()
        };
        if let Some(next) = next {
            if forward {
                tab.back.push(tab.current.clone());
            } else {
                tab.forward.push(tab.current.clone());
            }
            tab.current = next.clone();
            self.restore_view(&next);
        }
    }
    pub(super) fn can_go_back(&self) -> bool {
        self.nav.tabs
            .get(self.nav.active)
            .map(|tab| !tab.back.is_empty())
            .unwrap_or(false)
    }
    pub(super) fn account_back_label(&self) -> Option<&'static str> {
        let previous = self.nav.tabs.get(self.nav.active)?.back.last()?;
        match (self.dialog.as_str(), previous.dialog.as_str()) {
            ("customer" | "vehicle_card" | "vendor" | "detail", "") if previous.page == 10 => Some("Back to search results"),
            ("employee_card", "") if previous.page == 13 => Some("Back to employees"),
            ("employee_card", _) => Some("Back"),
            ("detail" | "customer" | "vehicle_card", "employee_card") => Some("Back to employee"),
            ("vehicle_card", "customer") => Some("Back to customer"),
            ("vehicle_card", "detail") => Some("Back to invoice"),
            ("vehicle_card", "history") => Some("Back to service history"),
            ("vehicle_card", "") if previous.page == 6 => Some("Back to report"),
            ("vehicle_card", "") if previous.page == 13 => Some("Back to employees"),
            ("vehicle_card", _) => Some("Back"),
            ("detail" | "statement" | "customer", "vehicle_card") => Some("Back to vehicle"),
            ("customer" | "detail", "") if previous.page == 6 => Some("Back to report"),
            ("purchase_detail", "") if previous.page == 6 => Some("Back to report"),
            ("customer", "") if previous.page == 13 => Some("Back to employees"),
            ("detail", "customer") => Some("Back to customer"),
            ("detail", "history") => Some("Back to service history"),
            ("purchase_detail", "vendor") => Some("Back to supplier"),
            _ => None,
        }
    }

    fn journal_reversal_panel(&mut self, ui: &mut Ui, index: usize) {
        if let Some(&reversal) = self.d.ops.journal_reversals.get(&index) {
            if ui.link("Open reversal entry").clicked() { self.open_record(Target::Journal(reversal), false); }
            return;
        }
        if let Some((&original, _)) = self.d.ops.journal_reversals.iter().find(|(_, reversal)| **reversal == index) {
            if ui.link("Open original entry").clicked() { self.open_record(Target::Journal(original), false); }
            return;
        }
        if !self.d.can_reverse_journal(index) { return; }
        let key = Id::new(("journal_reversal", &self.work.companies.active, self.active_tab_id(), index));
        let (mut date, mut reason) = ui.data(|data| data.get_temp::<(String, String)>(key))
            .unwrap_or_else(|| (today().max(self.d.journal[index].date.clone()), String::new()));
        let mut posted = None;
        CollapsingHeader::new("Reverse transaction").id_salt(key).show(ui, |ui| {
            muted(ui, "Post an opposite entry to correct the books. This does not move money or remove the original posting.");
            date_field(ui, "Reversal date", &mut date);
            field(ui, "Reason", &mut reason);
            let open_period = self.d.settings.lock_date.is_empty() || date > self.d.settings.lock_date;
            if !open_period { muted(ui, "Choose a reversal date in an open period."); }
            if ui.add_enabled(open_period && date_valid(&date) && !reason.trim().is_empty(), Button::new("Post reversal")).clicked() {
                self.unlock = false;
                self.commit(|d| { posted = Some(d.reverse_journal(index, &date, &reason)?); Ok(()) });
            }
        });
        if let Some(reversal) = posted.filter(|_| self.error.is_empty()) {
            ui.data_mut(|data| data.remove::<(String, String)>(key));
            self.open_record(Target::Journal(reversal), false);
            self.notice = "Reversal posted. The original entry was kept.".into();
        } else {
            ui.data_mut(|data| data.insert_temp(key, (date, reason)));
        }
    }
    pub(super) fn has_other_open_editors(&self) -> bool {
        self.nav.tabs.iter().enumerate().any(|(index, tab)| {
            index != self.nav.active && editing(&tab.current)
        })
    }
    fn open_search_target(&mut self, target: Target, new_tab: bool) {
        self.open_record(target.clone(), new_tab);
        match target {
            Target::Customer(id) => if let Some(c) = self.d.customers.iter().find(|c| c.id == id) {
                self.customer = c.clone();
                self.customer_tab = 0;
                self.work.return_to.clear();
                self.dialog = "customer".into();
            },
            Target::Stored(group, key) if group == "ops.vendors" => {
                let id = key.strip_prefix("id:").and_then(|id| id.parse::<u64>().ok());
                if let Some(v) = self.d.ops.vendors.iter().find(|v| Some(v.id) == id) {
                    self.work.vendor = v.clone();
                    self.workspace_tab = 0;
                    self.dialog = "vendor".into();
                }
            }
            _ => {}
        }
    }
    pub(super) fn current_page_label(&self) -> &'static str {
        page_name(self.page)
    }
    pub(super) fn preserve_document_editor(&mut self) {
        if matches!(self.dialog.as_str(), "invoice" | "expense" | "wages")
            || self.work.return_to == "invoice" && self.dialog == "customer"
        {
            self.new_tab(false);
        }
    }
    pub(super) fn navigate_sidebar(&mut self, page: usize) {
        self.preserve_document_editor();
        self.navigate_page(page);
    }
    pub(super) fn navigate_page(&mut self, page: usize) {
        self.sync_navigation();
        if page == 4 {
            self.work.purchase_tab = 1;
        }
        self.pending_workspace_close = false;
        self.pending_workspace_close_dialog.clear();
        self.page = page;
        self.dialog.clear();
        self.record = None;
        self.unlock = false;
        self.search = self.page_queries[page.min(self.page_queries.len() - 1)].clone();
    }
    pub(super) fn open_global_search(&mut self) {
        // Search is a workspace; the top query never becomes a local page filter.
        let query = self.global_query.clone();
        self.preserve_document_editor();
        self.global_query = query;
        self.pending_workspace_close = false;
        self.pending_workspace_close_dialog.clear();
        self.page = 10;
        self.dialog.clear();
        self.record = None;
    }
    fn close_tab(&mut self, index: usize, confirmed: bool) {
        self.save_current_tab();
        self.pending_workspace_close = false;
        self.pending_workspace_close_dialog.clear();
        if index >= self.nav.tabs.len() {
            return;
        }
        let tab = &self.nav.tabs[index];
        if !confirmed && (editing(&tab.current) || tab.back.iter().chain(&tab.forward).any(editing))
        {
            self.nav.close = Some(index);
            return;
        }
        self.nav.tabs.remove(index);
        if self.nav.tabs.is_empty() {
            self.page = 0;
            self.dialog.clear();
            self.record = None;
            self.nav.active = 0;
            self.ensure_navigation();
        } else {
            if self.nav.active > index {
                self.nav.active -= 1;
            } else if self.nav.active >= self.nav.tabs.len() {
                self.nav.active = self.nav.tabs.len() - 1;
            }
            let view = self.nav.tabs[self.nav.active].current.clone();
            self.restore_view(&view);
        }
        self.nav.close = None;
    }
    pub(super) fn navigation_shortcuts(&mut self, ctx: &Context) {
        use super::shortcuts::Action;
        let Some(action) = self.shortcut_action(ctx) else { return };
        if self.pending_workspace_close || self.nav.close.is_some() { return; }
        match action {
            Action::Invoice | Action::Estimate | Action::Purchase | Action::Customer | Action::Supplier => self.start_shortcut_record(action),
            Action::Overview | Action::Invoices | Action::Employees => {
                self.preserve_active_editor();
                self.navigate_page(match action { Action::Overview => 0, Action::Invoices => 1, _ => 13 });
            }
            Action::NewTab => self.new_tab(false),
            Action::CloseTab => self.close_tab(self.nav.active, false),
            Action::NextTab if !self.nav.tabs.is_empty() => self.switch_tab((self.nav.active + 1) % self.nav.tabs.len()),
            Action::Back => self.history_step(false),
            Action::Forward => self.history_step(true),
            Action::Search => ctx.memory_mut(|m| m.request_focus(Id::new("global_search"))),
            Action::Fullscreen if !self.dialog.is_empty() => {
                self.popup_fullscreen = !self.popup_fullscreen;
                ctx.request_repaint();
            }
            Action::Print if self.selected != 0 => {
                let selected = self.selected;
                self.preserve_active_editor();
                self.prepare_invoice_document(selected);
            }
            _ => {}
        }
    }
    pub(super) fn preserve_active_editor(&mut self) {
        if !self.dialog.is_empty() && editing(&self.capture_view()) {
            self.new_tab(false);
        }
    }
    pub(super) fn start_shortcut_record(&mut self, action: super::shortcuts::Action) {
        use super::shortcuts::Action;
        if self.pending_workspace_close || self.nav.close.is_some() { return; }
        self.preserve_active_editor();
        match action {
            Action::Invoice | Action::Estimate => {
                self.new_invoice();
                self.estimate = action == Action::Estimate;
            }
            Action::Purchase => self.new_expense(),
            Action::Customer => self.new_customer(),
            Action::Supplier => self.new_supplier(),
            _ => {}
        }
    }
    pub(super) fn navigation_bar(&mut self, ctx: &Context) {
        self.ensure_navigation();
        let mut switch = None;
        let mut close = None;
        TopBottomPanel::top("workspace_tabs")
            .frame(
                Frame::new()
                    .fill(card_color())
                    .inner_margin(Margin::symmetric(20, 5)),
            )
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    let tab = &self.nav.tabs[self.nav.active];
                    let back = !tab.back.is_empty();
                    let forward = !tab.forward.is_empty();
                    if ui
                        .add_enabled(back, Button::new("←"))
                        .on_hover_text("Back · Alt+Left")
                        .clicked()
                    {
                        self.history_step(false);
                    }
                    if ui
                        .add_enabled(forward, Button::new("→"))
                        .on_hover_text("Forward · Alt+Right")
                        .clicked()
                    {
                        self.history_step(true);
                    }
                    if ui
                        .button("+ Tab")
                        .on_hover_text("New workspace tab · Ctrl+T")
                        .clicked()
                    {
                        self.new_tab(false);
                    }
                    if ui
                        .button("Duplicate")
                        .on_hover_text("Copy this tab, including its filters and draft")
                        .clicked()
                    {
                        self.new_tab(true);
                    }
                    ScrollArea::horizontal()
                        .id_salt("tab_strip")
                        .max_width(ui.available_width())
                        .show(ui, |ui| {
                            ui.horizontal(|ui| {
                                for (index, tab) in self.nav.tabs.iter().enumerate() {
                                    let title = if index == self.nav.active {
                                        self.friendly_tab_title(&self.capture_view())
                                    } else {
                                        self.friendly_tab_title(&tab.current)
                                    };
                                    let short = title.chars().take(27).collect::<String>();
                                    ui.push_id(tab.id, |ui| {
                                        Frame::new()
                                            .fill(if index == self.nav.active { pale_color() } else { bg_color() })
                                            .corner_radius(5.)
                                            .inner_margin(Margin::symmetric(6, 1))
                                            .show(ui, |ui| {
                                                ui.horizontal(|ui| {
                                                    if ui
                                                        .selectable_label(
                                                            index == self.nav.active,
                                                            RichText::new(short).color(
                                                                if index == self.nav.active {
                                                                    ink()
                                                                } else {
                                                                    ink()
                                                                },
                                                            ),
                                                        )
                                                        .on_hover_text(&title)
                                                        .clicked()
                                                    {
                                                        switch = Some(index);
                                                    }
                                                    if ui
                                                        .small_button("×")
                                                        .on_hover_text("Close tab")
                                                        .clicked()
                                                    {
                                                        close = Some(index);
                                                    }
                                                });
                                            });
                                    });
                                }
                            });
                        });
                });
            });
        if let Some(i) = switch {
            self.switch_tab(i);
        }
        if let Some(i) = close {
            self.close_tab(i, false);
        }
    }
    pub(super) fn navigation_confirmations(&mut self, ctx: &Context) {
        if let Some(index) = self.nav.close {
            Window::new("Close this tab?").id(Id::new("close_tab_confirmation")).collapsible(false).resizable(false).anchor(Align2::CENTER_CENTER,[0.,0.]).show(ctx,|ui|{
                ui.label("This tab or its history contains an entry form. Closing discards its unsaved fields.");
                ui.horizontal(|ui|{
                    if ui.button("Keep tab open").clicked(){self.nav.close=None;}
                    if ui.button("Close & discard tab").clicked(){self.close_tab(index,true);}
                });
            });
        }
    }
    pub(super) fn stash_company_tabs(&mut self, id: &str) {
        self.save_current_tab();
        let tabs = std::mem::take(&mut self.nav.tabs);
        self.nav
            .companies
            .insert(id.into(), (tabs, self.nav.active));
        self.nav.active = 0;
        self.nav.close = None;
    }
    pub(super) fn resume_company_tabs(&mut self, id: &str) {
        self.page_queries = Default::default();
        self.search_groups = Default::default();
        self.global_query.clear();
        self.search_kind = "All types".into();
        self.record = None;
        if let Some((tabs, active)) = self.nav.companies.remove(id) {
            self.nav.tabs = tabs;
            self.nav.active = active;
            let view = self.nav.tabs[active].current.clone();
            self.restore_view(&view);
        } else {
            self.ensure_navigation();
        }
    }
}
#[derive(Clone)]
struct View {
    route: String,
    search_groups: SearchGroups,
    popup_fullscreen: bool,
    work: WorkView,
    global_query: String,
    page_queries: [String; 14],
    record: Option<crate::records::Target>,
    search_kind: String,
    brand: crate::branding::DocumentStyle,
    brand_logo_path: String,
    flow: WorkflowState,
    page: usize,
    search: String,
    filter: String,
    dialog: String,
    selected: u64,
    notice: String,
    error: String,
    from: String,
    to: String,
    period: usize,
    report: usize,
    journal: usize,
    customer: Customer,
    customer_tab: usize,
    workspace_tab: usize,
    lines: Vec<EditLine>,
    invoice_customer: u64,
    invoice_vehicle: usize,
    invoice_date: String,
    due: String,
    mileage: String,
    note: String,
    discount: String,
    total_target: String,
    estimate: bool,
    method: String,
    payment: String,
    payment_date: String,
    reference: String,
    reason: String,
    expense: Expense,
    settings: Settings,
    item: Item,
    item_price: String,
    item_cost: String,
    jmemo: String,
}
impl ShopApp {
    fn capture_view(&self) -> View {
        View {
            route: format!(
                "{}|{}|{}|{}|{:?}|{}|{}|{}|{}|{}",
                self.page,
                self.dialog,
                self.selected,
                self.work.target,
                self.record,
                self.report,
                self.journal,
                self.work.bank_tab,
                self.work.tab,
                self.flow.list_mode
            ),
            search_groups: self.search_groups.clone(),
            popup_fullscreen: self.popup_fullscreen,
            work: self.work.view(),
            global_query: self.global_query.clone(),
            page_queries: self.page_queries.clone(),
            record: self.record.clone(),
            search_kind: self.search_kind.clone(),
            brand: self.brand.clone(),
            brand_logo_path: self.brand_logo_path.clone(),
            flow: self.flow.clone(),
            page: self.page.clone(),
            search: self.search.clone(),
            filter: self.filter.clone(),
            dialog: self.dialog.clone(),
            selected: self.selected.clone(),
            notice: self.notice.clone(),
            error: self.error.clone(),
            from: self.from.clone(),
            to: self.to.clone(),
            period: self.period.clone(),
            report: self.report.clone(),
            journal: self.journal.clone(),
            customer: self.customer.clone(),
            customer_tab: self.customer_tab,
            workspace_tab: self.workspace_tab,
            lines: self.lines.clone(),
            invoice_customer: self.invoice_customer.clone(),
            invoice_vehicle: self.invoice_vehicle.clone(),
            invoice_date: self.invoice_date.clone(),
            due: self.due.clone(),
            mileage: self.mileage.clone(),
            note: self.note.clone(),
            discount: self.discount.clone(),
            total_target: self.total_target.clone(),
            estimate: self.estimate.clone(),
            method: self.method.clone(),
            payment: self.payment.clone(),
            payment_date: self.payment_date.clone(),
            reference: self.reference.clone(),
            reason: self.reason.clone(),
            expense: self.expense.clone(),
            settings: self.settings.clone(),
            item: self.item.clone(),
            item_price: self.item_price.clone(),
            item_cost: self.item_cost.clone(),
            jmemo: self.jmemo.clone(),
        }
    }
    fn restore_view(&mut self, view: &View) {
        self.pending_workspace_close = false;
        self.pending_workspace_close_dialog.clear();
        self.search_groups = view.search_groups.clone();
        self.popup_fullscreen = view.popup_fullscreen;
        self.work.restore_view(&view.work);
        self.global_query = view.global_query.clone();
        self.page_queries = view.page_queries.clone();
        self.record = view.record.clone();
        self.search_kind = view.search_kind.clone();
        self.brand = view.brand.clone();
        self.brand_logo_path = view.brand_logo_path.clone();
        self.flow = view.flow.clone();
        self.page = view.page.clone();
        self.search = view.search.clone();
        self.filter = view.filter.clone();
        self.dialog = view.dialog.clone();
        self.selected = view.selected.clone();
        self.notice = view.notice.clone();
        self.error = view.error.clone();
        self.from = view.from.clone();
        self.to = view.to.clone();
        self.period = view.period.clone();
        self.report = view.report.clone();
        self.journal = view.journal.clone();
        self.customer = view.customer.clone();
        self.customer_tab = view.customer_tab;
        self.workspace_tab = view.workspace_tab;
        self.lines = view.lines.clone();
        self.invoice_customer = view.invoice_customer.clone();
        self.invoice_vehicle = view.invoice_vehicle.clone();
        self.invoice_date = view.invoice_date.clone();
        self.due = view.due.clone();
        self.mileage = view.mileage.clone();
        self.note = view.note.clone();
        self.discount = view.discount.clone();
        self.total_target = view.total_target.clone();
        self.estimate = view.estimate.clone();
        self.method = view.method.clone();
        self.payment = view.payment.clone();
        self.payment_date = view.payment_date.clone();
        self.reference = view.reference.clone();
        self.reason = view.reason.clone();
        self.expense = view.expense.clone();
        self.settings = view.settings.clone();
        self.item = view.item.clone();
        self.item_price = view.item_price.clone();
        self.item_cost = view.item_cost.clone();
        self.jmemo = view.jmemo.clone();
        self.unlock = false;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn opening_wage_entry_preserves_existing_editors() {
        let ctx = Context::default();
        let mut app = ShopApp::from_context(&ctx, None);
        app.new_invoice();
        app.note = "Unfinished invoice".into();
        app.start_wages("");
        assert_eq!(app.dialog, "wages");
        assert_eq!(app.nav.tabs.len(), 2);
        app.navigate_sidebar(13);
        assert_eq!(app.nav.tabs.len(), 3);
        app.switch_tab(1);
        assert_eq!(app.dialog, "wages");
        app.close_tab(1, false);
        assert_eq!(app.nav.close, Some(1));
        app.switch_tab(0);
        assert_eq!(app.note, "Unfinished invoice");
    }

    #[test]
    fn mouse_side_buttons_follow_only_the_active_tabs_history() {
        let ctx = Context::default();
        let mut app = ShopApp::from_context(&ctx, None);
        app.ensure_navigation();
        app.navigate_page(2);
        app.new_tab(false);
        let active = app.active_tab_id();
        app.navigate_page(6);
        let mut mouse = |button, pressed| {
            let _ = ctx.run(RawInput {
                events: vec![Event::PointerButton { pos: Pos2::new(20., 20.), button, pressed, modifiers: Modifiers::NONE }],
                ..Default::default()
            }, |ctx| app.navigation_shortcuts(ctx));
            (app.page, app.active_tab_id())
        };
        assert_eq!(mouse(PointerButton::Extra1, true), (0, active));
        assert_eq!(mouse(PointerButton::Extra1, false), (0, active));
        assert_eq!(mouse(PointerButton::Extra2, true), (6, active));
        assert_eq!(mouse(PointerButton::Extra2, false), (6, active));
        app.switch_tab(0);
        assert_eq!(app.page, 2);
    }

    fn shortcut_frame(app: &mut ShopApp, ctx: &Context, key: Key, modifiers: Modifiers) {
        let _ = ctx.run(RawInput {
            modifiers,
            events: vec![Event::Key { key, physical_key: Some(key), pressed: true, repeat: false, modifiers }],
            ..Default::default()
        }, |ctx| app.navigation_shortcuts(ctx));
        let _ = ctx.run(RawInput {
            events: vec![Event::Key { key, physical_key: Some(key), pressed: false, repeat: false, modifiers }],
            ..Default::default()
        }, |_| {});
    }

    #[test]
    fn new_invoice_shortcut_preserves_open_bill_and_respects_close_confirmation() {
        let ctx = Context::default();
        let mut app = ShopApp::from_context(&ctx, None);
        app.new_expense();
        app.expense.memo = "Unfinished bill".into();
        app.ensure_navigation();
        app.pending_workspace_close = true;
        shortcut_frame(&mut app, &ctx, Key::I, Modifiers::CTRL);
        assert_eq!(app.dialog, "expense");
        assert_eq!(app.nav.tabs.len(), 1);
        app.pending_workspace_close = false;
        shortcut_frame(&mut app, &ctx, Key::I, Modifiers::CTRL);
        assert_eq!(app.dialog, "invoice");
        assert_eq!(app.nav.tabs.len(), 2);
        app.switch_tab(0);
        assert_eq!(app.dialog, "expense");
        assert_eq!(app.expense.memo, "Unfinished bill");
    }

    #[test]
    fn shortcut_capture_blocks_conflicts_and_persists_the_new_binding() {
        use super::super::shortcuts::Action;
        let ctx = Context::default();
        let mut app = ShopApp::from_context(&ctx, None);
        app.page = 8;
        app.settings_tab = 3;
        app.ensure_navigation();
        app.shortcut_capture = Some(Action::Estimate);
        shortcut_frame(&mut app, &ctx, Key::I, Modifiers::CTRL);
        assert_eq!(app.shortcut_capture, Some(Action::Estimate));
        assert!(app.error.contains("New invoice"));
        assert!(app.dialog.is_empty());
        shortcut_frame(&mut app, &ctx, Key::E, Modifiers::CTRL | Modifiers::SHIFT);
        assert_eq!(app.shortcut_capture, None);
        assert!(app.dialog.is_empty());
        app.work.companies = runtime::Companies::load(app.work.companies.root.clone()).unwrap();
        shortcut_frame(&mut app, &ctx, Key::E, Modifiers::CTRL);
        assert!(app.dialog.is_empty());
        shortcut_frame(&mut app, &ctx, Key::E, Modifiers::CTRL | Modifiers::SHIFT);
        assert_eq!(app.dialog, "invoice");
        assert!(app.estimate);
    }

    #[test]
    fn sidebar_keeps_incomplete_invoice_and_bill_in_their_original_tabs() {
        let ctx = Context::default();
        for mode in ["invoice", "expense"] {
            let mut app = ShopApp::from_context(&ctx, None);
            app.dialog = mode.into();
            app.note = "Unfinished customer note".into();
            app.lines[0].price = "12+".into();
            app.work.purchase_lines[0].net = "40+".into();
            app.pending_workspace_close = true;
            app.pending_workspace_close_dialog = mode.into();
            let before = (app.d.invoices.len(), app.d.expenses.len());

            app.navigate_sidebar(13);
            assert_eq!(app.page, 13);
            assert!(app.dialog.is_empty());
            assert_eq!(app.nav.tabs.len(), 2);
            app.switch_tab(0);
            assert_eq!(app.dialog, mode);
            assert_eq!(app.note, "Unfinished customer note");
            assert_eq!(app.lines[0].price, "12+");
            assert_eq!(app.work.purchase_lines[0].net, "40+");
            assert_eq!(before, (app.d.invoices.len(), app.d.expenses.len()));
            app.close_tab(0, false);
            assert_eq!(app.nav.close, Some(0));
            assert_eq!(app.nav.tabs.len(), 2);
        }
    }
    fn frame(app: &mut ShopApp, ctx: &Context, events: Vec<Event>, mode: usize) -> FullOutput {
        ctx.run(
            RawInput {
                screen_rect: Some(Rect::from_min_size(
                    Pos2::ZERO,
                    vec2(1440., if mode == 0 { 1800. } else { 940. }),
                )),
                events,
                ..Default::default()
            },
            |ctx| {
                CentralPanel::default().show(ctx, |ui| match mode {
                    0 => app.invoice_editor(ui),
                    1 => app.journals(ui),
                    2 => app.record_search_results(ui, true),
                    3 => {
                        app.page_search_bar(ui);
                    }
                    _ => app.record_detail(ui),
                });
            },
        )
    }
    fn click(app: &mut ShopApp, ctx: &Context, pos: Pos2, mode: usize) {
        frame(
            app,
            ctx,
            vec![
                Event::PointerMoved(pos),
                Event::PointerButton {
                    pos,
                    button: PointerButton::Primary,
                    pressed: true,
                    modifiers: Modifiers::NONE,
                },
            ],
            mode,
        );
        frame(
            app,
            ctx,
            vec![Event::PointerButton {
                pos,
                button: PointerButton::Primary,
                pressed: false,
                modifiers: Modifiers::NONE,
            }],
            mode,
        );
    }
    fn text_position(out: &FullOutput, needle: &str) -> Pos2 {
        out.shapes
            .iter()
            .find_map(|shape| match &shape.shape {
                Shape::Text(t) if t.galley.job.text.contains(needle) => {
                    Some(t.pos + t.galley.size() * 0.5)
                }
                _ => None,
            })
            .unwrap_or_else(|| panic!("Text not rendered: {needle}"))
    }
    #[test]
    fn invoice_search_shows_customer_vehicle_and_amounts_without_opening_record() {
        let ctx = Context::default();
        let mut app = ShopApp::from_context(&ctx, None);
        let index = app.d.invoices.iter().position(|i| {
            i.status == "Posted" && !app.d.is_estimate(i) && !app.d.vehicle_name(i).is_empty()
        }).unwrap();
        let mut invoice = app.d.invoices[index].clone();
        invoice.note = "Call before starting work".into();
        invoice.lines[0].description = "Inspect front brakes".into();
        invoice.lines[0].category = "Labour".into();
        invoice.lines[0].hours = 125;
        invoice.lines[0].qty = 2;
        invoice.lines[0].price = 9000;
        let mut extra = invoice.lines[0].clone();
        extra.description = "Brake pads".into();
        extra.category = "Parts".into();
        extra.qty = 3;
        extra.price = 2500;
        invoice.lines.resize(4, extra.clone());
        extra.description = "Brake hardware".into();
        invoice.lines.push(extra);
        app.d.invoices[index] = invoice.clone();
        let details = [
            format!("Customer: {}", app.d.customer(invoice.customer)),
            format!("Vehicle: {}", app.d.vehicle_name(&invoice)),
            format!("Subtotal: {}", money(invoice.subtotal())),
            format!("HST: {}", money(invoice.hst())),
            format!("Total: {}", money(invoice.total())),
            format!("Balance due: {}", money(app.d.balance(&invoice))),
            "Customer notes: Call before starting work".into(),
            "Inspect front brakes · Qty 2 × $90.00 = $180.00".into(),
            "Brake hardware · Qty 3 × $25.00 = $75.00".into(),
        ];
        app.global_query = invoice.number.clone();
        app.search_kind = "Invoice".into();
        app.page = 10;
        let output = frame(&mut app, &ctx, vec![], 2);
        assert!(!output.shapes.iter().any(|shape| matches!(&shape.shape,
            Shape::Text(text) if text.galley.job.text.contains("1.25 h") || text.galley.job.text.contains("2.50 h")
        )));
        for detail in &details {
            text_position(&output, detail);
        }
        assert!(app.dialog.is_empty());
        click(&mut app, &ctx, text_position(&output, &details[0]), 2);
        assert_eq!(app.dialog, "customer");
        assert_eq!(app.customer.id, invoice.customer);
        app.sync_navigation();
        assert_eq!(app.account_back_label(), Some("Back to search results"));
        app.history_step(false);
        assert_eq!(app.global_query, invoice.number);
        let output = frame(&mut app, &ctx, vec![], 2);
        click(&mut app, &ctx, text_position(&output, &details[1]), 2);
        assert_eq!(app.dialog, "vehicle_card");
        assert_eq!(app.record, Some(Target::Vehicle(invoice.customer, invoice.vehicle)));
    }

    #[test]
    fn vehicle_matches_are_grouped_under_a_single_customer_result() {
        let ctx = Context::default();
        let mut app = ShopApp::from_context(&ctx, None);
        let customer = &mut app.d.customers[0];
        customer.name = "Grouping Test Customer".into();
        customer.vehicles = vec![Vehicle {
            name: "First test vehicle".into(),
            plate: "GROUPTEST-01".into(),
            ..Default::default()
        }, Vehicle {
            name: "Second test vehicle".into(),
            plate: "GROUPTEST-02".into(),
            ..Default::default()
        }];
        let id = customer.id;
        app.global_query = "GROUPTEST".into();
        app.search_kind = "Vehicle".into();
        app.page = 10;
        let output = frame(&mut app, &ctx, vec![], 2);
        text_position(&output, "Customers & vehicles · 1");
        text_position(&output, "Grouping Test Customer");
        text_position(&output, "Vehicle: First test vehicle");
        assert_eq!(output.shapes.iter().filter(|shape| {
            matches!(&shape.shape, Shape::Text(text) if text.galley.job.text == "Open in new tab")
        }).count(), 1);
        let pos = text_position(&output, "Vehicle: Second test vehicle");
        click(&mut app, &ctx, pos, 2);
        assert_eq!(app.record, Some(Target::Vehicle(id, 1)));
        assert_eq!(app.dialog, "vehicle_card");
    }

    #[test]
    fn clearing_discount_keeps_totals_and_can_save_an_invoice_or_estimate() {
        let ctx = Context::default();
        let mut app = ShopApp::from_context(&ctx, None);
        app.new_invoice();
        app.select_invoice_customer(app.d.customers[0].id);
        app.lines = vec![EditLine {
            desc: "Test labour".into(),
            price: "100.00".into(),
            hours: "1".into(),
            ..Default::default()
        }];
        app.discount = "10.00".into();
        frame(&mut app, &ctx, vec![], 0);
        ctx.memory_mut(|m| m.request_focus(Id::new("invoice_discount")));
        frame(
            &mut app,
            &ctx,
            vec![Event::Key {
                key: Key::A,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: Modifiers {
                    ctrl: true,
                    command: true,
                    ..Modifiers::NONE
                },
            }],
            0,
        );
        let out = frame(
            &mut app,
            &ctx,
            vec![Event::Key {
                key: Key::Backspace,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: Modifiers::NONE,
            }],
            0,
        );
        assert!(app.discount.is_empty());
        assert_eq!(app.draft().unwrap().subtotal(), 10000);
        assert_eq!(app.draft().unwrap().total(), 11300);
        let _ = text_position(&out, "$113.00");
        for estimate in [false, true] {
            app.estimate = estimate;
            app.discount = "  ".into();
            assert_eq!(app.draft().unwrap().discount, 0);
        }
        app.discount = "invalid".into();
        assert!(app.draft().is_err());
        app.discount.clear();
        app.estimate = false;
        let out = frame(&mut app, &ctx, vec![], 0);
        let pos = text_position(&out, "Create invoice");
        let count = app.d.invoices.len();
        click(&mut app, &ctx, pos, 0);
        assert!(app.error.is_empty(), "{}", app.error);
        assert_eq!(app.d.invoices.len(), count + 1);
        assert_eq!(app.d.invoices.last().unwrap().discount, 0);
        app.new_invoice();
        app.select_invoice_customer(app.d.customers[0].id);
        app.estimate = true;
        app.discount = " ".into();
        app.lines = vec![EditLine {
            desc: "Blank-discount quote".into(),
            price: "80.00".into(),
            hours: "1".into(),
            ..Default::default()
        }];
        let out = frame(&mut app, &ctx, vec![], 0);
        let pos = text_position(&out, "Save estimate");
        click(&mut app, &ctx, pos, 0);
        assert!(app.error.is_empty(), "{}", app.error);
        let quote = app.d.invoices.last().unwrap();
        assert!(app.d.is_estimate(quote));
        assert_eq!(quote.discount, 0);
        assert_eq!(quote.total(), 9040);
    }
    #[test]
    fn tabs_keep_drafts_and_filters_and_closing_a_draft_requires_confirmation() {
        let ctx = Context::default();
        let mut app = ShopApp::from_context(&ctx, None);
        app.new_invoice();
        app.note = "Do not lose this draft".into();
        app.lines[0].desc = "Retained labour".into();
        app.page_queries[1] = "first tab filter".into();
        app.work.memo = "Retained purchase memo".into();
        app.ensure_navigation();
        app.sync_navigation();
        app.new_tab(false);
        app.navigate_page(2);
        app.page_queries[2] = "Sarah".into();
        app.note = "Other tab state".into();
        app.sync_navigation();
        app.switch_tab(0);
        assert_eq!(app.dialog, "invoice");
        assert_eq!(app.note, "Do not lose this draft");
        assert_eq!(app.lines[0].desc, "Retained labour");
        assert_eq!(app.work.memo, "Retained purchase memo");
        assert_eq!(app.page_queries[1], "first tab filter");
        app.close_tab(0, false);
        assert_eq!(app.nav.close, Some(0));
        assert_eq!(app.nav.tabs.len(), 2);
        app.nav.close = None;
        app.switch_tab(1);
        assert_eq!(app.page, 2);
        assert_eq!(app.page_queries[2], "Sarah");
        assert_eq!(app.note, "Other tab state");
    }
    #[test]
    fn closing_estimate_workflows_or_company_creation_requires_confirmation() {
        for mode in ["convert_estimate", "renew_estimate", "companies"] {
            let ctx = Context::default();
            let mut app = ShopApp::from_context(&ctx, None);
            app.dialog = mode.into();
            app.ensure_navigation();

            app.close_tab(0, false);

            assert_eq!(app.nav.close, Some(0), "{mode}");
            assert_eq!(app.nav.tabs.len(), 1);
        }
    }
    #[test]
    fn pending_close_confirmation_does_not_follow_navigation_or_tabs() {
        let ctx = Context::default();
        let mut app = ShopApp::from_context(&ctx, None);
        app.ensure_navigation();
        app.dialog = "invoice".into();
        app.sync_navigation();
        app.pending_workspace_close = true;

        app.navigate_page(2);
        assert!(!app.pending_workspace_close);

        app.new_tab(false);
        app.pending_workspace_close = true;
        app.switch_tab(0);
        assert!(!app.pending_workspace_close);
    }
    #[test]
    fn back_and_forward_restore_filters_dates_and_record_selection() {
        let ctx = Context::default();
        let mut app = ShopApp::from_context(&ctx, None);
        app.page = 7;
        app.journal = 3;
        app.from = "2000-01-01".into();
        app.to = "2099-12-31".into();
        app.page_queries[7] = "revenue".into();
        app.ensure_navigation();
        let id = app.d.invoices[0].id;
        app.open_record(Target::Document(id), false);
        app.sync_navigation();
        assert_eq!(app.selected, id);
        app.history_step(false);
        assert_eq!(app.page, 7);
        assert_eq!(app.journal, 3);
        assert_eq!(app.from, "2000-01-01");
        assert_eq!(app.page_queries[7], "revenue");
        app.history_step(true);
        assert_eq!(app.selected, id);
        assert_eq!(app.dialog, "detail");
    }
    #[test]
    fn journal_transaction_click_opens_its_invoice_and_manual_entries_still_open() {
        let ctx = Context::default();
        let mut app = ShopApp::from_context(&ctx, None);
        app.page = 7;
        app.journal = 3;
        app.from = "0000-01-01".into();
        app.to = "9999-12-31".into();
        let index = app
            .d
            .journal
            .iter()
            .position(|e| app.d.invoices.iter().any(|i| i.number == e.reference))
            .unwrap();
        let reference = app.d.journal[index].reference.clone();
        let id = app
            .d
            .invoices
            .iter()
            .find(|i| i.number == reference)
            .unwrap()
            .id;
        app.search = reference.clone();
        frame(&mut app, &ctx, vec![], 1);
        let out = frame(&mut app, &ctx, vec![], 1);
        let pos = text_position(&out, &reference);
        click(&mut app, &ctx, pos, 1);
        assert_eq!(app.selected, id);
        assert_eq!(app.dialog, "detail");
        let index = app.d.journal.len();
        app.d.journal.push(Entry {
            journal: "General".into(),
            date: today(),
            reference: "Manual opening".into(),
            memo: "Manual test".into(),
            splits: vec![
                ("Bank account".into(), 5000),
                ("Owner contributions".into(), -5000),
            ],
        });
        app.invalidate_record_search();
        app.page = 7;
        // Before expanding the row, a split account remains searchable but is not rendered.
        app.search = "Manual test Owner contrib*".into();
        frame(&mut app, &ctx, vec![], 1);
        let out = frame(&mut app, &ctx, vec![], 1);
        let reference_pos = text_position(&out, "Manual opening");
        let entry_pos = text_position(&out, "Entry");
        assert!(entry_pos.x > reference_pos.x);
        assert!((entry_pos.y - reference_pos.y).abs() < 4., "{entry_pos:?} vs {reference_pos:?}");
        assert!(!out.shapes.iter().any(|shape| matches!(
            &shape.shape, Shape::Text(t) if t.galley.job.text == "Owner contributions"
        )));
        let split_toggle = out.shapes.iter().find_map(|shape| match &shape.shape {
            Shape::Text(t) if t.galley.job.text == "+" => Some(t.pos + t.galley.size() * 0.5),
            _ => None,
        }).expect("split toggle");
        click(&mut app, &ctx, split_toggle, 1);
        let out = frame(&mut app, &ctx, vec![], 1);
        assert!(text_position(&out, "Owner contributions").y > reference_pos.y);
        click(&mut app, &ctx, text_position(&out, "Entry"), 1);
        assert_eq!(app.record, Some(Target::Journal(index)));
        app.open_journal_source(index);
        assert_eq!(app.record, Some(Target::Journal(index)));
        let out = frame(&mut app, &ctx, vec![], 4);
        let _ = text_position(&out, "DEBIT");
    }
    #[test]
    fn global_search_is_independent_of_page_queries_dates_and_company_tabs() {
        let ctx = Context::default();
        let mut app = ShopApp::from_context(&ctx, None);
        app.page = 1;
        app.page_queries[1] = "invoice query".into();
        app.from = "2099-01-01".into();
        app.to = "2099-12-31".into();
        app.ensure_navigation();
        app.global_query = "Sarah".into();
        app.open_global_search();
        app.sync_navigation();
        assert_eq!(app.page_queries[1], "invoice query");
        let out = frame(&mut app, &ctx, vec![], 2);
        let _ = text_position(&out, "Sarah Chen");
        app.history_step(false);
        assert_eq!(app.page, 1);
        assert_eq!(app.page_queries[1], "invoice query");
        app.navigate_page(2);
        app.page_queries[2] = "customer query".into();
        frame(&mut app, &ctx, vec![], 3);
        assert_eq!(app.search, "customer query");
        app.navigate_page(1);
        frame(&mut app, &ctx, vec![], 3);
        assert_eq!(app.search, "invoice query");
        app.new_invoice();
        app.note = "Company A unfinished invoice".into();
        app.sync_navigation();
        let original = app.work.companies.active.clone();
        let second = app
            .work
            .companies
            .create("Search Company B", "Corporation", None)
            .unwrap();
        app.switch_company(&second);
        assert!(app.page_queries.iter().all(String::is_empty));
        assert!(app.global_query.is_empty());
        app.switch_company(&original);
        assert_eq!(app.note, "Company A unfinished invoice");
        assert_eq!(app.dialog, "invoice");
    }
    #[test]
    fn opening_search_result_in_new_tab_keeps_the_originating_results() {
        let ctx = Context::default();
        let mut app = ShopApp::from_context(&ctx, None);
        app.page = 10;
        app.global_query = "Sarah".into();
        app.ensure_navigation();
        app.refresh_record_search();
        let target = app
            .nav
            .index
            .iter()
            .find(|r| r.kind == "Customer" && r.title == "Sarah Chen")
            .unwrap()
            .target
            .clone();
        app.open_record(target.clone(), true);
        app.sync_navigation();
        assert_eq!(app.nav.tabs.len(), 2);
        assert_eq!(app.record, Some(target));
        app.switch_tab(0);
        assert_eq!(app.page, 10);
        assert_eq!(app.global_query, "Sarah");
    }
    #[test]
    fn customer_shortcuts_clear_only_document_query_and_saved_changes_refresh_search() {
        let ctx = Context::default();
        let mut app = ShopApp::from_context(&ctx, None);
        app.page_queries[1] = "Unrelated invoice filter".into();
        app.page_queries[2] = "Keep customer filter".into();
        app.show_customer_documents(app.d.customers[0].id, true);
        assert!(app.page_queries[1].is_empty());
        assert_eq!(app.page_queries[2], "Keep customer filter");
        app.refresh_record_search();
        app.commit(|d| {
            d.customers[0].phone = "416-999-1122".into();
            d.log("Updated test phone");
            Ok(())
        });
        assert!(app.error.is_empty(), "{}", app.error);
        app.refresh_record_search();
        assert!(app
            .nav
            .index
            .iter()
            .any(|r| r.kind == "Customer" && records::matches("4169991122", &r.text)));
    }
    #[test]
    fn search_categories_count_all_results_and_can_be_selected_and_collapsed() {
        let ctx = Context::default();
        let mut app = ShopApp::from_context(&ctx, None);
        app.page = 10;
        for n in 0..150 {
            app.d.audit.push(Audit {
                time: today(),
                action: format!("Additional audit event {n}"),
            });
        }
        frame(&mut app, &ctx, vec![], 2);
        let out = frame(&mut app, &ctx, vec![], 2);
        let count = app
            .nav
            .index
            .iter()
            .filter(|r| records::category(r) == "History & audit")
            .count();
        let _ = text_position(&out, &format!("History & audit ({count})"));
        let pos = text_position(&out, "Customers & vehicles (");
        click(&mut app, &ctx, pos, 2);
        assert_eq!(app.search_groups.selected, "Customers & vehicles");
        let out = frame(&mut app, &ctx, vec![], 2);
        let _ = text_position(&out, "▾ Customers & vehicles ·");
        let pos = text_position(&out, "Collapse all");
        click(&mut app, &ctx, pos, 2);
        assert!(app.search_groups.closed.contains("Customers & vehicles"));
        let out = frame(&mut app, &ctx, vec![], 2);
        let pos = text_position(&out, "Expand all");
        click(&mut app, &ctx, pos, 2);
        assert!(app.search_groups.closed.is_empty());
        app.ensure_navigation();
        app.sync_navigation();
        app.new_tab(false);
        assert!(app.search_groups.selected.is_empty());
        app.switch_tab(0);
        assert_eq!(app.search_groups.selected, "Customers & vehicles");
    }
}
