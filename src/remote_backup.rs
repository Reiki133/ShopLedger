use crate::data::Store;
use argon2::Argon2;
use chacha20poly1305::{aead::AeadInPlace, KeyInit, XChaCha20Poly1305};
use std::{
    fs,
    io::{Read, Write},
    path::Path,
};
use zeroize::Zeroizing;

const MAGIC: &[u8; 8] = b"SLBAK001";
const HEADER: usize = 48;
pub(crate) const LIMIT: usize = 64 * 1024 * 1024;

pub(crate) fn valid_password(password: &str) -> bool {
    (12..=1024).contains(&password.len()) && !password.contains(['\n', '\r', '\0'])
}

fn cipher(password: &str, salt: &[u8]) -> Result<XChaCha20Poly1305, String> {
    if !valid_password(password) {
        return Err("Use a backup password of 12 to 1024 bytes, without line breaks".into());
    }
    let mut key = Zeroizing::new([0; 32]);
    Argon2::new(
        argon2::Algorithm::Argon2id,
        argon2::Version::V0x13,
        argon2::Params::new(65536, 3, 1, Some(32)).map_err(|e| e.to_string())?,
    )
    .hash_password_into(password.as_bytes(), salt, key.as_mut())
    .map_err(|e| e.to_string())?;
    Ok(XChaCha20Poly1305::new((&*key).into()))
}

pub(crate) fn receipt_name(name: &str) -> bool {
    // Attachment names are app-generated. Keep the archive portable and reject paths.
    name.len() <= 180
        && name
            .as_bytes()
            .first()
            .is_some_and(u8::is_ascii_alphanumeric)
        && name
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"-_.".contains(&b))
        && ["png", "jpg", "jpeg"].iter().any(|ext| {
            name.rsplit_once('.')
                .is_some_and(|(_, e)| e.eq_ignore_ascii_case(ext))
        })
        && !matches!(
            name.split('.')
                .next()
                .unwrap_or_default()
                .to_ascii_uppercase()
                .as_str(),
            "CON"
                | "PRN"
                | "AUX"
                | "NUL"
                | "COM1"
                | "COM2"
                | "COM3"
                | "COM4"
                | "COM5"
                | "COM6"
                | "COM7"
                | "COM8"
                | "COM9"
                | "LPT1"
                | "LPT2"
                | "LPT3"
                | "LPT4"
                | "LPT5"
                | "LPT6"
                | "LPT7"
                | "LPT8"
                | "LPT9"
        )
}

fn append(payload: &mut Vec<u8>, name: &str, path: &Path) -> Result<(), String> {
    let remaining = LIMIT
        .checked_sub(HEADER + 16 + payload.len() + 8 + name.len())
        .ok_or("Backup exceeds the 64 MiB remote download limit")?;
    let mut file = fs::File::open(path).map_err(|e| e.to_string())?;
    let size = file.metadata().map_err(|e| e.to_string())?.len();
    if size > remaining as u64 {
        return Err("Backup exceeds the 64 MiB remote download limit".into());
    }
    payload.extend_from_slice(&(name.len() as u32).to_le_bytes());
    payload.extend_from_slice(&(size as u32).to_le_bytes());
    payload.extend_from_slice(name.as_bytes());
    let start = payload.len();
    (&mut file)
        .take(size + 1)
        .read_to_end(payload)
        .map_err(|e| e.to_string())?;
    if payload.len() - start != size as usize {
        return Err("Backup file changed during packaging".into());
    }
    Ok(())
}

