use chrono::{DateTime, TimeDelta, Utc};
use ed25519_dalek::{Signature, VerifyingKey};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{
    fs::{self, DirBuilder, OpenOptions},
    io::{Read, Write},
    net::Ipv4Addr,
    path::Path,
};
use subtle::ConstantTimeEq;
use url::Url;

const LIFETIME: TimeDelta = TimeDelta::hours(48);
const USAGE: &str = "Usage:\n  shopledger remote-invite issue <state-dir> <https-server-url> <device-name>\n  shopledger remote-invite list <state-dir>\n  shopledger remote-invite cancel <state-dir> <invitation-id>\n  shopledger remote-invite enroll <state-dir>  (signed request on stdin; host only)\n  shopledger remote-invite revoke <state-dir> <device-id>";

#[derive(Serialize, Deserialize)]
struct Invitation<'a> {
    version: u8,
    server: &'a str,
    id: &'a str,
    secret: String,
}

#[derive(Serialize, Deserialize)]
struct PendingInvitation {
    server: String,
    device: String,
    secret_hash: String,
    expires_at: DateTime<Utc>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct EnrollmentRequest {
    pub(crate) id: String,
    secret: String,
    public_key: String,
    signature: String,
}

#[derive(Serialize, Deserialize)]
struct Device {
    server: String,
    device: String,
    public_key: String,
    enrolled_at: DateTime<Utc>,
    revoked: bool,
}

pub fn run(args: &[String]) -> Result<(), String> {
    match args {
        [action, state, server, device] if action == "issue" => {
            let (id, payload, expires_at) = issue(Path::new(state), server, device, Utc::now())?;
            eprintln!("Invitation ID: {id}\nExpires: {expires_at} (UTC)\nKeep the invitation private. It is printed once.");
            println!("{payload}");
        }
        [action, state, id] if action == "cancel" => {
            cancel(Path::new(state), id)?;
            println!("Canceled invitation {id}");
        }
        [action, state] if action == "list" => {
            let rows = inventory(Path::new(state), Utc::now())?;
            println!(
                "{}",
                serde_json::to_string_pretty(&rows).map_err(|e| e.to_string())?
            );
        }
        [action, state] if action == "enroll" => {
            let mut input = Vec::new();
            std::io::stdin()
                .take(4097)
                .read_to_end(&mut input)
                .map_err(|e| e.to_string())?;
            if input.len() > 4096 {
                return Err("Enrollment request is too large".into());
            }
            let request: EnrollmentRequest =
                serde_json::from_slice(&input).map_err(|_| "Invalid signed enrollment request")?;
            enroll(Path::new(state), &request, Utc::now())?;
            println!("Enrolled device {}", request.id);
        }
        [action, state, id] if action == "revoke" => {
            revoke(Path::new(state), id)?;
            println!("Revoked device {id}");
        }
        [flag] if flag == "--help" || flag == "-h" => println!("{USAGE}"),
        _ => return Err(USAGE.into()),
    }
    Ok(())
}

#[derive(Serialize)]
pub(crate) struct InventoryRow {
    pub(crate) id: String,
    pub(crate) label: String,
    pub(crate) status: &'static str,
    pub(crate) expires_at: Option<DateTime<Utc>>,
}

pub(crate) fn inventory(state: &Path, now: DateTime<Utc>) -> Result<Vec<InventoryRow>, String> {
    private_directory(state, false)?;
    let _lock = registry_lock(state)?;
    let mut rows = Vec::new();
    for entry in fs::read_dir(state).map_err(|e| e.to_string())? {
        let entry = entry.map_err(|e| e.to_string())?;
        let name = entry.file_name();
        let Some(id) = name.to_str().and_then(|name| name.strip_suffix(".json")) else {
            continue;
        };
        if checked_id(id).is_err() || !entry.file_type().map_err(|e| e.to_string())?.is_file() {
            continue;
        }
        let bytes = fs::read(entry.path()).map_err(|e| e.to_string())?;
        let (label, status, expires_at) =
            if let Ok(device) = serde_json::from_slice::<Device>(&bytes) {
                (
                    device.device,
                    if device.revoked {
                        "revoked"
                    } else {
                        "enrolled"
                    },
                    None,
                )
            } else if let Ok(invite) = serde_json::from_slice::<PendingInvitation>(&bytes) {
                (
                    invite.device,
                    if now >= invite.expires_at {
                        "expired"
                    } else {
                        "pending"
                    },
                    Some(invite.expires_at),
                )
            } else {
                return Err(format!("Invalid registry record {id}"));
            };
        rows.push(InventoryRow {
            id: id.to_owned(),
            label,
            status,
            expires_at,
        });
    }
    rows.sort_unstable_by(|a, b| a.id.cmp(&b.id));
    Ok(rows)
}

pub(crate) fn private_directory(path: &Path, create: bool) -> Result<(), String> {
    if create && !path.exists() {
        let mut builder = DirBuilder::new();
        builder.recursive(false);
        #[cfg(unix)]
        {
            use std::os::unix::fs::DirBuilderExt;
            builder.mode(0o700);
        }
        builder
            .create(path)
            .map_err(|e| format!("Cannot create invitation directory: {e}"))?;
    }
    let metadata =
        fs::symlink_metadata(path).map_err(|e| format!("Cannot read invitation directory: {e}"))?;
    if !metadata.is_dir() {
        return Err("Invitation state must be a directory, not a link or file".into());
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        if metadata.permissions().mode() & 0o077 != 0 {
            return Err(
                "Invitation directory must not allow group or public access (use mode 0700)".into(),
            );
        }
    }
    Ok(())
}

pub(crate) fn issue(
    state: &Path,
    server: &str,
    device: &str,
    now: DateTime<Utc>,
) -> Result<(String, String, DateTime<Utc>), String> {
    let server = Url::parse(server).map_err(|_| "Enter a valid HTTPS server address")?;
    if server.scheme() != "https"
        || !server.has_host()
        || !server.username().is_empty()
        || server.password().is_some()
        || server.query().is_some()
        || server.fragment().is_some()
        || server.path() != "/"
    {
        return Err("Use an HTTPS server origin without a path, login, query or fragment".into());
    }
    let device = device.trim();
    if device.is_empty() || device.len() > 100 || device.chars().any(char::is_control) {
        return Err(
            "Enter a device name between 1 and 100 bytes without control characters".into(),
        );
    }

    let mut random = zeroize::Zeroizing::new([0_u8; 48]);
    getrandom::fill(random.as_mut()).map_err(|e| format!("Could not generate an invitation: {e}"))?;
    let id = hex(&random[..16]);
    let secret = &random[16..];
    let expires_at = now + LIFETIME;
    let pending = PendingInvitation {
        server: server.to_string(),
        device: device.into(),
        secret_hash: sha256(secret),
        expires_at,
    };
    let payload = serde_json::to_string(&Invitation {
        version: 1,
        id: &id,
        server: server.as_str(),
        secret: hex(secret),
    })
    .map_err(|e| e.to_string())?;
    let bytes = serde_json::to_vec(&pending).map_err(|e| e.to_string())?;

    private_directory(state, true)?;
    let _lock = registry_lock(state)?;
    let path = state.join(format!("{id}.json"));
    let mut options = OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    let mut file = options
        .open(&path)
        .map_err(|e| format!("Cannot save invitation: {e}"))?;
    let result = file.write_all(&bytes).and_then(|()| file.sync_all());
    drop(file);
    if let Err(e) = result {
        let _ = fs::remove_file(&path);
        return Err(format!("Cannot save invitation: {e}"));
    }
    Ok((id, payload, expires_at))
}

/// The copy-and-paste secret: invitation ID and secret only, with no server
/// address baked in. The device supplies the address and port itself.
pub(crate) fn pairing_secret(invitation: &str) -> Result<String, String> {
    let invite: Invitation<'_> = serde_json::from_str(invitation)
        .map_err(|_| "Could not format pairing secret")?;
    Ok(format!("{}-{}", invite.id, invite.secret))
}

/// The QR payload: everything a device needs to autofill its address, port,
/// secret and certificate pin in one scan.
pub(crate) fn pairing_qr(
    invitation: &str,
    ip: Ipv4Addr,
    port: u16,
    pin: &str,
    outside: bool,
) -> Result<String, String> {
    let invite: Invitation<'_> = serde_json::from_str(invitation)
        .map_err(|_| "Could not format pairing QR code")?;
    let mode = if outside { "direct" } else { "lan" };
    Ok(format!(
        "shopledger-pair-v1|{mode}|{ip}|{port}|{}|{}|{pin}",
        invite.id, invite.secret
    ))
}

pub(crate) fn cancel(state: &Path, id: &str) -> Result<(), String> {
    let id = checked_id(id)?;
    private_directory(state, false)?;
    let _lock = registry_lock(state)?;
    let path = state.join(format!("{id}.json"));
    pending_at(&path)?;
    fs::remove_file(path).map_err(|e| format!("Cannot cancel invitation: {e}"))
}

pub(crate) fn checked_id(id: &str) -> Result<&str, String> {
    decode_hex::<16>(id).ok_or("Enter the 32-character invitation or device ID")?;
    Ok(id)
}

pub(crate) fn decode_hex<const N: usize>(text: &str) -> Option<[u8; N]> {
    if text.len() != N * 2 || !text.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f')) {
        return None;
    }
    let mut bytes = [0; N];
    for (index, byte) in bytes.iter_mut().enumerate() {
        *byte = u8::from_str_radix(&text[index * 2..index * 2 + 2], 16).ok()?;
    }
    Some(bytes)
}

