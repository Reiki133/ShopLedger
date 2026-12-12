use super::*;
use chrono::{Days, Months};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Section {
    Sales = 0,
    DirectCosts,
    Overhead,
    OtherIncome,
    OtherExpenses,
}

impl Section {
    fn account(account: &Account) -> Option<Self> {
        match (account.kind.as_str(), account.reporting_class()) {
            ("Revenue", "Other") => Some(Self::OtherIncome),
            ("Revenue", _) => Some(Self::Sales),
            ("Expense", "COGS") => Some(Self::DirectCosts),
            ("Expense", "SG&A") => Some(Self::Overhead),
            ("Expense", _) => Some(Self::OtherExpenses),
            _ => None,
        }
    }

    fn amount(self, signed_split: i64) -> i64 {
        match self {
            Self::Sales | Self::OtherIncome => -signed_split,
            _ => signed_split,
        }
    }
}

#[derive(Clone, Copy, Default)]
pub(super) struct Profit([i64; 5]);

impl Profit {
    fn section(self, section: Section) -> i64 {
        self.0[section as usize]
    }

    pub(super) fn revenue(self) -> i64 {
        self.section(Section::Sales) + self.section(Section::OtherIncome)
    }

    pub(super) fn costs(self) -> i64 {
        self.section(Section::DirectCosts)
            + self.section(Section::Overhead)
            + self.section(Section::OtherExpenses)
    }

    pub(super) fn gross(self) -> i64 {
        self.section(Section::Sales) - self.section(Section::DirectCosts)
    }

    pub(super) fn operating(self) -> i64 {
        self.gross() - self.section(Section::Overhead)
    }

    pub(super) fn net(self) -> i64 {
        self.revenue() - self.costs()
    }

    pub(super) fn gross_margin(self) -> Option<f64> {
        percentage(self.gross(), self.section(Section::Sales))
    }

    pub(super) fn operating_margin(self) -> Option<f64> {
        percentage(self.operating(), self.section(Section::Sales))
    }

    pub(super) fn net_margin(self) -> Option<f64> {
        percentage(self.net(), self.revenue())
    }
}

fn percentage(profit: i64, revenue: i64) -> Option<f64> {
    (revenue > 0).then(|| profit as f64 / revenue as f64 * 100.)
}

pub(super) fn margin_text(value: Option<f64>) -> String {
    value.map_or_else(|| "—".into(), |value| format!("{value:.1}%"))
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Period {
    pub(super) label: String,
    pub(super) from: String,
    pub(super) to: String,
}

impl Period {
    pub(super) fn new(label: impl Into<String>, from: &str, to: &str) -> Self {
        Self {
            label: label.into(),
            from: from.into(),
            to: to.into(),
        }
    }

    fn contains(&self, date: &str) -> bool {
        self.from.as_str() <= date && date <= self.to.as_str()
    }

    fn dates(&self) -> Option<(NaiveDate, NaiveDate)> {
        Some((
            NaiveDate::parse_from_str(&self.from, "%Y-%m-%d").ok()?,
            NaiveDate::parse_from_str(&self.to, "%Y-%m-%d").ok()?,
        ))
    }

    fn comparison(&self, mode: usize) -> Option<Self> {
        let (from, to) = self.dates()?;
        let (label, from, to) = if mode == 1 {
            (
                "Prior year",
                from.checked_sub_months(Months::new(12))?,
                to.checked_sub_months(Months::new(12))?,
            )
        } else {
            let days = (to - from).num_days().try_into().ok()?;
            let end = from.pred_opt()?;
            (
                "Previous period",
                end.checked_sub_days(Days::new(days))?,
                end,
            )
        };
        let (from, to) = (from.to_string(), to.to_string());
        (date_valid(&from) && date_valid(&to)).then(|| Self::new(label, &from, &to))
    }

    pub(super) fn months(&self) -> Vec<Self> {
        let Some((from, to)) = self.dates() else {
            return vec![];
        };
        let mut month = from.with_day(1).unwrap();
        let mut periods = Vec::new();
        while month <= to {
            let next = month.checked_add_months(Months::new(1));
            let last = next
                .and_then(|date| date.pred_opt())
                .map_or(to, |date| date.min(to));
            periods.push(Self::new(
                month.format("%b %Y").to_string(),
                &month.max(from).to_string(),
                &last.to_string(),
            ));
            let Some(next) = next else { break };
            month = next;
        }
        periods
    }
}

struct AccountActivity<'a> {
    name: &'a str,
    section: Section,
    amounts: Vec<i64>,
    transactions: BTreeMap<usize, i64>,
}

