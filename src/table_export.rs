use super::*;
use std::{io::Write, path::Path, process::Command, sync::Arc};

pub(super) fn headers<const N: usize>(titles: [&str; N]) -> Vec<String> {
    titles.into_iter().map(str::to_owned).collect()
}

pub(super) fn decimal(cents: i64) -> String {
    let sign = if cents < 0 { "-" } else { "" };
    let n = cents.unsigned_abs();
    format!("{sign}{}.{:02}", n / 100, n % 100)
}

fn csv(rows: &[Vec<String>]) -> Vec<u8> {
    // Excel detects UTF-8 from the BOM. Quoting alone does not prevent formulas.
    let mut text = String::from("\u{feff}");
    for row in rows {
        for (i, value) in row.iter().enumerate() {
            if i != 0 {
                text.push(',');
            }
            text.push('"');
            let trimmed = value.trim_start_matches(|c: char| {
                c.is_whitespace() || c.is_control() || c == '\u{feff}'
            });
            let negative_number =
                trimmed.starts_with('-') && trimmed.parse::<f64>().is_ok_and(f64::is_finite);
            if trimmed.starts_with(['=', '+', '-', '@']) && !negative_number {
                text.push('\'');
            }
            text.push_str(&value.replace('"', "\"\""));
            text.push('"');
        }
        text.push_str("\r\n");
    }
    text.into_bytes()
}

fn save(path: &Path, rows: &[Vec<String>]) -> Result<(), String> {
    let mut file = tempfile::NamedTempFile::new_in(path.parent().unwrap_or(Path::new(".")))
        .map_err(|e| e.to_string())?;
    file.write_all(&csv(rows))
        .and_then(|_| file.as_file().sync_all())
        .map_err(|e| e.to_string())?;
    file.persist_noclobber(path)
        .map_err(|e| format!("Cannot save {}: {}", path.display(), e.error))?;
    Ok(())
}

fn open_sheet(path: &Path) -> Result<(), String> {
    #[cfg(target_os = "windows")]
    let result = Command::new("powershell").env("SHOPLEDGER_CSV", path)
        .args(["-NoProfile", "-Command", r#"$ErrorActionPreference='Stop'; try {Start-Process excel.exe -ArgumentList ('"' + $env:SHOPLEDGER_CSV + '"')} catch {Invoke-Item -LiteralPath $env:SHOPLEDGER_CSV}"#]).status();
    #[cfg(target_os = "macos")]
    let result = Command::new("open")
        .args(["-a", "Microsoft Excel"])
        .arg(path)
        .status()
        .and_then(|s| {
            if s.success() {
                Ok(s)
            } else {
                Command::new("open").arg(path).status()
            }
        });
    #[cfg(target_os = "linux")]
    let result = Command::new("xdg-open").arg(path).spawn();
    #[cfg(target_os = "linux")]
    let mut child = result.map_err(|e| e.to_string())?;
    #[cfg(target_os = "linux")]
    std::thread::spawn(move || {
        let _ = child.wait();
    });
    #[cfg(not(target_os = "linux"))]
    if !result.map_err(|e| e.to_string())?.success() {
        return Err("Could not open a spreadsheet. Try Export CSV instead.".into());
    }
    Ok(())
}

fn export(ctx: &Context, name: &str, open: bool, rows: Vec<Vec<String>>) -> Result<String, String> {
    if rows.len() < 2 {
        return Err("No rows to export.".into());
    }
    let count = rows.len() - 1;
    if open {
        // Keep copies available for the lifetime of this desktop session.
        let key = Id::new("spreadsheet-copies");
        let dir = match ctx.data(|d| d.get_temp::<Arc<tempfile::TempDir>>(key)) {
            Some(dir) => dir,
            None => {
                let dir = Arc::new(tempfile::tempdir().map_err(|e| e.to_string())?);
                ctx.data_mut(|d| d.insert_temp(key, dir.clone()));
                dir
            }
        };
        let stem: String = name
            .chars()
            .map(|c| if c.is_ascii_alphanumeric() { c } else { '-' })
            .take(60)
            .collect();
        let mut file = tempfile::Builder::new()
            .prefix(&format!("{stem}-"))
            .suffix(".csv")
            .tempfile_in(dir.path())
            .map_err(|e| e.to_string())?;
        file.write_all(&csv(&rows)).map_err(|e| e.to_string())?;
        let path = file.into_temp_path().keep().map_err(|e| e.to_string())?;
        open_sheet(&path)?;
        Ok(format!(
            "{count} rows in a temporary copy. Use Save As to keep it."
        ))
    } else {
        let Some(mut path) = runtime::file_picker(true, &format!("Export {name} as CSV"))? else {
            return Ok(String::new());
        };
        if !path
            .extension()
            .is_some_and(|ext| ext.eq_ignore_ascii_case("csv"))
        {
            path.as_mut_os_string().push(".csv");
        }
        save(&path, &rows)?;
        Ok(format!("Saved {count} rows to {}", path.display()))
    }
}

pub(super) fn table_export(ui: &mut Ui, name: &str, rows: impl FnOnce() -> Vec<Vec<String>>) {
    let key = ui.make_persistent_id(("export-feedback", name));
    ui.horizontal_wrapped(|ui| {
        let save = ui.small_button("Export CSV").on_hover_text(format!("Save only this table: {name}")).clicked();
        let open = ui.small_button("Open in Excel").on_hover_text("Open a temporary CSV in Excel or your default CSV application. Changes do not update ShopLedger.").clicked();
        if save || open {
            let result = export(ui.ctx(), name, open, rows());
            ui.data_mut(|d| d.insert_temp(key, result));
        }
        if let Some(message) = ui.data(|d| d.get_temp::<Result<String, String>>(key)) {
            match message {
                Ok(text) if text.is_empty() => return,
                Ok(text) => muted(ui, &text),
                Err(text) => { ui.colored_label(error_color(), text); }
            }
            if ui.small_button("Dismiss").clicked() {
                ui.data_mut(|d| d.remove::<Result<String, String>>(key));
            }
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn spreadsheet_csv_preserves_amounts_quotes_and_protects_text() {
        let rows = vec![vec![
            "a,\"b\"\nc".into(),
            decimal(-5),
            " =1+2".into(),
            "-2+1".into(),
            "@name".into(),
        ]];
        assert_eq!(
            String::from_utf8(csv(&rows)).unwrap(),
            "\u{feff}\"a,\"\"b\"\"\nc\",\"-0.05\",\"' =1+2\",\"'-2+1\",\"'@name\"\r\n"
        );
        assert_eq!(decimal(i64::MIN), "-92233720368547758.08");
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("table.csv");
        save(&path, &rows).unwrap();
        assert!(save(&path, &[]).is_err());
        assert_eq!(std::fs::read(path).unwrap(), csv(&rows));
    }
}
