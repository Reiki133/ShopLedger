use super::*;
use crate::estimates::{plus_days, text_matches};

pub(super) const MONTH_REVENUE: &str = "Revenue this month";

fn revenue_invoice(data: &Data, invoice: &Invoice, period: &Period) -> bool {
    invoice.status == "Posted" && !data.is_estimate(invoice)
        && period.from <= invoice.date && invoice.date <= period.to
}

fn revenue_summary(data: &Data, period: &Period) -> (i64, i64, i64) {
    let invoices = data.invoices.iter().filter(|i| revenue_invoice(data, i, period))
        .map(Invoice::subtotal).sum::<i64>();
    let revenue = Matrix::new(data, std::slice::from_ref(period), false).totals[0].revenue();
    (invoices, revenue - invoices, revenue)
}

#[derive(Clone, Default)]
pub(super) struct WorkflowState {
    pub customer_query: String,
    pub vehicle_query: String,
    pub customer_cursor: usize,
    pub vehicle_cursor: usize,
    vehicle_picker_open: bool,
    pub adding_vehicle: bool,
    pub vehicle: Vehicle,
    pub valid_until: String,
    pub expiry_custom: bool,
    pub due_custom: bool,
    pub list_mode: usize,
    revenue_period: Option<Period>,
    pub document_customer: Option<u64>,
    pub customer_filter: String,
    pub renew_until: String,
    pub conversion_date: String,
    pub conversion_due: String,
    pub conversion_mileage: String,
    pub item_query: String,
    pub invoice_sort: usize,
    pub invoice_compact: bool,
    pub customer_sort: usize,
    pub customer_compact: bool,
    pub customer_filter_mode: usize,
}
impl ShopApp {
    pub(super) fn overview_documents(&mut self, filter: &str, customer: Option<u64>) {
        self.navigate_page(1);
        self.flow.list_mode = usize::from(matches!(filter, "Open estimates" | "Accepted"));
        self.flow.document_customer = customer;
        self.flow.customer_filter.clear();
        self.search.clear();
        self.page_queries[1].clear();
        self.filter = filter.into();
        self.flow.revenue_period = (filter == MONTH_REVENUE).then(|| {
            let to = today();
            Period::new(MONTH_REVENUE, &format!("{}-01", &to[..7]), &to)
        });
    }

