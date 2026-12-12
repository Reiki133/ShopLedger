use crate::data::*;
use chrono::{Duration, Local, NaiveDate};
use serde::{Deserialize, Serialize};
#[derive(Clone, Serialize, Deserialize, Default)]
pub struct EstimateMeta {
    pub estimate: u64,
    pub valid_until: String,
    pub invoice: Option<u64>,
    pub converted_at: String,
}
#[derive(Clone, Serialize, Deserialize)]
pub struct EstimateEvent {
    pub estimate: u64,
    pub time: String,
    pub action: String,
    pub note: String,
    pub snapshot: Invoice,
    #[serde(default)]
    pub customer_name: String,
    #[serde(default)]
    pub vehicle_name: String,
    #[serde(default)]
    pub valid_until: String,
}
pub fn plus_days(date: &str, days: i64) -> String {
    NaiveDate::parse_from_str(date, "%Y-%m-%d")
        .ok()
        .and_then(|d| d.checked_add_signed(Duration::days(days.clamp(0, 3650))))
        .map(|d| d.to_string())
        .unwrap_or_default()
}
pub fn text_matches(query: &str, values: &str) -> bool {
    let haystack = values.to_lowercase();
    query.split_whitespace().all(|word| {
        let needle = word.to_lowercase();
        haystack.contains(&needle)
            || haystack
                .chars()
                .filter(|c| c.is_alphanumeric())
                .collect::<String>()
                .contains(
                    &needle
                        .chars()
                        .filter(|c| c.is_alphanumeric())
                        .collect::<String>(),
                )
    })
}
impl Data {
    pub fn is_estimate(&self, i: &Invoice) -> bool {
        ["Estimate", "Accepted", "Declined", "Expired", "Converted"].contains(&i.status.as_str())
            || (i.status == "Draft" && i.number.starts_with("EST-"))
            || self.ops.estimate_meta.iter().any(|m| m.estimate == i.id)
    }
    pub fn estimate_meta(&self, id: u64) -> Option<&EstimateMeta> {
        self.ops.estimate_meta.iter().find(|m| m.estimate == id)
    }
    pub fn estimate_expiry(&self, i: &Invoice) -> String {
        self.estimate_meta(i.id)
            .map(|m| m.valid_until.clone())
            .unwrap_or_else(|| plus_days(&i.date, self.ops.estimate_valid_days))
    }
    pub fn linked_invoice(&self, id: u64) -> Option<u64> {
        self.estimate_meta(id).and_then(|m| m.invoice)
    }
    pub fn source_estimate(&self, id: u64) -> Option<u64> {
        self.ops
            .estimate_meta
            .iter()
            .find(|m| m.invoice == Some(id))
            .map(|m| m.estimate)
    }
    pub fn estimate_status(&self, i: &Invoice, asof: &str) -> String {
        if self.linked_invoice(i.id).is_some() {
            "Converted".into()
        } else if i.status == "Estimate" && self.estimate_expiry(i).as_str() < asof {
            "Expired".into()
        } else {
            i.status.clone()
        }
    }
    pub fn record_estimate_event(&mut self, id: u64, action: &str, note: &str) {
        if let Some(i) = self.invoices.iter().find(|i| i.id == id).cloned() {
            self.ops.estimate_events.push(EstimateEvent {
                estimate: id,
                time: Local::now().format("%Y-%m-%d %H:%M:%S").to_string(),
                action: action.into(),
                note: note.into(),
                customer_name: self
                    .ops
                    .snapshots
                    .iter()
                    .find(|s| s.invoice == id)
                    .map(|s| s.customer.name.clone())
                    .unwrap_or_else(|| self.customer(i.customer)),
                vehicle_name: self
                    .ops
                    .snapshots
                    .iter()
                    .find(|s| s.invoice == id)
                    .map(|s| s.vehicle.name.clone())
                    .unwrap_or_else(|| self.vehicle_name(&i)),
                valid_until: self.estimate_expiry(&i),
                snapshot: i,
            });
        }
    }
    pub fn ensure_estimate_meta(&mut self, id: u64, legacy: bool) {
        if self.estimate_meta(id).is_some() {
            return;
        }
        if let Some(i) = self.invoices.iter().find(|i| i.id == id).cloned() {
            if !self.is_estimate(&i) {
                return;
            }
            self.ops.estimate_meta.push(EstimateMeta {
                estimate: id,
                valid_until: plus_days(&i.date, self.ops.estimate_valid_days),
                ..Default::default()
            });
            self.record_estimate_event(id,if legacy{"Existing estimate added to workflow"}else{"Estimate created"},if legacy{"Earlier revisions are unavailable. Validity uses the editable default period; review this date if needed."}else{"Saved without posting to the ledger."});
        }
    }
    pub fn initialize_estimates(&mut self) {
        let ids = self
            .invoices
            .iter()
            .filter(|i| self.is_estimate(i) && self.estimate_meta(i.id).is_none())
            .map(|i| i.id)
            .collect::<Vec<_>>();
        for id in ids {
            self.ensure_estimate_meta(id, true);
        }
    }
    pub fn set_estimate_expiry(&mut self, id: u64, date: &str) -> Result<(), String> {
        let i = self
            .invoices
            .iter()
            .find(|i| i.id == id)
            .ok_or("Estimate not found")?
            .clone();
        if !self.is_estimate(&i) || self.linked_invoice(id).is_some() {
            return Err("Only an unconverted estimate can be renewed".into());
        }
        if !date_valid(date) || date < i.date.as_str() {
            return Err("Valid-until date must be on or after the estimate date".into());
        }
        self.ensure_estimate_meta(id, true);
        let m = self
            .ops
            .estimate_meta
            .iter_mut()
            .find(|m| m.estimate == id)
            .unwrap();
        if m.valid_until != date {
            m.valid_until = date.into();
            self.record_estimate_event(id, "Validity changed", &format!("Valid through {date}"));
        }
        Ok(())
    }
    pub fn expire_estimates(&mut self, asof: &str) -> Result<usize, String> {
        if !date_valid(asof) {
            return Err("Invalid expiry check date".into());
        }
        self.initialize_estimates();
        let ids = self
            .invoices
            .iter()
            .filter(|i| i.status == "Estimate" && self.estimate_expiry(i).as_str() < asof)
            .map(|i| i.id)
            .collect::<Vec<_>>();
        for id in &ids {
            self.invoices
                .iter_mut()
                .find(|i| i.id == *id)
                .unwrap()
                .status = "Expired".into();
            self.record_estimate_event(
                *id,
                "Expired",
                &format!("Validity ended before {asof}; no ledger entry posted."),
            );
            self.log(format!("Estimate {id} expired"));
        }
        Ok(ids.len())
    }
    pub fn change_estimate_status(&mut self, id: u64, status: &str) -> Result<(), String> {
        let i = self
            .invoices
            .iter()
            .find(|i| i.id == id)
            .ok_or("Estimate not found")?
            .clone();
        if !self.is_estimate(&i)
            || self.linked_invoice(id).is_some()
            || i.imported
            || i.status == "Voided"
        {
            return Err("This estimate cannot be changed".into());
        }
        if !["Accepted", "Declined"].contains(&status) {
            return Err("Choose Accept or Decline".into());
        }
        if status == "Accepted" && self.estimate_status(&i, &today()) == "Expired" {
            return Err("Renew this expired estimate before accepting it".into());
        }
        if i.status == status {
            return Ok(());
        }
        self.ensure_estimate_meta(id, true);
        self.invoices
            .iter_mut()
            .find(|i| i.id == id)
            .unwrap()
            .status = status.into();
        self.record_estimate_event(
            id,
            status,
            &format!("Estimate marked {}", status.to_lowercase()),
        );
        self.log(format!("Estimate {} {status}", i.number));
        Ok(())
    }
    pub fn renew_estimate(&mut self, id: u64, until: &str) -> Result<(), String> {
        let old = self
            .invoices
            .iter()
            .find(|i| i.id == id)
            .ok_or("Estimate not found")?
            .status
            .clone();
        if old == "Draft" {
            return Err("Save the draft as an estimate before renewing".into());
        }
        self.set_estimate_expiry(id, until)?;
        let i = self.invoices.iter_mut().find(|i| i.id == id).unwrap();
        if i.status == "Draft" {
            return Err("Save the draft as an estimate before renewing".into());
        }
        i.status = if old == "Accepted" {
            "Accepted"
        } else {
            "Estimate"
        }
        .into();
        self.record_estimate_event(
            id,
            "Renewed",
            &format!("Reopened and valid through {until}"),
        );
        self.log(format!("Estimate {id} renewed through {until}"));
        Ok(())
    }
    pub fn next_document_number(&self, estimate: bool) -> String {
        let max = self
            .invoices
            .iter()
            .filter_map(|i| i.number.rsplit('-').next()?.parse::<u64>().ok())
            .max()
            .unwrap_or(self.ops.invoice_start.saturating_sub(1));
        format!(
            "{}-{:04}",
            if estimate { "EST" } else { "INV" },
            max.saturating_add(1)
        )
    }
    pub fn convert_estimate(
        &mut self,
        id: u64,
        date: &str,
        due: &str,
        mileage: &str,
    ) -> Result<u64, String> {
        if let Some(invoice) = self.linked_invoice(id) {
            if self.invoices.iter().any(|i| i.id == invoice) {
                return Ok(invoice);
            }
            return Err("The linked invoice is missing; restore or review the company file".into());
        }
        let original = self
            .invoices
            .iter()
            .find(|i| i.id == id)
            .ok_or("Estimate not found")?
            .clone();
        if !["Estimate", "Accepted"].contains(&original.status.as_str())
            || self.estimate_status(&original, date) == "Expired"
        {
            return Err("Accept or renew this estimate before converting it".into());
        }
        if !date_valid(date) || !date_valid(due) || due < date || date < original.date.as_str() {
            return Err(
                "Choose valid invoice and due dates, with invoice date on or after the estimate and due date on or after invoice date".into(),
            );
        }
        let mut invoice = original.clone();
        invoice.id = 0;
        invoice.number = self.next_document_number(false);
        invoice.date = date.into();
        invoice.due = due.into();
        invoice.mileage = mileage.into();
        invoice.rate = self.tax_rate(date);
        invoice.status = "Posted".into();
        invoice.imported = false;
        invoice.tax_override = None;
        self.issue(invoice)?;
        let invoice = self.invoices.last().unwrap().clone();
        self.ensure_estimate_meta(id, true);
        let meta = self
            .ops
            .estimate_meta
            .iter_mut()
            .find(|m| m.estimate == id)
            .unwrap();
        meta.invoice = Some(invoice.id);
        meta.converted_at = date.into();
        self.invoices
            .iter_mut()
            .find(|i| i.id == id)
            .unwrap()
            .status = "Converted".into();
        self.record_estimate_event(
            id,
            "Converted to invoice",
            &format!(
                "{} issued on {date}. The original estimate and lines are retained.",
                invoice.number
            ),
        );
        self.log(format!("Estimate {} → {}", original.number, invoice.number));
        Ok(invoice.id)
    }
    pub fn publish_draft(&mut self, id: u64, mut invoice: Invoice) -> Result<u64, String> {
        let old = self
            .invoices
            .iter()
            .find(|i| i.id == id)
            .ok_or("Draft not found")?;
        if old.status != "Draft" || self.is_estimate(old) {
            return Err("Only an invoice draft can be posted here. Save an estimate, then use Convert to invoice.".into());
        }
        let mut staged = self.clone();
        staged.invoices.retain(|i| i.id != id);
        invoice.id = 0;
        invoice.status = "Posted".into();
        staged.issue(invoice)?;
        let new = staged.invoices.last().unwrap().id;
        staged.log(format!("Invoice draft {id} posted as document {new}"));
        *self = staged;
        Ok(new)
    }
    pub fn add_vehicle(&mut self, customer: u64, mut vehicle: Vehicle) -> Result<usize, String> {
        vehicle.name = vehicle.name.trim().into();
        vehicle.vin = vehicle.vin.trim().to_uppercase();
        vehicle.plate = vehicle.plate.trim().to_uppercase();
        if vehicle.name.is_empty() {
            return Err("Enter the vehicle year, make and model".into());
        }
        let c = self
            .customers
            .iter_mut()
            .find(|c| c.id == customer)
            .ok_or("Choose a customer before adding a vehicle")?;
        let compact = |s: &str| {
            s.chars()
                .filter(|c| c.is_alphanumeric())
                .flat_map(char::to_uppercase)
                .collect::<String>()
        };
        if c.vehicles.iter().any(|v| {
            (!vehicle.vin.is_empty() && compact(&v.vin) == compact(&vehicle.vin))
                || (!vehicle.plate.is_empty() && compact(&v.plate) == compact(&vehicle.plate))
        }) {
            return Err("That VIN or plate is already saved for this customer. Select the existing vehicle.".into());
        }
        let name = vehicle.name.clone();
        let index = c.vehicles.len();
        c.vehicles.push(vehicle);
        self.log(format!(
            "Vehicle added to {} · {name}",
            self.customer(customer)
        ));
        Ok(index)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn books() -> Data {
        let mut d = Data::default();
        d.next = 1;
        d.customers.push(Customer {
            id: 1,
            name: "Alex Example".into(),
            email: "alex@example.com".into(),
            vehicles: vec![Vehicle {
                name: "2019 Test Sedan".into(),
                plate: "ABCD 123".into(),
                mileage: "100000".into(),
                ..Default::default()
            }],
            ..Default::default()
        });
        d
    }
    fn quote(d: &mut Data, date: &str) -> u64 {
        let number = d.next_document_number(true);
        d.issue(Invoice {
            id: 0,
            number,
            customer: 1,
            vehicle: 0,
            mileage: "101000".into(),
            date: date.into(),
            due: date.into(),
            lines: vec![Line {
                description: "Brake service".into(),
                category: "Labour".into(),
                qty: 2,
                price: 9500,
                taxable: true,
                hours: 150,
                employee: "Jamie".into(),
                vehicle: None,
                service_package: None,
            }],
            discount: 500,
            rate: 1300,
            note: "Original quote notes".into(),
            status: "Estimate".into(),
            imported: false,
            tax_override: None,
        })
        .unwrap();
        d.invoices.last().unwrap().id
    }
    #[test]
    fn conversion_retains_original_quote_and_posts_exactly_once() {
        let mut d = books();
        let id = quote(&mut d, &today());
        let original = d.invoices[0].clone();
        let invoice = d
            .convert_estimate(id, &today(), &today(), "102000")
            .unwrap();
        assert_ne!(id, invoice);
        assert_eq!(d.invoices.len(), 2);
        let q = &d.invoices[0];
        let i = &d.invoices[1];
        assert_eq!(q.status, "Converted");
        assert_eq!(q.number, original.number);
        assert_eq!(q.date, original.date);
        assert_eq!(q.mileage, "101000");
        assert_eq!(q.total(), original.total());
        assert!(i.number.starts_with("INV-"));
        assert_eq!(i.lines[0].description, original.lines[0].description);
        assert_eq!(i.lines[0].hours, 150);
        assert_eq!(i.lines[0].employee, "Jamie");
        assert_eq!(i.discount, 500);
        assert_eq!(i.mileage, "102000");
        assert_eq!(d.source_estimate(invoice), Some(id));
        assert_eq!(d.linked_invoice(id), Some(invoice));
        assert_eq!(d.balance(q), 0);
        assert_eq!(d.account("Accounts receivable", "0000", "9999"), i.total());
        assert_eq!(
            d.convert_estimate(id, &today(), &today(), "103000")
                .unwrap(),
            invoice
        );
        assert_eq!(d.journal.len(), 1);
        assert_eq!(d.invoices.len(), 2);
        assert!(d
            .ops
            .estimate_events
            .iter()
            .any(|e| e.action == "Converted to invoice"));
    }
    #[test]
    fn open_estimates_expire_after_the_last_valid_day() {
        let mut d = books();
        let id = quote(&mut d, "2027-01-01");
        assert_eq!(d.estimate_expiry(&d.invoices[0]), "2027-01-31");
        assert_eq!(d.expire_estimates("2027-01-31").unwrap(), 0);
        assert_eq!(d.expire_estimates("2027-02-01").unwrap(), 1);
        assert_eq!(d.invoices[0].status, "Expired");
        assert_eq!(d.expire_estimates("2027-02-02").unwrap(), 0);
        assert!(d
            .convert_estimate(id, "2027-02-01", "2027-02-01", "")
            .is_err());
        assert!(d.journal.is_empty());
    }
    #[test]
    fn accepted_estimates_wait_for_invoicing_and_renewal_is_logged() {
        let mut d = books();
        let id = quote(&mut d, &today());
        d.change_estimate_status(id, "Accepted").unwrap();
        assert_eq!(d.expire_estimates(&plus_days(&today(), 60)).unwrap(), 0);
        assert_eq!(d.invoices[0].status, "Accepted");
        d.renew_estimate(id, &plus_days(&today(), 90)).unwrap();
        assert_eq!(d.invoices[0].status, "Accepted");
        assert!(d.ops.estimate_events.iter().any(|e| e.action == "Renewed"));
    }
    #[test]
    fn expired_estimate_can_be_renewed_without_affecting_books() {
        let mut d = books();
        let id = quote(&mut d, "2025-01-01");
        d.expire_estimates(&today()).unwrap();
        assert!(d.change_estimate_status(id, "Accepted").is_err());
        d.renew_estimate(id, &plus_days(&today(), 30)).unwrap();
        assert_eq!(d.invoices[0].status, "Estimate");
        assert!(d.journal.is_empty());
        d.change_estimate_status(id, "Accepted").unwrap();
        d.convert_estimate(id, &today(), &today(), "").unwrap();
        assert_eq!(d.journal.len(), 1);
    }
    #[test]
    fn revision_history_keeps_original_lines_prices_and_party_details() {
        let mut d = books();
        let id = quote(&mut d, &today());
        let mut revision = d.invoices[0].clone();
        revision.lines[0].price = 12000;
        revision.note = "Revised after inspection".into();
        d.customers[0].name = "Alex Renamed".into();
        d.save_estimate(revision).unwrap();
        let events = &d.ops.estimate_events;
        assert_eq!(events[0].snapshot.lines[0].price, 9500);
        assert_eq!(events[0].customer_name, "Alex Example");
        assert!(events
            .iter()
            .any(|e| e.snapshot.lines[0].price == 12000 && e.action == "Revision saved"));
        assert_eq!(d.invoices[0].id, id);
        assert!(d.journal.is_empty());
    }
    #[test]
    fn conversion_respects_current_tax_date_and_closed_periods() {
        let mut d = books();
        let id = quote(&mut d, "2027-01-01");
        d.ops.rates.push(crate::ops::Rate {
            date: "2027-01-10".into(),
            bps: 1400,
        });
        d.settings.lock_date = "2027-01-20".into();
        assert!(d
            .convert_estimate(id, "2027-01-15", "2027-01-15", "")
            .is_err());
        assert_eq!(d.invoices.len(), 1);
        assert!(d.linked_invoice(id).is_none());
        assert!(d.journal.is_empty());
        d.settings.lock_date.clear();
        let invoice = d
            .convert_estimate(id, "2027-01-15", "2027-01-15", "")
            .unwrap();
        assert_eq!(
            d.invoices.iter().find(|i| i.id == invoice).unwrap().rate,
            1400
        );
        assert_eq!(d.invoices[0].rate, 1300);
    }
    #[test]
    fn old_in_place_conversions_are_never_given_fabricated_links() {
        let mut d = books();
        let id = quote(&mut d, &today());
        d.ops.estimate_meta.clear();
        d.ops.estimate_events.clear();
        d.invoices[0].status = "Posted".into();
        d.initialize_estimates();
        assert!(!d.is_estimate(&d.invoices[0]));
        assert!(d.linked_invoice(id).is_none());
        assert!(d.ops.estimate_meta.is_empty());
    }
    #[test]
    fn adding_vehicle_checks_owner_and_keeps_saved_vehicle_indices() {
        let mut d = books();
        let vehicle = Vehicle {
            name: "2023 Test Truck".into(),
            plate: "NEW 777".into(),
            ..Default::default()
        };
        assert!(d.add_vehicle(99, vehicle.clone()).is_err());
        let index = d.add_vehicle(1, vehicle.clone()).unwrap();
        assert_eq!(index, 1);
        assert_eq!(d.customers[0].vehicles[0].name, "2019 Test Sedan");
        assert!(d.add_vehicle(1, vehicle).is_err());
        assert!(d.add_vehicle(1, Vehicle::default()).is_err());
    }
    #[test]
    fn search_matches_names_and_compact_phone_vin_plate_fields() {
        assert!(text_matches("alex example", "Alex Example 416-555-0101"));
        assert!(text_matches("4165550101", "Alex Example (416) 555-0101"));
        assert!(text_matches("rav4 2021", "2021 Toyota RAV4 ABCD 123"));
        assert!(text_matches("ABCD123", "2019 sedan · ABCD 123"));
        assert!(!text_matches("rav4 ford", "2021 Toyota RAV4"));
    }
    #[test]
    fn quote_workflow_survives_serialization_and_does_not_change_odometer() {
        let mut d = books();
        let id = quote(&mut d, &today());
        assert_eq!(d.customers[0].vehicles[0].mileage, "100000");
        d.convert_estimate(id, &today(), &today(), "102500")
            .unwrap();
        let restored: Data = serde_json::from_str(&serde_json::to_string(&d).unwrap()).unwrap();
        assert_eq!(restored.linked_invoice(id), d.linked_invoice(id));
        assert_eq!(
            restored.ops.estimate_events.len(),
            d.ops.estimate_events.len()
        );
        assert_eq!(restored.customers[0].vehicles[0].mileage, "102500");
    }
}
#[cfg(test)]
mod print_checks {
    use super::*;
    #[test]
    fn quote_and_linked_invoice_generate_distinct_printable_documents() {
        let mut d = Data::default();
        d.next = 1;
        d.customers.push(Customer {
            id: 1,
            name: "Quote Preview Customer".into(),
            vehicles: vec![Vehicle {
                name: "2020 Preview Sedan".into(),
                ..Default::default()
            }],
            ..Default::default()
        });
        d.issue(Invoice {
            id: 0,
            number: "EST-1001".into(),
            customer: 1,
            vehicle: 0,
            mileage: "120000".into(),
            date: today(),
            due: today(),
            lines: vec![Line {
                description: "Brake inspection and service".into(),
                category: "Labour".into(),
                qty: 1,
                price: 10000,
                taxable: true,
                hours: 100,
                employee: "Internal staff".into(),
                vehicle: None,
                service_package: None,
            }],
            discount: 0,
            rate: 1300,
            note: "Customer-facing scope from the estimate".into(),
            status: "Estimate".into(),
            imported: false,
            tax_override: None,
        })
        .unwrap();
        let id = d.invoices[0].id;
        let folder = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("test-output/estimate-workflow");
        crate::pdf::invoice(&d, &d.invoices[0], &folder.join("open-estimate.pdf")).unwrap();
        let invoice = d
            .convert_estimate(id, &today(), &today(), "120050")
            .unwrap();
        crate::pdf::invoice(&d, &d.invoices[0], &folder.join("converted-estimate.pdf")).unwrap();
        crate::pdf::invoice(
            &d,
            d.invoices.iter().find(|i| i.id == invoice).unwrap(),
            &folder.join("linked-invoice.pdf"),
        )
        .unwrap();
        assert!(folder.join("linked-invoice.pdf").is_file());
    }
}
