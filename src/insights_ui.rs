use super::*;
use std::collections::{BTreeMap, BTreeSet};

const DEFAULT_TILES: &[&str] = &["quotes", "kpis", "trend", "attention", "recent"];
const STANDARD_TILES: &[(&str, &str)] = &[
    ("quotes", "Estimate shortcuts"),
    ("kpis", "Monthly KPI cards"),
    ("trend", "Revenue and costs chart"),
    ("attention", "Needs your attention"),
    ("recent", "Recent invoices"),
];

#[derive(Clone, Copy, PartialEq, Eq)]
enum Insight {
    Profit,
    Cash,
    Collect,
    Pay,
    Sales,
    Spend,
    InvoiceProfit,
}

impl Insight {
    const ALL: [Self; 7] = [
        Self::Profit,
        Self::Cash,
        Self::Collect,
        Self::Pay,
        Self::Sales,
        Self::Spend,
        Self::InvoiceProfit,
    ];

    fn key(self) -> &'static str {
        match self {
            Self::Profit => "profitability",
            Self::Cash => "cash-movement",
            Self::Collect => "collections",
            Self::Pay => "bills-to-pay",
            Self::Sales => "customer-sales",
            Self::Spend => "supplier-spend",
            Self::InvoiceProfit => "profit-by-invoice",
        }
    }

    fn name(self) -> &'static str {
        match self {
            Self::Profit => "Profitability",
            Self::Cash => "Cash movement",
            Self::Collect => "Collections",
            Self::Pay => "Bills to pay",
            Self::Sales => "Sales by customer",
            Self::Spend => "Supplier spend",
            Self::InvoiceProfit => "Profit by invoice",
        }
    }

    fn label(self) -> [&'static str; 4] {
        match self {
            Self::Profit => ["Month", "Revenue", "Costs", "Net profit"],
            Self::Cash => ["Month", "Cash in", "Cash out", "Net movement"],
            Self::Collect => ["Customer", "Not overdue", "Overdue", "Outstanding"],
            Self::Pay => ["Supplier", "Not overdue", "Overdue", "Outstanding"],
            Self::Sales => ["Customer", "Sales before HST", "HST", "Invoiced total"],
            Self::Spend => ["Supplier", "Net purchases", "HST", "Billed total"],
            Self::InvoiceProfit => ["Invoice", "Revenue (before HST)", "Linked COGS costs", "Gross profit"],
        }
    }

    fn snapshot(self) -> bool {
        matches!(self, Self::Collect | Self::Pay)
    }
    fn time_series(self) -> bool {
        matches!(self, Self::Profit | Self::Cash)
    }
}

#[derive(Default)]
struct InsightRow {
    title: String,
    customer: Option<u64>,
    values: [i64; 3],
    sources: Vec<(crate::records::Target, String, i64)>,
    period: Option<Period>,
}

