use crate::data::*;
use crate::statement::{self, Statement};
use std::path::Path;
#[derive(Clone, Debug, PartialEq)]
pub enum Draw {
    Text {
        text: String,
        x: f32,
        y: f32,
        size: f32,
        color: [f32; 3],
    },
    Rect {
        x: f32,
        y: f32,
        w: f32,
        h: f32,
        color: [f32; 3],
    },
    Rule {
        x: f32,
        y: f32,
        x2: f32,
        y2: f32,
        width: f32,
        color: [f32; 3],
    },
    Logo {
        x: f32,
        y: f32,
        w: f32,
        h: f32,
    },
}
#[derive(Clone)]
pub struct DocumentScene {
    pub pages: Vec<Vec<Draw>>,
    pub logo: Option<(u32, u32, Vec<u8>)>,
}
pub fn invoice(original: &Data, invoice: &Invoice, path: &Path) -> Result<(), String> {
    invoice_document(original, invoice, Some(path)).map(|_| ())
}
pub fn invoice_scene(original: &Data, invoice: &Invoice) -> Result<DocumentScene, String> {
    invoice_document(original, invoice, None)
}
fn invoice_document(
    original: &Data,
    invoice: &Invoice,
    path: Option<&Path>,
) -> Result<DocumentScene, String> {
    let mut data = original.clone();
    let mut document = invoice.clone();
    if let Some(snapshot) = original
        .ops
        .snapshots
        .iter()
        .find(|s| s.invoice == invoice.id)
    {
        data.settings = snapshot.settings.clone();
        let mut c = snapshot.customer.clone();
        c.vehicles = vec![snapshot.vehicle.clone()];
        document.vehicle = 0;
        data.customers.retain(|x| x.id != c.id);
        data.customers.push(c);
    }
    let d = &data;
    let i = &document;
    let style = &original.ops.document_style;
    style.validate()?;
    let lines = invoice_lines(d, i, style);
    render_document(
        path,
        &lines,
        Some(&BrandPage {
            style,
            header: business_header(&d.settings, style),
            reference: i.number.clone(),
            statement: None,
        }),
    )
}

fn business_header(settings: &Settings, style: &crate::branding::DocumentStyle) -> Vec<String> {
    let mut header = vec![settings.shop.clone()];
    if !settings.address.trim().is_empty() {
        header.push(settings.address.clone());
    }
    if style.show_contact {
        let contact = [settings.phone.as_str(), settings.email.as_str()]
            .into_iter()
            .filter(|v| !v.is_empty())
            .collect::<Vec<_>>()
            .join("  ");
        if !contact.is_empty() {
            header.push(contact);
        }
    }
    header.push(format!("HST registration: {}", settings.hst_number));
    if !style.tagline.is_empty() {
        header.push(style.tagline.clone());
    }
    header
}

pub fn customer_statement(
    data: &Data,
    statement: &Statement,
    reminder: bool,
    path: &Path,
) -> Result<(), String> {
    statement_document(data, statement, reminder, Some(path)).map(|_| ())
}