pub(crate) fn pack(database: &Path, password: &str) -> Result<Vec<u8>, String> {
    let mut bytes = Zeroizing::new(Vec::new());
    append(&mut bytes, "books.sqlite", database)?;
    let receipts = database.with_extension("receipts");
    if receipts.is_dir() {
        for entry in fs::read_dir(receipts).map_err(|e| e.to_string())? {
            let entry = entry.map_err(|e| e.to_string())?;
            let name = entry.file_name();
            let name = name
                .to_str()
                .filter(|name| receipt_name(name))
                .ok_or("Unsupported receipt filename in backup")?;
            if !entry.file_type().map_err(|e| e.to_string())?.is_file() {
                return Err("Expected a regular receipt file".into());
            }
            append(&mut bytes, name, &entry.path())?;
        }
    }
    let mut header = [0; HEADER];
    header[..8].copy_from_slice(MAGIC);
    getrandom::fill(&mut header[8..]).map_err(|e| e.to_string())?;
    cipher(password, &header[8..24])?
        .encrypt_in_place((&header[24..]).into(), &header, &mut *bytes)
        .map_err(|_| "Could not encrypt backup")?;
    let mut result = header.to_vec();
    result.extend_from_slice(&bytes);
    Ok(result)
}

pub(crate) fn unpack(input: &Path, destination: &Path, password: &str) -> Result<(), String> {
    let mut encrypted = Zeroizing::new(Vec::new());
    fs::File::open(input)
        .map_err(|e| e.to_string())?
        .take((LIMIT + 1) as u64)
        .read_to_end(&mut encrypted)
        .map_err(|e| e.to_string())?;
    if !(HEADER + 16..=LIMIT).contains(&encrypted.len()) || &encrypted[..8] != MAGIC {
        return Err("Not a supported ShopLedger backup".into());
    }
    let header: [u8; HEADER] = encrypted[..HEADER].try_into().unwrap();
    let mut bytes = Zeroizing::new(encrypted.split_off(HEADER));
    cipher(password, &header[8..24])?
        .decrypt_in_place((&header[24..]).into(), &header, &mut *bytes)
        .map_err(|_| "Incorrect backup password or damaged archive")?;
    recover_into(destination, |books, receipts| {
        let mut rest = bytes.as_slice();
        let mut first = true;
        while !rest.is_empty() {
            let (lengths, tail) = rest.split_at_checked(8).ok_or("Incomplete backup entry")?;
            let name_len = u32::from_le_bytes(lengths[..4].try_into().unwrap()) as usize;
            let size = u32::from_le_bytes(lengths[4..].try_into().unwrap()) as usize;
            let (name, tail) = tail
                .split_at_checked(name_len)
                .ok_or("Incomplete backup filename")?;
            let (content, tail) = tail
                .split_at_checked(size)
                .ok_or("Incomplete backup file")?;
            let name = std::str::from_utf8(name).map_err(|_| "Invalid backup filename")?;
            let path = if first && name == "books.sqlite" {
                books.to_owned()
            } else if !first && receipt_name(name) {
                receipts.join(name)
            } else {
                return Err("Unexpected file in backup".into());
            };
            fs::File::create_new(path)
                .and_then(|mut file| file.write_all(content))
                .map_err(|e| e.to_string())?;
            first = false;
            rest = tail;
        }
        Ok(())
    })
}

fn restore_point_name(name: &str) -> bool {
    name.strip_prefix("shopledger-")
        .and_then(|name| name.strip_suffix(".sqlite"))
        .is_some_and(|stamp| {
            !stamp.is_empty()
                && stamp.len() <= 40
                && stamp
                    .bytes()
                    .all(|byte| byte.is_ascii_digit() || byte == b'-')
        })
}

pub(crate) fn list_restore_points(state: &Path) -> Result<Vec<String>, String> {
    use crate::remote_invites::private_directory;
    private_directory(state, false)?;
    let points = state.join("restore-points");
    match fs::symlink_metadata(&points) {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        _ => private_directory(&points, false)?,
    }
    let mut names = Vec::new();
    for entry in fs::read_dir(points).map_err(|e| e.to_string())? {
        let entry = entry.map_err(|e| e.to_string())?;
        if let Ok(name) = entry.file_name().into_string() {
            if restore_point_name(&name) && entry.file_type().map_err(|e| e.to_string())?.is_file()
            {
                names.push(name);
            }
        }
    }
    names.sort_unstable_by(|a, b| b.cmp(a));
    Ok(names)
}