fn insight_rows(
    data: &Data,
    insight: Insight,
    from: &str,
    to: &str,
    as_of: &str,
) -> Vec<InsightRow> {
    use crate::records::Target;
    let in_range = |date: &str| from <= date && date <= to;
    let period = Period::new("Selected", from, to);
    if insight == Insight::Profit {
        let months = period.months();
        let matrix = Matrix::new(data, &months, false);
        return months
            .into_iter()
            .zip(matrix.totals)
            .map(|(month, p)| InsightRow {
                title: month.label.clone(),
                values: [p.revenue(), p.costs(), p.net()],
                period: Some(month),
                ..Default::default()
            })
            .collect();
    }
    if insight == Insight::InvoiceProfit {
        let mut rows = data
            .invoices
            .iter()
            .filter(|i| i.status == "Posted" && !data.is_estimate(i) && in_range(&i.date))
            .map(|i| {
                let (revenue, cogs, profit) = data.invoice_profit(i);
                let mut sources = vec![(
                    Target::Document(i.id),
                    format!("{} · {} · {}", i.number, i.date, data.customer(i.customer)),
                    i.total(),
                )];
                for e in data.expenses.iter().filter(|e| !e.voided && e.invoice == Some(i.id)) {
                    let itc = if e.hst > 0 && e.claimable > 0 { (e.hst * e.claimable + 50) / 100 } else { 0 };
                    sources.push((
                        Target::Expense(e.id),
                        format!("EXP-{} · {} · {} · {}", e.id, e.date, e.vendor, e.category),
                        -(e.net + e.hst - itc),
                    ));
                }
                InsightRow {
                    title: format!("{} · {} · {}", i.number, data.customer(i.customer), i.date),
                    values: [revenue, cogs, profit],
                    sources,
                    ..Default::default()
                }
            })
            .collect::<Vec<_>>();
        rows.sort_by(|a, b| a.values[2].cmp(&b.values[2]).then_with(|| b.values[0].cmp(&a.values[0])));
        return rows;
    }
    if insight == Insight::Cash {
        let cash = data
            .ops
            .accounts
            .iter()
            .filter(|a| a.cash && a.kind == "Asset")
            .map(|a| a.name.as_str())
            .collect::<BTreeSet<_>>();
        let mut rows = period
            .months()
            .into_iter()
            .map(|month| InsightRow {
                title: month.label.clone(),
                period: Some(month),
                ..Default::default()
            })
            .collect::<Vec<_>>();
        for (index, entry) in data
            .journal
            .iter()
            .enumerate()
            .filter(|(_, e)| in_range(&e.date))
        {
            let amount = entry
                .splits
                .iter()
                .filter(|(account, _)| cash.contains(account.as_str()))
                .map(|(_, a)| a)
                .sum::<i64>();
            if amount == 0 {
                continue;
            } // Transfers within cash/bank do not change total cash.
            let index_month = rows.partition_point(|m| m.period.as_ref().unwrap().to < entry.date);
            if let Some(row) = rows.get_mut(index_month) {
                row.values[0] += amount.max(0);
                row.values[1] += amount.saturating_neg().max(0);
                row.values[2] += amount;
                row.sources.push((
                    Target::Journal(index),
                    format!("{}  {}", entry.date, entry.reference),
                    amount,
                ));
            }
        }
        return rows;
    }
    let mut groups = BTreeMap::<(u64, String), InsightRow>::new();
    let mut add = |id, name: String, values: [i64; 3], source| {
        let row = groups
            .entry((id, name.clone()))
            .or_insert_with(|| InsightRow {
                title: name,
                customer: matches!(insight, Insight::Collect | Insight::Sales).then_some(id),
                ..Default::default()
            });
        for (total, value) in row.values.iter_mut().zip(values) {
            *total += value;
        }
        row.sources.push(source);
    };
    if matches!(insight, Insight::Collect | Insight::Sales) {
        for i in data
            .invoices
            .iter()
            .filter(|i| i.status == "Posted" && !data.is_estimate(i))
        {
            let values = if insight == Insight::Collect {
                let amount = data.balance(i);
                if amount <= 0 || i.date.as_str() > as_of {
                    continue;
                }
                if !i.due.is_empty() && i.due.as_str() < as_of {
                    [0, amount, amount]
                } else {
                    [amount, 0, amount]
                }
            } else {
                if !in_range(&i.date) || data.ops.imported_openings.contains(&i.id) {
                    continue;
                }
                [i.subtotal(), i.hst(), i.total()]
            };
            add(
                i.customer,
                data.customer(i.customer),
                values,
                (
                    Target::Document(i.id),
                    format!("{}  {} (due {})", i.date, i.number, i.due),
                    values[2],
                ),
            );
        }
    } else {
        for e in &data.expenses {
            let values = if insight == Insight::Pay {
                let amount = data.bill_balance(e);
                if amount <= 0 || e.date.as_str() > as_of {
                    continue;
                }
                if !e.due.is_empty() && e.due.as_str() < as_of {
                    [0, amount, amount]
                } else {
                    [amount, 0, amount]
                }
            } else {
                if !in_range(&e.date) {
                    continue;
                }
                [e.net, e.hst, e.net + e.hst]
            };
            add(
                0,
                e.vendor.clone(),
                values,
                (
                    Target::Expense(e.id),
                    format!("{}  EXP-{} (due {})", e.date, e.id, e.due),
                    values[2],
                ),
            );
        }
    }
    let mut rows = groups.into_values().collect::<Vec<_>>();
    let priority = if insight.snapshot() { 1 } else { 2 };
    rows.sort_by(|a, b| {
        b.values[priority]
            .cmp(&a.values[priority])
            .then_with(|| b.values[2].cmp(&a.values[2]))
            .then_with(|| a.title.cmp(&b.title))
    });
    rows
}

fn single_expense_source(row: &InsightRow) -> Option<crate::records::Target> {
    match row.sources.as_slice() {
        [(target @ crate::records::Target::Expense(_), _, _)] => Some(target.clone()),
        _ => None,
    }
}

fn short_money(amount: i64) -> String {
    let dollars = amount as f64 / 100.;
    if dollars.abs() >= 1_000_000. {
        format!("{:.1}m", dollars / 1_000_000.)
    } else if dollars.abs() >= 1_000. {
        format!("{:.1}k", dollars / 1_000.)
    } else {
        format!("{dollars:.0}")
    }
}

