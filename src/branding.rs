use serde::{Deserialize, Serialize};
use std::path::Path;

/// Appearance is company-specific, independent of immutable posted business details.
#[derive(Clone, Serialize, Deserialize, PartialEq, Debug)]
#[serde(default)]
pub struct DocumentStyle {
    pub text_size: u8,
    pub spacing: u8,
    pub accent: [u8; 3],
    pub layout: String,
    pub logo: Vec<u8>,
    pub logo_name: String,
    pub logo_left: bool,
    pub tagline: String,
    pub invoice_title: String,
    pub estimate_title: String,
    pub vehicle_first: bool,
    pub notes_before_items: bool,
    pub show_contact: bool,
    pub show_vehicle_ids: bool,
    pub show_mileage: bool,
    pub show_unit_price: bool,
    pub payment_instructions: String,
    pub estimate_message: String,
    pub footer: String,
}
impl Default for DocumentStyle {
    fn default() -> Self {
        Self {
            text_size: 10,
            spacing: 100,
            accent: [35, 104, 79],
            layout: "Modern".into(),
            logo: vec![],
            logo_name: String::new(),
            logo_left: false,
            tagline: String::new(),
            invoice_title: "INVOICE".into(),
            estimate_title: "ESTIMATE".into(),
            vehicle_first: false,
            notes_before_items: false,
            show_contact: true,
            show_vehicle_ids: true,
            show_mileage: true,
            show_unit_price: false,
            payment_instructions: String::new(),
            estimate_message: String::new(),
            footer: String::new(),
        }
    }
}
impl DocumentStyle {
    pub fn import_logo(&mut self, path: &Path) -> Result<(), String> {
        let bytes = std::fs::read(path).map_err(|e| format!("Cannot read logo: {e}"))?;
        if bytes.len() > 12 * 1024 * 1024 {
            return Err("Choose a PNG or JPEG logo smaller than 12 MB".into());
        }
        let mut reader = receipt_image::io::Reader::new(std::io::Cursor::new(bytes))
            .with_guessed_format()
            .map_err(|e| e.to_string())?;
        let mut limits = receipt_image::io::Limits::default();
        limits.max_image_width = Some(12000);
        limits.max_image_height = Some(12000);
        limits.max_alloc = Some(64 * 1024 * 1024);
        reader.limits(limits);
        let image = reader
            .decode()
            .map_err(|_| "Choose a valid PNG or JPEG logo (up to 12000 pixels)")?;
        let image = image.thumbnail(800, 300);
        let mut out = std::io::Cursor::new(Vec::new());
        image
            .write_to(&mut out, receipt_image::ImageOutputFormat::Png)
            .map_err(|e| e.to_string())?;
        self.logo = out.into_inner();
        self.logo_name = path
            .file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .into();
        Ok(())
    }
    pub fn validate(&self) -> Result<(), String> {
        if !(9..=11).contains(&self.text_size) || !(90..=140).contains(&self.spacing) {
            return Err("Choose text size 9–11 and spacing 90–140%".into());
        }
        if !["Modern", "Classic", "Compact"].contains(&self.layout.as_str()) {
            return Err("Choose a document layout".into());
        }
        for (name, value, max) in [
            ("Invoice title", &self.invoice_title, 35),
            ("Estimate title", &self.estimate_title, 35),
            ("Tagline", &self.tagline, 100),
            ("Page footer", &self.footer, 90),
            ("Payment instructions", &self.payment_instructions, 3000),
            ("Estimate message", &self.estimate_message, 3000),
        ] {
            if value.chars().count() > max || (max <= 100 && value.contains(['\n', '\r', '\t'])) {
                return Err(format!(
                    "{name}: use {} (maximum {max} characters)",
                    if max <= 100 { "one line" } else { "short text" }
                ));
            }
        }
        if self.invoice_title.trim().is_empty() || self.estimate_title.trim().is_empty() {
            return Err("Invoice and estimate titles cannot be empty".into());
        }
        if !self.logo.is_empty() {
            let img =
                receipt_image::load_from_memory(&self.logo).map_err(|_| "Logo data is invalid")?;
            if img.width() > 800 || img.height() > 300 || self.logo.len() > 1024 * 1024 {
                return Err("Re-import the logo to resize it for printing".into());
            }
        }
        Ok(())
    }
}