fn statement_document(
    data: &Data,
    statement: &Statement,
    reminder: bool,
    path: Option<&Path>,
) -> Result<DocumentScene, String> {
    let style = &data.ops.document_style;
    style.validate()?;
    let title = if reminder { "PAYMENT REMINDER" } else { "CUSTOMER STATEMENT" };
    let customer = data.customers.iter().find(|c| c.id == statement.customer);
    let mut lines = vec![title.into(), format!("Account: {}", data.customer(statement.customer))];
    if let Some(customer) = customer {
        if !customer.address.trim().is_empty() {
            lines.push(customer.address.clone());
        }
        if let Some(vehicle) = statement.vehicle.and_then(|v| customer.vehicles.get(v)) {
            lines.push(format!("Vehicle: {}", vehicle.name));
            lines.push("Matching invoices show their full balance.".into());
        }
    }
    lines.push(format!("Period: {} to {}  |  CAD", statement.from, statement.to));
    lines.push(format!("Opening balance: {}", money(statement.opening)));
    if reminder {
        lines.push("Please review the balance below and contact us to arrange payment.".into());
    }
    render_document(path, &lines, Some(&BrandPage {
        style, header: business_header(&data.settings, style),
        reference: format!("Statement-{}", statement.customer), statement: Some(statement),
    }))
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum StatementRow {
    Header,
    Summary,
    Activity,
}

enum BodyRow {
    Text(String),
    Statement(StatementRow, [String; 5]),
}

fn statement_pages(intro: Vec<String>, statement: &Statement, capacity: usize) -> Vec<Vec<BodyRow>> {
    use BodyRow::Text;
    use StatementRow::{Activity, Header, Summary};

    let closing = [
        statement::ACTIVITY_NOTES[0].into(),
        statement::ACTIVITY_NOTES[1].into(),
        format!("Closing balance (CAD): {}", money(statement.closing)),
    ];
    let wrap_cells = |kind, mut cells: [String; 5]| {
        let mut label = cells[1].split_whitespace().collect::<Vec<_>>().join(" ");
        let mut rows = vec![];
        // The narrow item/activity column is shared by labels and indented activity.
        while let Some((end, _)) = label.char_indices().nth(22) {
            let split = label[..end].rfind(' ').unwrap_or(end);
            cells[1] = label[..split].into();
            rows.push(BodyRow::Statement(kind, cells));
            cells = Default::default();
            label = label[split..].trim_start().to_string();
        }
        cells[1] = label;
        rows.push(BodyRow::Statement(kind, cells));
        rows
    };
    let header = || BodyRow::Statement(Header, statement::HEADERS.map(String::from));
    let mut pages = vec![];
    let mut page: Vec<_> = intro.into_iter().map(Text).collect();
    while page.len() >= capacity {
        let rest = page.split_off(capacity);
        pages.push(std::mem::replace(&mut page, rest));
    }
    if statement.items.is_empty() {
        page.push(Text("No activity or outstanding items for this period.".into()));
    } else {
        for (index, item) in statement.items.iter().enumerate() {
            let mut group = wrap_cells(Summary, item.summary_cells());
            for activity in &item.applications {
                group.extend(wrap_cells(Activity, activity.cells()));
            }
            let needs_header = index == 0;
            let fit = capacity - 1; // One row is reserved for the column headers.
            let keep = if group.len() > fit {
                2
            } else if index + 1 == statement.items.len() && group.len() + closing.len() <= fit {
                group.len() + closing.len()
            } else {
                group.len()
            };
            if page.len() + usize::from(needs_header) + keep > capacity {
                pages.push(std::mem::take(&mut page));
            }
            if needs_header || page.is_empty() {
                page.push(header());
            }
            for row in group {
                if page.len() >= capacity {
                    let reference: String = item.reference.split_whitespace().collect::<Vec<_>>()
                        .join(" ").chars().take(56).collect();
                    pages.push(std::mem::replace(&mut page, vec![
                        header(), Text(format!("Continued: {} {reference}", item.kind)),
                    ]));
                }
                page.push(row);
            }
        }
    }
    if page.len() + closing.len() > capacity {
        pages.push(std::mem::take(&mut page));
    }
    page.extend(closing.into_iter().map(Text));
    pages.push(page);
    pages
}

fn invoice_lines(d: &Data, i: &Invoice, style: &crate::branding::DocumentStyle) -> Vec<String> {
    let estimate = d.is_estimate(i);
    let state = if i.status == "Voided" {
        "VOIDED"
    } else if i.status == "Draft" {
        "DRAFT - NOT POSTED"
    } else if i.status == "History" {
        "ARCHIVED SERVICE HISTORY"
    } else if estimate && i.status == "Converted" {
        "CONVERTED"
    } else if !estimate && d.balance(i) == 0 {
        "PAID INVOICE / RECEIPT"
    } else {
        ""
    };
    let mut lines = vec![format!(
        "{}   {}",
        if estimate {
            &style.estimate_title
        } else {
            &style.invoice_title
        },
        i.number
    )];
    if !state.is_empty() {
        lines.push(state.into());
    }
    lines.push(if estimate {
        format!("Date: {}   Valid through: {}", i.date, d.estimate_expiry(i))
    } else {
        format!("Date: {}   Due: {}", i.date, i.due)
    });
    lines.push(String::new());
    let mut customer = vec![format!("Bill to: {}", d.customer(i.customer))];
    let mut vehicle = vec![format!("Vehicle: {}", d.vehicle_name(i))];
    if let Some(c) = d.customers.iter().find(|c| c.id == i.customer) {
        if !c.address.is_empty() {
            customer.push(c.address.clone());
        }
        if let Some(v) = c.vehicles.get(i.vehicle) {
            if style.show_vehicle_ids && !v.plate.is_empty() {
                vehicle.push(format!("Plate: {}", v.plate));
            }
            if style.show_vehicle_ids && !v.vin.is_empty() {
                vehicle.push(format!("VIN: {}", v.vin));
            }
        }
    }
    if style.show_mileage && !i.mileage.is_empty() {
        vehicle.push(format!("Odometer: {} km", i.mileage));
    }
    if style.vehicle_first {
        lines.extend(vehicle);
        lines.push(String::new());
        lines.extend(customer);
    } else {
        lines.extend(customer);
        lines.push(String::new());
        lines.extend(vehicle);
    }
    if style.notes_before_items && !i.note.is_empty() {
        lines.extend([String::new(), "NOTES".into(), i.note.clone()]);
    }
    lines.push(String::new());
    let width = if style.show_unit_price { 40 } else { 46 };
    lines.push(if style.show_unit_price {
        format!(
            "{:<40} {:>5} {:>12} {:>14}",
            "DESCRIPTION", "QTY", "UNIT PRICE", "AMOUNT"
        )
    } else {
        format!("{:<46} {:>5} {:>14}", "DESCRIPTION", "QTY", "AMOUNT")
    });
    for l in &i.lines {
        for (k, part) in d.line_description(i, l)
            .chars()
            .collect::<Vec<_>>()
            .chunks(width)
            .enumerate()
        {
            let description = part.iter().collect::<String>();
            if k == 0 {
                lines.push(if style.show_unit_price {
                    format!(
                        "{:<40} {:>5} {:>12} {:>14}",
                        description,
                        l.qty,
                        money(l.price),
                        money(l.net())
                    )
                } else {
                    format!("{:<46} {:>5} {:>14}", description, l.qty, money(l.net()))
                });
            } else {
                lines.push(description);
            }
        }
    }
    lines.push(String::new());
    // A zero discount is not a charge and must not appear on either document.
    if i.discount != 0 {
        lines.push(format!("Discount: {}", money(i.discount)));
    }
    lines.extend([
        format!("Subtotal: {}", money(i.subtotal())),
        format!("HST ({:.2}%): {}", i.rate as f64 / 100., money(i.hst())),
        format!(
            "{} (CAD): {}",
            if estimate { "ESTIMATED TOTAL" } else { "TOTAL" },
            money(i.total())
        ),
    ]);
    if estimate {
        lines.push("Estimate only - no payment is due until invoiced.".into());
        if let Some(id) = d.linked_invoice(i.id) {
            if let Some(invoice) = d.invoices.iter().find(|x| x.id == id) {
                lines.push(format!("Converted to invoice {}", invoice.number));
            }
        }
    } else {
        lines.extend([
            format!("Payments / deposits applied: {}", money(d.paid(i.id))),
            format!("Credits applied: {}", money(d.credit_applied(i.id))),
            format!("Balance due: {}", money(d.balance(i))),
        ]);
        if let Some(id) = d.source_estimate(i.id) {
            if let Some(estimate) = d.invoices.iter().find(|x| x.id == id) {
                lines.push(format!("From estimate {}", estimate.number));
            }
        }
    }
    if !style.notes_before_items && !i.note.is_empty() {
        lines.extend([String::new(), "NOTES".into(), i.note.clone()]);
    }
    let message = if estimate {
        &style.estimate_message
    } else {
        &style.payment_instructions
    };
    if !message.is_empty() {
        lines.extend([
            String::new(),
            if estimate {
                "ESTIMATE INFORMATION"
            } else {
                "PAYMENT INFORMATION"
            }
            .into(),
            message.clone(),
        ]);
    }
    lines.push(String::new());
    // Original legal wording stays verbatim and cannot be hidden in design settings.
    lines.extend(d.settings.legal.lines().map(String::from));
    lines
}
struct BrandPage<'a> {
    style: &'a crate::branding::DocumentStyle,
    header: Vec<String>,
    reference: String,
    statement: Option<&'a Statement>,
}
fn wrap_words(value: &str, width: usize) -> Vec<String> {
    let width = width.max(1);
    let mut out = Vec::new();
    for line in value.lines() {
        if line.trim().is_empty() {
            out.push(String::new());
            continue;
        }
        if line.chars().count() <= width {
            out.push(line.to_string());
            continue;
        }
        let mut current = String::new();
        let mut current_len = 0usize;
        for word in line.split_whitespace() {
            let word_len = word.chars().count();
            if word_len > width {
                if !current.is_empty() {
                    out.push(std::mem::take(&mut current));
                }
                let chars: Vec<char> = word.chars().collect();
                let mut start = 0;
                while chars.len() - start > width {
                    out.push(chars[start..start + width].iter().collect());
                    start += width;
                }
                current = chars[start..].iter().collect();
                current_len = chars.len() - start;
            } else if current.is_empty() {
                current.push_str(word);
                current_len = word_len;
            } else if current_len + 1 + word_len <= width {
                current.push(' ');
                current.push_str(word);
                current_len += 1 + word_len;
            } else {
                out.push(std::mem::take(&mut current));
                current.push_str(word);
                current_len = word_len;
            }
        }
        if !current.is_empty() {
            out.push(current);
        }
    }
    if out.is_empty() {
        out.push(String::new());
    }
    out
}
pub fn write_pages(path: &Path, lines: &[String]) -> Result<(), String> {
    write_document(path, lines, None)
}
fn write_document(
    path: &Path,
    lines: &[String],
    brand: Option<&BrandPage<'_>>,
) -> Result<(), String> {
    render_document(Some(path), lines, brand).map(|_| ())
}
fn render_document(
    path: Option<&Path>,
    lines: &[String],
    brand: Option<&BrandPage<'_>>,
) -> Result<DocumentScene, String> {
    use std::collections::BTreeMap;
    let lines = lines
        .iter()
        .flat_map(|s| {
            let expanded = s.replace('\t', "    ");
            if expanded.is_empty() {
                vec![String::new()]
            } else {
                expanded
                    .split('\n')
                    .map(|l| l.trim_end_matches('\r').to_string())
                    .collect::<Vec<_>>()
            }
        })
        .collect::<Vec<_>>();
    let font_bytes = include_bytes!("../assets/DejaVuSansMono.ttf");
    let face = ttf_parser::Face::parse(font_bytes, 0).map_err(|_| "Unable to load PDF font")?;
    let wrap = |value: &str, width: usize| wrap_words(value, width);
    let layout = brand.map(|b| b.style.layout.as_str()).unwrap_or("Plain");
    let compact = layout == "Compact";
    let modern = layout == "Modern";
    let classic = layout == "Classic";
    let statement = brand.and_then(|b| b.statement);
    let body_size =
        brand.map(|b| b.style.text_size as f32).unwrap_or(10.) * if compact { 0.93 } else { 1. };
    let body_size = if statement.is_some() { body_size.min(10.) } else { body_size };
    let spacing = brand.map(|b| b.style.spacing as f32 / 100.).unwrap_or(1.);
    let leading = ((if compact {
        11.5
    } else if classic {
        15.
    } else {
        14.5
    }) * spacing)
        .max(body_size + 2.);
    let mut header = vec![];
    if let Some(b) = brand {
        for (k, text) in b.header.iter().enumerate() {
            header.extend(wrap(
                text,
                if k == 0 {
                    if b.style.logo.is_empty() {
                        53
                    } else {
                        38
                    }
                } else {
                    60
                },
            ));
        }
        if header.len() > 12 {
            return Err("Company header is too long. Shorten the business address or tagline before printing.".into());
        }
    }
    let mut expanded = vec![];
    for (index, s) in lines.iter().enumerate() {
        if s.is_empty() {
            expanded.push(String::new());
        } else {
            for chunk in wrap_words(
                s,
                if brand.is_some() && index == 0 {
                    48
                } else {
                    ((516. / (body_size * 0.603)) as usize).min(80)
                },
            ) {
                expanded.push(chunk);
            }
        }
    }
    if expanded.is_empty() {
        expanded.push(String::new());
    }
    let body_top = if brand.is_some() {
        744. - (header.len() as f32 * if compact { 10.5 } else { 13. }
            + if modern { 40. } else { 26. })
        .max(if compact { 64. } else { 90. })
    } else {
        744.
    };
    let capacity = if brand.is_some() {
        ((body_top - 80.) / leading) as usize
    } else {
        48
    };
    let is_table_header = |s: &str| s.starts_with("DESCRIPTION");
    let item_start = expanded.iter().position(|s| is_table_header(s));
    let total_start = expanded
        .iter()
        .position(|s| s.starts_with("Discount:") || s.starts_with("Subtotal:"));
    let total_end = expanded
        .iter()
        .position(|s| s.starts_with("Balance due:") || s.starts_with("Estimate only"));
    let mut pages = vec![];
    let mut at = 0;
    while statement.is_none() && at < expanded.len() {
        let continuing_items = brand.is_some()
            && item_start.map(|n| at > n).unwrap_or(false)
            && total_start.map(|n| at < n).unwrap_or(false);
        let mut end = (at + capacity - if continuing_items { 1 } else { 0 }).min(expanded.len());
        if brand.is_some() {
            if let (Some(start), Some(last)) = (total_start, total_end) {
                if start > at && start < end && last >= end {
                    end = start;
                }
            }
            if end > at + 1
                && (is_table_header(&expanded[end - 1])
                    || ["NOTES", "PAYMENT INFORMATION", "ESTIMATE INFORMATION"]
                        .contains(&expanded[end - 1].as_str()))
            {
                end -= 1;
            }
            // Wrapped item descriptions move with their quantity/amount row.
            // Exception: one description taller than a page must continue.
            if item_start.map(|n| end > n).unwrap_or(false)
                && total_start.map(|n| end < n).unwrap_or(false)
            {
                let width = if brand.unwrap().style.show_unit_price {
                    40
                } else {
                    46
                };
                let item_row = |line: &String| {
                    let tail = line.chars().skip(width).collect::<String>();
                    let parts = tail.split_whitespace().collect::<Vec<_>>();
                    parts.first().and_then(|s| s.parse::<i64>().ok()).is_some()
                        && parts.last().map(|s| s.contains('$')).unwrap_or(false)
                };
                if !item_row(&expanded[end]) && !expanded[end].trim().is_empty() {
                    if let Some(local) = expanded[at..end].iter().rposition(item_row) {
                        if local > 0 {
                            end = at + local;
                        }
                    }
                }
            }
        }
        let mut page = vec![];
        if continuing_items {
            page.push(expanded[item_start.unwrap()].clone());
        }
        page.extend_from_slice(&expanded[at..end]);
        pages.push(page.into_iter().map(BodyRow::Text).collect());
        at = end;
    }
    if let Some(statement) = statement {
        pages = statement_pages(expanded, statement, capacity);
    }
    let extra = brand
        .map(|b| format!("{} {} Page 0123456789 of /", b.reference, b.style.footer))
        .unwrap_or_default();
    let body_text = pages.iter().flatten().flat_map(|row| match row {
        BodyRow::Text(text) => std::slice::from_ref(text),
        BodyRow::Statement(_, cells) => cells.as_slice(),
    });
    let mut chars = BTreeMap::new();
    for ch in body_text.chain(&header).flat_map(|line| line.chars()).chain(extra.chars()) {
        if !chars.contains_key(&ch) {
            if face.glyph_index(ch).is_none() {
                return Err(format!("Cannot preserve character {ch:?} in this PDF. Please use a supported character."));
            }
            let code = (chars.len() + 1) as u16;
            chars.insert(ch, code);
        }
    }
    let mut widths = vec![0; chars.len()];
    let mut glyphs = vec![0u8; (chars.len() + 1) * 2];
    let mut mappings = vec![];
    for (&ch, &code) in &chars {
        let glyph = face.glyph_index(ch).unwrap();
        widths[code as usize - 1] =
            face.glyph_hor_advance(glyph).unwrap_or(600) as u32 * 1000 / face.units_per_em() as u32;
        glyphs[code as usize * 2..code as usize * 2 + 2].copy_from_slice(&glyph.0.to_be_bytes());
        let mut utf16 = [0u16; 2];
        let unicode = ch
            .encode_utf16(&mut utf16)
            .iter()
            .map(|n| format!("{n:04X}"))
            .collect::<String>();
        mappings.push(format!("<{code:04X}> <{unicode}>"));
    }
    let mut cmap = String::from("/CIDInit /ProcSet findresource begin 12 dict begin begincmap /CIDSystemInfo << /Registry (Adobe) /Ordering (UCS) /Supplement 0 >> def /CMapName /ShopLedgerUnicode def /CMapType 2 def 1 begincodespacerange <0000> <FFFF> endcodespacerange\n");
    for chunk in mappings.chunks(100) {
        cmap.push_str(&format!(
            "{} beginbfchar\n{}\nendbfchar\n",
            chunk.len(),
            chunk.join("\n")
        ));
    }
    cmap.push_str("endcmap CMapName currentdict /CMap defineresource pop end end");
    let count = pages.len();
    let logo = brand
        .filter(|b| !b.style.logo.is_empty())
        .map(|b| {
            let img = receipt_image::load_from_memory(&b.style.logo)
                .map_err(|e| e.to_string())?
                .to_rgba8();
            let mut rgb = vec![];
            for p in img.pixels() {
                for channel in &p.0[..3] {
                    rgb.push(
                        ((*channel as u32 * p[3] as u32 + 255 * (255 - p[3] as u32) + 127) / 255)
                            as u8,
                    );
                }
            }
            Ok::<_, String>((img.width(), img.height(), rgb))
        })
        .transpose()?;
    let logo_object = 9 + count * 2;
    fn stream(bytes: &[u8], extra: &str) -> Vec<u8> {
        let mut out = format!("<< /Length {} {extra} >>\nstream\n", bytes.len()).into_bytes();
        out.extend_from_slice(bytes);
        out.extend_from_slice(b"\nendstream");
        out
    }
    let mut objects: Vec<Vec<u8>> = vec![
        b"<< /Type /Catalog /Pages 2 0 R >>".to_vec(),
        format!("<< /Type /Pages /Kids [{}] /Count {} >>",(0..count).map(|n|format!("{} 0 R",9+n*2)).collect::<Vec<_>>().join(" "),count).into_bytes(),
        b"<< /Type /Font /Subtype /Type0 /BaseFont /DejaVuSansMono /Encoding /Identity-H /DescendantFonts [4 0 R] /ToUnicode 8 0 R >>".to_vec(),
        format!("<< /Type /Font /Subtype /CIDFontType2 /BaseFont /DejaVuSansMono /CIDSystemInfo << /Registry (Adobe) /Ordering (Identity) /Supplement 0 >> /FontDescriptor 5 0 R /CIDToGIDMap 7 0 R /DW 600 /W [1 [{}]] >>",widths.iter().map(|n|n.to_string()).collect::<Vec<_>>().join(" ")).into_bytes(),
        b"<< /Type /FontDescriptor /FontName /DejaVuSansMono /Flags 32 /FontBBox [-1021 -463 1793 1232] /ItalicAngle 0 /Ascent 928 /Descent -236 /CapHeight 728 /StemV 80 /FontFile2 6 0 R >>".to_vec(),
        stream(font_bytes, &format!("/Length1 {}",font_bytes.len())), stream(&glyphs,""), stream(cmap.as_bytes(),"")
    ];
    let encode = |value: &str| {
        value
            .chars()
            .map(|c| format!("{:04X}", chars[&c]))
            .collect::<String>()
    };
    let draw = |value: &str, x: f32, y: f32, size: f32, color: [f32; 3]| {
        format!(
            "BT /F1 {size} Tf {} {} {} rg 1 0 0 1 {x} {y} Tm <{}> Tj ET\n",
            color[0],
            color[1],
            color[2],
            encode(value)
        )
    };
    let mut scene_pages = vec![];
    for (n, rows) in pages.iter().enumerate() {
        let image_resource = if logo.is_some() {
            format!("/XObject << /Logo {logo_object} 0 R >>")
        } else {
            String::new()
        };
        objects.push(format!("<< /Type /Page /Parent 2 0 R /MediaBox [0 0 612 792] /Resources << /Font << /F1 3 0 R >> {image_resource} >> /Contents {} 0 R >>",10+n*2).into_bytes());
        let mut ops = vec![];
        let mut accent = [0., 0., 0.];
        let mut text_accent = accent;
        let mut on_accent = [1., 1., 1.];
        if let Some(b) = brand {
            accent = b.style.accent.map(|c| c as f32 / 255.);
            let light = accent[0] * 0.2126 + accent[1] * 0.7152 + accent[2] * 0.0722 > 0.6;
            text_accent = if light { [0.12, 0.16, 0.15] } else { accent };
            on_accent = if light {
                [0.12, 0.16, 0.15]
            } else {
                [1., 1., 1.]
            };
            if modern {
                ops.push(Draw::Rect {
                    x: 0.,
                    y: 0.,
                    w: 9.,
                    h: 792.,
                    color: accent,
                });
                ops.push(Draw::Rect {
                    x: 34.,
                    y: body_top + 24.,
                    w: 544.,
                    h: 748. - body_top,
                    color: accent.map(|c| 0.94 + c * 0.06),
                });
            } else {
                ops.push(Draw::Rule {
                    x: 48.,
                    y: 768.,
                    x2: 564.,
                    y2: 768.,
                    width: if compact { 1. } else { 2. },
                    color: accent,
                });
                if classic {
                    ops.push(Draw::Rule {
                        x: 48.,
                        y: 763.,
                        x2: 564.,
                        y2: 763.,
                        width: 0.5,
                        color: accent,
                    });
                }
            }
            let x = if logo.is_some() && b.style.logo_left {
                196.
            } else {
                48.
            };
            let mut y = 744.;
            for (k, line) in header.iter().enumerate() {
                let size = if k == 0 {
                    if compact {
                        12.
                    } else {
                        16.
                    }
                } else if compact {
                    8.5
                } else {
                    9.
                };
                let text_x = if classic && logo.is_none() {
                    (612. - line.chars().count() as f32 * size * 0.603) / 2.
                } else {
                    x
                };
                ops.push(Draw::Text {
                    text: line.clone(),
                    x: text_x,
                    y,
                    size,
                    color: if k == 0 {
                        text_accent
                    } else {
                        [0.24, 0.28, 0.27]
                    },
                });
                y -= if k == 0 {
                    if compact {
                        15.
                    } else {
                        22.
                    }
                } else if compact {
                    10.5
                } else {
                    13.
                };
            }
            if let Some((w, h, _)) = &logo {
                let scale = (if compact { 100. } else { 130. } / *w as f32)
                    .min(if compact { 40. } else { 60. } / *h as f32);
                let (w, h) = (*w as f32 * scale, *h as f32 * scale);
                ops.push(Draw::Logo {
                    x: if b.style.logo_left { 48. } else { 564. - w },
                    y: 750. - h,
                    w,
                    h,
                });
            }
            if classic {
                ops.push(Draw::Rule {
                    x: 48.,
                    y: body_top + 15.,
                    x2: 564.,
                    y2: body_top + 15.,
                    width: 0.5,
                    color: accent,
                });
            }
            if compact {
                ops.push(Draw::Rule {
                    x: 48.,
                    y: body_top + 13.,
                    x2: 564.,
                    y2: body_top + 13.,
                    width: 0.5,
                    color: [0.7, 0.74, 0.72],
                });
            }
            ops.push(Draw::Rule {
                x: 48.,
                y: 67.,
                x2: 564.,
                y2: 67.,
                width: 0.4,
                color: [0.8, 0.83, 0.81],
            });
            let reference = format!("{} / Page {} of {}", b.reference, n + 1, count);
            ops.push(Draw::Text {
                x: if classic {
                    (612. - reference.chars().count() as f32 * 4.816) / 2.
                } else {
                    48.
                },
                y: 35.,
                size: 8.,
                color: [0.35, 0.4, 0.38],
                text: reference,
            });
            if !b.style.footer.is_empty() {
                ops.push(Draw::Text {
                    text: b.style.footer.clone(),
                    x: 48.,
                    y: 51.,
                    size: 8.,
                    color: [0.35, 0.4, 0.38],
                });
            }
        }
        let mut y = body_top;
        for (k, row) in rows.iter().enumerate() {
            let line = match row {
                BodyRow::Text(line) => line,
                BodyRow::Statement(kind, cells) => {
                    let color = match kind {
                        StatementRow::Header | StatementRow::Summary => {
                            let is_header = *kind == StatementRow::Header;
                            ops.push(Draw::Rect {
                                x: 42., y: y - 4., w: 528., h: leading,
                                color: if is_header { accent } else { accent.map(|c| 0.9 + c * 0.1) },
                            });
                            if is_header { on_accent } else { [0.12, 0.16, 0.15] }
                        }
                        StatementRow::Activity => [0.28, 0.32, 0.31],
                    };
                    let indent = if *kind == StatementRow::Activity { 8. } else { 0. };
                    for (col, text) in cells.iter().enumerate().filter(|(_, text)| !text.is_empty()) {
                        let mut size = body_size;
                        let x = match col {
                            0 => 48. + indent,
                            1 => 120. + indent,
                            _ => {
                                let (right, width) = [(356., 88.), (470., 111.), (564., 91.)][col - 2];
                                let chars = text.chars().count() as f32;
                                size = size.min(width / (chars * 0.602));
                                right - chars * size * 0.602
                            }
                        };
                        ops.push(Draw::Text { text: text.clone(), x, y, size, color });
                    }
                    y -= leading;
                    continue;
                }
            };
            let title = brand.is_some() && n == 0 && k == 0;
            let table = is_table_header(line);
            let section =
                ["NOTES", "PAYMENT INFORMATION", "ESTIMATE INFORMATION"].contains(&line.as_str());
            let total = line.starts_with("TOTAL (CAD)")
                || line.starts_with("ESTIMATED TOTAL (CAD)")
                || line.starts_with("Balance due:")
                || (statement.is_some() && line.starts_with("Closing balance (CAD):"));
            let summary = total
                || line.starts_with("Subtotal:")
                || line.starts_with("Discount:")
                || line.starts_with("HST (")
                || line.starts_with("Payments / deposits applied:")
                || line.starts_with("Credits applied:")
                || line.starts_with("Balance due:");
            let mut color = [0.12, 0.16, 0.15];
            let mut x = 48.;
            let mut size = body_size;
            if summary && !modern {
                x = (564. - line.chars().count() as f32 * size * 0.603).max(48.);
            }
            if title {
                size = if modern {
                    16.5
                } else if classic {
                    16.
                } else {
                    13.
                };
                color = text_accent;
            }
            if modern {
                if title || table {
                    ops.push(Draw::Rect {
                        x: 42.,
                        y: y - 4.,
                        w: 528.,
                        h: if title { 23. } else { leading },
                        color: accent,
                    });
                    color = on_accent;
                } else if summary {
                    ops.push(Draw::Rect {
                        x: 302.,
                        y: y - 3.,
                        w: 268.,
                        h: leading,
                        color: if total {
                            accent
                        } else {
                            accent.map(|c| 0.93 + c * 0.07)
                        },
                    });
                    size = body_size
                        .min(10.)
                        .min(248. / (line.chars().count().max(1) as f32 * 0.602));
                    x = 312. + (248. - line.chars().count() as f32 * size * 0.603).max(0.);
                    color = if total { on_accent } else { text_accent };
                } else if section {
                    ops.push(Draw::Rule {
                        x: 48.,
                        y: y - 3.,
                        x2: 564.,
                        y2: y - 3.,
                        width: 0.7,
                        color: accent,
                    });
                    color = text_accent;
                }
            } else if classic {
                if title {
                    x = (612. - line.chars().count() as f32 * size * 0.603) / 2.;
                }
                if table || section || total {
                    ops.push(Draw::Rule {
                        x: 48.,
                        y: y - 4.,
                        x2: 564.,
                        y2: y - 4.,
                        width: if total { 1. } else { 0.5 },
                        color: accent,
                    });
                    color = text_accent;
                }
            } else if compact {
                if table || section || total {
                    ops.push(Draw::Rect {
                        x: 45.,
                        y: y - 3.,
                        w: 522.,
                        h: leading,
                        color: [0.93, 0.94, 0.94],
                    });
                    color = text_accent;
                }
            }
            ops.push(Draw::Text {
                text: line.clone(),
                x,
                y,
                size,
                color,
            });
            y -= if title && modern {
                leading + 6.
            } else {
                leading
            };
        }
        let mut text = String::new();
        for op in &ops {
            match op {
                Draw::Text {
                    text: value,
                    x,
                    y,
                    size,
                    color,
                } => text.push_str(&draw(value, *x, *y, *size, *color)),
                Draw::Rect { x, y, w, h, color } => text.push_str(&format!(
                    "{} {} {} rg {x} {y} {w} {h} re f\n",
                    color[0], color[1], color[2]
                )),
                Draw::Rule {
                    x,
                    y,
                    x2,
                    y2,
                    width,
                    color,
                } => text.push_str(&format!(
                    "{} {} {} RG {width} w {x} {y} m {x2} {y2} l S\n",
                    color[0], color[1], color[2]
                )),
                Draw::Logo { x, y, w, h } => {
                    text.push_str(&format!("q {w} 0 0 {h} {x} {y} cm /Logo Do Q\n"))
                }
            }
        }
        objects.push(stream(text.as_bytes(), ""));
        scene_pages.push(ops);
    }
    let scene = DocumentScene {
        pages: scene_pages,
        logo: logo.clone(),
    };
    let Some(path) = path else { return Ok(scene) };
    if let Some((w, h, rgb)) = logo {
        objects.push(stream(&rgb, &format!("/Type /XObject /Subtype /Image /Width {w} /Height {h} /ColorSpace /DeviceRGB /BitsPerComponent 8")));
    }
    let mut bytes = b"%PDF-1.4\n".to_vec();
    let mut offsets = vec![0];
    for (n, obj) in objects.iter().enumerate() {
        offsets.push(bytes.len());
        bytes.extend_from_slice(format!("{} 0 obj\n", n + 1).as_bytes());
        bytes.extend_from_slice(obj);
        bytes.extend_from_slice(b"\nendobj\n");
    }
    let start = bytes.len();
    bytes.extend_from_slice(format!("xref\n0 {}\n0000000000 65535 f \n", offsets.len()).as_bytes());
    for n in offsets.iter().skip(1) {
        bytes.extend_from_slice(format!("{n:010} 00000 n \n").as_bytes());
    }
    bytes.extend_from_slice(
        format!(
            "trailer << /Size {} /Root 1 0 R >>\nstartxref\n{}\n%%EOF",
            offsets.len(),
            start
        )
        .as_bytes(),
    );
    if let Some(p) = path.parent() {
        std::fs::create_dir_all(p).map_err(|e| e.to_string())?;
    }
    std::fs::write(path, bytes).map_err(|e| e.to_string())?;
    Ok(scene)
}