// A zero-based diverging chart with exact values in hover labels and the table below.
fn insight_chart(ui: &mut Ui, insight: Insight, rows: &[InsightRow], compact: bool) -> Option<usize> {
    if !insight.time_series() {
        return ranked_chart(ui, insight, rows, compact);
    }
    let columns = &[0, 1, 2];
    let labels = insight.label();
    let colors = [accent(), orange_color(), ink()];
    ui.horizontal_wrapped(|ui| {
        for &i in columns {
            legend(ui, colors[i], labels[i + 1]);
        }
        muted(ui, "CAD");
    });
    let offset = rows.len().saturating_sub(12);
    let shown = &rows[offset..];
    let (raw_low, raw_high) = shown
        .iter()
        .flat_map(|r| columns.iter().map(|&i| r.values[i]))
        .fold((0_i64, 0_i64), |(lo, hi), n| (lo.min(n), hi.max(n)));
    let raw_low = raw_low as f32;
    let raw_high = if raw_low == 0. && raw_high == 0 {
        100.
    } else {
        raw_high as f32
    };
    let (tick_start, tick_end, tick_step) = chart_ticks(raw_low, raw_high);
    let pad = (tick_end - tick_start) * 0.10;
    let (low, high) = (tick_start - pad, tick_end + pad);
    let (rect, _) =
        ui.allocate_exact_size(vec2(ui.available_width().max(1.), if compact { 230. } else { 334. }), Sense::hover());
    let plot = Rect::from_min_max(rect.min + vec2(64., 16.), rect.max - vec2(14., 33.));
    if plot.width() <= 10. || shown.is_empty() {
        return None;
    }
    let y = |n: f32| plot.bottom() - plot.height() * (n - low) / (high - low);
    let painter = ui.painter().clone();
    painter.rect_filled(rect, 8., pale_color());
    for index in 0..=((tick_end - tick_start) / tick_step).round() as usize {
        let tick = tick_start + index as f32 * tick_step;
        let pos = y(tick);
        painter.hline(plot.x_range(), pos, if tick.abs() < tick_step * 0.001 {
            Stroke::new(1.5_f32, muted_color())
        } else { Stroke::new(1.0_f32, border_color()) });
        painter.text(
            pos2(plot.left() - 4., pos),
            Align2::RIGHT_CENTER,
            format!("${}", short_money(tick.round() as i64)),
            FontId::proportional(12.),
            muted_color(),
        );
    }
    let step = plot.width() / shown.len() as f32;
    let bar = (step * 0.72 / columns.len() as f32).clamp(1., 32.);
    let mut clicked = None;
    for (i, row) in shown.iter().enumerate() {
        let x = plot.left() + step * i as f32;
        let hit = Rect::from_min_size(pos2(x, plot.top()), vec2(step, plot.height() + 22.));
        let response = ui
            .interact(hit, ui.id().with((insight.key(), i)), Sense::click())
            .on_hover_cursor(CursorIcon::PointingHand)
            .on_hover_text(format!(
                "{}\n{}: {}\n{}: {}\n{}: {}",
                row.title,
                labels[1],
                money(row.values[0]),
                labels[2],
                money(row.values[1]),
                labels[3],
                money(row.values[2])
            ));
        if response.clicked() {
            clicked = Some(offset + i);
        }
        if response.hovered() { painter.rect_filled(hit, 5., accent().gamma_multiply(0.08)); }
        for (j, &column) in columns.iter().enumerate() {
            let cx = x + step / 2. + (j as f32 - columns.len() as f32 / 2.) * bar;
            let end = y(row.values[column] as f32);
            if row.values[column] != 0 {
                painter.rect_filled(
                    Rect::from_min_max(
                        pos2(cx, end.min(y(0.))),
                        pos2(cx + (bar - 2.).max(1.), end.max(y(0.))),
                    ),
                    2.,
                    colors[column],
                );
                if step >= 115. || column == 2 && step >= 48. {
                    painter.text(
                        pos2(cx + bar / 2., if row.values[column] > 0 { end - 3. } else { end + 3. }),
                        if row.values[column] > 0 { Align2::CENTER_BOTTOM } else { Align2::CENTER_TOP },
                         format!("${}", short_money(row.values[column])),
                        FontId::proportional(12.),
                        colors[column],
                    );
                }
            }
        }
        let label = if step >= 71. {
            row.title.as_str()
        } else {
            row.title.split_whitespace().next().unwrap_or(&row.title)
        };
        let label_every = (44. / step).ceil() as usize;
        if i % label_every == 0 {
            painter.text(
                pos2(x + step / 2., plot.bottom() + 5.),
                Align2::CENTER_TOP,
                label,
                FontId::proportional(12.),
                muted_color(),
            );
        }
    }
    clicked
}

fn chart_ticks(low: f32, high: f32) -> (f32, f32, f32) {
    let ideal = ((high - low) / 5.).max(100.);
    let power = 10_f32.powf(ideal.log10().floor());
    let step = [1., 2., 2.5, 5., 10.].into_iter()
        .map(|factor| factor * power).find(|&step| step >= ideal).unwrap_or(10. * power);
    ((low / step).floor() * step, ((high / step).ceil().max(if low == high { 1. } else { 0. })) * step, step)
}