pub(crate) fn registry_lock(state: &Path) -> Result<fs::File, String> {
    let file = OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(false)
        .open(state.join("registry.lock"))
        .map_err(|e| format!("Cannot open device registry lock: {e}"))?;
    file.lock()
        .map_err(|e| format!("Cannot lock device registry: {e}"))?;
    Ok(file)
}

fn pending_at(path: &Path) -> Result<PendingInvitation, String> {
    fs::read(path)
        .ok()
        .and_then(|bytes| serde_json::from_slice(&bytes).ok())
        .ok_or_else(|| "Invitation is unavailable".into())
}

fn enrollment_message(server: &str, request: &EnrollmentRequest) -> String {
    format!(
        "shopledger-enrollment-v1\n{server}\n{}\n{}\n{}",
        request.id, request.secret, request.public_key
    )
}

pub(crate) fn enroll(
    state: &Path,
    request: &EnrollmentRequest,
    now: DateTime<Utc>,
) -> Result<(), String> {
    enroll_if(state, request, now, || true)
}

pub(crate) fn enroll_if(
    state: &Path,
    request: &EnrollmentRequest,
    now: DateTime<Utc>,
    authorized: impl FnOnce() -> bool,
) -> Result<(), String> {
    let id = checked_id(&request.id)?;
    let invalid = "Invalid, expired, or already used invitation or device proof";
    let secret = decode_hex::<32>(&request.secret).ok_or(invalid)?;
    let public = decode_hex::<32>(&request.public_key).ok_or(invalid)?;
    let key = VerifyingKey::from_bytes(&public).map_err(|_| invalid)?;
    let signature = Signature::from_bytes(&decode_hex::<64>(&request.signature).ok_or(invalid)?);
    let hash = sha256(&secret);
    private_directory(state, false)?;
    let _lock = registry_lock(state)?;
    if !authorized() {
        return Err(invalid.into());
    }
    let path = state.join(format!("{id}.json"));
    let pending = pending_at(&path).map_err(|_| invalid)?;
    if now >= pending.expires_at
        || !bool::from(hash.as_bytes().ct_eq(pending.secret_hash.as_bytes()))
    {
        return Err(invalid.into());
    }
    key.verify_strict(
        enrollment_message(&pending.server, request).as_bytes(),
        &signature,
    )
    .map_err(|_| invalid)?;
    replace_with_device(
        &path,
        &Device {
            server: pending.server,
            device: pending.device,
            public_key: request.public_key.clone(),
            enrolled_at: now,
            revoked: false,
        },
    )
}