pub(super) struct Matrix<'a> {
    pub(super) totals: Vec<Profit>,
    accounts: BTreeMap<&'a str, AccountActivity<'a>>,
}

impl<'a> Matrix<'a> {
    pub(super) fn new(data: &'a Data, periods: &[Period], drilldown: bool) -> Self {
        let classes = data
            .ops
            .accounts
            .iter()
            .filter_map(|account| Some((account.name.as_str(), Section::account(account)?)))
            .collect::<BTreeMap<_, _>>();
        let mut result = Self {
            totals: vec![Profit::default(); periods.len()],
            accounts: BTreeMap::new(),
        };
        // Month buckets are ordered and disjoint; comparisons may overlap (e.g. a multi-year selection).
        let tail = periods.get(1..).unwrap_or_default();
        let partitioned = tail.windows(2).all(|pair| pair[0].to < pair[1].from);
        for (index, entry) in data.journal.iter().enumerate() {
            let tail_start = if partitioned {
                tail.partition_point(|period| period.to < entry.date)
            } else {
                0
            };
            let tail_end = if partitioned {
                (tail_start + 1).min(tail.len())
            } else {
                tail.len()
            };
            let columns = (0..periods.len().min(1)).chain((tail_start + 1)..(tail_end + 1));
            for (match_index, col) in columns
                .filter(|&col| periods[col].contains(&entry.date))
                .enumerate()
            {
                for (name, amount) in &entry.splits {
                    let Some(&section) = classes.get(name.as_str()) else {
                        continue;
                    };
                    let amount = section.amount(*amount);
                    result.totals[col].0[section as usize] += amount;
                    if drilldown && amount != 0 {
                        let account =
                            result
                                .accounts
                                .entry(name)
                                .or_insert_with(|| AccountActivity {
                                    name,
                                    section,
                                    amounts: vec![0; periods.len()],
                                    transactions: BTreeMap::new(),
                                });
                        account.amounts[col] += amount;
                        if match_index == 0 {
                            *account.transactions.entry(index).or_default() += amount;
                        }
                    }
                }
            }
        }
        result
    }
}