fn ranked_chart(ui: &mut Ui, insight: Insight, rows: &[InsightRow], compact: bool) -> Option<usize> {
    let labels = insight.label();
    let shown = &rows[..rows.len().min(6)];
    let (low, high) = shown.iter().map(|r| r.values[2] as f64)
        .fold((0_f64, 0_f64), |(lo, hi), n| (lo.min(n), hi.max(n)));
    let mut selected = None;
    muted(ui, labels[3]);
    if insight.snapshot() { legend(ui, orange_color(), "Overdue portion"); }
    for (i, row) in shown.iter().enumerate() {
        let height = if compact { 42. } else { 52. };
        let (rect, response) = ui.allocate_exact_size(vec2(ui.available_width(), height), Sense::click());
        let response = response.on_hover_cursor(CursorIcon::PointingHand).on_hover_text(format!("{}\n{}: {}\n{}: {}\n{}: {}",
            row.title, labels[1], money(row.values[0]), labels[2], money(row.values[1]), labels[3], money(row.values[2])));
        let painter = ui.painter().with_clip_rect(rect);
        painter.rect_filled(rect, 6., if response.hovered() { accent().gamma_multiply(0.15) } else { pale_color() });
        let amount = money(row.values[2]);
        let amount_font = FontId::proportional(if compact { 13. } else { 16. });
        let amount_width = painter.layout_no_wrap(amount.clone(), amount_font.clone(), ink()).size().x;
        let title_rect = Rect::from_min_max(rect.min + vec2(10., 4.), pos2((rect.right() - amount_width - 20.).max(rect.left() + 10.), rect.bottom()));
        painter.with_clip_rect(title_rect).text(title_rect.left_top(), Align2::LEFT_TOP, &row.title, FontId::proportional(13.), ink());
        painter.text(rect.right_top() + vec2(-10., 4.), Align2::RIGHT_TOP, amount, amount_font, ink());
        let track = Rect::from_min_max(pos2(rect.left() + 10., rect.bottom() - 17.), rect.right_bottom() - vec2(10., 7.));
        let x = |n: f64| track.left() + track.width() * ((n - low) / (high - low).max(1.)) as f32;
        painter.rect_filled(track, 3., border_color());
        let bar = |from, to, color| {
            let (a, b) = (x(from), x(to));
            if a != b { painter.rect_filled(Rect::from_min_max(pos2(a.min(b), track.top()), pos2(a.max(b), track.bottom())), 3., color); }
        };
        let value = row.values[2] as f64;
        bar(0., value, if value < 0. { orange_color() } else { accent_fill() });
        if insight.snapshot() { bar((value - row.values[1] as f64).max(0.), value, orange_color()); }
        if low < 0. { painter.vline(x(0.), track.y_range(), Stroke::new(1.0_f32, muted_color())); }
        if response.clicked() { selected = Some(i); }
    }
    selected
}

pub(super) fn monthly_kpi_chart(ui: &mut Ui, months: &[Period], values: &[[i64; 3]]) -> Option<usize> {
    let rows = months.iter().zip(values).map(|(period, &values)| InsightRow {
        title: period.label.clone(), values, ..Default::default()
    }).collect::<Vec<_>>();
    insight_chart(ui, Insight::Profit, &rows, false)
}

pub(super) fn report_kpi(ui: &mut Ui, label: &str, value: &str, context: &str) {
    card().fill(pale_color()).inner_margin(12).show(ui, |ui| {
        ui.set_min_width(ui.available_width().min(145.));
        ui.label(RichText::new(label).size(12.).strong().color(muted_color()));
        ui.label(RichText::new(value).size(24.).strong().color(ink()));
        muted(ui, context);
    });
}