#[cfg(test)]
mod branding_tests {
    use super::*;
    use crate::branding::DocumentStyle;
    fn fixture(estimate: bool) -> (Data, Invoice) {
        let mut d = Data::default();
        d.customers.push(Customer {
            id: 1,
            name: "Sample customer".into(),
            address: "12 Example Street".into(),
            vehicles: vec![Vehicle {
                name: "2021 Sample vehicle".into(),
                plate: "TEST 123".into(),
                vin: "TEST-VIN".into(),
                mileage: "48000".into(),
            }],
            ..Default::default()
        });
        d.settings.shop = "Example Auto Service".into();
        d.settings.address = "25 Workshop Avenue\nOntario, Canada".into();
        d.settings.phone = "555-0100".into();
        d.settings.email = "shop@example.com".into();
        d.settings.hst_number = "123456789 RT0001".into();
        d.settings.legal =
            "Exact legal text: café - reviewed terms.\nSecond unchanged legal line.".into();
        let i = Invoice {
            id: 2,
            number: if estimate { "EST-TEST" } else { "INV-TEST" }.into(),
            customer: 1,
            vehicle: 0,
            mileage: "48010".into(),
            date: "2026-12-10".into(),
            due: "2027-01-09".into(),
            lines: vec![Line {
                description: "Inspection and service".into(),
                category: "Labour".into(),
                qty: 2,
                price: 5000,
                taxable: true,
                hours: 100,
                employee: "Never print internal staff".into(),
                vehicle: None,
                 service_package: None,
            }],
            discount: 0,
            rate: 1300,
            note: "Customer job notes".into(),
            status: if estimate { "Estimate" } else { "Posted" }.into(),
            imported: false,
            tax_override: None,
        };
        (d, i)
    }
    #[test]
    fn templates_have_distinct_geometry_and_compact_fits_more_items() {
        let (mut d, mut i) = fixture(false);
        for n in 0..100 {
            let mut l = i.lines[0].clone();
            l.description = format!("Service item {n}");
            i.lines.push(l);
        }
        let mut plans = vec![];
        for layout in ["Modern", "Classic", "Compact"] {
            d.ops.document_style.layout = layout.into();
            plans.push(invoice_scene(&d, &i).unwrap());
        }
        assert_ne!(plans[0].pages[0], plans[1].pages[0]);
        assert_ne!(plans[1].pages[0], plans[2].pages[0]);
        assert!(plans[2].pages.len() < plans[1].pages.len());
        for scene in plans {
            for page in scene.pages {
                for draw in page {
                    if let Draw::Text {
                        text, x, y, size, ..
                    } = draw
                    {
                        assert!(y >= 30. && y <= 760., "{text}: {y}");
                        assert!(
                            x >= 0. && x + text.chars().count() as f32 * size * 0.603 <= 613.,
                            "{text}: x={x} size={size}"
                        );
                    }
                }
            }
        }
    }
    #[test]
    fn zero_discount_is_omitted_and_real_discount_is_kept_for_both_documents() {
        for estimate in [false, true] {
            let (d, mut i) = fixture(estimate);
            let style = DocumentStyle::default();
            let lines = invoice_lines(&d, &i, &style);
            assert!(!lines.iter().any(|s| s.starts_with("Discount:")));
            i.discount = 1250;
            let lines = invoice_lines(&d, &i, &style);
            assert!(lines.contains(&"Discount: $12.50".into()));
            assert!(lines.contains(&"Subtotal: $87.50".into()));
            assert!(lines.contains(&format!(
                "{} (CAD): $98.88",
                if estimate { "ESTIMATED TOTAL" } else { "TOTAL" }
            )));
        }
    }
    #[test]
    fn custom_section_order_and_visibility_leave_tax_and_legal_intact() {
        let (d, i) = fixture(false);
        let mut style = DocumentStyle::default();
        style.vehicle_first = true;
        style.notes_before_items = true;
        style.show_vehicle_ids = false;
        style.show_mileage = false;
        style.show_unit_price = true;
        style.payment_instructions = "Please pay by e-transfer.".into();
        style.estimate_message = "Estimate-specific information".into();
        let lines = invoice_lines(&d, &i, &style);
        let pos = |s: &str| lines.iter().position(|l| l.starts_with(s)).unwrap();
        assert!(pos("Vehicle:") < pos("Bill to:"));
        assert!(pos("NOTES") < pos("DESCRIPTION"));
        assert!(lines.iter().any(|s| s.contains("UNIT PRICE")));
        assert!(!lines.iter().any(|s| s.starts_with("Plate:")
            || s.starts_with("VIN:")
            || s.starts_with("Odometer:")));
        assert!(lines.contains(&"HST (13.00%): $13.00".into()));
        assert!(lines.contains(&"Please pay by e-transfer.".into()));
        assert!(!lines.contains(&style.estimate_message));
        for text in d.settings.legal.lines() {
            assert!(lines.iter().any(|s| s == text));
        }
    }
    #[test]
    fn statement_aligns_dated_activity_with_summary_amounts_on_every_page() {
        use crate::statement::{Application, Item};
        let mut data = Data::demo();
        data.ops.document_style.text_size = 11;
        let statement = Statement {
            customer: data.customers[0].id, vehicle: None, from: "2026-02-01".into(), to: "2026-02-28".into(),
            opening: 0, closing: 60 * 6500,
            items: (0..60).map(|i| Item { reference: format!("INV-{i:04}"), date: "2026-02-02".into(),
                kind: "Invoice", charge: 10_000, applications: vec![
                    Application { date: "2026-02-06".into(), description: "Payment (Cheque)".into(), amount: 4000 },
                    Application { date: "2026-02-08".into(), description: "Credit released CR-42".into(), amount: -500 },
                ] }).collect(),
        };
        for layout in ["Modern", "Classic", "Compact"] {
            data.ops.document_style.layout = layout.into();
            let scene = statement_document(&data, &statement, false, None).unwrap();
            assert!(scene.pages.len() > 1);
            let mut seen = [0; 5];
            for page in scene.pages {
                let position = |label: &str| page.iter().find_map(|op| match op {
                    Draw::Text { text, x, y, size, .. } if text == label =>
                        Some((*x, *y, x + text.chars().count() as f32 * size * 0.602)),
                    _ => None,
                });
                let Some((_, header_y, payments_right)) = position("Payments / credits") else {
                    assert!(position("Payment (Cheque)").is_none());
                    continue;
                };
                let charge_right = position("Original amount").unwrap().2;
                let balance_right = position("Balance due").unwrap().2;
                let payment = position("Payment (Cheque)").unwrap();
                assert!(payment.0 > position("Item / activity").unwrap().0);
                for op in &page {
                    if let Draw::Text { text, x, y, size, .. } = op {
                        let (index, right) = match text.as_str() {
                            "$100.00" => (0, charge_right),
                            "$35.00" => (1, payments_right),
                            "$65.00" => (2, balance_right),
                            "$40.00" => (3, payments_right),
                            "-$5.00" => (4, payments_right),
                            _ => continue,
                        };
                        assert!((x + text.chars().count() as f32 * size * 0.602 - right).abs() < 0.01);
                        seen[index] += 1;
                        if index >= 3 {
                            let date = if index == 3 { "2026-02-06" } else { "2026-02-08" };
                            assert!(page.iter().any(|row| matches!(row, Draw::Text { text, y: date_y, .. }
                                if text == date && date_y == y && *y < header_y)));
                        }
                    }
                }
            }
            assert_eq!(seen, [60; 5]);
        }
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("statement.pdf");
        customer_statement(&data, &statement, true, &path).unwrap();
        assert!(std::fs::read(path).unwrap().starts_with(b"%PDF-"));
    }

