use chrono::{Datelike, Local, Months, NaiveDate};
use eframe::egui::{self, AboveOrBelow, DragValue, Grid, TextEdit, Ui};

pub(crate) fn date_edit(ui: &mut Ui, date: &mut String, width: f32) -> bool {
    date_edit_hint(ui, date, width, "YYYY-MM-DD")
}

pub(crate) fn date_edit_hint(ui: &mut Ui, date: &mut String, width: f32, hint: &str) -> bool {
    ui.horizontal(|ui| {
        let field = ui.add(TextEdit::singleline(date).desired_width(width).hint_text(hint));
        let id = field.id.with("calendar");
        let today = Local::now().date_naive();
        let selected = NaiveDate::parse_from_str(date, "%Y-%m-%d").ok();
        let initial = selected.filter(|d| (1..=9999).contains(&d.year())).unwrap_or(today).with_day(1).unwrap();
        if field.clicked() && !ui.memory(|memory| memory.is_popup_open(id)) {
            ui.memory_mut(|memory| memory.open_popup(id));
            ui.data_mut(|data| data.insert_temp(id, initial));
        }
        let screen = ui.ctx().screen_rect();
        let anchor = ui.ctx().layer_transform_to_global(ui.layer_id())
            .map_or(field.rect, |transform| transform * field.rect);
        let position = if screen.bottom() - anchor.bottom() < 245. && anchor.top() - screen.top() > 245. {
            AboveOrBelow::Above
        } else {
            AboveOrBelow::Below
        };
        let chosen = egui::popup::popup_above_or_below_widget(
            ui, id, &field, position, egui::popup::PopupCloseBehavior::CloseOnClickOutside,
            |ui| {
                let mut month = ui.data(|data| data.get_temp::<NaiveDate>(id)).unwrap_or(initial);
                let mut chosen = None;
                ui.horizontal(|ui| {
                    let previous = month.checked_sub_months(Months::new(1)).filter(|d| d.year() >= 1);
                    let next = month.checked_add_months(Months::new(1)).filter(|d| d.year() <= 9999);
                    if ui.add_enabled(previous.is_some(), egui::Button::new("<")).on_hover_text("Previous month").clicked() {
                        month = previous.unwrap();
                    }
                    if ui.add_enabled(next.is_some(), egui::Button::new(">")).on_hover_text("Next month").clicked() {
                        month = next.unwrap();
                    }
                    ui.strong(month.format("%B").to_string());
                    let mut year = month.year();
                    if ui.add(DragValue::new(&mut year).range(1..=9999)).on_hover_text("Calendar year").changed() {
                        month = month.with_year(year).unwrap();
                    }
                });
                Grid::new("calendar_days").min_col_width(27.).show(ui, |ui| {
                    for day in ["Mo", "Tu", "We", "Th", "Fr", "Sa", "Su"] {
                        ui.label(day);
                    }
                    ui.end_row();
                    let offset = month.weekday().num_days_from_monday();
                    for cell in 0..42 {
                        if let Some(day) = (cell + 1_u32).checked_sub(offset).and_then(|day| month.with_day(day)) {
                            if ui.selectable_label(Some(day) == selected, day.day().to_string())
                                .on_hover_text(day.format("%A, %B %e, %Y").to_string()).clicked()
                            {
                                chosen = Some(day);
                            }
                        } else {
                            ui.label("");
                        }
                        if cell % 7 == 6 { ui.end_row(); }
                    }
                });
                if ui.button("Today").clicked() { chosen = Some(today); }
                ui.data_mut(|data| data.insert_temp(id, month));
                chosen
            },
        ).flatten();
        if let Some(day) = chosen {
            ui.memory_mut(|memory| memory.close_popup());
            let value = day.format("%Y-%m-%d").to_string();
            if *date != value {
                *date = value;
                return true;
            }
        }
        field.changed()
    }).inner
}

pub(crate) fn date_field(ui: &mut Ui, label: &str, date: &mut String) {
    ui.label(label);
    date_edit(ui, date, 110.);
}