pub(super) fn trend_lines(ui: &mut Ui, months: &[Period], series: &[(&str, &[i64])], hours: bool) {
    if months.is_empty() || series.is_empty() { muted(ui, "No series to chart."); return; }
    let start = months.len().saturating_sub(12);
    if start > 0 { muted(ui, "Chart shows the latest 12 selected months."); }
    if months.len() == 1 { muted(ui, "Select multiple months to compare changes."); }
    let format = |value: i64| if hours { format!("{:.2} h", value as f64 / 100.) } else { money(value) };
    let palette = [accent(), Color32::from_rgb(52, 122, 208), orange_color(), Color32::from_rgb(164, 91, 169),
        Color32::from_rgb(173, 89, 54), Color32::from_rgb(49, 143, 143), ink()];
    ui.horizontal_wrapped(|ui| {
        for (index, (name, _)) in series.iter().enumerate() { legend(ui, palette[index % palette.len()], name); }
    });
    let (low, high) = series.iter().flat_map(|(_, values)| values[start..].iter().copied())
        .fold((0, 0), |(lo, hi), value| (lo.min(value), hi.max(value)));
    let (lo, hi, step) = chart_ticks(low as f32, high as f32);
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 300.), Sense::hover());
    let plot = Rect::from_min_max(rect.min + vec2(76., 20.), rect.max - vec2(24., 35.));
    if plot.width() <= 16. { return; }
    let painter = ui.painter_at(rect);
    painter.rect_filled(rect, 8., pale_color());
    let y = |value: f32| plot.bottom() - plot.height() * (value - lo) / (hi - lo);
    for i in 0..=((hi - lo) / step).round() as usize {
        let value = lo + i as f32 * step;
        painter.hline(plot.x_range(), y(value), Stroke::new(1.0_f32, if value == 0. { muted_color() } else { border_color() }));
        let label = if hours { format!("{} h", value / 100.) } else { format!("${}", short_money(value as i64)) };
        painter.text(pos2(plot.left() - 8., y(value)), Align2::RIGHT_CENTER, label, FontId::proportional(12.), muted_color());
    }
    let spacing = plot.width() / (months.len() - start) as f32;
    let x = |i: usize| plot.left() + spacing * (i as f32 + 0.5);
    for (index, month) in months[start..].iter().enumerate() {
        let hit = Rect::from_min_size(pos2(x(index) - spacing / 2., plot.top()), vec2(spacing, plot.height()));
        let response = ui.interact(hit, ui.id().with(("trend_month", index)), Sense::hover());
        if response.hovered() { painter.vline(x(index), plot.y_range(), Stroke::new(1.0_f32, muted_color())); }
        response.on_hover_ui(|ui| {
            ui.strong(&month.label);
            for (name, values) in series {
                ui.label(format!("{name}: {}", format(values[start + index])));
            }
        });
        if index % (52. / spacing).ceil().max(1.) as usize == 0 {
            let label = if spacing >= 73. { &month.label } else { month.label.split_whitespace().next().unwrap_or(&month.label) };
            painter.text(pos2(x(index), plot.bottom() + 10.), Align2::CENTER_TOP, label, FontId::proportional(12.), muted_color());
        }
    }
    for (index, (_, values)) in series.iter().enumerate() {
        let color = palette[index % palette.len()];
        let points = values[start..].iter().enumerate().map(|(i, &value)| pos2(x(i), y(value as f32))).collect::<Vec<_>>();
        if points.len() > 1 { painter.add(Shape::line(points.clone(), Stroke::new(2.5_f32, color))); }
        for point in points { painter.circle_filled(point, 3.5, color); }
    }
}

impl ShopApp {
    fn overview_tiles(&self) -> Vec<String> {
        self.work
            .companies
            .overview
            .get(&self.work.companies.active)
            .cloned()
            .unwrap_or_else(|| DEFAULT_TILES.iter().map(|s| (*s).into()).collect())
    }

    fn save_overview_tiles(&mut self, tiles: Vec<String>) {
        let mut companies = self.work.companies.clone();
        companies.overview.insert(companies.active.clone(), tiles);
        match companies.save() {
            Ok(()) => self.work.companies = companies,
            Err(error) => self.error = error,
        }
    }

    pub(super) fn overview_layout(&mut self, ui: &mut Ui) -> Vec<String> {
        let mut tiles = self.overview_tiles();
        let before = tiles.clone();
        ui.menu_button("Customize Overview", |ui| {
            muted(ui, "Show or hide sections for this company.");
            for (key, label) in STANDARD_TILES
                .iter()
                .copied()
                .chain(Insight::ALL.map(|i| (i.key(), i.name())))
            {
                let mut shown = tiles.iter().any(|tile| tile == key);
                if ui.checkbox(&mut shown, label).changed() {
                    if shown {
                        tiles.push(key.into());
                    } else {
                        tiles.retain(|tile| tile != key);
                    }
                }
            }
            ui.separator();
            if ui.button("Restore default layout").clicked() {
                tiles = DEFAULT_TILES.iter().map(|&s| s.into()).collect();
            }
        });
        if tiles != before {
            self.save_overview_tiles(tiles.clone());
        }
        if tiles.is_empty() {
            muted(
                ui,
                "No sections are shown. Use Customize Overview to add a KPI or report.",
            );
        }
        tiles
    }

    fn insights_id(&self) -> Id {
        Id::new((
            "business-insights",
            self.active_tab_id(),
            &self.work.companies.active,
        ))
    }

