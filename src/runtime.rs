use crate::{data::*, pdf};
use serde::{Deserialize, Serialize};
use std::{
    io::{Read, Write},
    net::TcpListener,
    path::{Path, PathBuf},
    process::{Command, Stdio},
    sync::{
        atomic::{AtomicBool, Ordering},
        Arc, Mutex,
    },
};

#[derive(Clone, Serialize, Deserialize)]
pub struct Company {
    pub id: String,
    pub name: String,
    pub file: PathBuf,
    pub entity: String,
    pub archived: bool,
}
#[derive(Clone, Serialize, Deserialize, PartialEq)]
pub struct CustomColors {
    pub background: [u8; 3],
    pub card: [u8; 3],
    pub text: [u8; 3],
    pub muted: [u8; 3],
    pub accent: [u8; 3],
    pub selection: [u8; 3],
    pub border: [u8; 3],
    pub warning: [u8; 3],
}
impl Default for CustomColors {
    fn default() -> Self {
        Self {
            background: [246, 247, 243],
            card: [255, 255, 255],
            text: [30, 51, 47],
            muted: [114, 128, 121],
            accent: [35, 104, 79],
            selection: [233, 241, 232],
            border: [227, 232, 224],
            warning: [174, 104, 48],
        }
    }
}
#[derive(Clone, Serialize, Deserialize, PartialEq)]
pub struct Appearance {
    pub mode: String,
    pub custom: CustomColors,
}
impl Default for Appearance {
    fn default() -> Self {
        Self {
            mode: "light".into(),
            custom: CustomColors::default(),
        }
    }
}
#[derive(Clone, Serialize, Deserialize, Default)]
pub struct Companies {
    pub active: String,
    pub companies: Vec<Company>,
    #[serde(default)]
    pub appearance: Appearance,
    #[serde(default)]
    pub overview: std::collections::BTreeMap<String, Vec<String>>,
    #[serde(default)]
    pub shortcuts: crate::ui::shortcuts::Bindings,
    #[serde(skip)]
    pub root: PathBuf,
}
impl Companies {
    pub fn load(root: PathBuf) -> Result<Self, String> {
        std::fs::create_dir_all(&root).map_err(|e| e.to_string())?;
        let index = root.join("companies.json");
        let mut registry = if index.exists() {
            serde_json::from_slice::<Self>(&std::fs::read(&index).map_err(|e| e.to_string())?)
                .map_err(|e| format!("Company list could not be read: {e}"))?
        } else {
            let file = root.join("shopledger.sqlite");
            Self {
                active: "legacy".into(),
                companies: vec![Company {
                    id: "legacy".into(),
                    name: "Maple Street Auto".into(),
                    file,
                    entity: "Sole proprietor".into(),
                    archived: false,
                }],
                appearance: Appearance::default(),
                overview: Default::default(),
                shortcuts: Default::default(),
                root: root.clone(),
            }
        };
        registry.root = root;
        registry.save()?;
        Ok(registry)
    }
    pub fn save(&self) -> Result<(), String> {
        let path = self.root.join("companies.json");
        static SAVE_ID: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
        let temp = self.root.join(format!(
            "companies-{}-{}.pending",
            std::process::id(),
            SAVE_ID.fetch_add(1, Ordering::Relaxed)
        ));
        std::fs::write(
            &temp,
            serde_json::to_vec_pretty(self).map_err(|e| e.to_string())?,
        )
        .map_err(|e| e.to_string())?;
        std::fs::rename(temp, path).map_err(|e| e.to_string())
    }
    pub fn current(&self) -> Option<&Company> {
        self.companies.iter().find(|c| c.id == self.active)
    }
    pub fn create(
        &mut self,
        name: &str,
        entity: &str,
        copy: Option<&Data>,
    ) -> Result<String, String> {
        if name.trim().is_empty() {
            return Err("Enter a company name".into());
        }
        let id = format!(
            "company-{}",
            chrono::Local::now().timestamp_nanos_opt().unwrap()
        );
        let file = self.root.join("companies").join(&id).join("books.sqlite");
        let mut d = Data::default();
        d.settings.shop = name.trim().into();
        d.ops.entity = entity.into();
        d.normalize();
        if let Some(old) = copy {
            d.customers = old.customers.clone();
            d.catalog = old.catalog.clone();
            d.ops.packages = old.ops.packages.clone();
            d.next = old.next;
        }
        d.log("Company created with fresh books");
        let store = Store::open(file.clone())?;
        store.save(&d)?;
        self.companies.push(Company {
            id: id.clone(),
            name: name.trim().into(),
            file,
            entity: entity.into(),
            archived: false,
        });
        self.save()?;
        Ok(id)
    }
    pub fn set_active(&mut self, id: &str) -> Result<(Store, Data), String> {
        let c = self
            .companies
            .iter()
            .find(|c| c.id == id)
            .ok_or("Company not found")?;
        let s = Store::open(c.file.clone())?;
        let mut d = s
            .load()?
            .ok_or("Company file contains no business records")?;
        d.normalize();
        s.backup()?;
        self.active = id.into();
        self.save()?;
        Ok((s, d))
    }
}
pub fn open_document(path: &Path) -> Result<(), String> {
    #[cfg(target_os = "linux")]
    let result = Command::new("xdg-open").arg(path).spawn();
    #[cfg(target_os = "macos")]
    let result = Command::new("open").arg(path).spawn();
    #[cfg(target_os = "windows")]
    let result = Command::new("cmd")
        .args(["/C", "start", ""])
        .arg(path)
        .spawn();
    result
        .map(|_| ())
        .map_err(|e| format!("Could not open the PDF viewer: {e}"))
}
pub fn file_picker(save: bool, title: &str) -> Result<Option<PathBuf>, String> {
    browse_path(save, false, title)
}