pub(crate) fn revoke(state: &Path, id: &str) -> Result<(), String> {
    let id = checked_id(id)?;
    private_directory(state, false)?;
    let _lock = registry_lock(state)?;
    let path = state.join(format!("{id}.json"));
    let mut device: Device = fs::read(&path)
        .ok()
        .and_then(|bytes| serde_json::from_slice(&bytes).ok())
        .ok_or("Enrolled device not found")?;
    device.revoked = true;
    replace_with_device(&path, &device)
}

fn replace_with_device(path: &Path, device: &Device) -> Result<(), String> {
    atomic_registry_write(
        path,
        &serde_json::to_vec(device).map_err(|e| e.to_string())?,
    )
}

pub(crate) fn active_device(state: &Path, id: &str) -> Option<(String, VerifyingKey)> {
    let id = checked_id(id).ok()?;
    let device: Device =
        serde_json::from_slice(&fs::read(state.join(format!("{id}.json"))).ok()?).ok()?;
    if device.revoked {
        return None;
    }
    let key = VerifyingKey::from_bytes(&decode_hex(&device.public_key)?).ok()?;
    Some((device.server, key))
}

pub(crate) fn atomic_registry_write(path: &Path, bytes: &[u8]) -> Result<(), String> {
    let staged = path.with_extension("pending-write");
    // Every registry writer holds the lock, including cancellation.
    match fs::remove_file(&staged) {
        Ok(()) => {}
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
        Err(e) => return Err(e.to_string()),
    }
    let mut options = OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    let mut file = options.open(&staged).map_err(|e| e.to_string())?;
    let result = file.write_all(bytes).and_then(|()| file.sync_all());
    drop(file);
    let result = result.and_then(|()| fs::rename(&staged, path));
    if let Err(e) = result {
        let _ = fs::remove_file(&staged);
        return Err(format!("Cannot update device registry: {e}"));
    }
    #[cfg(unix)]
    fs::File::open(path.parent().ok_or("Missing registry directory")?)
        .and_then(|directory| directory.sync_all())
        .map_err(|e| e.to_string())?;
    Ok(())
}