    #[test]
    fn long_statement_item_carries_its_reference_across_pages() {
        use crate::statement::{Application, Item};
        let data = Data::demo();
        let statement = Statement {
            customer: data.customers[0].id, vehicle: None,
            from: "2026-02-01".into(), to: "2026-02-28".into(), opening: 0, closing: 2000,
            items: vec![Item { reference: "INV-A".into(), date: "2026-02-02".into(),
                kind: "Invoice", charge: 10_000,
                applications: (0..80).map(|_| Application { date: "2026-02-06".into(),
                    description: "Payment (Cheque) / long customer-supplied reference".into(), amount: 100,
                }).collect(),
            }],
        };
        let scene = statement_document(&data, &statement, false, None).unwrap();
        let mut payments = 0;
        for (index, page) in scene.pages.iter().enumerate() {
            let has = |needle: &str| page.iter().any(|op| matches!(op, Draw::Text { text, .. } if text == needle));
            if has("Payments / credits") && index > 0 {
                assert!(has("Continued: Invoice INV-A"));
                assert!(!has("$100.00"));
            }
            payments += page.iter().filter(|op| matches!(op, Draw::Text { text, .. } if text == "$1.00")).count();
        }
        assert!(scene.pages.len() > 2);
        assert_eq!(payments, 80);
    }