#[derive(Clone, Copy)]
enum Row {
    Section(Section),
    Money(&'static str, fn(Profit) -> i64),
    Margin(&'static str, fn(Profit) -> Option<f64>),
}

const ROWS: &[Row] = &[
    Row::Section(Section::Sales),
    Row::Section(Section::DirectCosts),
    Row::Money("Gross profit", Profit::gross),
    Row::Margin("Gross margin", Profit::gross_margin),
    Row::Section(Section::Overhead),
    Row::Money("Operating profit", Profit::operating),
    Row::Margin("Operating margin", Profit::operating_margin),
    Row::Section(Section::OtherIncome),
    Row::Section(Section::OtherExpenses),
    Row::Money("Net profit", Profit::net),
    Row::Margin("Net margin", Profit::net_margin),
];

#[derive(serde::Serialize, serde::Deserialize)]
pub(crate) struct ProfitSummary {
    pub(crate) from: String,
    pub(crate) to: String,
    pub(crate) previous: Option<(String, String)>,
    pub(crate) rows: Vec<ProfitSummaryRow>,
}

#[derive(serde::Serialize, serde::Deserialize)]
pub(crate) struct ProfitSummaryRow {
    pub(crate) label: String,
    pub(crate) selected: String,
    pub(crate) previous: Option<String>,
}

pub(crate) fn profit_summary(data: &Data, from: &str, to: &str) -> ProfitSummary {
    let selected = Period::new("Selected period", from, to);
    let mut periods = vec![selected.clone()];
    periods.extend(selected.comparison(0));
    let matrix = Matrix::new(data, &periods, false);
    let rows = ROWS
        .iter()
        .map(|row| {
            let value = |profit: Profit| match row {
                Row::Section(section) => money(profit.section(*section)),
                Row::Money(_, get) => money(get(profit)),
                Row::Margin(_, get) => margin_text(get(profit)),
            };
            let label = match row {
                Row::Section(section) => section_label(*section),
                Row::Money(label, _) | Row::Margin(label, _) => *label,
            };
            ProfitSummaryRow {
                label: label.into(),
                selected: value(matrix.totals[0]),
                previous: matrix.totals.get(1).copied().map(value),
            }
        })
        .collect();
    ProfitSummary {
        from: from.into(),
        to: to.into(),
        previous: periods
            .get(1)
            .map(|period| (period.from.clone(), period.to.clone())),
        rows,
    }
}

fn section_label(section: Section) -> &'static str {
    match section {
        Section::Sales => "Operating revenue",
        Section::DirectCosts => "Cost of goods sold",
        Section::Overhead => "Operating expenses (SG&A)",
        Section::OtherIncome => "Other revenue",
        Section::OtherExpenses => "Other expenses",
    }
}

fn amount_cells(ui: &mut Ui, values: &[i64], variance: bool, strong: bool) {
    for &value in values {
        matrix_cell(ui, money(value), strong);
    }
    if variance {
        let delta = values[0] - values[1];
        let plus = if delta > 0 { "+" } else { "" };
        matrix_cell(ui, format!("{plus}{}", money(delta)), strong);
    }
}

fn matrix_cell(ui: &mut Ui, text: String, strong: bool) -> Response {
    numeric_cell(ui, text, strong, 116.)
}

fn numeric_cell(ui: &mut Ui, text: String, strong: bool, width: f32) -> Response {
    let color = if strong {
        ui.visuals().strong_text_color()
    } else {
        ui.visuals().text_color()
    };
    let galley = ui
        .painter()
        .layout_no_wrap(text, TextStyle::Monospace.resolve(ui.style()), color);
    let size = galley.size();
    let (rect, response) = ui.allocate_exact_size(
        vec2(width.max(size.x + 12.), size.y.max(18.)),
        Sense::hover(),
    );
    if ui.is_rect_visible(rect) {
        let pos = pos2(rect.right() - 6. - size.x, rect.center().y - size.y / 2.);
        ui.painter().galley(pos, galley, color);
    }
    response
}

fn toggle(ui: &mut Ui, open: &mut bool, enabled: bool, depth: usize, label: &str) {
    ui.horizontal(|ui| {
        ui.add_space(depth as f32 * 16.);
        let prefix = if !enabled {
            "    "
        } else if *open {
            "▾  "
        } else {
            "▸  "
        };
        if ui
            .add_enabled(
                enabled,
                Button::new(format!("{prefix}{label}")).frame(false),
            )
            .clicked()
        {
            *open = !*open;
        }
    });
}

#[derive(Clone, Default)]
struct Expansion {
    sections: BTreeSet<usize>,
    accounts: BTreeSet<String>,
    transactions: BTreeSet<(String, usize)>,
}

impl ShopApp {
    pub(super) fn open_pnl_period(&mut self, from: String, to: String, preset: usize) {
        self.navigate_page(6);
        self.report = 0;
        self.work.extra_report = 0;
        self.period = preset;
        self.from = from;
        self.to = to;
    }