    pub(super) fn business_insights(&mut self, ui: &mut Ui) {
        let id = self.insights_id();
        let mut insight = ui
            .data(|d| d.get_temp::<Insight>(id))
            .unwrap_or(Insight::Profit);
        ui.horizontal_wrapped(|ui| {
            for option in Insight::ALL {
                ui.selectable_value(&mut insight, option, option.name());
            }
        });
        ui.data_mut(|d| d.insert_temp(id, insight));
        let mut tiles = self.overview_tiles();
        let pinned = tiles.iter().any(|tile| tile == insight.key());
        if ui
            .small_button(if pinned {
                "Remove from Overview"
            } else {
                "Pin to Overview"
            })
            .clicked()
        {
            if pinned {
                tiles.retain(|tile| tile != insight.key());
            } else {
                tiles.push(insight.key().into());
            }
            self.save_overview_tiles(tiles);
        }
        let from = self.from.clone();
        let to = self.to.clone();
        self.render_insight(ui, insight, &from, &to, false);
    }

    pub(super) fn overview_insight(&mut self, ui: &mut Ui, key: &str) -> bool {
        let Some(insight) = Insight::ALL.into_iter().find(|i| i.key() == key) else {
            return false;
        };
        let now = Local::now().date_naive();
        let months = if insight.time_series() { 5 } else { 0 };
        let from = now
            .with_day(1)
            .unwrap()
            .checked_sub_months(chrono::Months::new(months))
            .unwrap()
            .to_string();
        let to = now.to_string();
        if self.render_insight(ui, insight, &from, &to, true) {
            self.navigate_page(6);
            self.report = 7;
            self.work.extra_report = 0;
            self.from = from;
            self.to = to;
            let id = self.insights_id();
            ui.data_mut(|d| d.insert_temp(id, insight));
        }
        true
    }