    pub(super) fn reset_invoice_flow(&mut self) {
        self.flow.customer_query.clear();
        self.flow.vehicle_query.clear();
        self.flow.customer_cursor = 0;
        self.flow.vehicle_cursor = 0;
        self.flow.vehicle_picker_open = false;
        self.flow.adding_vehicle = false;
        self.flow.vehicle = Vehicle::default();
        self.flow.valid_until = plus_days(&self.invoice_date, self.d.ops.estimate_valid_days);
        self.flow.expiry_custom = false;
        self.flow.due_custom = false;
        self.flow.item_query.clear();
        self.invoice_vehicle = usize::MAX;
        if let Some(id) = self.flow.document_customer.filter(|_| self.page == 1) {
            if self.d.customers.iter().any(|c| c.id == id) {
                self.select_invoice_customer(id);
            }
        }
    }
    pub(super) fn select_invoice_customer(&mut self, id: u64) {
        let Some(c) = self.d.customers.iter().find(|c| c.id == id).cloned() else {
            return;
        };
        if self.invoice_customer != id {
            for line in &mut self.lines {
                line.vehicle = None;
            }
        }
        self.invoice_customer = id;
        self.flow.customer_query = c.name;
        self.flow.vehicle_query.clear();
        self.flow.vehicle_cursor = 0;
        self.flow.vehicle_picker_open = false;
        self.flow.adding_vehicle = c.vehicles.is_empty();
        self.invoice_vehicle = usize::MAX;
        self.mileage.clear();
        if !self.flow.due_custom && !self.estimate {
            self.due = self.d.customer_due_date(id, &self.invoice_date);
        }
        if c.vehicles.len() == 1 {
            self.select_invoice_vehicle(0);
        }
    }
    fn select_invoice_vehicle(&mut self, index: usize) {
        if self
            .d
            .customers
            .iter()
            .find(|c| c.id == self.invoice_customer)
            .and_then(|c| c.vehicles.get(index))
            .is_some()
        {
            self.invoice_vehicle = index;
            self.flow.vehicle_query.clear();
            self.flow.vehicle_picker_open = false;
            self.flow.adding_vehicle = false;
            self.mileage.clear();
        }
    }
    pub(super) fn sync_invoice_flow(&mut self) {
        self.flow.customer_query = self.d.customer(self.invoice_customer);
        self.flow.vehicle_query.clear();
        self.flow.vehicle_picker_open = false;
        self.flow.adding_vehicle = false;
        self.flow.expiry_custom = true;
        self.flow.due_custom = true;
        if let Some(i) = self
            .d
            .invoices
            .iter()
            .find(|i| i.id == self.work.edit_invoice)
        {
            self.flow.valid_until = self.d.estimate_expiry(i);
        }
        self.flow.item_query.clear();
    }
    pub(super) fn start_customer_document(&mut self, customer: u64, estimate: bool) {
        self.new_invoice();
        self.select_invoice_customer(customer);
        self.estimate = estimate;
        self.flow.valid_until = plus_days(&self.invoice_date, self.d.ops.estimate_valid_days);
    }
    pub(super) fn start_customer_vehicle_document(
        &mut self,
        customer: u64,
        vehicle_index: usize,
        estimate: bool,
    ) {
        self.start_customer_document(customer, estimate);
        self.select_invoice_vehicle(vehicle_index);
    }
    pub(super) fn show_customer_documents(&mut self, customer: u64, estimates: bool) {
        self.flow.document_customer = Some(customer);
        self.flow.customer_filter.clear();
        self.flow.list_mode = if estimates { 1 } else { 2 };
        self.filter = if estimates {
            "All estimates"
        } else {
            "All documents"
        }
        .into();
        self.search.clear();
        self.page_queries[1].clear();
        self.page = 1;
        self.dialog.clear();
    }
    pub(super) fn invoice_party_picker(&mut self, ui: &mut Ui) {
        ui.columns(2, |cols| {
            card().inner_margin(14).show(&mut cols[0], |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal(|ui| {
                    ui.label(RichText::new("1  Customer").strong().size(16.));
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if ui.small_button("+ New customer").clicked() {
                            self.work.return_to = "invoice".into();
                            self.new_customer();
                        }
                    });
                });
                let response = ui.add(
                    TextEdit::singleline(&mut self.flow.customer_query)
                        .id(Id::new("invoice_customer_search"))
                        .hint_text("Search name, phone or email…")
                        .desired_width(f32::INFINITY),
                );
                select_existing_query(
                    ui,
                    &response,
                    &self.flow.customer_query,
                    self.invoice_customer != 0,
                );
                if response.changed() {
                    self.invoice_customer = 0;
                    self.invoice_vehicle = usize::MAX;
                    self.flow.customer_cursor = 0;
                    self.flow.vehicle_query.clear();
                    self.flow.vehicle_picker_open = false;
                    self.flow.adding_vehicle = false;
                    self.mileage.clear();
                }
                let mut matches = self
                    .d
                    .customers
                    .iter()
                    .filter(|c| {
                        text_matches(
                            &self.flow.customer_query,
                            &format!("{} {} {}", c.name, c.phone, c.email),
                        )
                    })
                    .cloned()
                    .collect::<Vec<_>>();
                matches.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
                if response.has_focus() || self.invoice_customer == 0 {
                    let mut selected = None;
                    let limit = matches.len().min(20);
                    if response.has_focus() || response.lost_focus() {
                        if ui.input_mut(|i| i.consume_key(Modifiers::NONE, Key::ArrowDown)) {
                            self.flow.customer_cursor =
                                (self.flow.customer_cursor + 1).min(limit.saturating_sub(1));
                        }
                        if ui.input_mut(|i| i.consume_key(Modifiers::NONE, Key::ArrowUp)) {
                            self.flow.customer_cursor = self.flow.customer_cursor.saturating_sub(1);
                        }
                        if ui.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Enter)) {
                            selected = matches.get(self.flow.customer_cursor).map(|c| c.id);
                        }
                    }
                    ScrollArea::vertical()
                        .id_salt("customer_matches")
                        .max_height(120.)
                        .show(ui, |ui| {
                            for (k, c) in matches.iter().take(20).enumerate() {
                                if ui
                                    .selectable_label(
                                        response.has_focus() && k == self.flow.customer_cursor,
                                        format!(
                                            "{} · {} · {} vehicle{} · owing {}",
                                            c.name,
                                            c.phone,
                                            c.vehicles.len(),
                                            if c.vehicles.len() == 1 { "" } else { "s" },
                                            money(self.d.customer_due(c.id))
                                        ),
                                    )
                                    .clicked()
                                {
                                    selected = Some(c.id)
                                }
                            }
                        });
                    if matches.is_empty() {
                        muted(ui, "No matching customer. Add a new customer above.");
                    } else if matches.len() > 20 {
                        muted(
                            ui,
                            &format!("{} matches — keep typing to narrow the list", matches.len()),
                        );
                    }
                    if let Some(id) = selected {
                        self.select_invoice_customer(id);
                        ui.memory_mut(|m| {
                            m.request_focus(Id::new(if self.invoice_vehicle == usize::MAX {
                                "invoice_vehicle_search"
                            } else {
                                "invoice_mileage"
                            }))
                        });
                    }
                }
                if let Some(c) = self
                    .d
                    .customers
                    .iter()
                    .find(|c| c.id == self.invoice_customer)
                {
                    ui.label(RichText::new(&c.name).strong().color(ink()));
                    muted(ui, &format!("{}  {}", c.phone, c.email));
                    let due = self.d.customer_due(c.id);
                    if due > 0 {
                        ui.colored_label(orange_color(), format!("Outstanding balance: {}", money(due)));
                    }
                }
            });
            card().inner_margin(14).show(&mut cols[1], |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal(|ui| {
                    ui.label(RichText::new("2  Vehicle").strong().size(16.));
                    if self.invoice_customer != 0 {
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if ui.small_button("+ Add vehicle").clicked() {
                                self.flow.vehicle_picker_open = false;
                                self.flow.adding_vehicle = true;
                                self.flow.vehicle = Vehicle::default();
                                if self.invoice_vehicle == usize::MAX {
                                    self.flow.vehicle.name = self.flow.vehicle_query.clone();
                                }
                            }
                        });
                    }
                });
                if self.invoice_customer == 0 {
                    muted(
                        ui,
                        "Choose a customer first. Their saved vehicles will appear here.",
                    );
                    return;
                }
                let response = ui.add(
                    TextEdit::singleline(&mut self.flow.vehicle_query)
                        .id(Id::new("invoice_vehicle_search"))
                        .hint_text("Search year, make, model, plate or VIN…")
                        .desired_width(f32::INFINITY),
                );
                if response.changed() {
                    self.flow.vehicle_cursor = 0;
                }
                if response.has_focus() && !self.flow.adding_vehicle {
                    self.flow.vehicle_picker_open = true;
                }
                let vehicles = self
                    .d
                    .customers
                    .iter()
                    .find(|c| c.id == self.invoice_customer)
                    .map(|c| c.vehicles.clone())
                    .unwrap_or_default();
                let matches = vehicles
                    .iter()
                    .enumerate()
                    .filter(|(_, v)| {
                        text_matches(
                            &self.flow.vehicle_query,
                            &format!("{} {} {}", v.name, v.plate, v.vin),
                        )
                    })
                    .collect::<Vec<_>>();
                if !self.flow.adding_vehicle
                    && (self.flow.vehicle_picker_open || self.invoice_vehicle == usize::MAX)
                {
                    let mut selected = None;
                    if response.has_focus() || response.lost_focus() {
                        if ui.input_mut(|i| i.consume_key(Modifiers::NONE, Key::ArrowDown)) {
                            self.flow.vehicle_cursor =
                                (self.flow.vehicle_cursor + 1).min(matches.len().saturating_sub(1));
                        }
                        if ui.input_mut(|i| i.consume_key(Modifiers::NONE, Key::ArrowUp)) {
                            self.flow.vehicle_cursor = self.flow.vehicle_cursor.saturating_sub(1);
                        }
                        if ui.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Enter)) {
                            selected = matches
                                .get(self.flow.vehicle_cursor)
                                .map(|(index, _)| *index);
                        }
                    }
                    let results = ScrollArea::vertical()
                        .id_salt("vehicle_matches")
                        .max_height(120.)
                        .show(ui, |ui| {
                            for (k, (index, v)) in matches.iter().enumerate() {
                                if ui
                                    .selectable_label(
                                        response.has_focus() && k == self.flow.vehicle_cursor,
                                        format!(
                                            "{} · plate {} · {} km · VIN {}",
                                            v.name,
                                            if v.plate.is_empty() { "not entered" } else { &v.plate },
                                            if v.mileage.is_empty() { "not entered" } else { &v.mileage },
                                            if v.vin.is_empty() {
                                                "not entered".to_string()
                                            } else {
                                                v.vin.chars().rev().take(6).collect::<Vec<_>>()
                                                    .into_iter().rev().collect::<String>()
                                            }
                                        ),
                                    )
                                    .clicked()
                                {
                                    selected = Some(*index)
                                }
                            }
                        });
                    if matches.is_empty() {
                        muted(ui, "No matching vehicle. Add one for this customer above.");
                    }
                    if let Some(index) = selected {
                        self.select_invoice_vehicle(index);
                        ui.memory_mut(|m| m.request_focus(Id::new("invoice_mileage")));
                    } else if self.invoice_vehicle != usize::MAX {
                        let picker_rect = response.rect.union(results.inner_rect).expand(8.);
                        let clicked_outside = ui.input(|i| {
                            i.pointer.any_pressed() && i.pointer.interact_pos()
                                .is_some_and(|pos| !picker_rect.contains(pos))
                        });
                        if clicked_outside || ui.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape)) {
                            self.flow.vehicle_picker_open = false;
                            response.surrender_focus();
                        }
                    }
                }
                if self.flow.adding_vehicle {
                    self.inline_vehicle_form(ui);
                } else if let Some(v) = vehicles.get(self.invoice_vehicle) {
                    if customer_link(ui, &v.name, 15.).on_hover_text("Choose a different default vehicle").clicked() {
                        self.flow.vehicle_query.clear();
                        self.flow.vehicle_cursor = 0;
                        self.flow.vehicle_picker_open = true;
                        response.request_focus();
                    }
                    muted(
                        ui,
                        &format!(
                            "{} · last odometer {} km",
                            if v.plate.is_empty() {
                                "Plate not entered"
                            } else {
                                &v.plate
                            },
                            v.mileage
                        ),
                    );
                    ui.label("New odometer reading (optional)");
                    ui.add(
                        TextEdit::singleline(&mut self.mileage)
                            .id(Id::new("invoice_mileage"))
                            .hint_text("km")
                            .desired_width(180.),
                    );
                }
            });
        });
    }
    fn inline_vehicle_form(&mut self, ui: &mut Ui) {
        ui.add_space(5.);
        ui.label(
            RichText::new(format!(
                "Add vehicle to {}",
                self.d.customer(self.invoice_customer)
            ))
            .strong(),
        );
        field(ui, "Year, make and model *", &mut self.flow.vehicle.name);
        field(ui, "Plate (optional)", &mut self.flow.vehicle.plate);
        field(ui, "VIN (optional)", &mut self.flow.vehicle.vin);
        field(
            ui,
            "Current odometer (optional)",
            &mut self.flow.vehicle.mileage,
        );
        ui.horizontal(|ui| {
            if primary(ui, "Save & use this vehicle").clicked() {
                let customer = self.invoice_customer;
                let vehicle = self.flow.vehicle.clone();
                let mileage = vehicle.mileage.clone();
                let mut saved = None;
                self.commit(|d| {
                    saved = Some(d.add_vehicle(customer, vehicle)?);
                    Ok(())
                });
                if self.error.is_empty() {
                    if let Some(index) = saved {
                        self.select_invoice_vehicle(index);
                        self.mileage = mileage;
                        self.flow.vehicle = Vehicle::default();
                        self.notice =
                            "Vehicle saved and selected; your invoice lines are still here".into();
                    }
                }
            }
            if ui.button("Cancel").clicked() {
                self.flow.adding_vehicle = false;
            }
        });
    }
    pub(super) fn document_dates(&mut self, ui: &mut Ui) {
        ui.horizontal_wrapped(|ui| {
            ui.label(if self.estimate {
                "Estimate date"
            } else {
                "Invoice date"
            });
            let edited = ui
                .add(TextEdit::singleline(&mut self.invoice_date).desired_width(110.))
                .changed();
            if edited {
                if self.estimate && !self.flow.expiry_custom {
                    self.flow.valid_until =
                        plus_days(&self.invoice_date, self.d.ops.estimate_valid_days);
                } else if !self.estimate && !self.flow.due_custom {
                    self.due = self
                        .d
                        .customer_due_date(self.invoice_customer, &self.invoice_date);
                }
            }
            if self.estimate {
                ui.label("Valid through");
                if ui
                    .add(TextEdit::singleline(&mut self.flow.valid_until).desired_width(110.))
                    .changed()
                {
                    self.flow.expiry_custom = true;
                }
                muted(ui, "Open estimates expire after this date.");
            } else {
                ui.label("Payment due");
                if ui
                    .add(TextEdit::singleline(&mut self.due).desired_width(110.))
                    .changed()
                {
                    self.flow.due_custom = true;
                }
            }
            muted(ui, "YYYY-MM-DD");
        });
    }
    pub(super) fn estimate_detail(&mut self, ui: &mut Ui, i: &Invoice) {
        if let Some(source) = self.d.source_estimate(i.id) {
            ui.horizontal(|ui| {
                ui.label("Created from estimate");
                let label = self
                    .d
                    .invoices
                    .iter()
                    .find(|q| q.id == source)
                    .map(|q| q.number.clone())
                    .unwrap_or(source.to_string());
                if ui.link(label).clicked() {
                    self.view_invoice(source)
                }
            });
        }
        if !self.d.is_estimate(i) {
            return;
        }
        let status = self.d.estimate_status(i, &today());
        let expiry = self.d.estimate_expiry(i);
        ui.horizontal_wrapped(|ui| {
            ui.label(RichText::new(format!("Valid through {}", short_date(&expiry))).strong());
            if status == "Expired" {
                ui.colored_label(orange_color(), "Expired — renew before converting");
            } else if status == "Accepted" {
                ui.label("Accepted — waiting to be invoiced");
            }
            if let Some(invoice) = self.d.linked_invoice(i.id) {
                let label = self
                    .d
                    .invoices
                    .iter()
                    .find(|x| x.id == invoice)
                    .map(|x| x.number.clone())
                    .unwrap_or(invoice.to_string());
                if primary(ui, &format!("Open linked invoice {label} →")).clicked() {
                    self.view_invoice(invoice)
                }
            }
        });
        if !["Converted", "Voided", "Draft"].contains(&status.as_str()) {
            ui.horizontal_wrapped(|ui| {
                if ["Estimate", "Accepted"].contains(&status.as_str())
                    && primary(ui, "Convert to invoice →").clicked()
                {
                    self.open_estimate_conversion(i);
                }
                if status == "Estimate" && ui.button("Mark accepted").clicked() {
                    let id = i.id;
                    self.commit(|d| d.change_estimate_status(id, "Accepted"));
                }
                if ["Estimate", "Accepted"].contains(&status.as_str())
                    && ui.button("Decline").clicked()
                {
                    let id = i.id;
                    self.commit(|d| d.change_estimate_status(id, "Declined"));
                }
                if ui.button("Renew / extend validity").clicked() {
                    self.flow.renew_until = plus_days(&today(), self.d.ops.estimate_valid_days);
                    self.dialog = "renew_estimate".into();
                }
            });
        }
        CollapsingHeader::new("Estimate history & saved versions").default_open(true).show(ui,|ui|{let events=self.d.ops.estimate_events.iter().filter(|e|e.estimate==i.id).cloned().collect::<Vec<_>>();if events.is_empty(){muted(ui,"This estimate predates version history. Saving a revision will start its timeline.");}for(index,event)in events.iter().enumerate().rev(){ui.push_id(index,|ui|{ui.label(RichText::new(format!("{} · {}",event.time,event.action)).strong());muted(ui,&event.note);CollapsingHeader::new(format!("Saved version · {} · {}",event.snapshot.number,money(event.snapshot.total()))).show(ui,|ui|{ui.label(format!("{} · {}",event.customer_name,event.vehicle_name));ui.label(format!("Estimate date {} · valid through {} · odometer {}",event.snapshot.date,event.valid_until,event.snapshot.mileage));for line in &event.snapshot.lines{report_row(ui,&line.description,line.net(),false);}report_row(ui,"Quoted total",event.snapshot.total(),true);if !event.snapshot.note.is_empty(){ui.label(&event.snapshot.note);}});});}});
    }
    pub(super) fn open_estimate_conversion(&mut self, i: &Invoice) {
        self.selected = i.id;
        self.flow.conversion_date = today();
        self.flow.conversion_due = self
            .d
            .customer_due_date(i.customer, &self.flow.conversion_date);
        self.flow.conversion_mileage = i.mileage.clone();
        self.error.clear();
        self.dialog = "convert_estimate".into();
    }
    pub(super) fn estimate_workflow_page(&mut self, ui: &mut Ui) {
        let mode = self.dialog.clone();
        let Some(estimate) = self.d.invoices.iter().find(|invoice| invoice.id == self.selected).cloned() else {
            ui.colored_label(orange_color(), "The selected estimate could not be found.");
            return;
        };
        ui.set_max_width(700.);
        ui.label(RichText::new(format!(
            "{} · {}",
            estimate.number,
            self.d.customer(estimate.customer)
        )).size(21.).strong());
        ui.label(self.d.vehicle_name(&estimate));
        if mode == "renew_estimate" {
            field(ui, "New valid-through date (YYYY-MM-DD)", &mut self.flow.renew_until);
            if primary(ui, "Renew estimate").clicked() {
                let date = self.flow.renew_until.clone();
                self.commit(|data| data.renew_estimate(estimate.id, &date));
                if self.error.is_empty() {
                    self.dialog = "detail".into();
                }
            }
        } else {
            field(ui, "Invoice date", &mut self.flow.conversion_date);
            field(ui, "Payment due date", &mut self.flow.conversion_due);
            field(ui, "Odometer reading (optional)", &mut self.flow.conversion_mileage);
            let mut preview = estimate.clone();
            preview.rate = self.d.tax_rate(&self.flow.conversion_date);
            preview.tax_override = None;
            report_row(ui, "Estimate total", estimate.total(), false);
            report_row(ui, "Invoice total", preview.total(), true);
            if estimate.rate != preview.rate {
                ui.colored_label(
                    orange_color(),
                    format!(
                        "The tax rate on this invoice date is {:.2}%; quoted pre-tax prices are retained.",
                        preview.rate as f64 / 100.
                    ),
                );
            }
            muted(ui, "All lines carry over. The estimate stays in the customer's history, with a link to this new invoice.");
            if self.protect(&self.flow.conversion_date) {
                ui.checkbox(&mut self.unlock, "Confirm invoice posting in the closed period (audited)");
            }
            if primary(ui, "Create linked invoice").clicked() {
                let date = self.flow.conversion_date.clone();
                let due = self.flow.conversion_due.clone();
                let mileage = self.flow.conversion_mileage.clone();
                let mut created = None;
                self.commit(|data| {
                    created = Some(data.convert_estimate(estimate.id, &date, &due, &mileage)?);
                    Ok(())
                });
                if self.error.is_empty() {
                    if let Some(id) = created {
                        self.flow.list_mode = 0;
                        self.filter = "All invoices".into();
                        self.view_invoice(id);
                        self.notice = "Invoice created. The original estimate and its history are preserved.".into();
                    }
                }
            }
        }
        if ui.button("Back to estimate").clicked() {
            self.dialog = "detail".into();
        }
        if !self.error.is_empty() {
            ui.colored_label(orange_color(), &self.error);
        }
    }
}
impl ShopApp {
    pub(super) fn document_visible(&self, i: &Invoice) -> bool {
        let quote = self.d.is_estimate(i);
        if self.flow.list_mode == 0 && quote || self.flow.list_mode == 1 && !quote {
            return false;
        }
        if self
            .flow
            .document_customer
            .map(|id| i.customer != id)
            .unwrap_or(false)
        {
            return false;
        }
        let customer = self.d.customers.iter().find(|c| c.id == i.customer);
        if !text_matches(
            &self.flow.customer_filter,
            &customer
                .map(|c| format!("{} {} {}", c.name, c.phone, c.email))
                .unwrap_or_default(),
        ) {
            return false;
        }
        let status = self.d.status(i);
        match self.filter.as_str() {
            MONTH_REVENUE => self.flow.revenue_period.as_ref()
                .is_some_and(|period| revenue_invoice(&self.d, i, period)),
            "Unpaid" => self.d.balance(i) > 0,
            "Overdue" => status == "Overdue",
            "Paid" => i.status == "Posted" && self.d.balance(i) == 0,
            "Drafts" => i.status == "Draft",
            "Open estimates" => quote && status == "Estimate",
            "Accepted" => quote && status == "Accepted",
            "Expiring soon" => {
                quote && status == "Estimate" && self.d.estimate_expiry(i) <= plus_days(&today(), 7)
            }
            "Expired" => quote && status == "Expired",
            "Declined" => quote && status == "Declined",
            "Converted" => quote && status == "Converted",
            "All estimates" | "Estimates" => quote,
            "History" => i.status == "History",
            _ => true,
        }
    }
    pub(super) fn documents_workspace(&mut self, ui: &mut Ui) {
        let is_quotes = self.flow.list_mode == 1;
        self.header(
            ui,
            if is_quotes {
                "Estimates & follow-up"
            } else {
                "Invoices & estimates"
            },
            if is_quotes {
                "Find a customer's quote, see what needs attention, and carry it into an invoice."
            } else {
                "Choose a customer, choose a vehicle, and keep the job moving."
            },
            "+  New invoice",
        );
        ui.horizontal_wrapped(|ui| {
            for (k, label) in [(0, "Invoices"), (1, "Estimates"), (2, "All documents")] {
                if ui
                    .selectable_value(&mut self.flow.list_mode, k, label)
                    .changed()
                {
                    self.filter = match k {
                        0 => "All invoices",
                        1 => "Open estimates",
                        _ => "All documents",
                    }
                    .into();
                }
            }
        });
        ui.add_space(12.);
        if let Some(id) = self.flow.document_customer {
            ui.horizontal(|ui| {
                ui.label(RichText::new(self.d.customer(id)).size(19.).strong());
                if ui.small_button("Show all customers ×").clicked() {
                    self.flow.document_customer = None;
                    self.flow.customer_filter.clear();
                }
            });
        }
        ui.horizontal(|ui| {
            ui.label("Customer");
            ui.add(
                TextEdit::singleline(&mut self.flow.customer_filter)
                    .hint_text("Filter by customer name…")
                    .desired_width(300.),
            );
            if !self.flow.customer_filter.is_empty() && ui.small_button("Clear").clicked() {
                self.flow.customer_filter.clear()
            }
        });
        ui.add_space(12.);
        if self.flow.list_mode == 1 {
            ui.columns(4, |columns| {
                for (ui, (label, status)) in columns.iter_mut().zip([
                    ("OPEN", "Estimate"),
                    ("ACCEPTED", "Accepted"),
                    ("EXPIRED", "Expired"),
                    ("CONVERTED", "Converted"),
                ]) {
                    let count = self
                        .d
                        .invoices
                        .iter()
                        .filter(|i| {
                            self.d.is_estimate(i)
                                && self.d.estimate_status(i, &today()) == status
                                && self
                                    .flow
                                    .document_customer
                                    .map(|id| i.customer == id)
                                    .unwrap_or(true)
                                && text_matches(
                                    &self.flow.customer_filter,
                                    &self.d.customer(i.customer),
                                )
                        })
                        .count();
                    card().inner_margin(12).show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        muted(ui, label);
                        if ui
                            .link(RichText::new(count.to_string()).size(25.).strong())
                            .clicked()
                        {
                            self.filter = if status == "Estimate" {
                                "Open estimates"
                            } else {
                                status
                            }
                            .into()
                        }
                    });
                }
            });
            ui.add_space(12.);
        }
        card().show(ui, |ui| {
            ui.horizontal_wrapped(|ui| {
                let statuses: Vec<&str> = if self.flow.list_mode == 1 {
                    vec![
                        "Open estimates",
                        "Accepted",
                        "Expiring soon",
                        "Expired",
                        "Declined",
                        "Converted",
                        "All estimates",
                        "Drafts",
                    ]
                } else {
                    vec![
                        "All invoices",
                        "Unpaid",
                        "Overdue",
                        "Paid",
                        "Drafts",
                        "History",
                    ]
                };
                for status in statuses {
                    if ui.selectable_label(self.filter == status, status).clicked() {
                        self.filter = status.into();
                    }
                }
            });
            if self.filter == MONTH_REVENUE {
                if let Some(period) = self.flow.revenue_period.clone() {
                    let (invoices, adjustments, revenue) = revenue_summary(&self.d, &period);
                    ui.horizontal_wrapped(|ui| {
                        ui.strong(format!("Posted invoices · {} to {}", period.from, period.to));
                        if ui.small_button("Clear period ×").clicked() {
                            self.filter = "All invoices".into();
                        }
                    });
                    ui.label(format!(
                        "All customers before HST · Invoices {} · Net adjustments {} · Revenue {}",
                        money(invoices), money(adjustments), money(revenue)
                    ));
                    muted(ui, "Adjustments include credits and other journal revenue. Search only narrows the invoices below.");
                    if ui.link("Review revenue entries in Profit & Loss →").clicked() {
                        self.open_pnl_period(period.from, period.to, 0);
                    }
                }
            }
            ui.add_space(8.);
            ui.horizontal(|ui| {
                ui.label("Sort");
                ComboBox::from_id_salt("invoice_sort")
                    .selected_text(
                        ["Newest first", "Oldest first", "Largest balance", "Customer A–Z"]
                            [self.flow.invoice_sort.min(3)],
                    )
                    .show_ui(ui, |ui| {
                        for (index, label) in [
                            "Newest first",
                            "Oldest first",
                            "Largest balance",
                            "Customer A–Z",
                        ]
                        .iter()
                        .enumerate()
                        {
                            ui.selectable_value(&mut self.flow.invoice_sort, index, *label);
                        }
                    });
                ui.checkbox(&mut self.flow.invoice_compact, "Compact rows");
            });
            if !self.d.invoices.iter().any(|i| self.matches_invoice(i)) {
                ui.add_space(15.);
                ui.label(
                    RichText::new(if self.flow.list_mode == 1 {
                        "No estimates in this view"
                    } else {
                        "No matching documents"
                    })
                    .size(18.)
                    .strong(),
                );
                muted(
                    ui,
                    "Change the customer or status filter, or start a new document above.",
                );
            } else {
                self.invoice_table(ui, false);
            }
        });
    }
    pub(super) fn customer_document_actions(&mut self, ui: &mut Ui, id: u64) {
        let count = self
            .d
            .invoices
            .iter()
            .filter(|i| i.customer == id && self.d.is_estimate(i))
            .count();
        ui.horizontal_wrapped(|ui| {
            if ui.small_button("New invoice").clicked() {
                self.start_customer_document(id, false)
            }
            if ui.small_button("New estimate").clicked() {
                self.start_customer_document(id, true)
            }
            if count > 0 && ui.link(format!("Estimates ({count})")).clicked() {
                self.show_customer_documents(id, true)
            }
        });
    }
    pub(super) fn estimate_preferences(&mut self, ui: &mut Ui) {
        card().show(ui,|ui|{ui.label(RichText::new("Estimate follow-up").size(20.).strong());ui.horizontal(|ui|{ui.label("Default validity");ui.add(DragValue::new(&mut self.d.ops.estimate_valid_days).range(0..=3650).suffix(" days"));if ui.button("Save estimate default").clicked(){self.commit(|d|{d.log(format!("Default estimate validity set to {} days",d.ops.estimate_valid_days));Ok(())});}});muted(ui,"Used for new estimates; each estimate can have its own valid-through date. Open estimates age out automatically. Accepted estimates remain available until invoiced or declined.");});
    }
    pub(super) fn dashboard_quote_shortcuts(&mut self, ui: &mut Ui) {
        let open = self
            .d
            .invoices
            .iter()
            .filter(|i| self.d.is_estimate(i) && self.d.estimate_status(i, &today()) == "Estimate")
            .count();
        let accepted = self
            .d
            .invoices
            .iter()
            .filter(|i| self.d.is_estimate(i) && self.d.estimate_status(i, &today()) == "Accepted")
            .count();
        if open + accepted == 0 {
            return;
        }
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().interact_size.y = 20.;
            if ui.link(format!("{open} open estimates")).clicked() {
                self.overview_documents("Open estimates", None);
            }
            if ui
                .link(format!("{accepted} accepted · ready to invoice →"))
                .clicked()
            {
                self.overview_documents("Accepted", None);
            }
        });
        ui.add_space(10.);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn frame(app: &mut ShopApp, ctx: &Context, events: Vec<Event>, view: usize) -> FullOutput {
        ctx.run(
            RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(1440., 1000.))),
                events,
                ..Default::default()
            },
            |ctx| {
                if view == 3 {
                    CentralPanel::default().show(ctx, |ui| app.dashboard(ui));
                } else if view == 2 {
                    CentralPanel::default().show(ctx, |ui| app.estimate_workflow_page(ui));
                } else {
                    CentralPanel::default().show(ctx, |ui| {
                        if view == 0 {
                            app.invoice_party_picker(ui)
                        } else {
                            app.invoice_editor(ui)
                        }
                    });
                }
            },
        )
    }
    fn key(key: Key, modifiers: Modifiers) -> Event {
        Event::Key {
            key,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers,
        }
    }
    fn button(output: &FullOutput, label: &str) -> Pos2 {
        output
            .shapes
            .iter()
            .find_map(|shape| match &shape.shape {
                Shape::Text(t) if t.galley.job.text == label => Some(t.pos + t.galley.size() * 0.5),
                _ => None,
            })
            .unwrap_or_else(|| panic!("Button not rendered: {label}"))
    }
    fn click(app: &mut ShopApp, ctx: &Context, position: Pos2, view: usize) {
        frame(
            app,
            ctx,
            vec![
                Event::PointerMoved(position),
                Event::PointerButton {
                    pos: position,
                    button: PointerButton::Primary,
                    pressed: true,
                    modifiers: Modifiers::NONE,
                },
            ],
            view,
        );
        frame(
            app,
            ctx,
            vec![Event::PointerButton {
                pos: position,
                button: PointerButton::Primary,
                pressed: false,
                modifiers: Modifiers::NONE,
            }],
            view,
        );
    }
    #[test]
    fn overview_cards_open_clean_invoice_filters_and_month_to_date_reports() {
        for (label, filter) in [
            ("OUTSTANDING", "Unpaid"),
            ("overdue · time for a friendly reminder", "Overdue"),
            ("REVENUE THIS MONTH", MONTH_REVENUE),
            ("COSTS THIS MONTH", ""),
            ("GROSS MARGIN", ""),
            ("OPERATING MARGIN", ""),
            ("NET MARGIN", ""),
        ] {
            let ctx = Context::default();
            let mut app = ShopApp::from_context(&ctx, None);
            app.flow.list_mode = 1;
            app.flow.customer_filter = "stale".into();
            app.flow.document_customer = Some(u64::MAX);
            app.page_queries[1] = "stale".into();
            app.report = 2;
            let output = frame(&mut app, &ctx, vec![], 3);
            click(&mut app, &ctx, button(&output, label), 3);
            if filter.is_empty() {
                assert_eq!((app.page, app.report), (6, 0), "{label}");
                assert_eq!(app.from, format!("{}-01", &today()[..7]));
                assert_eq!(app.to, today());
            } else {
                assert_eq!(app.page, 1, "{label}");
                assert_eq!(app.filter, filter);
                assert_eq!(app.flow.list_mode, 0);
                assert_eq!(app.flow.document_customer, None);
                assert!(app.flow.customer_filter.is_empty());
                assert!(app.search.is_empty() && app.page_queries[1].is_empty());
            }
        }
    }

    #[test]
    fn overview_revenue_reconciles_posted_subtotals_with_journal_adjustments() {
        let mut app = ShopApp::from_context(&Context::default(), None);
        app.overview_documents(MONTH_REVENUE, None);
        let period = app.flow.revenue_period.clone().unwrap();
        let mut invoice = app.d.invoices[0].clone();
        invoice.id = 9999;
        invoice.status = "Posted".into();
        invoice.date = period.from.clone();
        invoice.lines.truncate(1);
        invoice.lines[0].price = 10500;
        invoice.lines[0].qty = 1;
        invoice.discount = 500;
        invoice.tax_override = Some(1300);
        assert!(app.matches_invoice(&invoice));
        app.d.invoices = vec![invoice.clone()];
        for date in [plus_days(&period.to, 1), "1999-12-31".into()] {
            invoice.date = date;
            assert!(!app.matches_invoice(&invoice));
            app.d.invoices.push(invoice.clone());
        }
        invoice.date = period.to.clone();
        assert!(app.matches_invoice(&invoice));
        for status in ["Draft", "Estimate", "History", "Void"] {
            invoice.status = status.into();
            assert!(!app.matches_invoice(&invoice));
            app.d.invoices.push(invoice.clone());
        }
        app.d.journal.clear();
        for amount in [-10000, 1600] {
            app.d.journal.push(Entry {
                journal: "Sales".into(),
                date: period.to.clone(),
                reference: String::new(),
                memo: String::new(),
                splits: vec![("Service revenue".into(), amount), ("Accounts receivable".into(), -amount)],
            });
        }
        assert_eq!(revenue_summary(&app.d, &period), (10000, -1600, 8400));
    }

    #[test]
    fn typing_a_customer_and_enter_selects_the_customer_and_only_vehicle() {
        let ctx = Context::default();
        let mut app = ShopApp::from_context(&ctx, None);
        app.new_invoice();
        frame(&mut app, &ctx, vec![], 0);
        ctx.memory_mut(|m| m.request_focus(Id::new("invoice_customer_search")));
        frame(&mut app, &ctx, vec![Event::Text("sarah".into())], 0);
        assert_eq!(app.invoice_customer, 0);
        frame(&mut app, &ctx, vec![key(Key::Enter, Modifiers::NONE)], 0);
        assert_eq!(app.d.customer(app.invoice_customer), "Sarah Chen");
        assert_eq!(app.invoice_vehicle, 0);
        assert!(app.d.customers.iter().find(|c| c.id == app.invoice_customer).unwrap().vehicles[0].name.contains("RAV4"));
        assert!(app.flow.vehicle_query.is_empty());
    }
    #[test]
    fn vehicle_search_matches_a_plate_without_spaces() {
        let ctx = Context::default();
        let mut app = ShopApp::from_context(&ctx, None);
        app.new_invoice();
        let id = app
            .d
            .customers
            .iter()
            .find(|c| c.name == "Emma Thompson")
            .unwrap()
            .id;
        app.select_invoice_customer(id);
        frame(&mut app, &ctx, vec![], 0);
        ctx.memory_mut(|m| m.request_focus(Id::new("invoice_vehicle_search")));
        frame(
            &mut app,
            &ctx,
            vec![key(Key::A, Modifiers::CTRL), Event::Text("CVLR142".into())],
            0,
        );
        assert_eq!(app.invoice_vehicle, 0);
        assert_eq!(app.flow.vehicle_query, "CVLR142");
        frame(&mut app, &ctx, vec![key(Key::Enter, Modifiers::NONE)], 0);
        assert_eq!(app.invoice_vehicle, 0);
        assert!(app.flow.vehicle_query.is_empty());
    }

    #[test]
    fn clicking_selected_vehicle_reopens_unfiltered_picker() {
        let ctx = Context::default();
        let mut app = ShopApp::from_context(&ctx, None);
        app.new_invoice();
        let c = app.d.customers.iter_mut().find(|c| c.name == "Sarah Chen").unwrap();
        c.vehicles.push(Vehicle { name: "Second Test Vehicle".into(), ..Default::default() });
        let id = c.id;
        let name = c.vehicles[0].name.clone();
        app.select_invoice_customer(id);
        app.select_invoice_vehicle(0);
        let output = frame(&mut app, &ctx, vec![], 0);
        click(&mut app, &ctx, button(&output, &name), 0);
        frame(&mut app, &ctx, vec![], 0);
        assert!(ctx.memory(|m| m.has_focus(Id::new("invoice_vehicle_search"))));
        assert!(app.flow.vehicle_query.is_empty());
        assert_eq!(app.invoice_vehicle, 0);
        frame(&mut app, &ctx, vec![Event::Text("Second Test".into())], 0);
        frame(&mut app, &ctx, vec![key(Key::Enter, Modifiers::NONE)], 0);
        assert_eq!(app.invoice_vehicle, 1);
    }

    #[test]
    fn clicking_vehicle_result_changes_the_selected_default() {
        let ctx = Context::default();
        let mut app = ShopApp::from_context(&ctx, None);
        app.new_invoice();
        let c = app.d.customers.iter_mut().find(|c| c.name == "Sarah Chen").unwrap();
        c.vehicles.push(Vehicle { name: "Second Test Vehicle".into(), ..Default::default() });
        let id = c.id;
        let name = c.vehicles[0].name.clone();
        app.select_invoice_customer(id);
        app.select_invoice_vehicle(0);
        let output = frame(&mut app, &ctx, vec![], 0);
        click(&mut app, &ctx, button(&output, &name), 0);
        let output = frame(&mut app, &ctx, vec![], 0);
        let result = button(&output, "Second Test Vehicle · plate not entered · not entered km · VIN not entered");
        click(&mut app, &ctx, result, 0);
        assert_eq!(app.invoice_vehicle, 1);
        let output = frame(&mut app, &ctx, vec![], 0);
        button(&output, "Second Test Vehicle");
    }
    #[test]
    fn save_and_use_vehicle_button_preserves_the_in_progress_invoice() {
        let ctx = Context::default();
        let mut app = ShopApp::from_context(&ctx, None);
        app.new_invoice();
        let id = app.d.customers[0].id;
        app.select_invoice_customer(id);
        app.lines = vec![EditLine {
            desc: "Keep my existing invoice line".into(),
            price: "100.00".into(),
            ..Default::default()
        }];
        app.note = "Keep this customer note".into();
        let original_date = app.invoice_date.clone();
        let count = app.d.customers[0].vehicles.len();
        app.flow.adding_vehicle = true;
        app.flow.vehicle = Vehicle {
            name: "2024 New Test Truck".into(),
            plate: "NEW 999".into(),
            mileage: "1200".into(),
            ..Default::default()
        };
        frame(&mut app, &ctx, vec![], 0);
        let output = frame(&mut app, &ctx, vec![], 0);
        let position = button(&output, "Save & use this vehicle");
        click(&mut app, &ctx, position, 0);
        assert!(app.error.is_empty(), "{}", app.error);
        assert_eq!(app.d.customers[0].vehicles.len(), count + 1);
        assert_eq!(app.invoice_vehicle, count);
        assert_eq!(app.invoice_customer, id);
        assert!(!app.flow.adding_vehicle);
        assert_eq!(app.mileage, "1200");
        assert_eq!(app.lines[0].desc, "Keep my existing invoice line");
        assert_eq!(app.note, "Keep this customer note");
        assert_eq!(app.invoice_date, original_date);
        let stored = app.store.as_ref().unwrap().load().unwrap().unwrap();
        assert_eq!(stored.customers[0].vehicles.len(), count + 1);
    }
    #[test]
    fn customer_estimate_view_only_shows_that_customers_quotes() {
        let ctx = Context::default();
        let mut app = ShopApp::from_context(&ctx, None);
        let base = app.d.invoices[0].clone();
        let mut ids = vec![];
        for customer in [app.d.customers[0].id, app.d.customers[1].id] {
            let mut q = base.clone();
            q.id = 0;
            q.number = app.d.next_document_number(true);
            q.customer = customer;
            q.date = today();
            q.due = today();
            q.status = "Estimate".into();
            app.d.issue(q).unwrap();
            ids.push(app.d.invoices.last().unwrap().id);
        }
        let customer = app.d.customers[0].id;
        app.show_customer_documents(customer, true);
        let visible = app
            .d
            .invoices
            .iter()
            .filter(|i| app.matches_invoice(i))
            .map(|i| i.id)
            .collect::<Vec<_>>();
        assert_eq!(visible, vec![ids[0]]);
    }
    #[test]
    fn create_linked_invoice_button_opens_the_new_invoice() {
        let ctx = Context::default();
        let mut app = ShopApp::from_context(&ctx, None);
        let mut q = app.d.invoices[0].clone();
        q.id = 0;
        q.number = app.d.next_document_number(true);
        q.status = "Estimate".into();
        q.date = today();
        q.due = today();
        app.d.issue(q).unwrap();
        let q = app.d.invoices.last().unwrap().clone();
        let journal_count = app.d.journal.len();
        app.open_estimate_conversion(&q);
        frame(&mut app, &ctx, vec![], 2);
        let output = frame(&mut app, &ctx, vec![], 2);
        let position = button(&output, "Create linked invoice");
        click(&mut app, &ctx, position, 2);
        assert!(app.error.is_empty(), "{}", app.error);
        assert_eq!(app.dialog, "detail");
        assert_ne!(app.selected, q.id);
        assert_eq!(app.d.linked_invoice(q.id), Some(app.selected));
        assert_eq!(app.d.source_estimate(app.selected), Some(q.id));
        assert_eq!(app.d.journal.len(), journal_count + 1);
        assert_eq!(
            app.d.invoices.iter().find(|i| i.id == q.id).unwrap().status,
            "Converted"
        );
    }
}

fn select_existing_query(ui: &Ui, response: &Response, text: &str, selected: bool) {
    if selected && response.gained_focus() && !response.changed() && !text.is_empty() {
        if let Some(mut state) = TextEdit::load_state(ui.ctx(), response.id) {
            state
                .cursor
                .set_char_range(Some(eframe::egui::text::CCursorRange::two(
                    eframe::egui::text::CCursor::new(0),
                    eframe::egui::text::CCursor::new(text.chars().count()),
                )));
            state.store(ui.ctx(), response.id);
        }
    }
}