    pub(super) fn monthly_margin_kpis(&mut self, ui: &mut Ui) {
        let months = Period::new("", &self.from, &self.to).months();
        let totals = Matrix::new(&self.d, &months, false).totals;
        let mut open = None;
        card().show(ui, |ui| {
            ui.label(RichText::new("Monthly margin analysis").size(20.).strong());
            muted(
                ui,
                "Select a month to open its staged P&L and trace the postings.",
            );
            ui.add_space(10.);
            ScrollArea::horizontal()
                .id_salt("kpi_scroll")
                .show(ui, |ui| {
                    Grid::new("monthly_kpis")
                        .num_columns(14)
                        .spacing([8., 4.])
                        .striped(true)
                        .show(ui, |ui| {
                            muted(ui, "MONTH");
                            for title in [
                                "Op. sales",
                                "COGS",
                                "Gross profit",
                                "Gross margin",
                                "SG&A",
                                "Op. profit",
                                "Op. margin",
                                "Other revenue",
                                "Other expenses",
                                "Total revenue",
                                "Total costs",
                                "Net profit",
                                "Net margin",
                            ] {
                                numeric_cell(ui, title.into(), true, 82.);
                            }
                            ui.end_row();
                            for (month, profit) in months.iter().zip(totals).rev() {
                                if ui
                                    .link(&month.label)
                                    .on_hover_text(format!("{} to {}", month.from, month.to))
                                    .clicked()
                                {
                                    open = Some(month.clone());
                                }
                                for value in [
                                    money(profit.section(Section::Sales)),
                                    money(profit.section(Section::DirectCosts)),
                                    money(profit.gross()),
                                    margin_text(profit.gross_margin()),
                                    money(profit.section(Section::Overhead)),
                                    money(profit.operating()),
                                    margin_text(profit.operating_margin()),
                                    money(profit.section(Section::OtherIncome)),
                                    money(profit.section(Section::OtherExpenses)),
                                    money(profit.revenue()),
                                    money(profit.costs()),
                                    money(profit.net()),
                                    margin_text(profit.net_margin()),
                                ] {
                                    numeric_cell(ui, value, false, 82.);
                                }
                                ui.end_row();
                            }
                        });
                });
            ui.add_space(8.);
            muted(ui, "Gross profit = operating sales − COGS. Operating profit = gross profit − SG&A. Net profit = operating profit + other revenue − other expenses.");
            margin_note(ui);
        });
        if let Some(month) = open {
            self.open_pnl_period(month.from, month.to, 3);
        }
    }

    pub(super) fn monthly_kpis_csv(&self) -> String {
        let months = Period::new("", &self.from, &self.to).months();
        let totals = Matrix::new(&self.d, &months, false).totals;
        let mut text = String::from(
            "Month,Revenue cents,Costs cents,Net profit cents,Net margin percent,Gross profit cents,Gross margin percent,Operating profit cents,Operating margin percent,Operating sales cents,COGS cents,SG&A cents,Other revenue cents,Other expenses cents\r\n",
        );
        let percent = |value: Option<f64>| value.map_or_else(String::new, |v| format!("{v:.2}"));
        for (month, profit) in months.iter().zip(totals) {
            text.push_str(&format!(
                "{},{},{},{},{},{},{},{},{},{},{},{},{},{}\r\n",
                &month.from[..7],
                profit.revenue(),
                profit.costs(),
                profit.net(),
                percent(profit.net_margin()),
                profit.gross(),
                percent(profit.gross_margin()),
                profit.operating(),
                percent(profit.operating_margin()),
                profit.section(Section::Sales),
                profit.section(Section::DirectCosts),
                profit.section(Section::Overhead),
                profit.section(Section::OtherIncome),
                profit.section(Section::OtherExpenses),
            ));
        }
        text
    }