pub(crate) fn recover_restore_point(
    state: &Path,
    name: &str,
    destination: &Path,
) -> Result<(), String> {
    use crate::remote_invites::private_directory;
    if !restore_point_name(name) {
        return Err("Enter a ShopLedger restore point filename, not a path".into());
    }
    private_directory(state, false)?;
    let points = state.join("restore-points");
    private_directory(&points, false)?;
    let source = points.join(name);
    if !fs::symlink_metadata(&source).is_ok_and(|info| info.is_file()) {
        return Err("Restore point is not a regular file".into());
    }
    recover_into(destination, |books, receipts| {
        fs::copy(&source, books).map_err(|e| e.to_string())?;
        let directory = source.with_extension("receipts");
        match fs::symlink_metadata(&directory) {
            Ok(info) if info.is_dir() => {
                for entry in fs::read_dir(directory).map_err(|e| e.to_string())? {
                    let entry = entry.map_err(|e| e.to_string())?;
                    let name = entry.file_name();
                    if !name.to_str().is_some_and(receipt_name)
                        || !entry.file_type().is_ok_and(|kind| kind.is_file())
                    {
                        return Err("Invalid receipt file in restore point".into());
                    }
                    fs::copy(entry.path(), receipts.join(name)).map_err(|e| e.to_string())?;
                }
            }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
            _ => return Err("Invalid receipt directory in restore point".into()),
        }
        Ok(())
    })
}

fn recover_into(
    destination: &Path,
    populate: impl FnOnce(&Path, &Path) -> Result<(), String>,
) -> Result<(), String> {
    let mut builder = fs::DirBuilder::new();
    #[cfg(unix)]
    {
        use std::os::unix::fs::DirBuilderExt;
        builder.mode(0o700);
    }
    builder
        .create(destination)
        .map_err(|e| format!("Cannot create new recovery directory: {e}"))?;
    let result = (|| {
        let books = destination.join("books.sqlite");
        let receipts = destination.join("receipts");
        builder.create(&receipts).map_err(|e| e.to_string())?;
        populate(&books, &receipts)?;
        verify_snapshot(&books, &receipts)
    })();
    if result.is_err() {
        let _ = fs::remove_dir_all(destination);
    }
    result
}

pub(crate) fn verify_snapshot(books: &Path, receipts: &Path) -> Result<(), String> {
    let restored = Store::read_backup(books)?;
    if receipts.is_dir() {
        for entry in fs::read_dir(receipts).map_err(|e| e.to_string())? {
            let entry = entry.map_err(|e| e.to_string())?;
            if !entry.file_name().to_str().is_some_and(receipt_name)
                || !entry.file_type().is_ok_and(|kind| kind.is_file())
            {
                return Err("Invalid receipt file in snapshot".into());
            }
        }
    }
    for attachment in &restored.ops.attachments {
        if !receipt_name(&attachment.file)
            || !fs::symlink_metadata(receipts.join(&attachment.file))
                .is_ok_and(|info| info.is_file())
        {
            return Err(
                "A receipt referenced by the company is missing from the recovery files".into(),
            );
        }
    }
    Ok(())
}

pub(crate) fn run(args: &[String]) -> Result<(), String> {
    let [input, destination] = args else {
        return Err("Usage: shopledger remote-backup-unpack <backup.slbackup> <new-directory> (password on stdin)".into());
    };
    let mut password = Zeroizing::new(String::new());
    std::io::stdin()
        .take(1027)
        .read_to_string(&mut password)
        .map_err(|e| e.to_string())?;
    unpack(
        Path::new(input),
        Path::new(destination),
        password.trim_end_matches(['\n', '\r']),
    )?;
    println!("Backup verified and unpacked to {destination}. The live company was not changed.");
    Ok(())
}