    #[test]
    fn branded_pdf_fixtures_cover_layouts_logos_discounts_and_page_breaks() {
        let folder =
            std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("test-output/branding");
        std::fs::create_dir_all(&folder).unwrap();
        // A neutral test shape, not a company asset.
        let mut logo =
            receipt_image::RgbaImage::from_pixel(480, 180, receipt_image::Rgba([255, 255, 255, 0]));
        for (x, y, p) in logo.enumerate_pixels_mut() {
            if (25..155).contains(&x) && (25..155).contains(&y) {
                *p = receipt_image::Rgba([31, 78, 121, 255]);
            } else if (190..450).contains(&x) && (65..115).contains(&y) {
                *p = receipt_image::Rgba([31, 78, 121, 128]);
            }
        }
        let logo_path = folder.join("test-logo.png");
        logo.save(&logo_path).unwrap();
        for layout in ["Modern", "Classic", "Compact"] {
            for estimate in [false, true] {
                let (mut d, mut i) = fixture(estimate);
                let style = &mut d.ops.document_style;
                style.layout = layout.into();
                style.accent = [31, 78, 121];
                style.import_logo(&logo_path).unwrap();
                style.logo_left = layout == "Classic";
                style.vehicle_first = layout == "Compact";
                style.notes_before_items = layout == "Classic";
                style.show_unit_price = true;
                style.tagline = "Service with clear records".into();
                style.footer = "Thank you for choosing our shop.".into();
                style.payment_instructions =
                    "Payment by cash, debit or e-transfer.\nPlease include your invoice number."
                        .into();
                style.estimate_message =
                    "Contact the shop to accept this estimate and arrange service.".into();
                let name = format!(
                    "{}-{}",
                    layout.to_lowercase(),
                    if estimate { "estimate" } else { "invoice" }
                );
                invoice(&d, &i, &folder.join(format!("{name}-zero.pdf"))).unwrap();
                i.discount = 1250;
                invoice(&d, &i, &folder.join(format!("{name}-discount.pdf"))).unwrap();
            }
        }
        let (mut d, mut i) = fixture(false);
        d.invoices.push(i.clone());
        d.snapshot_invoice(i.id);
        d.settings.shop = "Changed business details must not replace posted details".into();
        d.settings.legal = "Changed legal wording must not replace original".into();
        d.ops.document_style.accent = [122, 40, 66];
        d.ops.document_style.layout = "Classic".into();
        d.ops.document_style.footer = "New appearance, preserved document content".into();
        for n in 1..=82 {
            let mut line = i.lines[0].clone();
            line.description =
                format!("Service line {n:02} with a description that wraps onto the following row");
            i.lines.push(line);
        }
        i.discount = 1250;
        invoice(&d, &i, &folder.join("multipage-preserved-details.pdf")).unwrap();
        for page in invoice_scene(&d, &i).unwrap().pages {
            let text = page
                .iter()
                .filter_map(|draw| {
                    if let Draw::Text { text, .. } = draw {
                        Some(text.as_str())
                    } else {
                        None
                    }
                })
                .collect::<Vec<_>>();
            for (index, line) in text.iter().enumerate() {
                if line.starts_with("Service line ") {
                    assert!(
                        text.get(index + 1)
                            .map(|next| next.trim_start().starts_with("onto the following row"))
                            .unwrap_or(false),
                        "Wrapped item split at page boundary: {line}"
                    );
                }
            }
        }
        let pdf = std::fs::read(folder.join("multipage-preserved-details.pdf")).unwrap();
        let printable = String::from_utf8_lossy(&pdf);
        let pages: usize = printable
            .split("/Count ")
            .nth(1)
            .unwrap()
            .split_whitespace()
            .next()
            .unwrap()
            .parse()
            .unwrap();
        assert!(pages > 2);
    }
    #[test]
    fn wrap_words_never_splits_a_word_unless_it_exceeds_the_line() {
        assert_eq!(
            wrap_words("alpha beta gamma delta", 10),
            vec!["alpha beta", "gamma", "delta"]
        );
        assert_eq!(
            wrap_words("abcdefghijklm nop", 5),
            vec!["abcde", "fghij", "klm", "nop"]
        );
        assert_eq!(wrap_words("short line", 10), vec!["short line"]);
        assert_eq!(wrap_words("one\n\ntwo words here", 10), vec!["one", "", "two words", "here"]);
    }
    #[test]
    fn long_invoice_note_prints_with_words_intact() {
        let (d, mut i) = fixture(false);
        i.note = "Please return to retorque the lug nuts after driving forty kilometres \
                  and check the torque again before the next long trip."
            .replace("  ", " ");
        let scene = invoice_scene(&d, &i).unwrap();
        let texts: Vec<String> = scene
            .pages
            .iter()
            .flat_map(|page| page.iter())
            .filter_map(|draw| match draw {
                Draw::Text { text, .. } => Some(text.clone()),
                _ => None,
            })
            .collect();
        let notes_at = texts.iter().position(|t| t == "NOTES").unwrap();
        let printed_words: Vec<&str> = texts[notes_at + 1..]
            .iter()
            .flat_map(|t| t.split_whitespace())
            .collect();
        let note_words: Vec<&str> = i.note.split_whitespace().collect();
        assert_eq!(
            &printed_words[..note_words.len()],
            note_words.as_slice(),
            "note words were split across printed lines: {printed_words:?}"
        );
    }
}