    pub(super) fn profit_and_loss(&mut self, ui: &mut Ui) {
        let choice_id = ui.make_persistent_id("pnl_comparison");
        let mut mode = ui.data_mut(|data| data.get_temp::<usize>(choice_id).unwrap_or_default());
        ui.horizontal_wrapped(|ui| {
            muted(ui, "COMPARE");
            ui.selectable_value(&mut mode, 0, "Previous period");
            ui.selectable_value(&mut mode, 1, "Prior year");
            ui.selectable_value(&mut mode, 2, "By month");
            if ui.link("Configure reporting classes").clicked() {
                self.navigate_page(12);
            }
        });
        ui.data_mut(|data| data.insert_temp(choice_id, mode));

        let selected = Period::new("Selected period", &self.from, &self.to);
        let mut periods = vec![selected.clone()];
        let month_limit = 36;
        let month_view = mode == 2
            && selected.dates().is_some_and(|(first, last)| {
                (last.year() - first.year()) * 12 + last.month() as i32 - (first.month() as i32)
                    < month_limit
            });
        if mode == 2 && !month_view {
            muted(
                ui,
                "Month view supports up to 36 columns. Showing the previous-period comparison for this range.",
            );
        }
        if month_view {
            periods.extend(selected.months());
        } else if let Some(comparison) = selected.comparison(mode) {
            periods.push(comparison);
        }
        let variance = !month_view && periods.len() == 2;
        let matrix = Matrix::new(&self.d, &periods, true);
        let expansion_id = ui.make_persistent_id("pnl_expansion");
        let mut expansion =
            ui.data_mut(|data| data.get_temp::<Expansion>(expansion_id).unwrap_or_default());
        let mut source_to_open = None;
        ui.add_space(10.);
        card().show(ui, |ui| {
            ui.label(RichText::new("Staged profit & loss").size(20.).strong());
            muted(ui, "Expand a section, account, and transaction to see the source lines in place.");
            if variance {
                muted(ui, &format!("Comparison: {} to {}. Δ = selected minus comparison; margins use percentage points.", periods[1].from, periods[1].to));
            }
            ui.add_space(10.);
            ScrollArea::horizontal().id_salt("pnl_scroll").auto_shrink([false, true]).show(ui, |ui| {
                Grid::new("pnl_matrix").num_columns(1 + periods.len() + usize::from(variance))
                    .min_col_width(110.).spacing([10., 5.]).striped(true).show(ui, |ui| {
                        ui.label(RichText::new("STAGE / ACCOUNT / TRANSACTION").strong());
                        for period in &periods {
                            matrix_cell(ui, period.label.clone(), true)
                                .on_hover_text(format!("{} to {}", period.from, period.to));
                        }
                        if variance { matrix_cell(ui, "Δ change".into(), true); }
                        ui.end_row();

                        for &row in ROWS {
                            match row {
                                Row::Section(section) => {
                                    let enabled = matrix.accounts.values().any(|a| a.section == section);
                                    let mut open = expansion.sections.contains(&(section as usize));
                                    toggle(ui, &mut open, enabled, 0, section_label(section));
                                    let amounts = matrix.totals.iter().map(|p| p.section(section)).collect::<Vec<_>>();
                                    amount_cells(ui, &amounts, variance, true);
                                    ui.end_row();
                                    if open {
                                        expansion.sections.insert(section as usize);
                                        for activity in matrix.accounts.values().filter(|a| a.section == section) {
                                            if let Some(target) = self.pnl_account(ui, activity, &periods, variance, &mut expansion) {
                                                source_to_open = Some(target);
                                            }
                                        }
                                    } else {
                                        expansion.sections.remove(&(section as usize));
                                    }
                                }
                                Row::Money(label, get) => {
                                    ui.label(RichText::new(label).strong().color(accent()));
                                    let amounts = matrix.totals.iter().copied().map(get).collect::<Vec<_>>();
                                    amount_cells(ui, &amounts, variance, true);
                                    ui.end_row();
                                }
                                Row::Margin(label, get) => {
                                    muted(ui, label);
                                    let values = matrix.totals.iter().copied().map(get).collect::<Vec<_>>();
                                    for &value in &values { matrix_cell(ui, margin_text(value), false); }
                                    if variance {
                                        let delta = values[0].zip(values[1]).map_or_else(|| "—".into(), |(a, b)| format!("{:+.1} pp", a - b));
                                        matrix_cell(ui, delta, false);
                                    }
                                    ui.end_row();
                                }
                            }
                        }
                    });
            });
            ui.add_space(8.);
            margin_note(ui);
        });
        if let Some(target) = source_to_open {
            self.open_record(target, false);
        }
        ui.data_mut(|data| data.insert_temp(expansion_id, expansion));
    }

    fn pnl_account(
        &self,
        ui: &mut Ui,
        activity: &AccountActivity<'_>,
        periods: &[Period],
        variance: bool,
        expanded: &mut Expansion,
    ) -> Option<crate::records::Target> {
        let name = activity.name;
        let mut open = expanded.accounts.contains(name);
        toggle(ui, &mut open, true, 1, name);
        amount_cells(ui, &activity.amounts, variance, false);
        ui.end_row();
        if !open {
            expanded.accounts.remove(name);
            return None;
        }
        expanded.accounts.insert(name.to_owned());

        let mut entries = activity.transactions.iter().collect::<Vec<_>>();
        entries.sort_unstable_by_key(|(&index, _)| {
            std::cmp::Reverse((&self.d.journal[index].date, index))
        });
        let mut source_to_open = None;
        for (&index, &amount) in entries {
            let entry = &self.d.journal[index];
            let key = (name.to_owned(), index);
            let mut open = expanded.transactions.contains(&key);
            let reference = if entry.reference.is_empty() {
                "(no reference)"
            } else {
                &entry.reference
            };
            toggle(
                ui,
                &mut open,
                true,
                2,
                &format!("{} · {reference}", entry.date),
            );
            let amounts = periods
                .iter()
                .map(|p| if p.contains(&entry.date) { amount } else { 0 })
                .collect::<Vec<_>>();
            amount_cells(ui, &amounts, variance, false);
            ui.end_row();
            if open {
                expanded.transactions.insert(key);
                if let Some(target) = self.pnl_transaction_lines(ui, index) {
                    source_to_open = Some(target);
                }
                for _ in 0..periods.len() + usize::from(variance) {
                    ui.label("");
                }
                ui.end_row();
            } else {
                expanded.transactions.remove(&key);
            }
        }
        source_to_open
    }