/// A non-posting sample uses current company details and draft appearance.
pub fn preview(
    original: &crate::data::Data,
    style: &DocumentStyle,
    estimate: bool,
    path: &Path,
) -> Result<(), String> {
    let (d, i) = sample(original, style, estimate)?;
    crate::pdf::invoice(&d, &i, path)
}
pub fn sample(
    original: &crate::data::Data,
    style: &DocumentStyle,
    estimate: bool,
) -> Result<(crate::data::Data, crate::data::Invoice), String> {
    use crate::data::*;
    style.validate()?;
    let mut d = crate::data::Data::default();
    d.settings = original.settings.clone();
    d.ops.estimate_valid_days = original.ops.estimate_valid_days;
    d.ops.document_style = style.clone();
    let id = u64::MAX;
    d.customers.retain(|c| c.id != id);
    d.ops.snapshots.retain(|s| s.invoice != id);
    d.customers.push(Customer {
        id,
        name: "Sample customer - preview only".into(),
        address: "123 Example Street, Ontario".into(),
        vehicles: vec![Vehicle {
            name: "2022 Sample vehicle".into(),
            plate: "SAMPLE".into(),
            vin: "PREVIEW-VEHICLE".into(),
            mileage: "82000".into(),
        }],
        ..Default::default()
    });
    let i = Invoice {
        id,
        number: if estimate {
            "PREVIEW-ESTIMATE"
        } else {
            "PREVIEW-INVOICE"
        }
        .into(),
        customer: id,
        vehicle: 0,
        mileage: "82000".into(),
        date: today(),
        due: crate::estimates::plus_days(&today(), 30),
        lines: vec![
            Line {
                description: "Sample inspection and service".into(),
                category: "Labour".into(),
                qty: 1,
                price: 8000,
                taxable: true,
                hours: 100,
                employee: String::new(),
                vehicle: None,
                service_package: None,
            },
            Line {
                description: "Sample replacement part".into(),
                category: "Parts".into(),
                qty: 2,
                price: 2500,
                taxable: true,
                hours: 0,
                employee: String::new(),
                vehicle: None,
                service_package: None,
            },
        ],
        discount: 0,
        rate: d.settings.rate,
        note: "Sample job notes. Preview only - no transaction has been saved.".into(),
        status: if estimate { "Estimate" } else { "Posted" }.into(),
        imported: false,
        tax_override: None,
    };
    Ok((d, i))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn older_company_files_load_defaults_and_custom_designs_survive_roundtrip() {
        let d = crate::data::Data::default();
        let mut old = serde_json::to_value(&d).unwrap();
        old["ops"].as_object_mut().unwrap().remove("document_style");
        let mut loaded: crate::data::Data = serde_json::from_value(old).unwrap();
        assert_eq!(loaded.ops.document_style, DocumentStyle::default());
        loaded.ops.document_style.accent = [10, 20, 30];
        loaded.ops.document_style.notes_before_items = true;
        loaded.ops.document_style.footer = "Company-specific footer".into();
        let encoded = serde_json::to_vec(&loaded).unwrap();
        let restored: crate::data::Data = serde_json::from_slice(&encoded).unwrap();
        assert_eq!(restored.ops.document_style, loaded.ops.document_style);
        assert_eq!(d.ops.document_style, DocumentStyle::default());
    }
    #[test]
    fn invalid_designs_cannot_be_saved_and_previews_do_not_post() {
        let mut style = DocumentStyle::default();
        style.invoice_title.clear();
        assert!(style.validate().is_err());
        style.invoice_title = "INVOICE".into();
        style.footer = "a".repeat(91);
        assert!(style.validate().is_err());
        style.footer.clear();
        let d = crate::data::Data::default();
        let before = serde_json::to_value(&d).unwrap();
        let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("test-output/branding");
        preview(&d, &style, false, &folder.join("sample-invoice.pdf")).unwrap();
        preview(&d, &style, true, &folder.join("sample-estimate.pdf")).unwrap();
        assert_eq!(serde_json::to_value(&d).unwrap(), before);
    }
}