pub fn folder_picker(title: &str) -> Result<Option<PathBuf>, String> {
    browse_path(false, true, title)
}

fn browse_path(save: bool, folder: bool, title: &str) -> Result<Option<PathBuf>, String> {
    #[cfg(target_os = "linux")]
    let out = {
        let mut c = Command::new("zenity");
        c.arg("--file-selection").arg(format!("--title={title}"));
        if folder {
            c.arg("--directory");
        }
        if save {
            c.arg("--save").arg("--confirm-overwrite");
        }
        c.output()
    };
    #[cfg(target_os = "macos")]
    let out = {
        Command::new("osascript")
            .args([
                "-e",
                if folder {
                    "POSIX path of (choose folder)"
                } else if save {
                    "POSIX path of (choose file name)"
                } else {
                    "POSIX path of (choose file)"
                },
            ])
            .output()
    };
    #[cfg(target_os = "windows")]
    let out = {
        let script = if folder {
            "Add-Type -AssemblyName System.Windows.Forms; $d=New-Object System.Windows.Forms.FolderBrowserDialog; if($d.ShowDialog() -eq 'OK'){[Console]::Write($d.SelectedPath)}"
        } else if save {
            "Add-Type -AssemblyName System.Windows.Forms; $d=New-Object System.Windows.Forms.SaveFileDialog; if($d.ShowDialog() -eq 'OK'){[Console]::Write($d.FileName)}"
        } else {
            "Add-Type -AssemblyName System.Windows.Forms; $d=New-Object System.Windows.Forms.OpenFileDialog; if($d.ShowDialog() -eq 'OK'){[Console]::Write($d.FileName)}"
        };
        Command::new("powershell")
            .args(["-NoProfile", "-Command", script])
            .output()
    };
    let out =
        out.map_err(|e| format!("Could not open the system chooser: {e}"))?;
    if !out.status.success() {
        return Ok(None);
    }
    let output = String::from_utf8_lossy(&out.stdout);
    let p = output.trim_end_matches(['\r', '\n']);
    Ok(if p.is_empty() {
        None
    } else {
        Some(PathBuf::from(p))
    })
}
#[derive(Clone, Default)]
pub struct Printers {
    pub names: Vec<String>,
    pub default: String,
    pub issue: String,
}
pub fn printers() -> Printers {
    #[cfg(target_os = "linux")]
    {
        let mut p = Printers::default();
        match Command::new("lpstat").arg("-a").output() {
            Ok(o) if o.status.success() => {
                p.names = String::from_utf8_lossy(&o.stdout)
                    .lines()
                    .filter_map(|l| l.split_whitespace().next().map(String::from))
                    .collect()
            }
            Ok(o) => p.issue = String::from_utf8_lossy(&o.stderr).trim().into(),
            Err(e) => p.issue = e.to_string(),
        }
        if let Ok(o) = Command::new("lpstat").arg("-d").output() {
            if o.status.success() {
                p.default = String::from_utf8_lossy(&o.stdout)
                    .split(':')
                    .next_back()
                    .unwrap_or("")
                    .trim()
                    .into()
            }
        }
        if p.names.is_empty() && p.issue.is_empty() {
            p.issue="No printers are configured. Add one in your computer's printer settings, or open the PDF and print from its viewer.".into()
        }
        p
    }
    #[cfg(target_os = "macos")]
    {
        let mut p = Printers::default();
        if let Ok(o) = Command::new("lpstat").arg("-a").output() {
            p.names = String::from_utf8_lossy(&o.stdout)
                .lines()
                .filter_map(|l| l.split_whitespace().next().map(String::from))
                .collect()
        }
        p
    }
    #[cfg(target_os = "windows")]
    {
        let mut p = Printers::default();
        if let Ok(o) = Command::new("powershell")
            .args([
                "-NoProfile",
                "-Command",
                "Get-Printer | Select-Object -ExpandProperty Name",
            ])
            .output()
        {
            p.names = String::from_utf8_lossy(&o.stdout)
                .lines()
                .map(String::from)
                .collect()
        }
        p
    }
}
pub fn print_document(path: &Path, printer: &str, copies: u32) -> Result<String, String> {
    if !(1..=100).contains(&copies) {
        return Err("Choose between 1 and 100 copies".into());
    }
    if !path.is_file() {
        return Err("PDF does not exist".into());
    }
    #[cfg(any(target_os = "linux", target_os = "macos"))]
    {
        let mut c = Command::new("lp");
        if !printer.is_empty() {
            c.arg("-d").arg(printer);
        }
        let out = c
            .arg("-n")
            .arg(copies.to_string())
            .arg(path)
            .output()
            .map_err(|e| format!("Print service unavailable: {e}"))?;
        if !out.status.success() {
            return Err(format!("Printer did not accept the job: {}. You can open the PDF and print from the viewer.",String::from_utf8_lossy(&out.stderr).trim()));
        }
        Ok(String::from_utf8_lossy(&out.stdout).trim().into())
    }
    #[cfg(target_os = "windows")]
    {
        let safe = path.to_string_lossy().replace('\'', "''");
        let target = printer.replace('\'', "''");
        let script = if printer.is_empty() {
            format!("Start-Process -FilePath '{safe}' -Verb Print -Wait")
        } else {
            format!(
                "Start-Process -FilePath '{safe}' -Verb PrintTo -ArgumentList '\"{target}\"' -Wait"
            )
        };
        for _ in 0..copies {
            let o = Command::new("powershell")
                .args(["-NoProfile", "-Command", &script])
                .output()
                .map_err(|e| e.to_string())?;
            if !o.status.success() {
                return Err(String::from_utf8_lossy(&o.stderr).into());
            }
        }
        Ok("Sent to the system PDF print handler".into())
    }
}
pub fn attach_image(source: &Path, folder: &Path, expense: u64) -> Result<String, String> {
    std::fs::create_dir_all(folder).map_err(|e| e.to_string())?;
    let img =
        receipt_image::open(source).map_err(|e| format!("Could not read receipt image: {e}"))?;
    let file = format!(
        "receipt-{expense}-{}.png",
        chrono::Local::now().timestamp_millis()
    );
    img.thumbnail(1800, 1800)
        .save(folder.join(&file))
        .map_err(|e| e.to_string())?;
    Ok(file)
}
pub fn base64(bytes: &[u8]) -> String {
    const C: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut s = String::new();
    for b in bytes.chunks(3) {
        let n = ((b[0] as u32) << 16)
            | ((b.get(1).copied().unwrap_or(0) as u32) << 8)
            | b.get(2).copied().unwrap_or(0) as u32;
        s.push(C[((n >> 18) & 63) as usize] as char);
        s.push(C[((n >> 12) & 63) as usize] as char);
        s.push(if b.len() > 1 {
            C[((n >> 6) & 63) as usize] as char
        } else {
            '='
        });
        s.push(if b.len() > 2 {
            C[(n & 63) as usize] as char
        } else {
            '='
        });
    }
    s
}
pub fn email_mime(
    from: &str,
    to: &str,
    subject: &str,
    body: &str,
    file: &Path,
) -> Result<Vec<u8>, String> {
    if [from, to, subject].iter().any(|v| v.contains(['\r', '\n']))
        || !from.contains('@')
        || !to.contains('@')
    {
        return Err("Enter valid email addresses and a single-line subject".into());
    }
    let boundary = "ShopLedgerMessageBoundary42";
    let attachment = std::fs::read(file).map_err(|e| e.to_string())?;
    let name = file
        .file_name()
        .unwrap_or_default()
        .to_string_lossy()
        .replace(['"', '\r', '\n'], "_");
    let encoded = base64(&attachment)
        .as_bytes()
        .chunks(76)
        .map(|c| String::from_utf8_lossy(c).to_string())
        .collect::<Vec<_>>()
        .join("\r\n");
    let mime=format!("From: {from}\r\nTo: {to}\r\nSubject: =?UTF-8?B?{}?=\r\nMIME-Version: 1.0\r\nContent-Type: multipart/mixed; boundary=\"{boundary}\"\r\n\r\n--{boundary}\r\nContent-Type: text/plain; charset=UTF-8\r\nContent-Transfer-Encoding: base64\r\n\r\n{}\r\n--{boundary}\r\nContent-Type: application/octet-stream\r\nContent-Disposition: attachment; filename=\"{name}\"\r\nContent-Transfer-Encoding: base64\r\n\r\n{encoded}\r\n--{boundary}--\r\n",base64(subject.as_bytes()),base64(body.as_bytes()));
    Ok(mime.into_bytes())
}
pub fn send_gmail(
    from: &str,
    to: &str,
    password: &str,
    mime: &[u8],
    folder: &Path,
) -> Result<(), String> {
    if password.trim().is_empty() {
        return Err(
            "Enter a Google app password or load it from the operating-system keyring".into(),
        );
    }
    if from.contains(['\n', '\r']) || to.contains(['\n', '\r']) {
        return Err("Invalid email address".into());
    }
    std::fs::create_dir_all(folder).map_err(|e| e.to_string())?;
    let file = folder.join(format!(
        "message-{}.eml",
        chrono::Local::now().timestamp_nanos_opt().unwrap()
    ));
    std::fs::write(&file, mime).map_err(|e| e.to_string())?;
    let escaped = format!("{}:{}", from, password.replace(' ', ""))
        .replace('\\', "\\\\")
        .replace('"', "\\\"");
    if escaped.contains(['\r', '\n']) {
        return Err("Invalid credential".into());
    }
    let mut child = Command::new("curl")
        .args([
            "--silent",
            "--show-error",
            "--fail",
            "--connect-timeout",
            "15",
            "--max-time",
            "90",
            "--url",
            "smtps://smtp.gmail.com:465",
            "--ssl-reqd",
            "--mail-from",
            from,
            "--mail-rcpt",
            to,
            "--upload-file",
        ])
        .arg(&file)
        .args(["--config", "-"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| format!("Gmail transport is unavailable: {e}"))?;
    child
        .stdin
        .take()
        .unwrap()
        .write_all(format!("user = \"{escaped}\"\n").as_bytes())
        .map_err(|e| e.to_string())?;
    let out = child.wait_with_output().map_err(|e| e.to_string())?;
    let _ = std::fs::remove_file(file);
    if out.status.success() {
        Ok(())
    } else {
        Err(format!(
            "Gmail did not accept the message: {}",
            String::from_utf8_lossy(&out.stderr).trim()
        ))
    }
}
pub fn keyring(company: &str, kind: &str, save: Option<&str>) -> Result<String, String> {
    #[cfg(target_os = "linux")]
    {
        let mut c = Command::new("secret-tool");
        if save.is_some() {
            c.args(["store", "--label=ShopLedger credential"]);
        } else {
            c.arg("lookup");
        }
        c.args(["service", "ShopLedger", "company", company, "kind", kind])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        let mut p = c.spawn().map_err(|e| e.to_string())?;
        if let Some(secret) = save {
            p.stdin
                .take()
                .unwrap()
                .write_all(secret.as_bytes())
                .map_err(|e| e.to_string())?;
        } else {
            p.stdin.take();
        }
        let out = p.wait_with_output().map_err(|e| e.to_string())?;
        if out.status.success() {
            Ok(String::from_utf8_lossy(&out.stdout).trim().into())
        } else {
            Err("The operating-system keyring could not store or retrieve this credential. Unlock your keyring or enter it for this session.".into())
        }
    }
    #[cfg(target_os = "windows")]
    {
        windows_credentials::access(company, kind, save)
    }
    #[cfg(not(any(target_os = "linux", target_os = "windows")))]
    {
        let _ = (company, kind, save);
        Err("Enter credentials for this session. OS keyring integration is available on Windows and Linux.".into())
    }
}
#[cfg(target_os = "windows")]
mod windows_credentials {
    use std::{ffi::c_void, io, slice};

    #[repr(C)]
    struct FileTime {
        low_date_time: u32,
        high_date_time: u32,
    }

    #[repr(C)]
    struct Credential {
        flags: u32,
        credential_type: u32,
        target_name: *mut u16,
        comment: *mut u16,
        last_written: FileTime,
        credential_blob_size: u32,
        credential_blob: *mut u8,
        persist: u32,
        attribute_count: u32,
        attributes: *mut c_void,
        target_alias: *mut u16,
        user_name: *mut u16,
    }

    #[link(name = "Advapi32")]
    extern "system" {
        fn CredWriteW(credential: *const Credential, flags: u32) -> i32;
        fn CredReadW(
            target_name: *const u16,
            credential_type: u32,
            flags: u32,
            credential: *mut *mut Credential,
        ) -> i32;
        fn CredFree(buffer: *mut c_void);
    }

    pub(super) fn access(company: &str, kind: &str, save: Option<&str>) -> Result<String, String> {
        const CRED_TYPE_GENERIC: u32 = 1;
        const CRED_PERSIST_LOCAL_MACHINE: u32 = 2;
        const CRED_MAX_CREDENTIAL_BLOB_SIZE: usize = 2560;

        let target_name = format!("ShopLedger/{company}/{kind}")
            .encode_utf16()
            .chain(std::iter::once(0))
            .collect::<Vec<_>>();
        if let Some(secret) = save {
            if secret.len() > CRED_MAX_CREDENTIAL_BLOB_SIZE {
                return Err("Credential is too long to store in Windows Credential Manager".into());
            }
            let mut secret = secret.as_bytes().to_vec();
            let credential = Credential {
                flags: 0,
                credential_type: CRED_TYPE_GENERIC,
                target_name: target_name.as_ptr() as *mut u16,
                comment: std::ptr::null_mut(),
                last_written: FileTime {
                    low_date_time: 0,
                    high_date_time: 0,
                },
                credential_blob_size: secret.len() as u32,
                credential_blob: if secret.is_empty() {
                    std::ptr::null_mut()
                } else {
                    secret.as_mut_ptr()
                },
                persist: CRED_PERSIST_LOCAL_MACHINE,
                attribute_count: 0,
                attributes: std::ptr::null_mut(),
                target_alias: std::ptr::null_mut(),
                user_name: std::ptr::null_mut(),
            };
            let succeeded = unsafe { CredWriteW(&credential, 0) };
            if succeeded == 0 {
                return Err(format!(
                    "Windows Credential Manager could not save this credential: {}",
                    io::Error::last_os_error()
                ));
            }
            return Ok(String::new());
        }

        let mut credential = std::ptr::null_mut();
        let succeeded = unsafe {
            CredReadW(
                target_name.as_ptr(),
                CRED_TYPE_GENERIC,
                0,
                &mut credential,
            )
        };
        if succeeded == 0 {
            return Err(format!(
                "Windows Credential Manager could not retrieve this credential: {}",
                io::Error::last_os_error()
            ));
        }
        if credential.is_null() {
            return Err("Windows Credential Manager returned an empty credential".into());
        }
        let value = unsafe {
            let entry = &*credential;
            if entry.credential_blob_size == 0 {
                Some(Vec::new())
            } else if entry.credential_blob.is_null() {
                None
            } else {
                Some(
                    slice::from_raw_parts(
                        entry.credential_blob,
                        entry.credential_blob_size as usize,
                    )
                    .to_vec(),
                )
            }
        };
        unsafe { CredFree(credential.cast()) };
        let bytes = value.ok_or_else(|| {
            "Windows Credential Manager returned an invalid credential".to_string()
        })?;
        String::from_utf8(bytes)
            .map_err(|error| format!("Stored credential is not valid UTF-8: {error}"))
    }
}
pub fn encrypt_backup(
    source: &Path,
    dest: &Path,
    password: &str,
    decrypt: bool,
) -> Result<(), String> {
    if password.len() < 8 {
        return Err("Use a backup password of at least 8 characters".into());
    }
    let staged = if decrypt {
        let folder = dest.parent().filter(|p| !p.as_os_str().is_empty()).unwrap_or(Path::new("."));
        Some(tempfile::tempdir_in(folder).map_err(|e| e.to_string())?)
    } else {
        None
    };
    let output = staged.as_ref().map_or_else(|| dest.to_owned(), |dir| dir.path().join("restore.sqlite"));
    let mut c = Command::new("openssl");
    c.args(["enc", "-aes-256-cbc", "-pbkdf2", "-iter", "200000", "-salt"]);
    if decrypt {
        c.arg("-d");
    }
    let o = c
        .arg("-in")
        .arg(source)
        .arg("-out")
        .arg(&output)
        .args(["-pass", "env:SHOPLEDGER_ENCRYPTION_SECRET"])
        .env("SHOPLEDGER_ENCRYPTION_SECRET", password)
        .output()
        .map_err(|e| format!("Backup encryption is unavailable: {e}"))?;
    if o.status.success() {
        if decrypt {
            // CBC padding alone does not establish that the password or backup is correct.
            crate::data::Store::read_backup(&output)
                .map_err(|_| "Decrypted file is not a valid ShopLedger backup. Check the password and file.")?;
            std::fs::rename(&output, dest).map_err(|e| e.to_string())?;
        }
        Ok(())
    } else {
        Err("Backup encryption/decryption failed. Check the password and file.".into())
    }
}
pub fn export_accountant(d: &Data, f: &str, t: &str, folder: &Path) -> Result<PathBuf, String> {
    export(d, folder)?;
    fn write_csv(path: &Path, headers: &[&str], rows: &[Vec<String>]) -> Result<(), String> {
        let mut csv = String::new();
        let quote = |value: &str| format!("\"{}\"", value.replace('"', "\"\""));
        csv.push_str(&headers.iter().map(|value| quote(value)).collect::<Vec<_>>().join(","));
        csv.push('\r');
        csv.push('\n');
        for row in rows {
            csv.push_str(&row.iter().map(|value| quote(value)).collect::<Vec<_>>().join(","));
            csv.push('\r');
            csv.push('\n');
        }
        std::fs::write(path, csv).map_err(|error| error.to_string())
    }
    write_csv(
        &folder.join("profit-and-loss.csv"),
        &["Measure", "Amount", "From", "To"],
        &[
            vec!["Revenue".into(), d.revenue(f, t).to_string(), f.into(), t.into()],
            vec!["Costs".into(), d.costs(f, t).to_string(), f.into(), t.into()],
            vec!["Net profit".into(), (d.revenue(f, t) - d.costs(f, t)).to_string(), f.into(), t.into()],
        ],
    )?;
    let balances = d.trial_balance("0000", t);
    let balance_rows = balances.iter().map(|(account, kind, balance)| {
        vec![account.clone(), kind.clone(), balance.to_string()]
    }).collect::<Vec<_>>();
    write_csv(&folder.join("balance-sheet.csv"), &["Account", "Type", "Balance"], &balance_rows)?;
    let (operating, investing, financing) = d.cash_flow(f, t);
    write_csv(
        &folder.join("cash-flow.csv"),
        &["Movement", "Amount", "From", "To"],
        &[
            vec!["Operating".into(), operating.to_string(), f.into(), t.into()],
            vec!["Investing".into(), investing.to_string(), f.into(), t.into()],
            vec!["Financing".into(), financing.to_string(), f.into(), t.into()],
        ],
    )?;
    let journal_rows = d.journal.iter().filter(|entry| entry.date.as_str() >= f && entry.date.as_str() <= t).flat_map(|entry| {
        entry.splits.iter().map(|(account, amount)| vec![
            entry.date.clone(), entry.reference.clone(), entry.journal.clone(), entry.memo.clone(),
            account.clone(), amount.to_string(),
        ])
    }).collect::<Vec<_>>();
    write_csv(
        &folder.join("journal.csv"),
        &["Date", "Reference", "Journal", "Memo", "Account", "Amount cents"],
        &journal_rows,
    )?;
    let reconciliation_rows = d.ops.reconciliations.iter()
        .filter(|reconciliation| reconciliation.date.as_str() >= f && reconciliation.date.as_str() <= t)
        .map(|reconciliation| vec![
            reconciliation.account.clone(), reconciliation.date.clone(),
            reconciliation.opening.to_string(), reconciliation.closing.to_string(),
            reconciliation.entries.len().to_string(), reconciliation.reversed.to_string(),
            reconciliation.reversal_reason.clone(),
        ])
        .collect::<Vec<_>>();
    write_csv(
        &folder.join("bank-reconciliations.csv"),
        &["Account", "Statement date", "Opening cents", "Closing cents", "Cleared entries", "Reversed", "Reason"],
        &reconciliation_rows,
    )?;
    let receivable_rows = d.invoices.iter()
        .filter(|invoice| invoice.status == "Posted")
        .map(|invoice| vec![
            invoice.number.clone(), invoice.date.clone(), d.customer(invoice.customer),
            d.vehicle_name(invoice), d.balance(invoice).to_string(), d.status(invoice),
        ])
        .collect::<Vec<_>>();
    write_csv(
        &folder.join("accounts-receivable-aging.csv"),
        &["Invoice", "Date", "Customer", "Vehicle", "Balance cents", "Status"],
        &receivable_rows,
    )?;
    let payable_rows = d.expenses.iter()
        .filter(|expense| !expense.voided)
        .map(|expense| vec![
            format!("EXP-{}", expense.id), expense.date.clone(), expense.vendor.clone(),
            expense.due.clone(), d.bill_balance(expense).to_string(),
        ])
        .collect::<Vec<_>>();
    write_csv(
        &folder.join("accounts-payable-aging.csv"),
        &["Bill", "Date", "Supplier", "Due", "Balance cents"],
        &payable_rows,
    )?;
    let payroll_rows = d.ops.wages.iter()
        .filter(|record| d.journal.iter().any(|entry| entry.reference == record.reference && entry.date.as_str() >= f && entry.date.as_str() <= t))
        .map(|record| vec![record.employee.clone(), record.payroll_reference.clone(),
            record.gross.to_string(), record.bonus.to_string(), record.net.to_string()])
        .collect::<Vec<_>>();
    write_csv(
        &folder.join("payroll.csv"),
        &["Employee", "Payroll run", "Gross cents", "Bonus cents", "Net cents"],
        &payroll_rows,
    )?;
    let asset_rows = d.ops.assets.iter().map(|asset| vec![
        asset.name.clone(), asset.date.clone(), asset.cost.to_string(), asset.residual.to_string(),
        asset.months.to_string(), asset.posted_months.len().to_string(),
    ]).collect::<Vec<_>>();
    write_csv(
        &folder.join("fixed-assets.csv"),
        &["Asset", "Acquired", "Cost cents", "Residual cents", "Useful life months", "Periods posted"],
        &asset_rows,
    )?;
    let mut text = String::from("Account,Type,Debit cents,Credit cents\r\n");
    let mut lines = vec![
        d.settings.shop.clone(),
        format!("Accountant package · {f} to {t}"),
        String::new(),
        format!("Revenue: {}", money(d.revenue(f, t))),
        format!("Expenses: {}", money(d.costs(f, t))),
        format!("Net profit: {}", money(d.revenue(f, t) - d.costs(f, t))),
        String::new(),
        "TRIAL BALANCE".into(),
    ];
    for (a, k, n) in d.trial_balance("0000", t) {
        text.push_str(&format!(
            "\"{}\",\"{}\",{},{}\r\n",
            a.replace('"', "\"\""),
            k,
            n.max(0),
            (-n).max(0)
        ));
        lines.push(format!("{:<38} {:>16}", a, money(n)));
    }
    std::fs::write(folder.join("trial-balance.csv"), text).map_err(|e| e.to_string())?;
    let tax = d.tax_summary(f, t);
    write_csv(
        &folder.join("hst-working-paper.csv"),
        &["CRA line", "Description", "Amount cents"],
        &[
            vec![String::from("101"), String::from("Sales and other revenue"), tax.revenue.to_string()],
            vec![String::from("103"), String::from("HST collected or collectible"), tax.hst.to_string()],
            vec![String::from("104"), String::from("Adjustments added"), tax.added.to_string()],
            vec![String::from("106"), String::from("Input tax credits"), tax.itc.to_string()],
            vec![String::from("107"), String::from("Adjustments deducted"), tax.deducted.to_string()],
            vec![String::from("109"), String::from("Net tax"), tax.net.to_string()],
        ],
    )?;
    lines.extend([
        String::new(),
        "HST WORKING PAPER · before other credits".into(),
        format!("101 Revenue: {}", money(tax.revenue)),
        format!("103 HST: {}", money(tax.hst)),
        format!("104 Additions: {}", money(tax.added)),
        format!("106 ITCs: {}", money(tax.itc)),
        format!("107 Deductions: {}", money(tax.deducted)),
        format!("109 Net tax: {}", money(tax.net)),
    ]);
    let (op, inv, fin) = d.cash_flow(f, t);
    lines.extend([
        String::new(),
        format!("Operating cash movement: {}", money(op)),
        format!("Investing cash movement: {}", money(inv)),
        format!("Financing cash movement: {}", money(fin)),
    ]);
    let p = folder.join("accountant-summary.pdf");
    pdf::write_pages(&p, &lines)?;
    Ok(p)
}

pub struct SharedViewer {
    pub data: Arc<Mutex<Data>>,
    pub token: String,
    pub port: u16,
    stop: Arc<AtomicBool>,
}
impl Drop for SharedViewer {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
    }
}
pub fn html_escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#39;")
}
impl SharedViewer {
    pub fn start(data: Data, port: u16, folder: PathBuf) -> Result<Self, String> {
        let listener = TcpListener::bind(("0.0.0.0", port))
            .map_err(|e| format!("Cannot open local companion port: {e}"))?;
        listener.set_nonblocking(true).map_err(|e| e.to_string())?;
        let mut bytes = [0u8; 24];
        #[cfg(unix)]
        {
            std::fs::File::open("/dev/urandom")
                .and_then(|mut f| f.read_exact(&mut bytes))
                .map_err(|e| e.to_string())?;
        }
        #[cfg(not(unix))]
        {
            let o = Command::new("openssl")
                .args(["rand", "24"])
                .output()
                .map_err(|e| e.to_string())?;
            if !o.status.success() || o.stdout.len() < 24 {
                return Err("Cannot create an access key".into());
            }
            bytes.copy_from_slice(&o.stdout[..24]);
        }
        let token = bytes.iter().map(|b| format!("{b:02x}")).collect::<String>();
        let shared = Arc::new(Mutex::new(data));
        let thread_data = shared.clone();
        let stop = Arc::new(AtomicBool::new(false));
        let stopped = stop.clone();
        let key = token.clone();
        std::thread::spawn(move || {
            while !stopped.load(Ordering::Relaxed) {
                match listener.accept() {
                    Ok((mut stream, _)) => {
                        let _ = stream.set_read_timeout(Some(std::time::Duration::from_secs(2)));
                        let _ = stream.set_write_timeout(Some(std::time::Duration::from_secs(2)));
                        let mut buf = [0u8; 16384];
                        let Ok(n) = stream.read(&mut buf) else {
                            continue;
                        };
                        let request = String::from_utf8_lossy(&buf[..n]);
                        let mut parts = request.lines().next().unwrap_or("").split_whitespace();
                        let method = parts.next().unwrap_or("");
                        let target = parts.next().unwrap_or("");
                        let path = target.split('?').next().unwrap_or("/");
                        let valid = target
                            .split('?')
                            .nth(1)
                            .map(|q| q.split('&').any(|p| p == format!("key={key}")))
                            .unwrap_or(false);
                        let (content_type, body, status) = if !valid {
                            (
                                "text/plain",
                                b"This local companion requires the access link from ShopLedger."
                                    .to_vec(),
                                "401 Unauthorized",
                            )
                        } else if method != "GET" {
                            ("text/plain",b"This companion is read-only. Enter transactions in the desktop app.".to_vec(),"405 Method Not Allowed")
                        } else if let Ok(d) = thread_data.lock() {
                            if let Some(id) = path
                                .strip_prefix("/invoice/")
                                .and_then(|s| s.parse::<u64>().ok())
                            {
                                if let Some(i) = d.invoices.iter().find(|i| i.id == id) {
                                    let p = folder.join(format!("shared-{}.pdf", i.id));
                                    match pdf::invoice(&d, i, &p)
                                        .and_then(|_| std::fs::read(p).map_err(|e| e.to_string()))
                                    {
                                        Ok(bytes) => ("application/pdf", bytes, "200 OK"),
                                        Err(e) => (
                                            "text/plain",
                                            e.into_bytes(),
                                            "500 Internal Server Error",
                                        ),
                                    }
                                } else {
                                    ("text/plain", b"Invoice not found".to_vec(), "404 Not Found")
                                }
                            } else {
                                (
                                    "text/html; charset=utf-8",
                                    shared_html(&d, &key).into_bytes(),
                                    "200 OK",
                                )
                            }
                        } else {
                            (
                                "text/plain",
                                b"Company temporarily unavailable".to_vec(),
                                "503 Unavailable",
                            )
                        };
                        let header=format!("HTTP/1.1 {status}\r\nContent-Type: {content_type}\r\nContent-Length: {}\r\nCache-Control: no-store\r\nX-Content-Type-Options: nosniff\r\nReferrer-Policy: no-referrer\r\nConnection: close\r\n\r\n",body.len());
                        let _ = stream.write_all(header.as_bytes());
                        let _ = stream.write_all(&body);
                    }
                    Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                        std::thread::sleep(std::time::Duration::from_millis(60))
                    }
                    Err(_) => break,
                }
            }
        });
        Ok(Self {
            data: shared,
            token,
            port,
            stop,
        })
    }
}
pub fn local_address() -> String {
    if let Ok(out) = Command::new("hostname").arg("-I").output() {
        if let Some(ip) = String::from_utf8_lossy(&out.stdout)
            .split_whitespace()
            .find(|s| !s.contains(':'))
        {
            return ip.into();
        }
    }
    "127.0.0.1".into()
}
fn shared_html(d: &Data, key: &str) -> String {
    let mut s=format!("<!doctype html><html><meta name='viewport' content='width=device-width,initial-scale=1'><title>{}</title><style>body{{font:16px system-ui;background:#f6f7f3;color:#1e332f;max-width:1000px;margin:30px auto;padding:20px}}section{{background:white;padding:20px;border:1px solid #e3e8e0;border-radius:12px;margin:15px 0}}a{{color:#23684f}}td,th{{padding:12px;text-align:left;border-bottom:1px solid #eee}}table{{width:100%}}small{{color:#728079}}</style><h1>{}</h1><small>Private local companion · read-only · enter transactions in the desktop app</small>",html_escape(&d.settings.shop),html_escape(&d.settings.shop));
    let outstanding = d
        .customers
        .iter()
        .map(|c| d.customer_due(c.id))
        .sum::<i64>();
    s.push_str(&format!("<section><h2>Outstanding: {}</h2><p>{} customers · {} invoices</p></section><section><h2>Invoices & service history</h2><table><tr><th>Invoice</th><th>Customer / vehicle</th><th>Total</th><th>Balance</th></tr>",money(outstanding),d.customers.len(),d.invoices.len()));
    for i in d.invoices.iter().rev().take(200) {
        s.push_str(&format!("<tr><td><a href='/invoice/{}?key={}'>{}</a><br><small>{}</small></td><td>{}<br><small>{}</small></td><td>{}</td><td>{}</td></tr>",i.id,key,html_escape(&i.number),html_escape(&i.date),html_escape(&d.customer(i.customer)),html_escape(&d.vehicle_name(i)),money(i.total()),money(d.balance(i))));
    }
    s.push_str("</table></section><section><h2>Customers & vehicles</h2>");
    for c in &d.customers {
        s.push_str(&format!(
            "<h3>{}</h3><p>{} · {}</p>",
            html_escape(&c.name),
            html_escape(&c.phone),
            html_escape(&c.email)
        ));
        for v in &c.vehicles {
            s.push_str(&format!(
                "<p>{} · {} · {} km</p>",
                html_escape(&v.name),
                html_escape(&v.plate),
                html_escape(&v.mileage)
            ));
        }
    }
    s.push_str("</section></html>");
    s
}