    fn pnl_transaction_lines(&self, ui: &mut Ui, index: usize) -> Option<crate::records::Target> {
        // Anchor the content at the row top instead of centering a growing cell in the grid.
        let start = ui.cursor().min;
        let mut lines = ui.new_child(
            UiBuilder::new()
                .max_rect(Rect::from_min_size(start + vec2(48., 4.), vec2(300., 0.)))
                .layout(Layout::top_down(Align::Min)),
        );
        lines.style_mut().wrap_mode = Some(TextWrapMode::Wrap);
        lines.spacing_mut().item_spacing.y = 4.;
        let target = self.ledger_source_details(&mut lines, index);
        ui.allocate_exact_size(
            vec2(348., lines.min_rect().bottom() - start.y + 4.),
            Sense::hover(),
        );
        target
    }

    pub(super) fn billed_hours_report(&mut self, ui: &mut Ui) {
        let mut staff = BTreeMap::<Option<&str>, BTreeMap<(&str, u64), Vec<&Line>>>::new();
        for invoice in self.d.invoices.iter().filter(|invoice| {
            invoice.status == "Posted" && invoice.date >= self.from && invoice.date <= self.to
        }) {
            for line in invoice
                .lines
                .iter()
                .filter(|line| line.category == "Labour")
            {
                let employee = line.employee.trim();
                staff
                    .entry((!employee.is_empty()).then_some(employee))
                    .or_default()
                    .entry((&invoice.date, invoice.id))
                    .or_default()
                    .push(line);
            }
        }
        let mut open = None;
        let hours = |line: &Line| line.hours * line.qty;
        card().show(ui, |ui| {
            ui.heading("Billed hours by employee");
            muted(ui, "Expand an employee, then an invoice. Billed hours are hours per unit multiplied by quantity, not time-clock hours.");
            if staff.is_empty() {
                muted(ui, "No billed labour in this period.");
            }
            for (employee, invoices) in staff {
                let total = invoices.values().flatten().map(|line| hours(line)).sum::<i64>();
                CollapsingHeader::new(format!("{}  |  {:.2} h", employee.unwrap_or("Unassigned"), total as f64 / 100.))
                    .id_salt(("hours_employee", employee))
                    .show(ui, |ui| {
                        for ((date, id), lines) in invoices.into_iter().rev() {
                            let Some(invoice) = self.d.invoices.iter().find(|invoice| invoice.id == id) else { continue };
                            let total = lines.iter().map(|line| hours(line)).sum::<i64>();
                            CollapsingHeader::new(format!("{}  |  {}  |  {}  |  {}  |  {:.2} h",
                                invoice.number, date, self.d.customer(invoice.customer), self.d.vehicle_name(invoice), total as f64 / 100.))
                                .id_salt(("hours_invoice", employee, id)).show(ui, |ui| {
                                    if ui.link("Open invoice").clicked() { open = Some(id); }
                                    for line in lines {
                                        ui.label(format!("{}: {:.2} h per unit × {} = {:.2} h", line.description,
                                            line.hours as f64 / 100., line.qty, hours(line) as f64 / 100.));
                                    }
                                });
                        }
                    });
            }
        });
        if let Some(id) = open {
            self.open_record(crate::records::Target::Document(id), false);
        }
    }
}

pub(super) fn margin_note(ui: &mut Ui) {
    muted(
        ui,
        "Gross and operating margins use operating revenue; net margin uses total revenue. A dash means revenue is zero or negative.",
    );
    muted(
        ui,
        "COGS uses actual postings to COGS accounts, not catalog estimates. Recoverable HST and owner draws are excluded.",
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn report_transaction_shows_invoice_lines_without_ledger_columns() {
        let ctx = Context::default();
        let app = ShopApp::from_context(&ctx, None);
        let (index, invoice) = app
            .d
            .journal
            .iter()
            .enumerate()
            .find_map(|(index, _)| match crate::records::source(&app.d, index) {
                Some(crate::records::Target::Document(id)) => app
                    .d
                    .invoices
                    .iter()
                    .find(|invoice| invoice.id == id && !invoice.lines.is_empty())
                    .map(|invoice| (index, invoice)),
                _ => None,
            })
            .unwrap();
        let description = invoice.lines[0].description.clone();
        let period = Period::new("Selected", "2000-01-01", "2099-12-31");
        let activity = AccountActivity {
            name: "Sales",
            section: Section::Sales,
            amounts: vec![100],
            transactions: BTreeMap::from([(index, 100)]),
        };
        let mut expanded = Expansion {
            accounts: BTreeSet::from(["Sales".into()]),
            transactions: BTreeSet::from([("Sales".into(), index)]),
            ..Default::default()
        };
        let output = ctx.run(RawInput::default(), |ctx| {
            CentralPanel::default().show(ctx, |ui| {
                Grid::new("inline_test").num_columns(2).show(ui, |ui| {
                    app.pnl_account(
                        ui,
                        &activity,
                        std::slice::from_ref(&period),
                        false,
                        &mut expanded,
                    );
                    ui.label("Next row");
                    ui.end_row();
                });
            });
        });
        let labels = output
            .shapes
            .iter()
            .filter_map(|shape| match &shape.shape {
                Shape::Text(text) => Some(text.galley.job.text.as_str()),
                _ => None,
            })
            .collect::<Vec<_>>();
        assert!(labels.iter().any(|label| label.contains(&description)));
        assert!(labels.contains(&"Open source invoice"));
        let y = |matches: &dyn Fn(&str) -> bool| {
            output
                .shapes
                .iter()
                .find_map(|shape| match &shape.shape {
                    Shape::Text(text) if matches(&text.galley.job.text) => {
                        Some(text.galley.rect.translate(text.pos.to_vec2()))
                    }
                    _ => None,
                })
                .unwrap()
        };
        assert!(
            y(&|label| label.contains(&description)).bottom()
                <= y(&|label| label == "Next row").top()
        );
        assert!(["POSTED ACCOUNT", "DEBIT", "CREDIT"]
            .iter()
            .all(|label| !labels.contains(label)));
    }

    #[test]
    fn kpi_headers_do_not_overlap() {
        let ctx = Context::default();
        let mut app = ShopApp::from_context(&ctx, None);
        let input = || RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(1440., 800.))),
            ..Default::default()
        };
        let mut render = || {
            ctx.run(input(), |ctx| {
                CentralPanel::default().show(ctx, |ui| app.monthly_margin_kpis(ui));
            })
        };
        render();
        let output = render();
        assert!(output.shapes.iter().any(|shape| {
            matches!(&shape.shape, Shape::Text(text) if text.galley.job.text == "SG&A")
        }));
        let costs = output
            .shapes
            .iter()
            .find_map(|shape| match &shape.shape {
                Shape::Text(text) if text.galley.job.text == "COGS" => {
                    Some(text.pos.x + text.galley.size().x)
                }
                _ => None,
            })
            .unwrap();
        let gross = output
            .shapes
            .iter()
            .find_map(|shape| match &shape.shape {
                Shape::Text(text) if text.galley.job.text == "Gross profit" => Some(text.pos.x),
                _ => None,
            })
            .unwrap();
        assert!(
            gross - costs >= 10.,
            "Costs ends at {costs}; Gross profit starts at {gross}"
        );
        let csv = app.monthly_kpis_csv();
        let mut rows = csv.lines();
        let header = rows.next().unwrap();
        assert!(header.contains(
            "Operating sales cents,COGS cents,SG&A cents,Other revenue cents,Other expenses cents"
        ));
        for row in rows {
            assert_eq!(row.split(',').count(), header.split(',').count());
        }
    }

    fn account(name: &str, kind: &str, class: &str) -> Account {
        Account {
            name: name.into(),
            kind: kind.into(),
            reporting_class: class.into(),
            ..Account::default()
        }
    }

    #[test]
    fn staged_margins_reconcile_with_postings_including_inactive_accounts_and_credits() {
        let mut data = Data::default();
        data.ops.accounts = vec![
            account("Sales", "Revenue", "Revenue"),
            account("Interest", "Revenue", "Other"),
            account("Direct", "Expense", "COGS"),
            account("Rent", "Expense", "SG&A"),
            account("Other costs", "Expense", "Other"),
            account("HST recoverable", "Asset", "Other"),
        ];
        data.post(
            "2026-02-01",
            "INV-1",
            "Sale",
            vec![("Sales".into(), -100_000), ("Bank".into(), 100_000)],
        )
        .unwrap();
        data.post(
            "2026-02-01",
            "CR-2",
            "Credit",
            vec![("Sales".into(), 10_000), ("Bank".into(), -10_000)],
        )
        .unwrap();
        data.post(
            "2026-02-05",
            "EXP-3",
            "Two lines, partly recoverable HST",
            vec![
                ("Direct".into(), 20_600),
                ("Direct".into(), 10_300),
                ("Rent".into(), 9_000),
                ("HST recoverable".into(), 900),
                ("Bank".into(), -40_800),
            ],
        )
        .unwrap();
        data.post(
            "2026-02-07",
            "MANUAL",
            "Other activity",
            vec![
                ("Interest".into(), -10_000),
                ("Other costs".into(), 500),
                ("Bank".into(), 9_500),
            ],
        )
        .unwrap();

        let dates = Period::new("Selected", "2026-02-01", "2026-02-28");
        let matrix = Matrix::new(&data, &[dates.clone(), dates.comparison(0).unwrap()], true);
        let current = matrix.totals[0];
        assert_eq!(current.revenue(), data.revenue(&dates.from, &dates.to));
        assert_eq!(current.costs(), data.costs(&dates.from, &dates.to));
        assert_eq!(
            (current.gross(), current.operating(), current.net()),
            (59_100, 50_100, 59_600)
        );
        assert_eq!(margin_text(current.gross_margin()), "65.7%");
        assert_eq!(margin_text(current.operating_margin()), "55.7%");
        assert_eq!(margin_text(current.net_margin()), "59.6%");
        assert_eq!(matrix.totals[1].net_margin(), None);
        let direct = &matrix.accounts["Direct"];
        assert_eq!(direct.amounts, [30_900, 0]);
        assert_eq!(direct.transactions.get(&2), Some(&30_900));
        assert_eq!(
            matrix.accounts["Sales"].transactions.get(&1),
            Some(&-10_000)
        );
        assert!(!matrix.accounts.contains_key("HST recoverable"));
    }

    #[test]
    fn partial_months_and_comparison_boundaries_are_inclusive() {
        let range = Period::new("Selected", "2024-01-20", "2024-03-10");
        let months = range.months();
        assert_eq!(
            (months[0].from.as_str(), months[0].to.as_str()),
            ("2024-01-20", "2024-01-31")
        );
        assert_eq!(months[1].to, "2024-02-29");
        assert_eq!(months[2].to, "2024-03-10");
        let prior = range.comparison(0).unwrap();
        assert_eq!(
            (prior.from.as_str(), prior.to.as_str()),
            ("2023-11-30", "2024-01-19")
        );
        let leap = Period::new("Leap day", "2024-02-29", "2024-02-29")
            .comparison(1)
            .unwrap();
        assert_eq!((&*leap.from, &*leap.to), ("2023-02-28", "2023-02-28"));

        let mut data = Data::default();
        data.ops
            .accounts
            .push(account("Sales", "Revenue", "Revenue"));
        data.post(
            "2024-02-29",
            "INV-1",
            "Sale",
            vec![("Sales".into(), -500), ("Bank".into(), 500)],
        )
        .unwrap();
        let mut all_columns = vec![range];
        all_columns.extend(months);
        let matrix = Matrix::new(&data, &all_columns, true);
        assert_eq!(matrix.accounts["Sales"].amounts, [500, 0, 500, 0]);
        assert_eq!(matrix.accounts["Sales"].transactions.get(&0), Some(&500));
    }
}