    fn render_insight(
        &mut self,
        ui: &mut Ui,
        insight: Insight,
        from: &str,
        to: &str,
        compact: bool,
    ) -> bool {
        let as_of = today();
        let rows = insight_rows(&self.d, insight, from, to, &as_of);
        let labels = insight.label();
        let mut open_report = false;
        let mut go = None;
        let mut pnl = None;
        card().show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            ui.horizontal_wrapped(|ui| {
                ui.heading(insight.name());
                if compact && ui.link("Open report").clicked() { open_report = true; }
            });
            muted(ui, &if insight.snapshot() {
                format!("Current open balances ({as_of}); independent of the report period.")
            } else { format!("{from} to {to}") });
            let note = match insight {
                Insight::Profit => "Ledger basis, before HST. Click a month for the comparative Profit & Loss.",
                Insight::Cash => "Net movement across cash/bank asset accounts; internal transfers cancel. Not a formal cash flow statement.",
                Insight::Collect => "Follow up on the largest overdue customer balances first. Open a customer card or expand their list of invoices.",
                Insight::Pay => "Prioritize overdue supplier bills. Select a supplier with one bill to open it directly; otherwise expand it and select the bill.",
                Insight::Sales => "Posted invoice totals by invoice date, excluding opening receivables. Not ledger revenue; excludes separate credit notes and journal adjustments.",
                Insight::Spend => "Recorded purchases at bill date, before supplier credits or payments. Not ledger expenses.",
                Insight::InvoiceProfit => "Internal only — never shown on customer invoices or statements. Revenue is the invoice subtotal before HST; costs are expenses attached to the invoice (COGS accounts only), including any HST that cannot be claimed. Invoices with nothing attached show their full subtotal as profit.",
            };
            muted(ui, note);
            if rows.is_empty() { muted(ui, "No matching records."); return; }
            let totals = rows.iter().fold([0; 3], |mut totals, row| {
                for (total, value) in totals.iter_mut().zip(row.values) { *total += value; } totals
            });
            let comparison = (insight == Insight::Profit).then(|| Period::new("Selected period", from, to).comparison(0)).flatten()
                .map(|previous| ([previous.from.clone(), previous.to.clone()], Matrix::new(&self.d, &[previous], false).totals[0]));
            ui.horizontal_wrapped(|ui| {
                for (index, (label, value)) in labels[1..].iter().zip(totals).enumerate() {
                    let context = if let Some((_, prev)) = &comparison {
                        let change = value - [prev.revenue(), prev.costs(), prev.net()][index];
                        format!("{}{change} vs previous period", if change > 0 { "+" } else { "" }, change = money(change))
                    } else if insight.snapshot() && index == 1 && totals[2] > 0 {
                        format!("{:.1}% of outstanding", value as f64 * 100. / totals[2] as f64)
                    } else if insight.time_series() {
                        format!("Across {} months", rows.len())
                    } else {
                        format!("Across {} records", rows.len())
                    };
                    report_kpi(ui, label, &money(value), &context);
                }
                if insight == Insight::Profit && totals[0] > 0 {
                    report_kpi(ui, "Net margin", &format!("{:.1}%", totals[2] as f64 * 100. / totals[0] as f64), "Net profit ÷ revenue");
                }
            });
            if let Some(([from, to], _)) = comparison {
                muted(ui, &format!("Comparison period: {from} to {to}"));
            }
            ui.add_space(10.);
            ui.label(RichText::new(if insight.time_series() { "Monthly trend" } else { "Ranked breakdown" }).size(18.).strong());
            if insight.time_series() && rows.len() > 12 { muted(ui, "Chart shows the last 12 selected months. The table includes the full period."); }
            if !insight.time_series() && rows.len() > 6 { muted(ui, "Chart shows the first six rows in the table."); }
            muted(ui, if compact { "Select the chart to open the report." } else if insight == Insight::Profit { "Select a month to open its Profit & Loss." } else { "Select a chart entry to see its transactions." });
            let selected = insight_chart(ui, insight, &rows, compact);
            if compact {
                if selected.is_some() { open_report = true; }
                return;
            }
            table_export(ui, insight.key(), || {
                let mut export = vec![headers(labels)];
                export.extend(rows.iter().map(|r| vec![r.title.clone(), decimal(r.values[0]), decimal(r.values[1]), decimal(r.values[2])]));
                export
            });
            let detail_id = self.insights_id().with((insight.key(), from, to));
            let mut expanded = ui.data(|d| d.get_temp::<usize>(detail_id));
            if let Some(index) = selected { expanded = Some(index); }
            ScrollArea::horizontal().id_salt(insight.key()).show(ui, |ui| {
                Grid::new(("insight-table", insight.key())).striped(true).spacing(vec2(16., 6.)).show(ui, |ui| {
                    for label in labels { ui.label(RichText::new(label).strong()); } ui.end_row();
                    for (i, row) in rows.iter().enumerate() {
                        if let Some(customer) = row.customer {
                            ui.horizontal(|ui| {
                                if customer_link(ui, &row.title, 14.).on_hover_text("Open customer card").clicked() {
                                    go = Some(crate::records::Target::Customer(customer));
                                }
                                if ui.small_button(if expanded == Some(i) { "Hide invoices" } else { "Invoices" }).clicked() {
                                    expanded = (expanded != Some(i)).then_some(i);
                                }
                            });
                        } else if ui.link(format!("{}{}", if insight.time_series() { String::new() } else { format!("{}. ", i + 1) }, row.title)).clicked() {
                            if insight == Insight::Profit {
                                pnl = row.period.clone();
                            } else if let Some(target) = single_expense_source(row) {
                                go = Some(target);
                            } else { expanded = (expanded != Some(i)).then_some(i); }
                        }
                        for value in row.values { ui.monospace(money(value)); } ui.end_row();
                    }
                });
            });
            if insight == Insight::Profit {
                if let Some(index) = selected { pnl = rows[index].period.clone(); }
            } else if let Some(row) = expanded.and_then(|i| rows.get(i)) {
                ui.separator();
                ui.label(RichText::new(format!("{}: contributing records", row.title)).strong());
                table_export(ui, "insight-source-records", || {
                    let mut export = vec![headers(["Record", "Amount"])];
                    export.extend(row.sources.iter().map(|(_, name, amount)| vec![name.clone(), decimal(*amount)])); export
                });
                for (target, title, amount) in &row.sources {
                    ui.horizontal_wrapped(|ui| {
                        if ui.link(title).clicked() { go = Some(target.clone()); }
                        ui.monospace(money(*amount));
                    });
                }
            }
            ui.data_mut(|d| match expanded { Some(i) => d.insert_temp(detail_id, i), None => { d.remove::<usize>(detail_id); } });
        });
        if let Some(target) = go {
            match target {
                crate::records::Target::Customer(id) => self.open_report_customer(id),
                crate::records::Target::Expense(id) => self.open_supplier_bill(id),
                target => self.open_record(target, false),
            }
        }
        if let Some(month) = pnl {
            self.open_pnl_period(month.from, month.to, 0);
        }
        open_report
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chart_scale_covers_signed_and_empty_periods_with_readable_ticks() {
        for (low, high) in [(0., 0.), (-12_700., 32_400.), (-2_000., 0.), (0., 6_500_000.)] {
            let (start, end, step) = chart_ticks(low, high);
            assert!(start <= low && high <= end && start < end);
            assert!((1. ..=7.).contains(&((end - start) / step)));
            assert!((start / step).fract().abs() < 0.001);
            assert!((end / step).fract().abs() < 0.001);
        }
    }

    #[test]
    fn monthly_chart_click_keeps_index_from_full_period() {
        let ctx = Context::default();
        let months = Period::new("Trend", "2025-01-01", "2026-02-28").months();
        let values = vec![[15_000, 19_000, -4_000]; months.len()];
        let mut selected = None;
        let mut frame = |events| ctx.run(RawInput {
            events, screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(1200., 600.))),
            ..Default::default()
        }, |ctx| {
            CentralPanel::default().show(ctx, |ui| {
                selected = monthly_kpi_chart(ui, &months, &values).or(selected);
            });
        });
        let output = frame(vec![]);
        let label = output.shapes.iter().find_map(|shape| match &shape.shape {
            Shape::Text(text) if text.galley.job.text == "Mar 2025" => Some(text),
            _ => None,
        }).expect("first visible month");
        let pos = label.pos + label.galley.rect.center().to_vec2() - vec2(0., 50.);
        for pressed in [true, false] {
            frame(vec![Event::PointerMoved(pos), Event::PointerButton {
                pos, button: PointerButton::Primary, pressed, modifiers: Modifiers::NONE,
            }]);
        }
        assert_eq!(selected, Some(2));
    }

    #[test]
    fn cash_movement_excludes_internal_transfers_and_respects_period() {
        let mut data = Data::demo();
        data.journal.clear();
        let cash = data
            .ops
            .accounts
            .iter()
            .filter(|a| a.cash && a.kind == "Asset")
            .take(2)
            .map(|a| a.name.clone())
            .collect::<Vec<_>>();
        let entry = |date: &str, reference: &str, splits| Entry {
            date: date.into(),
            reference: reference.into(),
            journal: "General".into(),
            memo: String::new(),
            splits,
        };
        data.journal = vec![
            entry(
                "2026-01-01",
                "deposit",
                vec![(cash[0].clone(), 1000), ("Other".into(), -1000)],
            ),
            entry(
                "2026-01-10",
                "transfer",
                vec![(cash[0].clone(), -600), (cash[1].clone(), 600)],
            ),
            entry(
                "2026-01-15",
                "withdrawal",
                vec![(cash[1].clone(), -250), ("Other".into(), 250)],
            ),
            entry(
                "2026-02-01",
                "future",
                vec![(cash[0].clone(), 400), ("Other".into(), -400)],
            ),
        ];
        let rows = insight_rows(
            &data,
            Insight::Cash,
            "2026-01-01",
            "2026-01-31",
            "2026-02-01",
        );
        assert_eq!(rows[0].values, [1000, 250, 750]);
        assert_eq!(rows[0].sources.len(), 2);
    }

    #[test]
    fn bills_to_pay_single_bill_supplier_opens_bill_directly() {
        let ctx = Context::default();
        let mut app = ShopApp::from_context(&ctx, None);
        app.d.expenses = vec![Expense {
            id: 7,
            vendor: "Test Supplier".into(),
            category: "Parts & supplies".into(),
            date: "2026-01-10".into(),
            due: "2026-02-10".into(),
            net: 10000,
            hst: 1300,
            claimable: 100,
            paid: false,
            memo: String::new(),
            voided: false,
            customer: None,
            vehicle: None,
            invoice: None,
        }];
        app.d.ops.bill_payments.clear();
        app.d.ops.vendor_credits.clear();
        let render = |app: &mut ShopApp, events| {
            ctx.run(
                RawInput {
                    events,
                    screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(1200., 1100.))),
                    ..Default::default()
                },
                |ctx| {
                    CentralPanel::default().show(ctx, |ui| {
                        app.render_insight(ui, Insight::Pay, "2026-01-01", "2026-01-31", false);
                    });
                },
            )
        };
        let output = render(&mut app, vec![]);
        let label = output.shapes.iter().find_map(|shape| match &shape.shape {
            Shape::Text(text) if text.galley.job.text == "1. Test Supplier" => {
                Some(text.galley.rect.translate(text.pos.to_vec2()).center())
            }
            _ => None,
        });
        let pos = label.expect("supplier row in Bills to pay");
        render(&mut app, vec![Event::PointerMoved(pos)]);
        for pressed in [true, false] {
            render(&mut app, vec![Event::PointerButton {
                pos,
                button: PointerButton::Primary,
                pressed,
                modifiers: Modifiers::NONE,
            }]);
        }
        assert_eq!(app.dialog, "purchase_detail");
        assert_eq!(app.work.target, 7);
    }

    #[test]
    fn overview_layout_is_saved_per_company_and_can_be_empty() {
        let ctx = Context::default();
        let mut app = ShopApp::from_context(&ctx, None);
        assert_eq!(app.overview_tiles(), DEFAULT_TILES);
        let active = app.work.companies.active.clone();
        app.save_overview_tiles(vec![Insight::Cash.key().into()]);
        let persisted = runtime::Companies::load(app.work.companies.root.clone()).unwrap();
        assert_eq!(persisted.overview[&active], ["cash-movement"]);
        app.work.companies.active = "another-company".into();
        assert_eq!(app.overview_tiles(), DEFAULT_TILES);
        app.work.companies.active = active;
        app.save_overview_tiles(vec![]);
        assert!(app.overview_tiles().is_empty());
    }
}