pub(crate) fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

fn sha256(secret: &[u8]) -> String {
    hex(&Sha256::digest(secret))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn issues_private_hashed_invitation_with_expiration_and_can_cancel() {
        let now = Utc::now();
        let dir = std::env::temp_dir().join(format!(
            "shopledger-invite-{}-{}",
            std::process::id(),
            now.timestamp_nanos_opt().unwrap()
        ));
        assert!(issue(&dir, "http://books.example.com", "Home", now).is_err());
        assert!(!dir.exists());
        let (id, payload, expires) =
            issue(&dir, "https://books.example.com", " Home Laptop ", now).unwrap();
        let path = dir.join(format!("{id}.json"));
        let raw = fs::read_to_string(&path).unwrap();
        let invite: serde_json::Value = serde_json::from_str(&payload).unwrap();
        let secret = invite["secret"].as_str().unwrap();
        assert_eq!(secret.len(), 64);
        assert!(!raw.contains(secret));
        let record: PendingInvitation = serde_json::from_str(&raw).unwrap();
        let bytes = (0..64)
            .step_by(2)
            .map(|i| u8::from_str_radix(&secret[i..i + 2], 16).unwrap())
            .collect::<Vec<_>>();
        assert_eq!(record.secret_hash, sha256(&bytes));
        assert_eq!(record.expires_at, now + LIFETIME);
        assert_eq!(record.expires_at, expires);
        assert_eq!(record.device, "Home Laptop");
        assert_eq!(record.server, invite["server"].as_str().unwrap());
        assert_eq!(pairing_secret(&payload).unwrap(), format!("{id}-{secret}"));
        assert_eq!(
            pairing_qr(&payload, Ipv4Addr::new(192, 168, 1, 20), 8765, "ab".repeat(32).as_str(), false).unwrap(),
            format!("shopledger-pair-v1|lan|192.168.1.20|8765|{id}|{secret}|{}", "ab".repeat(32))
        );
        assert!(pairing_qr(&payload, Ipv4Addr::new(8, 8, 8, 8), 443, "pin", true)
            .unwrap()
            .starts_with("shopledger-pair-v1|direct|8.8.8.8|443|"));
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            assert_eq!(dir.metadata().unwrap().permissions().mode() & 0o777, 0o700);
            assert_eq!(path.metadata().unwrap().permissions().mode() & 0o777, 0o600);
        }
        assert!(cancel(&dir, "../invalid").is_err());
        cancel(&dir, &id).unwrap();
        assert!(!path.exists());
        assert!(cancel(&dir, &id).is_err());
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn enrollment_is_signed_expiring_single_use_and_revocable() {
        use ed25519_dalek::{Signer, SigningKey};

        let now = Utc::now();
        let dir = std::env::temp_dir().join(format!(
            "shopledger-enroll-{}-{}",
            std::process::id(),
            now.timestamp_nanos_opt().unwrap()
        ));
        let (id, payload, expiry) =
            issue(&dir, "https://books.example.com", "Home laptop", now).unwrap();
        let invite: serde_json::Value = serde_json::from_str(&payload).unwrap();
        let origin = invite["server"].as_str().unwrap();
        let key = SigningKey::from_bytes(&[17; 32]);
        let mut request = EnrollmentRequest {
            id: id.clone(),
            secret: invite["secret"].as_str().unwrap().into(),
            public_key: hex(key.verifying_key().as_bytes()),
            signature: hex(&[0; 64]),
        };
        assert!(enroll(&dir, &request, now).is_err());
        request.signature = hex(&key
            .sign(enrollment_message("https://other.example.com/", &request).as_bytes())
            .to_bytes());
        assert!(enroll(&dir, &request, now).is_err());
        request.signature = hex(&key
            .sign(enrollment_message(origin, &request).as_bytes())
            .to_bytes());
        assert!(enroll(&dir, &request, expiry).is_err());

        let (a, b) = std::thread::scope(|scope| {
            let a = scope.spawn(|| enroll(&dir, &request, now));
            let b = scope.spawn(|| enroll(&dir, &request, now));
            (a.join().unwrap(), b.join().unwrap())
        });
        assert_ne!(a.is_ok(), b.is_ok());
        assert!(cancel(&dir, &id).is_err());
        let path = dir.join(format!("{id}.json"));
        let raw = fs::read_to_string(&path).unwrap();
        assert!(!raw.contains(&request.secret));
        let device: Device = serde_json::from_str(&raw).unwrap();
        assert!(!device.revoked);
        assert_eq!(device.public_key, request.public_key);
        revoke(&dir, &id).unwrap();
        let listed = serde_json::to_value(inventory(&dir, now).unwrap()).unwrap();
        assert_eq!(
            listed,
            serde_json::json!([{
                "id": id, "label": "Home laptop", "status": "revoked", "expires_at": null
            }])
        );
        let device: Device = serde_json::from_slice(&fs::read(path).unwrap()).unwrap();
        assert!(device.revoked);
        assert!(enroll(&dir, &request, now).is_err());
        fs::remove_dir_all(dir).unwrap();
    }
}
