use crate::{
    data::{date_valid, Customer, Data, Expense, Invoice, Line, Store, Vehicle},
    ops::PurchaseLine,
    remote_backup, remote_invites as registry,
};
use argon2::{password_hash::SaltString, Argon2, PasswordHash, PasswordHasher, PasswordVerifier};
use axum::{
    extract::{DefaultBodyLimit, Request, State},
    http::{header, HeaderMap, HeaderValue, StatusCode},
    middleware::{self, Next},
    response::Response,
    routing::{get, post},
    Json, Router,
};
use ed25519_dalek::Signature;
use hyper_util::{
    rt::{TokioIo, TokioTimer},
    service::TowerToHyperService,
};
use rustls::pki_types::{pem::PemObject, CertificateDer, PrivateKeyDer};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{
    collections::{HashMap, VecDeque},
    fs,
    io::{Read, Write},
    net::{Ipv4Addr, SocketAddrV4},
    path::{Path, PathBuf},
    sync::{Arc, Mutex},
    time::{Duration, Instant},
};
use tokio_rustls::{rustls, TlsAcceptor};

const CHALLENGE_TTL: Duration = Duration::from_secs(60);
const SESSION_IDLE: Duration = Duration::from_secs(30 * 60);
const SESSION_MAX: Duration = Duration::from_secs(8 * 60 * 60);
const USAGE: &str = "Usage:\n  shopledger remote-host set-password <state-dir> <username>  (password on stdin)\n  shopledger remote-host serve-local <state-dir> <port> [company.sqlite] [options]\n  shopledger remote-host serve-https <state-dir> <port> <cert-chain.pem> <private-key.pem> [company.sqlite] [options]\n  shopledger remote-host recover-point <state-dir> <restore-point-filename> <new-directory>\nReplace serve-local or serve-https with check-local or check-https to validate without listening.\nOptions: --allow-payments --allow-backups --allow-bills --allow-invoices --allow-corrections\nBoth listeners bind to 127.0.0.1. Use an HTTPS reverse proxy or tunnel for access from another computer.";

#[derive(Serialize, Deserialize)]
struct Credentials {
    username: String,
    hash: String,
}

#[derive(Clone)]
struct Host {
    directory: Arc<PathBuf>,
    auth: Arc<Mutex<Auth>>,
    company: Option<Arc<PathBuf>>,
    allow_payments: bool,
    allow_backups: bool,
    allow_bills: bool,
    allow_invoices: bool,
    allow_corrections: bool,
    writes: Arc<Mutex<()>>,
}

#[derive(Serialize, Deserialize)]
pub(crate) struct CompanyOverview {
    #[serde(default)]
    pub(crate) mobile_workspaces: bool,
    #[serde(default)]
    pub(crate) bills: Vec<BillSummary>,
    pub(crate) name: String,
    pub(crate) documents: Vec<DocumentSummary>,
    #[serde(default)]
    pub(crate) allow_payments: bool,
    #[serde(default)]
    pub(crate) allow_backups: bool,
    pub(crate) bill_options: Option<BillOptions>,
    pub(crate) invoice_options: Option<InvoiceOptions>,
}

#[derive(Serialize, Deserialize)]
pub(crate) struct BillSummary {
    #[serde(default)]
    pub(crate) id: u64,
    pub(crate) number: String,
    pub(crate) supplier: String,
    pub(crate) memo: String,
    pub(crate) date: String,
    pub(crate) due: String,
    pub(crate) total: i64,
    pub(crate) balance: i64,
    pub(crate) voided: bool,
}

#[derive(Serialize, Deserialize)]
pub(crate) struct BillDetail {
    pub(crate) receipts: Vec<ReceiptSummary>,
    pub(crate) can_attach_receipt: bool,
    pub(crate) receipt_count: usize,
    pub(crate) payment_account: Option<String>,
    pub(crate) payment_count: usize,
    pub(crate) summary: BillSummary,
    pub(crate) net: i64,
    pub(crate) hst: i64,
    pub(crate) lines: Vec<BillLine>,
    pub(crate) remaining_lines: usize,
}

#[derive(Serialize, Deserialize)]
pub(crate) struct ReceiptSummary {
    pub(crate) name: String,
    pub(crate) label: String,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct RecordBillPayment {
    pub(crate) expected_balance: i64,
    pub(crate) expected_payment_count: usize,
    pub(crate) account: String,
    pub(crate) amount: i64,
    pub(crate) date: String,
}

#[derive(Serialize, Deserialize)]
pub(crate) struct BillLine {
    pub(crate) description: String,
    pub(crate) account: String,
    pub(crate) net: i64,
    pub(crate) hst: i64,
    pub(crate) claimable: i64,
}

#[derive(Serialize, Deserialize)]
pub(crate) struct InvoiceOptions {
    pub(crate) next: u64,
    pub(crate) vehicles: Vec<VehicleOption>,
}

#[derive(Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct NewCustomer {
    pub(crate) expected_next: u64,
    pub(crate) name: String,
    pub(crate) phone: String,
    pub(crate) email: String,
    pub(crate) vehicle: String,
    pub(crate) plate: String,
}

#[derive(Serialize, Deserialize)]
pub(crate) struct VehicleOption {
    pub(crate) customer: u64,
    pub(crate) index: usize,
    pub(crate) label: String,
    pub(crate) fingerprint: String,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct InvoiceInput {
    #[serde(default)]
    pub(crate) draft: bool,
    #[serde(default)]
    pub(crate) estimate: bool,
    pub(crate) expected_next: u64,
    pub(crate) customer: u64,
    pub(crate) vehicle: usize,
    pub(crate) fingerprint: String,
    pub(crate) date: String,
    pub(crate) due: String,
    pub(crate) lines: Vec<InvoiceInputLine>,
}

pub(crate) const INVOICE_CATEGORIES: [&str; 3] = ["Labour", "Parts", "Fees"];

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct InvoiceInputLine {
    pub(crate) description: String,
    pub(crate) category: String,
    pub(crate) quantity: i64,
    pub(crate) unit_price: i64,
    pub(crate) taxable: bool,
}

#[derive(Serialize, Deserialize)]
pub(crate) struct BillOptions {
    pub(crate) next: u64,
    pub(crate) accounts: Vec<String>,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct RecordBill {
    pub(crate) expected_next: u64,
    pub(crate) vendor: String,
    pub(crate) date: String,
    pub(crate) due: String,
    pub(crate) lines: Vec<RecordBillLine>,
}

pub(crate) const BILL_LINE_LIMIT: usize = 6;
pub(crate) const BILL_NET_LIMIT: i64 = 100_000_000_000;

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct RecordBillLine {
    pub(crate) description: String,
    pub(crate) account: String,
    pub(crate) net: i64,
    pub(crate) hst: i64,
    pub(crate) claimable: i64,
}

#[derive(Serialize, Deserialize)]
pub(crate) struct DocumentSummary {
    #[serde(default)]
    pub(crate) id: u64,
    pub(crate) number: String,
    pub(crate) date: String,
    pub(crate) customer: String,
    pub(crate) status: String,
    pub(crate) total: i64,
    pub(crate) due: Option<i64>,
    #[serde(default)]
    pub(crate) payment_count: usize,
}

#[derive(Serialize, Deserialize)]
pub(crate) struct DocumentSearchResults {
    pub(crate) documents: Vec<DocumentSummary>,
    pub(crate) has_more: bool,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct DocumentSearch {
    query: String,
}

impl DocumentSearch {
    fn normalized(&self) -> Result<String, StatusCode> {
        let query = self.query.trim();
        if query.is_empty() || query.len() > 160 || query.chars().any(char::is_control) {
            return Err(StatusCode::UNPROCESSABLE_ENTITY);
        }
        Ok(query.to_lowercase())
    }
}

#[derive(Serialize, Deserialize)]
pub(crate) struct BillSearchResults {
    pub(crate) bills: Vec<BillSummary>,
    pub(crate) has_more: bool,
}

#[derive(Serialize, Deserialize)]
pub(crate) struct DocumentDetail {
    pub(crate) draft_token: Option<String>,
    pub(crate) correction_token: Option<String>,
    pub(crate) valid_until: Option<String>,
    pub(crate) conversion_token: Option<String>,
    pub(crate) id: u64,
    pub(crate) number: String,
    pub(crate) customer: String,
    pub(crate) vehicle: String,
    pub(crate) date: String,
    pub(crate) due_date: String,
    pub(crate) status: String,
    pub(crate) lines: Vec<DocumentLine>,
    pub(crate) remaining_lines: usize,
    pub(crate) subtotal: i64,
    pub(crate) discount: i64,
    pub(crate) tax: i64,
    pub(crate) total: i64,
    pub(crate) balance: Option<i64>,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct ConvertEstimate {
    pub(crate) fingerprint: String,
    pub(crate) date: String,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct EditDraftLine {
    pub(crate) fingerprint: String,
    pub(crate) date: String,
    pub(crate) index: usize,
    pub(crate) description: String,
    pub(crate) quantity: i64,
    pub(crate) price: i64,
    pub(crate) taxable: bool,
    // A category is supplied only when appending a new line.
    pub(crate) append_category: Option<String>,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct CorrectPrice {
    pub(crate) fingerprint: String,
    pub(crate) line: usize,
    pub(crate) price: i64,
    pub(crate) date: String,
    pub(crate) reason: String,
}

#[derive(Serialize, Deserialize)]
pub(crate) struct DocumentLine {
    pub(crate) description: String,
    pub(crate) quantity: i64,
    pub(crate) price: i64,
    pub(crate) amount: i64,
    pub(crate) taxable: bool,
}

pub(crate) const PAYMENT_METHODS: [&str; 5] =
    ["Cash", "Cheque", "Credit card", "Debit", "E-transfer"];

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct RecordPayment {
    pub(crate) invoice: u64,
    pub(crate) expected_due: i64,
    pub(crate) expected_payment_count: usize,
    pub(crate) amount: i64,
    pub(crate) method: String,
    pub(crate) date: String,
    pub(crate) reference: String,
}

#[derive(Default)]
struct Auth {
    challenges: HashMap<String, (String, Instant)>,
    sessions: HashMap<[u8; 32], Session>,
    attempts: VecDeque<Instant>,
    checking_password: bool,
}

struct Session {
    device: String,
    credentials: [u8; 32],
    created: Instant,
    last_used: Instant,
}

#[derive(Deserialize)]
struct DeviceId {
    device: String,
}

#[derive(Deserialize)]
struct Login {
    device: String,
    challenge: String,
    signature: String,
    username: String,
    password: String,
}

#[derive(Deserialize)]
struct Enrollment {
    request: registry::EnrollmentRequest,
    username: String,
    password: String,
}

#[derive(Serialize)]
struct Challenge {
    challenge: String,
}

#[derive(Serialize)]
struct Token {
    token: String,
}

pub fn run(args: &[String]) -> Result<(), String> {
    match args {
        [cmd, directory, username] if cmd == "set-password" => {
            let mut password = zeroize::Zeroizing::new(String::new());
            std::io::stdin()
                .take(1027)
                .read_to_string(&mut password)
                .map_err(|e| e.to_string())?;
            if password.len() > 1026 {
                return Err("Password exceeds the input limit".into());
            }
            let password = password.strip_suffix('\n').unwrap_or(&password);
            set_password(
                Path::new(directory),
                username,
                password.strip_suffix('\r').unwrap_or(password),
            )?;
            println!("Remote password saved. Existing sessions can no longer be used.");
        }
        [cmd, directory, port, rest @ ..]
            if matches!(
                cmd.as_str(),
                "serve-local" | "serve-https" | "check-local" | "check-https"
            ) =>
        {
            let (tls, rest) = if cmd.ends_with("-https") {
                let [chain, key, rest @ ..] = rest else {
                    return Err(USAGE.into());
                };
                (Some(load_tls(Path::new(chain), Path::new(key))?), rest)
            } else {
                (None, rest)
            };
            let port = port
                .parse::<u16>()
                .ok()
                .filter(|port| *port > 0)
                .ok_or("Enter a valid port")?;
            let mut host = Host::open(directory.into())?;
            for flag in rest.iter().skip(1) {
                match flag.as_str() {
                    "--allow-payments" if !host.allow_payments => host.allow_payments = true,
                    "--allow-backups" if !host.allow_backups => host.allow_backups = true,
                    "--allow-bills" if !host.allow_bills => host.allow_bills = true,
                    "--allow-invoices" if !host.allow_invoices => host.allow_invoices = true,
                    "--allow-corrections" if !host.allow_corrections => {
                        host.allow_corrections = true
                    }
                    _ => return Err(USAGE.into()),
                }
            }
            if let Some(path) = rest.first() {
                if path.starts_with("--") {
                    return Err(
                        "Specify the company SQLite file before enabling company options".into(),
                    );
                }
                let path =
                    fs::canonicalize(path).map_err(|e| format!("Cannot locate company: {e}"))?;
                Store::read_backup(&path).map_err(|e| format!("Cannot read company: {e}"))?;
                host.company = Some(Arc::new(path));
            }
            if cmd.starts_with("check-") {
                println!("Host configuration validated for 127.0.0.1:{port}. No listener started.");
                return Ok(());
            }
            tokio::runtime::Builder::new_current_thread()
                .enable_all()
                .build()
                .map_err(|e| e.to_string())?
                .block_on(async {
                    let addr = SocketAddrV4::new(Ipv4Addr::LOCALHOST, port);
                    let listener = tokio::net::TcpListener::bind(addr)
                        .await
                        .map_err(|e| e.to_string())?;
                    eprintln!(
                        "ShopLedger {} listening on {addr}. Company access: {}.",
                        if tls.is_some() {
                            "HTTPS"
                        } else {
                            "HTTP (local proxy only)"
                        },
                        if host.allow_payments
                            || host.allow_bills
                            || host.allow_invoices
                            || host.allow_corrections
                        {
                            "selected write operations enabled"
                        } else if host.company.is_some() {
                            "read-only"
                        } else {
                            "disabled"
                        }
                    );
                    if let Some(tls) = tls {
                        serve_https(listener, router(host), tls).await
                    } else {
                        axum::serve(listener, router(host))
                            .await
                            .map_err(|e| e.to_string())
                    }
                })?;
        }
        [cmd, directory] if cmd == "list-points" => {
            let names = remote_backup::list_restore_points(Path::new(directory))?;
            if names.is_empty() {
                println!("No restore points found.");
            }
            for name in names {
                println!("{name}");
            }
        }
        [cmd, directory, filename, destination] if cmd == "recover-point" => {
            let destination = Path::new(destination);
            remote_backup::recover_restore_point(Path::new(directory), filename, destination)?;
            println!(
                "Recovered company: {}",
                destination.join("books.sqlite").display()
            );
            println!("Live books unchanged. Stop the old host, verify the recovered company, then start the host with this database path to switch to it.");
        }
        [flag] if flag == "--help" || flag == "-h" => {
            println!("{USAGE}\n  shopledger remote-host list-points <state-dir>")
        }
        _ => return Err(USAGE.into()),
    }
    Ok(())
}

pub(crate) fn load_tls(chain: &Path, key: &Path) -> Result<TlsAcceptor, String> {
    load_tls_versions(chain, key, &[&rustls::version::TLS13])
}

fn load_tls_versions(chain: &Path, key: &Path, versions: &[&'static rustls::SupportedProtocolVersion]) -> Result<TlsAcceptor, String> {
    let chain = CertificateDer::pem_file_iter(chain)
        .and_then(|certs| certs.collect::<Result<Vec<_>, _>>())
        .map_err(|e| format!("Cannot read the TLS certificate chain: {e}"))?;
    let key = PrivateKeyDer::from_pem_file(key)
        .map_err(|e| format!("Cannot read the TLS private key: {e}"))?;
    #[allow(deprecated)] // Use the same ring provider as the desktop transport.
    let provider = Arc::new(rustls::crypto::ring::default_provider());
    let config = rustls::ServerConfig::builder_with_provider(provider)
        .with_protocol_versions(versions)
        .map_err(|e| format!("Cannot configure TLS: {e}"))?
        .with_no_client_auth()
        .with_single_cert(chain, key)
        .map_err(|e| format!("Invalid TLS certificate or key: {e}"))?;
    Ok(TlsAcceptor::from(Arc::new(config)))
}

pub(crate) async fn serve_https(
    listener: tokio::net::TcpListener,
    app: Router,
    tls: TlsAcceptor,
) -> Result<(), String> {
    let slots = Arc::new(tokio::sync::Semaphore::new(32));
    loop {
        let slot = slots
            .clone()
            .acquire_owned()
            .await
            .map_err(|e| e.to_string())?;
        let (socket, _) = listener.accept().await.map_err(|e| e.to_string())?;
        let tls = tls.clone();
        let service = TowerToHyperService::new(app.clone());
        tokio::spawn(async move {
            let _slot = slot;
            if let Ok(Ok(stream)) =
                tokio::time::timeout(Duration::from_secs(10), tls.accept(socket)).await
            {
                let mut http = hyper::server::conn::http1::Builder::new();
                http.timer(TokioTimer::new())
                    .header_read_timeout(Duration::from_secs(10))
                    .keep_alive(false)
                    .max_buf_size(16 * 1024);
                // Bound slow body uploads and abandoned downloads as well as handshakes.
                let _ = tokio::time::timeout(
                    Duration::from_secs(240),
                    http.serve_connection(TokioIo::new(stream), service),
                )
                .await;
            }
        });
    }
}

pub(crate) fn set_password(directory: &Path, username: &str, password: &str) -> Result<(), String> {
    if username.is_empty()
        || username.len() > 64
        || !username
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"._-".contains(&b))
    {
        return Err(
            "Use a username with 1 to 64 letters, numbers, dots, underscores or dashes".into(),
        );
    }
    if !(12..=1024).contains(&password.len()) || password.contains(['\n', '\r', '\0']) {
        return Err("Use a password between 12 and 1024 bytes, without line breaks".into());
    }
    let salt = SaltString::encode_b64(&random::<16>()?).map_err(|e| e.to_string())?;
    let hash = Argon2::default()
        .hash_password(password.as_bytes(), &salt)
        .map_err(|e| e.to_string())?
        .to_string();
    let bytes = serde_json::to_vec(&Credentials {
        username: username.into(),
        hash,
    })
    .map_err(|e| e.to_string())?;
    registry::private_directory(directory, true)?;
    let _lock = registry::registry_lock(directory)?;
    registry::atomic_registry_write(&directory.join("credentials.json"), &bytes)
}

pub(crate) struct DesktopHost {
    pub(crate) addr: std::net::SocketAddr,
    pub(crate) pin: Option<String>,
    stop: Option<tokio::sync::oneshot::Sender<()>>,
    worker: Option<std::thread::JoinHandle<Result<(), String>>>,
}

impl DesktopHost {
    pub(crate) fn start(state: &Path, company: &Path, port: u16) -> Result<Self, String> {
        Self::bind(state, company, Ipv4Addr::LOCALHOST, port, None)
    }

    pub(crate) fn start_lan(state: &Path, company: &Path, ip: Ipv4Addr, port: u16) -> Result<Self, String> {
        if !ip.is_private() { return Err("Enter the shop computer's private IPv4 address (for example, 192.168.1.20).".into()); }
        Host::open(state.into())?;
        let (tls, pin) = lan_certificate(state, ip)?;
        Self::bind(state, company, ip, port, Some((tls, pin)))
    }

    fn bind(state: &Path, company: &Path, ip: Ipv4Addr, port: u16, tls: Option<(TlsAcceptor, String)>) -> Result<Self, String> {
        let mut host = Host::open(state.into())?;
        let company = fs::canonicalize(company).map_err(|e| format!("Cannot locate company: {e}"))?;
        Store::read_backup(&company).map_err(|e| format!("Cannot read company: {e}"))?;
        // The desktop holds an editable copy of the books. Do not enable a second writer.
        host.company = Some(Arc::new(company));
        let addr = SocketAddrV4::new(ip, port);
        let listener = std::net::TcpListener::bind(addr)
            .map_err(|e| format!("Cannot listen on {addr}: {e}"))?;
        let addr = listener.local_addr().map_err(|e| e.to_string())?;
        listener.set_nonblocking(true).map_err(|e| e.to_string())?;
        let runtime = tokio::runtime::Builder::new_current_thread().enable_all()
            .build().map_err(|e| e.to_string())?;
        let listener = {
            let _runtime = runtime.enter();
            tokio::net::TcpListener::from_std(listener).map_err(|e| e.to_string())?
        };
        let (stop, stopped) = tokio::sync::oneshot::channel();
        let pin = tls.as_ref().map(|(_, pin)| pin.clone());
        let worker = std::thread::Builder::new().name("shopledger-host".into()).spawn(move || {
            let result = runtime.block_on(async {
                tokio::select! {
                    _ = stopped => Ok(()),
                    result = async {
                        let app = router(host);
                        if let Some((tls, _)) = tls { serve_https(listener, app, tls).await }
                        else { axum::serve(listener, app).await.map_err(|e| e.to_string()) }
                    } => result,
                }
            });
            runtime.shutdown_timeout(Duration::from_secs(1));
            result
        }).map_err(|e| e.to_string())?;
        Ok(Self { addr, pin, stop: Some(stop), worker: Some(worker) })
    }

    pub(crate) fn finished(&self) -> bool {
        self.worker.as_ref().is_some_and(|worker| worker.is_finished())
    }

    pub(crate) fn stop(&mut self) -> Result<(), String> {
        if let Some(stop) = self.stop.take() { let _ = stop.send(()); }
        if let Some(worker) = self.worker.take() {
            worker.join().map_err(|_| "Remote host stopped unexpectedly")??;
        }
        Ok(())
    }
}

fn lan_certificate(state: &Path, ip: Ipv4Addr) -> Result<(TlsAcceptor, String), String> {
    let _lock = registry::registry_lock(state)?;
    let directory = state.join(format!("lan-{ip}"));
    if !directory.exists() {
        let temp = tempfile::tempdir_in(state).map_err(|e| e.to_string())?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            fs::set_permissions(temp.path(), fs::Permissions::from_mode(0o700))
                .map_err(|e| e.to_string())?;
        }
        // Publish the key and certificate together so a failed start cannot leave a half-pair.
        let status = std::process::Command::new("openssl").current_dir(temp.path())
            .args(["req", "-x509", "-newkey", "ec", "-pkeyopt", "ec_paramgen_curve:P-256", "-nodes",
                "-days", "1825", "-subj", "/CN=ShopLedger LAN", "-addext", &format!("subjectAltName=IP:{ip}"),
                "-addext", "basicConstraints=critical,CA:FALSE", "-keyout", "key.pem", "-out", "cert.pem"])
            .output().map_err(|e| format!("Cannot start OpenSSL to create the LAN certificate: {e}"))?;
        if !status.status.success() { return Err("OpenSSL could not create the LAN certificate.".into()); }
        fs::rename(temp.path(), &directory).map_err(|e| e.to_string())?;
    }
    registry::private_directory(&directory, false)?;
    let cert = directory.join("cert.pem");
    let der = CertificateDer::from_pem_file(&cert).map_err(|e| format!("Cannot read LAN certificate: {e}"))?;
    Ok((load_tls_versions(&cert, &directory.join("key.pem"), &[&rustls::version::TLS13, &rustls::version::TLS12])?, registry::hex(&Sha256::digest(&der))))
}

impl Drop for DesktopHost {
    fn drop(&mut self) { let _ = self.stop(); }
}

fn random<const N: usize>() -> Result<[u8; N], String> {
    let mut bytes = [0; N];
    getrandom::fill(&mut bytes).map_err(|e| e.to_string())?;
    Ok(bytes)
}

impl Host {
    fn writes_enabled(&self) -> bool {
        self.allow_payments || self.allow_bills || self.allow_invoices || self.allow_corrections
    }

    fn restore_point(&self, store: &Store) -> Result<(), StatusCode> {
        let points = self.directory.join("restore-points");
        let unavailable = StatusCode::SERVICE_UNAVAILABLE;
        registry::private_directory(&points, true).map_err(|_| unavailable)?;
        store
            .checked_backup_in(&points, remote_backup::verify_snapshot)
            .map(|_| ())
            .map_err(|_| unavailable)
    }

    fn open(directory: PathBuf) -> Result<Self, String> {
        registry::private_directory(&directory, false)?;
        let host = Self {
            directory: Arc::new(directory),
            auth: Arc::new(Mutex::new(Auth::default())),
            company: None,
            allow_payments: false,
            allow_backups: false,
            allow_bills: false,
            allow_invoices: false,
            allow_corrections: false,
            writes: Arc::new(Mutex::new(())),
        };
        let (credentials, _) = host
            .credentials()
            .map_err(|_| "Set a remote password on the host before starting the service")?;
        let hash = PasswordHash::new(&credentials.hash)
            .map_err(|_| "Invalid host password record; reset the remote password")?;
        if hash.algorithm.as_str() != "argon2id" || hash.salt.is_none() || hash.hash.is_none() {
            return Err("Invalid host password record; reset the remote password".into());
        }
        Ok(host)
    }

    fn credentials(&self) -> Result<(Credentials, [u8; 32]), StatusCode> {
        let bytes = fs::read(self.directory.join("credentials.json"))
            .map_err(|_| StatusCode::SERVICE_UNAVAILABLE)?;
        let identity = Sha256::digest(&bytes).into();
        let credentials =
            serde_json::from_slice(&bytes).map_err(|_| StatusCode::SERVICE_UNAVAILABLE)?;
        Ok((credentials, identity))
    }

    async fn check_password(
        &self,
        username: String,
        password: String,
    ) -> Result<[u8; 32], StatusCode> {
        if username.len() > 64 || password.len() > 1024 {
            return Err(StatusCode::UNAUTHORIZED);
        }
        let now = Instant::now();
        {
            let mut auth = self
                .auth
                .lock()
                .map_err(|_| StatusCode::SERVICE_UNAVAILABLE)?;
            auth.attempts
                .retain(|time| now.duration_since(*time) < Duration::from_secs(60));
            if auth.checking_password || auth.attempts.len() >= 20 {
                return Err(StatusCode::TOO_MANY_REQUESTS);
            }
            auth.attempts.push_back(now);
            auth.checking_password = true;
        }
        let host = self.clone();
        tokio::task::spawn_blocking(move || {
            struct Release(Host);
            impl Drop for Release {
                fn drop(&mut self) {
                    if let Ok(mut auth) = self.0.auth.lock() {
                        auth.checking_password = false;
                    }
                }
            }
            let _release = Release(host.clone());
            let (credentials, identity) = host.credentials()?;
            let parsed = PasswordHash::new(&credentials.hash)
                .map_err(|_| StatusCode::SERVICE_UNAVAILABLE)?;
            if Argon2::default()
                .verify_password(password.as_bytes(), &parsed)
                .is_err()
                || credentials.username != username
            {
                return Err(StatusCode::UNAUTHORIZED);
            }
            Ok(identity)
        })
        .await
        .map_err(|_| StatusCode::SERVICE_UNAVAILABLE)?
    }

    fn authorize(&self, headers: &HeaderMap, logout: bool) -> Result<(), StatusCode> {
        let token = headers
            .get(header::AUTHORIZATION)
            .and_then(|value| value.to_str().ok())
            .and_then(|value| value.strip_prefix("Bearer "))
            .and_then(registry::decode_hex::<32>)
            .ok_or(StatusCode::UNAUTHORIZED)?;
        let token: [u8; 32] = Sha256::digest(token).into();
        let now = Instant::now();
        // All registry mutations are atomic; each request observes revocation independently of its session.
        let (_, credentials) = self.credentials()?;
        let mut auth = self
            .auth
            .lock()
            .map_err(|_| StatusCode::SERVICE_UNAVAILABLE)?;
        auth.sessions
            .retain(|_, session| session.valid(now) && session.credentials == credentials);
        let session = auth
            .sessions
            .get_mut(&token)
            .ok_or(StatusCode::UNAUTHORIZED)?;
        if registry::active_device(&self.directory, &session.device).is_none() {
            auth.sessions.remove(&token);
            return Err(StatusCode::UNAUTHORIZED);
        }
        session.last_used = now;
        if logout {
            auth.sessions.remove(&token);
        }
        Ok(())
    }
}

impl Session {
    fn valid(&self, now: Instant) -> bool {
        now.duration_since(self.created) < SESSION_MAX
            && now.duration_since(self.last_used) < SESSION_IDLE
    }
}

fn router(host: Host) -> Router {
    Router::new()
        .route("/v1/auth/enroll", post(enroll))
        .route("/v1/auth/challenge", post(challenge))
        .route("/v1/auth/login", post(login))
        .route("/v1/auth/session", get(session).delete(logout))
        .route("/v1/company/overview", get(company_overview))
        .route("/v1/company/workspaces/{kind}", post(mobile_workspace))
        .route("/v1/company/documents/search", post(search_documents))
        .route("/v1/company/profit-loss/{from}/{to}", get(profit_loss))
        .route("/v1/company/documents/{id}", get(document_detail))
        .route("/v1/company/documents/{id}/pdf", get(document_pdf))
        .route("/v1/company/documents/{id}/convert", post(convert_estimate))
        .route("/v1/company/documents/{id}/post-draft", post(post_draft))
        .route(
            "/v1/company/documents/{id}/draft-line",
            post(edit_draft_line),
        )
        .route(
            "/v1/company/documents/{id}/draft-line/{index}/remove",
            post(remove_draft_line),
        )
        .route(
            "/v1/company/documents/{id}/correct-price",
            post(correct_price),
        )
        .route("/v1/company/payments", post(record_payment))
        .route("/v1/company/bills", post(record_bill))
        .route("/v1/company/bills/search", post(search_bills))
        .route("/v1/company/bills/{id}", get(bill_detail))
        .route("/v1/company/bills/{id}/payments", post(record_bill_payment))
        .route(
            "/v1/company/bills/{id}/receipts/{name}",
            get(download_receipt),
        )
        .route("/v1/company/invoices", post(record_invoice))
        .route("/v1/company/customers", post(create_customer))
        .route("/v1/company/backup", post(download_backup))
        .layer(DefaultBodyLimit::max(4096))
        .route("/v1/company/bills/{id}/receipts", post(upload_receipt))
        .layer(middleware::from_fn(no_store))
        .with_state(host)
}

#[cfg(test)]
pub(crate) fn tls_fixture_router(directory: &Path, origin: &str) -> (Router, String) {
    let state = directory.join("private");
    let path = directory.join("fixture.sqlite");
    set_password(&state, "owner", "tls-fixture-password").unwrap();
    let (_, invite, _) =
        registry::issue(&state, origin, "TLS test device", chrono::Utc::now()).unwrap();
    let mut data = Data::demo();
    data.settings.shop = "Synthetic HTTPS company".into();
    let template = data.invoices[0].clone();
    for index in 0..55 {
        let mut invoice = template.clone();
        invoice.id = data.id();
        invoice.number = format!("EST-FIXTURE-{:04}", index + 1);
        invoice.date = if index == 0 {
            "1999-01-01"
        } else {
            "2000-01-01"
        }
        .into();
        invoice.status = "Draft".into();
        data.invoices.push(invoice);
    }
    let template = data.expenses[0].clone();
    for index in 0..55 {
        let mut bill = template.clone();
        bill.id = data.id();
        bill.vendor = "Fixture archive supplier".into();
        bill.memo = format!("Archive charge {:04}", index + 1);
        data.expenses.push(bill);
    }
    Store::open(path.clone()).unwrap().save(&data).unwrap();
    let mut host = Host::open(state).unwrap();
    host.company = Some(Arc::new(path));
    host.allow_invoices = true;
    host.allow_corrections = true;
    host.allow_bills = true;
    host.allow_payments = true;
    host.allow_backups = true;
    (router(host), invite)
}

pub(crate) const PDF_LIMIT: u64 = 16 * 1024 * 1024;

async fn document_pdf(
    State(host): State<Host>,
    headers: HeaderMap,
    axum::extract::Path(id): axum::extract::Path<u64>,
) -> Result<([(axum::http::HeaderName, &'static str); 1], Vec<u8>), StatusCode> {
    host.authorize(&headers, false)?;
    let path = host.company.clone().ok_or(StatusCode::NOT_FOUND)?;
    let worker = host.clone();
    let bytes = tokio::task::spawn_blocking(move || {
        let _slot = worker.writes.try_lock().map_err(|_| StatusCode::CONFLICT)?;
        let unavailable = StatusCode::SERVICE_UNAVAILABLE;
        let data = Store::read_backup(&path).map_err(|_| unavailable)?;
        let invoice = data
            .invoices
            .iter()
            .find(|invoice| invoice.id == id)
            .ok_or(StatusCode::NOT_FOUND)?;
        let workspace = tempfile::tempdir_in(worker.directory.as_ref()).map_err(|_| unavailable)?;
        let path = workspace.path().join("document.pdf");
        crate::pdf::invoice(&data, invoice, &path).map_err(|_| unavailable)?;
        let mut bytes = Vec::new();
        fs::File::open(path)
            .map_err(|_| unavailable)?
            .take(PDF_LIMIT + 1)
            .read_to_end(&mut bytes)
            .map_err(|_| unavailable)?;
        if bytes.len() as u64 > PDF_LIMIT {
            return Err(StatusCode::PAYLOAD_TOO_LARGE);
        }
        Ok(bytes)
    })
    .await
    .map_err(|_| StatusCode::SERVICE_UNAVAILABLE)??;
    host.authorize(&headers, false)?;
    Ok(([(header::CONTENT_TYPE, "application/pdf")], bytes))
}

async fn document_detail(
    State(host): State<Host>,
    headers: HeaderMap,
    axum::extract::Path(id): axum::extract::Path<u64>,
) -> Result<Json<DocumentDetail>, StatusCode> {
    const LINE_LIMIT: usize = 250;
    host.authorize(&headers, false)?;
    let path = host.company.clone().ok_or(StatusCode::NOT_FOUND)?;
    let allow_invoices = host.allow_invoices;
    let allow_corrections = host.allow_corrections;
    let detail = tokio::task::spawn_blocking(move || {
        let data = Store::read_backup(&path).map_err(|_| StatusCode::SERVICE_UNAVAILABLE)?;
        let invoice = data
            .invoices
            .iter()
            .find(|invoice| invoice.id == id)
            .ok_or(StatusCode::NOT_FOUND)?;
        Ok::<_, StatusCode>(DocumentDetail {
            draft_token: if allow_invoices
                && invoice.status == "Draft"
                && !data.is_estimate(invoice)
                && !invoice.imported
            {
                estimate_fingerprint(&data, invoice)
            } else {
                None
            },
            correction_token: if allow_corrections && correctable(&data, invoice) {
                estimate_fingerprint(&data, invoice)
            } else {
                None
            },
            valid_until: data
                .is_estimate(invoice)
                .then(|| data.estimate_expiry(invoice)),
            conversion_token: if allow_invoices
                && matches!(invoice.status.as_str(), "Estimate" | "Accepted")
                && data.linked_invoice(id).is_none()
                && data.estimate_status(invoice, &crate::data::today()) != "Expired"
            {
                estimate_fingerprint(&data, invoice)
            } else {
                None
            },
            id: invoice.id,
            number: invoice.number.chars().take(120).collect(),
            customer: data.customer(invoice.customer).chars().take(160).collect(),
            vehicle: data.vehicle_name(invoice).chars().take(160).collect(),
            date: invoice.date.chars().take(32).collect(),
            due_date: if data.is_estimate(invoice) {
                String::new()
            } else {
                invoice.due.chars().take(32).collect()
            },
            status: data.status(invoice).chars().take(80).collect(),
            lines: invoice
                .lines
                .iter()
                .take(LINE_LIMIT)
                .map(|line| DocumentLine {
                    description: line.description.chars().take(240).collect(),
                    quantity: line.qty,
                    price: line.price,
                    amount: line.net(),
                    taxable: line.taxable,
                })
                .collect(),
            remaining_lines: invoice.lines.len().saturating_sub(LINE_LIMIT),
            subtotal: invoice.subtotal(),
            discount: invoice.discount,
            tax: invoice.hst(),
            total: invoice.total(),
            balance: (invoice.status == "Posted" && !data.is_estimate(invoice))
                .then(|| data.balance(invoice)),
        })
    })
    .await
    .map_err(|_| StatusCode::SERVICE_UNAVAILABLE)??;
    host.authorize(&headers, false)?;
    Ok(Json(detail))
}

fn bill_summary(data: &Data, bill: &Expense) -> BillSummary {
    BillSummary {
        id: bill.id,
        number: format!("EXP-{}", bill.id),
        supplier: bill.vendor.chars().take(160).collect(),
        memo: bill.memo.chars().take(240).collect(),
        date: bill.date.chars().take(32).collect(),
        due: bill.due.chars().take(32).collect(),
        total: bill.net.saturating_add(bill.hst),
        balance: data.bill_balance(bill),
        voided: bill.voided,
    }
}

async fn bill_detail(
    State(host): State<Host>,
    headers: HeaderMap,
    axum::extract::Path(id): axum::extract::Path<u64>,
) -> Result<Json<BillDetail>, StatusCode> {
    host.authorize(&headers, false)?;
    let path = host.company.clone().ok_or(StatusCode::NOT_FOUND)?;
    let allow_payments = host.allow_payments;
    let allow_bills = host.allow_bills;
    let detail = tokio::task::spawn_blocking(move || {
        let data = Store::read_backup(&path).map_err(|_| StatusCode::SERVICE_UNAVAILABLE)?;
        let bill = data
            .expenses
            .iter()
            .find(|bill| bill.id == id)
            .ok_or(StatusCode::NOT_FOUND)?;
        let lines = data
            .ops
            .purchase_lines
            .iter()
            .filter(|line| line.expense == id);
        let remaining_lines = lines.clone().count().saturating_sub(250);
        let lines = lines
            .take(250)
            .map(|line| BillLine {
                description: line.description.chars().take(240).collect(),
                account: line.category.chars().take(160).collect(),
                net: line.net,
                hst: line.hst,
                claimable: line.claimable,
            })
            .collect();
        Ok::<_, StatusCode>(BillDetail {
            receipts: data
                .ops
                .attachments
                .iter()
                .filter(|receipt| {
                    receipt.expense == id && remote_backup::receipt_name(&receipt.file)
                })
                .take(50)
                .map(|receipt| ReceiptSummary {
                    name: receipt.file.clone(),
                    label: receipt.label.chars().take(160).collect(),
                })
                .collect(),
            can_attach_receipt: allow_bills && !bill.voided,
            receipt_count: data
                .ops
                .attachments
                .iter()
                .filter(|receipt| receipt.expense == id)
                .count(),
            payment_account: (allow_payments && data.bank_valid(&data.ops.bank).is_ok())
                .then(|| data.ops.bank.clone()),
            payment_count: bill_payment_count(&data, id),
            summary: bill_summary(&data, bill),
            net: bill.net,
            hst: bill.hst,
            lines,
            remaining_lines,
        })
    })
    .await
    .map_err(|_| StatusCode::SERVICE_UNAVAILABLE)??;
    host.authorize(&headers, false)?;
    Ok(Json(detail))
}

pub(crate) const RECEIPT_LIMIT: usize = 8 * 1024 * 1024;
pub(crate) const RECEIPT_DOWNLOAD_LIMIT: u64 = 32 * 1024 * 1024;

async fn download_receipt(
    State(host): State<Host>,
    headers: HeaderMap,
    axum::extract::Path((id, name)): axum::extract::Path<(u64, String)>,
) -> Result<([(axum::http::HeaderName, &'static str); 1], Vec<u8>), StatusCode> {
    host.authorize(&headers, false)?;
    let missing = StatusCode::NOT_FOUND;
    if !remote_backup::receipt_name(&name) {
        return Err(missing);
    }
    let path = host.company.clone().ok_or(missing)?;
    let (kind, bytes) = tokio::task::spawn_blocking(move || {
        let data = Store::read_backup(&path).map_err(|_| StatusCode::SERVICE_UNAVAILABLE)?;
        if !data.expenses.iter().any(|bill| bill.id == id)
            || !data
                .ops
                .attachments
                .iter()
                .any(|receipt| receipt.expense == id && receipt.file == name)
        {
            return Err(missing);
        }
        let folder = path.parent().ok_or(missing)?.join("receipts");
        let file = folder.join(&name);
        if !fs::symlink_metadata(folder).is_ok_and(|info| info.is_dir())
            || !fs::symlink_metadata(&file).is_ok_and(|info| info.is_file())
        {
            return Err(missing);
        }
        let mut bytes = Vec::new();
        fs::File::open(file)
            .map_err(|_| missing)?
            .take(RECEIPT_DOWNLOAD_LIMIT + 1)
            .read_to_end(&mut bytes)
            .map_err(|_| StatusCode::SERVICE_UNAVAILABLE)?;
        if bytes.len() as u64 > RECEIPT_DOWNLOAD_LIMIT {
            return Err(StatusCode::PAYLOAD_TOO_LARGE);
        }
        let kind = match receipt_image::guess_format(&bytes) {
            Ok(receipt_image::ImageFormat::Png) => "image/png",
            Ok(receipt_image::ImageFormat::Jpeg) => "image/jpeg",
            _ => return Err(StatusCode::UNPROCESSABLE_ENTITY),
        };
        Ok((kind, bytes))
    })
    .await
    .map_err(|_| StatusCode::SERVICE_UNAVAILABLE)??;
    host.authorize(&headers, false)?;
    Ok(([(header::CONTENT_TYPE, kind)], bytes))
}

async fn upload_receipt(
    State(host): State<Host>,
    axum::extract::Path(id): axum::extract::Path<u64>,
    request: Request,
) -> Result<StatusCode, StatusCode> {
    let (parts, body) = request.into_parts();
    let headers = parts.headers;
    host.authorize(&headers, false)?;
    if !host.allow_bills {
        return Err(StatusCode::FORBIDDEN);
    }
    let body = axum::body::to_bytes(body, RECEIPT_LIMIT)
        .await
        .map_err(|_| StatusCode::PAYLOAD_TOO_LARGE)?;
    write_company_with_receipt(host, headers, crate::data::today(), move |data| {
        let bill = data
            .expenses
            .iter()
            .find(|bill| bill.id == id)
            .ok_or(StatusCode::NOT_FOUND)?;
        if bill.voided {
            return Err(StatusCode::FORBIDDEN);
        }
        let invalid = StatusCode::UNPROCESSABLE_ENTITY;
        let mut reader = receipt_image::io::Reader::new(std::io::Cursor::new(body))
            .with_guessed_format()
            .map_err(|_| invalid)?;
        if !matches!(
            reader.format(),
            Some(receipt_image::ImageFormat::Png | receipt_image::ImageFormat::Jpeg)
        ) {
            return Err(invalid);
        }
        let mut limits = receipt_image::io::Limits::default();
        limits.max_image_width = Some(4096);
        limits.max_image_height = Some(4096);
        limits.max_alloc = Some(128 * 1024 * 1024);
        reader.limits(limits);
        let image = reader.decode().map_err(|_| invalid)?.thumbnail(1800, 1800);
        let mut png = std::io::Cursor::new(Vec::new());
        image
            .write_to(&mut png, receipt_image::ImageFormat::Png)
            .map_err(|_| invalid)?;
        let bytes = png.into_inner();
        let fingerprint = registry::hex(&Sha256::digest(&bytes));
        let file = format!("receipt-{id}-{fingerprint}.png");
        if data
            .ops
            .attachments
            .iter()
            .any(|receipt| receipt.file == file)
        {
            return Err(StatusCode::CONFLICT);
        }
        data.ops.attachments.push(crate::ops::Attachment {
            expense: id,
            file: file.clone(),
            label: "Receipt uploaded remotely".into(),
        });
        data.log(format!("Receipt attached remotely to EXP-{id}"));
        Ok(Some((file, bytes)))
    })
    .await
}

fn bill_payment_count(data: &Data, id: u64) -> usize {
    data.ops
        .bill_payments
        .iter()
        .filter(|payment| payment.expense == id)
        .count()
}

async fn record_bill_payment(
    State(host): State<Host>,
    headers: HeaderMap,
    axum::extract::Path(id): axum::extract::Path<u64>,
    Json(payment): Json<RecordBillPayment>,
) -> Result<StatusCode, StatusCode> {
    host.authorize(&headers, false)?;
    if !host.allow_payments {
        return Err(StatusCode::FORBIDDEN);
    }
    let bad = StatusCode::UNPROCESSABLE_ENTITY;
    if !date_valid(&payment.date) || payment.amount <= 0 {
        return Err(bad);
    }
    write_company(host, headers, payment.date.clone(), move |data| {
        let bill = data
            .expenses
            .iter()
            .find(|bill| bill.id == id)
            .ok_or(StatusCode::NOT_FOUND)?;
        let balance = data.bill_balance(bill);
        if balance != payment.expected_balance
            || bill_payment_count(data, id) != payment.expected_payment_count
            || data.ops.bank != payment.account
        {
            return Err(StatusCode::CONFLICT);
        }
        if payment.amount > balance || payment.date < bill.date {
            return Err(bad);
        }
        data.pay_bill(id, payment.amount, &payment.account, &payment.date)
            .map_err(|_| bad)
    })
    .await
}

async fn profit_loss(
    State(host): State<Host>,
    headers: HeaderMap,
    axum::extract::Path((from, to)): axum::extract::Path<(String, String)>,
) -> Result<Json<crate::ui::reporting_ui::ProfitSummary>, StatusCode> {
    host.authorize(&headers, false)?;
    if !date_valid(&from) || !date_valid(&to) || from > to {
        return Err(StatusCode::UNPROCESSABLE_ENTITY);
    }
    let path = host.company.clone().ok_or(StatusCode::NOT_FOUND)?;
    let report = tokio::task::spawn_blocking(move || {
        let data = Store::read_backup(&path).map_err(|_| StatusCode::SERVICE_UNAVAILABLE)?;
        Ok::<_, StatusCode>(crate::ui::reporting_ui::profit_summary(&data, &from, &to))
    })
    .await
    .map_err(|_| StatusCode::SERVICE_UNAVAILABLE)??;
    host.authorize(&headers, false)?;
    Ok(Json(report))
}

fn document_summaries(data: &Data, query: Option<&str>) -> DocumentSearchResults {
    let names: HashMap<_, _> = data
        .customers
        .iter()
        .map(|customer| (customer.id, customer.name.to_lowercase()))
        .collect();
    let mut invoices: Vec<_> = data
        .invoices
        .iter()
        .filter(|invoice| {
            query.is_none_or(|query| {
                invoice.number.to_lowercase().contains(query)
                    || names
                        .get(&invoice.customer)
                        .is_some_and(|name| name.contains(query))
            })
        })
        .collect();
    invoices.sort_unstable_by_key(|invoice| std::cmp::Reverse((&invoice.date, invoice.id)));
    let has_more = invoices.len() > 50;
    let documents = invoices
        .into_iter()
        .take(50)
        .map(|invoice| DocumentSummary {
            id: invoice.id,
            number: invoice.number.chars().take(120).collect(),
            date: invoice.date.chars().take(32).collect(),
            customer: data.customer(invoice.customer).chars().take(160).collect(),
            status: data.status(invoice).chars().take(80).collect(),
            total: invoice.total(),
            due: (invoice.status == "Posted" && !data.is_estimate(invoice))
                .then(|| data.balance(invoice)),
            payment_count: payment_count(data, invoice.id),
        })
        .collect();
    DocumentSearchResults {
        documents,
        has_more,
    }
}

async fn search_documents(
    State(host): State<Host>,
    headers: HeaderMap,
    Json(input): Json<DocumentSearch>,
) -> Result<Json<DocumentSearchResults>, StatusCode> {
    host.authorize(&headers, false)?;
    let query = input.normalized()?;
    let path = host.company.clone().ok_or(StatusCode::NOT_FOUND)?;
    let results = tokio::task::spawn_blocking(move || {
        let data = Store::read_backup(&path).map_err(|_| StatusCode::SERVICE_UNAVAILABLE)?;
        Ok::<_, StatusCode>(document_summaries(&data, Some(&query)))
    })
    .await
    .map_err(|_| StatusCode::SERVICE_UNAVAILABLE)??;
    host.authorize(&headers, false)?;
    Ok(Json(results))
}

fn bill_summaries(data: &Data, query: Option<&str>) -> BillSearchResults {
    let mut bills: Vec<_> = data
        .expenses
        .iter()
        .filter(|bill| {
            query.is_none_or(|query| {
                bill.vendor.to_lowercase().contains(query)
                    || bill.memo.to_lowercase().contains(query)
                    || format!("exp-{}", bill.id).contains(query)
            })
        })
        .collect();
    bills.sort_unstable_by_key(|bill| std::cmp::Reverse(bill.id));
    BillSearchResults {
        has_more: bills.len() > 50,
        bills: bills
            .into_iter()
            .take(50)
            .map(|bill| bill_summary(data, bill))
            .collect(),
    }
}

async fn search_bills(
    State(host): State<Host>,
    headers: HeaderMap,
    Json(input): Json<DocumentSearch>,
) -> Result<Json<BillSearchResults>, StatusCode> {
    host.authorize(&headers, false)?;
    let query = input.normalized()?;
    let path = host.company.clone().ok_or(StatusCode::NOT_FOUND)?;
    let results = tokio::task::spawn_blocking(move || {
        let data = Store::read_backup(&path).map_err(|_| StatusCode::SERVICE_UNAVAILABLE)?;
        Ok::<_, StatusCode>(bill_summaries(&data, Some(&query)))
    })
    .await
    .map_err(|_| StatusCode::SERVICE_UNAVAILABLE)??;
    host.authorize(&headers, false)?;
    Ok(Json(results))
}

async fn company_overview(
    State(host): State<Host>,
    headers: HeaderMap,
) -> Result<Json<CompanyOverview>, StatusCode> {
    host.authorize(&headers, false)?;
    let path = host.company.clone().ok_or(StatusCode::NOT_FOUND)?;
    let allow_payments = host.allow_payments;
    let allow_backups = host.allow_backups;
    let allow_bills = host.allow_bills;
    let allow_invoices = host.allow_invoices;
    let overview = tokio::task::spawn_blocking(move || {
        let data = Store::read_backup(&path).map_err(|_| StatusCode::SERVICE_UNAVAILABLE)?;
        let documents = document_summaries(&data, None).documents;
        let bills = bill_summaries(&data, None).bills;
        Ok::<_, StatusCode>(CompanyOverview {
            mobile_workspaces: true,
            bills,
            name: data.settings.shop.chars().take(200).collect(),
            documents,
            allow_payments,
            allow_backups,
            invoice_options: allow_invoices.then(|| InvoiceOptions {
                next: data.next,
                vehicles: data
                    .customers
                    .iter()
                    .rev()
                    .flat_map(|customer| {
                        customer
                            .vehicles
                            .iter()
                            .enumerate()
                            .map(move |(index, vehicle)| VehicleOption {
                                customer: customer.id,
                                index,
                                label: format!(
                                    "{} / {} ({})",
                                    customer.name.chars().take(65).collect::<String>(),
                                    vehicle.name.chars().take(65).collect::<String>(),
                                    index + 1
                                ),
                                fingerprint: vehicle_fingerprint(vehicle),
                            })
                    })
                    .take(200)
                    .collect(),
            }),
            bill_options: allow_bills.then(|| BillOptions {
                next: data.next,
                accounts: data
                    .ops
                    .accounts
                    .iter()
                    .filter(|a| a.active && a.kind == "Expense" && a.name.len() <= 160)
                    .map(|a| a.name.clone())
                    .take(100)
                    .collect(),
            }),
        })
    })
    .await
    .map_err(|_| StatusCode::SERVICE_UNAVAILABLE)??;
    host.authorize(&headers, false)?;
    Ok(Json(overview))
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct WorkspaceRequest {
    #[serde(default)]
    query: String,
    #[serde(default)]
    offset: usize,
}

async fn mobile_workspace(
    State(host): State<Host>,
    headers: HeaderMap,
    axum::extract::Path(kind): axum::extract::Path<String>,
    Json(input): Json<WorkspaceRequest>,
) -> Result<Json<serde_json::Value>, StatusCode> {
    host.authorize(&headers, false)?;
    let query = input.query.trim();
    if !crate::mobile_workspace::valid_kind(&kind)
        || query.len() > 160 || query.chars().any(char::is_control)
        || input.offset > 1_000_000 || input.offset % 25 != 0
    {
        return Err(StatusCode::UNPROCESSABLE_ENTITY);
    }
    let query = query.to_lowercase();
    let path = host.company.clone().ok_or(StatusCode::NOT_FOUND)?;
    let result = tokio::task::spawn_blocking(move || {
        let data = Store::read_backup(&path).map_err(|_| StatusCode::SERVICE_UNAVAILABLE)?;
        crate::mobile_workspace::view(&data, &kind, &query, input.offset).ok_or(StatusCode::NOT_FOUND)
    }).await.map_err(|_| StatusCode::SERVICE_UNAVAILABLE)??;
    host.authorize(&headers, false)?;
    Ok(Json(result))
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct BackupRequest {
    password: String,
}

async fn download_backup(
    State(host): State<Host>,
    headers: HeaderMap,
    Json(request): Json<BackupRequest>,
) -> Result<([(axum::http::HeaderName, &'static str); 1], Vec<u8>), StatusCode> {
    host.authorize(&headers, false)?;
    if !host.allow_backups {
        return Err(StatusCode::FORBIDDEN);
    }
    let path = host.company.clone().ok_or(StatusCode::NOT_FOUND)?;
    let password = zeroize::Zeroizing::new(request.password);
    if !remote_backup::valid_password(&password) {
        return Err(StatusCode::UNPROCESSABLE_ENTITY);
    }
    let bytes = tokio::task::spawn_blocking(move || {
        let _writer = host.writes.try_lock().map_err(|_| StatusCode::CONFLICT)?;
        let unavailable = StatusCode::SERVICE_UNAVAILABLE;
        let workspace = tempfile::tempdir_in(host.directory.as_ref()).map_err(|_| unavailable)?;
        let snapshot = Store::open_readonly(&path)
            .and_then(|store| {
                store.checked_backup_in(workspace.path(), remote_backup::verify_snapshot)
            })
            .map_err(|_| unavailable)?;
        let bytes = remote_backup::pack(&snapshot, &password).map_err(|_| unavailable)?;
        host.authorize(&headers, false)?;
        Ok::<_, StatusCode>(bytes)
    })
    .await
    .map_err(|_| StatusCode::SERVICE_UNAVAILABLE)??;
    Ok(([(header::CONTENT_TYPE, "application/octet-stream")], bytes))
}

fn payment_count(data: &Data, invoice: u64) -> usize {
    data.payments
        .iter()
        .filter(|payment| payment.invoice == invoice)
        .count()
}

async fn record_payment(
    State(host): State<Host>,
    headers: HeaderMap,
    Json(payment): Json<RecordPayment>,
) -> Result<StatusCode, StatusCode> {
    host.authorize(&headers, false)?;
    if !host.allow_payments {
        return Err(StatusCode::FORBIDDEN);
    }
    if !date_valid(&payment.date)
        || !PAYMENT_METHODS.contains(&payment.method.as_str())
        || payment.amount <= 0
        || payment.reference.len() > 200
        || payment.reference.chars().any(char::is_control)
    {
        return Err(StatusCode::UNPROCESSABLE_ENTITY);
    }
    let date = payment.date.clone();
    write_company(host, headers, date, move |data| {
        let invoice = data
            .invoices
            .iter()
            .find(|i| i.id == payment.invoice && i.status == "Posted" && !data.is_estimate(i))
            .ok_or(StatusCode::NOT_FOUND)?;
        let due = data.balance(invoice);
        if due != payment.expected_due
            || payment_count(&data, invoice.id) != payment.expected_payment_count
        {
            return Err(StatusCode::CONFLICT);
        }
        if payment.amount > due || payment.date < invoice.date {
            return Err(StatusCode::UNPROCESSABLE_ENTITY);
        }
        let account = if payment.method == "Cash" {
            "Cash on hand".into()
        } else {
            data.ops.bank.clone()
        };
        data.receive(
            payment.invoice,
            payment.amount,
            &payment.method,
            &account,
            &payment.date,
            &payment.reference,
        )
        .map_err(|_| StatusCode::UNPROCESSABLE_ENTITY)
    })
    .await
}

async fn record_bill(
    State(host): State<Host>,
    headers: HeaderMap,
    Json(bill): Json<RecordBill>,
) -> Result<StatusCode, StatusCode> {
    host.authorize(&headers, false)?;
    if !host.allow_bills {
        return Err(StatusCode::FORBIDDEN);
    }
    let bad = StatusCode::UNPROCESSABLE_ENTITY;
    let valid_text = |text: &str| {
        !text.trim().is_empty() && text.len() <= 160 && !text.chars().any(char::is_control)
    };
    if !date_valid(&bill.date)
        || (!bill.due.is_empty() && !date_valid(&bill.due))
        || !valid_text(&bill.vendor)
        || !(1..=BILL_LINE_LIMIT).contains(&bill.lines.len())
        || bill.lines.iter().any(|line| {
            !valid_text(&line.description)
                || !valid_text(&line.account)
                || !(1..=BILL_NET_LIMIT).contains(&line.net)
                || !(0..=line.net).contains(&line.hst)
                || !(0..=100).contains(&line.claimable)
        })
        || bill.lines.iter().map(|line| line.net).sum::<i64>() > BILL_NET_LIMIT
    {
        return Err(bad);
    }
    let date = bill.date.clone();
    write_company(host, headers, date, move |data| {
        if data.next != bill.expected_next {
            return Err(StatusCode::CONFLICT);
        }
        if bill.lines.iter().any(|line| {
            !data
                .ops
                .accounts
                .iter()
                .any(|a| a.active && a.kind == "Expense" && a.name == line.account)
        }) {
            return Err(bad);
        }
        let vendor = bill.vendor.trim().to_owned();
        let due = if bill.due.is_empty() {
            data.vendor_due_date(&vendor, &bill.date)
        } else {
            bill.due
        };
        if due < bill.date {
            return Err(bad);
        }
        let expense = Expense {
            id: 0,
            vendor,
            category: bill.lines[0].account.clone(),
            date: bill.date,
            due,
            memo: bill.lines[0].description.trim().into(),
            net: 0,
            hst: 0,
            claimable: 0,
            paid: false,
            voided: false, customer: None, vehicle: None, invoice: None,
        };
        let lines = bill
            .lines
            .into_iter()
            .map(|line| PurchaseLine {
                expense: 0,
                category: line.account,
                description: line.description.trim().into(),
                net: line.net,
                hst: line.hst,
                claimable: line.claimable,
            })
            .collect();
        data.book_purchase(expense, lines, "")
            .map(|_| ())
            .map_err(|_| bad)
    })
    .await
}

fn vehicle_fingerprint(vehicle: &Vehicle) -> String {
    let identity = serde_json::json!([vehicle.name, vehicle.vin, vehicle.plate]);
    registry::hex(&Sha256::digest(identity.to_string()))
}

async fn create_customer(
    State(host): State<Host>,
    headers: HeaderMap,
    Json(input): Json<NewCustomer>,
) -> Result<StatusCode, StatusCode> {
    host.authorize(&headers, false)?;
    if !host.allow_invoices {
        return Err(StatusCode::FORBIDDEN);
    }
    let bad = StatusCode::UNPROCESSABLE_ENTITY;
    if input.name.trim().is_empty()
        || input.vehicle.trim().is_empty()
        || [
            (&input.name, 160),
            (&input.vehicle, 160),
            (&input.email, 254),
            (&input.phone, 64),
            (&input.plate, 32),
        ]
        .into_iter()
        .any(|(text, limit)| text.len() > limit || text.chars().any(char::is_control))
    {
        return Err(bad);
    }
    write_company(host, headers, crate::data::today(), move |data| {
        if data.next != input.expected_next {
            return Err(StatusCode::CONFLICT);
        }
        let customer = Customer {
            id: data.id(),
            name: input.name.trim().into(),
            phone: input.phone.trim().into(),
            email: input.email.trim().into(),
            vehicles: vec![Vehicle {
                name: input.vehicle.trim().into(),
                plate: input.plate.trim().into(),
                ..Default::default()
            }],
            ..Default::default()
        };
        data.log(format!(
            "Customer and vehicle added remotely: {}",
            customer.name
        ));
        data.customers.push(customer);
        Ok(())
    })
    .await
}

async fn record_invoice(
    State(host): State<Host>,
    headers: HeaderMap,
    Json(input): Json<InvoiceInput>,
) -> Result<StatusCode, StatusCode> {
    host.authorize(&headers, false)?;
    if !host.allow_invoices {
        return Err(StatusCode::FORBIDDEN);
    }
    let bad = StatusCode::UNPROCESSABLE_ENTITY;
    if !date_valid(&input.date)
        || (!input.due.is_empty() && (!date_valid(&input.due) || input.due < input.date))
        || (input.estimate && (input.draft || !input.due.is_empty()))
        || !(1..=6).contains(&input.lines.len())
        || input.lines.iter().any(|line| {
            line.description.trim().is_empty()
                || line.description.len() > 240
                || line.description.chars().any(char::is_control)
                || !INVOICE_CATEGORIES.contains(&line.category.as_str())
                || !(1..=10000).contains(&line.quantity)
                || !(0..=100_000_000).contains(&line.unit_price)
        })
    {
        return Err(bad);
    }
    let date = input.date.clone();
    write_company(host, headers, date, move |data| {
        if data.next != input.expected_next {
            return Err(StatusCode::CONFLICT);
        }
        let vehicle = data
            .customers
            .iter()
            .find(|customer| customer.id == input.customer)
            .and_then(|customer| customer.vehicles.get(input.vehicle))
            .ok_or(StatusCode::CONFLICT)?;
        if vehicle_fingerprint(vehicle) != input.fingerprint {
            return Err(StatusCode::CONFLICT);
        }
        let due = if input.estimate {
            crate::estimates::plus_days(&input.date, data.ops.estimate_valid_days)
        } else if input.due.is_empty() {
            data.customer_due_date(input.customer, &input.date)
        } else {
            input.due
        };
        if due < input.date {
            return Err(bad);
        }
        let invoice = Invoice {
            id: 0,
            number: data.next_document_number(input.estimate),
            customer: input.customer,
            vehicle: input.vehicle,
            mileage: String::new(),
            rate: data.tax_rate(&input.date),
            date: input.date,
            due,
            lines: input
                .lines
                .into_iter()
                .map(|line| Line {
                    description: line.description.trim().into(),
                    category: line.category,
                    qty: line.quantity,
                    price: line.unit_price,
                    taxable: line.taxable,
                    hours: 0,
                    employee: String::new(),
                    vehicle: None,
                    service_package: None,
                })
                .collect(),
            discount: 0,
            note: String::new(),
            status: if input.estimate {
                "Estimate"
            } else if input.draft {
                "Draft"
            } else {
                "Posted"
            }
            .into(),
            imported: false,
            tax_override: None,
        };
        if invoice.total() <= 0 {
            return Err(bad);
        }
        data.issue(invoice).map_err(|_| bad)
    })
    .await
}

fn estimate_fingerprint(data: &Data, invoice: &Invoice) -> Option<String> {
    let vehicle = data
        .customers
        .iter()
        .find(|customer| customer.id == invoice.customer)?
        .vehicles
        .get(invoice.vehicle)?;
    let bytes = serde_json::to_vec(&(
        invoice,
        data.estimate_expiry(invoice),
        vehicle_fingerprint(vehicle),
    ))
    .ok()?;
    Some(registry::hex(&Sha256::digest(bytes)))
}

async fn edit_draft_line(
    State(host): State<Host>,
    headers: HeaderMap,
    axum::extract::Path(id): axum::extract::Path<u64>,
    Json(input): Json<EditDraftLine>,
) -> Result<StatusCode, StatusCode> {
    host.authorize(&headers, false)?;
    if !host.allow_invoices {
        return Err(StatusCode::FORBIDDEN);
    }
    let bad = StatusCode::UNPROCESSABLE_ENTITY;
    let description = input.description.trim();
    if description.is_empty()
        || description.len() > 240
        || description.chars().any(char::is_control)
        || !(1..=10000).contains(&input.quantity)
        || !(0..=100_000_000).contains(&input.price)
        || !date_valid(&input.date)
        || registry::decode_hex::<32>(&input.fingerprint).is_none()
        || input
            .append_category
            .as_ref()
            .is_some_and(|category| !INVOICE_CATEGORIES.contains(&category.as_str()))
    {
        return Err(bad);
    }
    write_company(host, headers, input.date.clone(), move |data| {
        let mut draft = matching_draft(data, id, &input.date, &input.fingerprint)?.clone();
        if let Some(category) = input.append_category {
            if draft.lines.len() >= 6 || input.index != draft.lines.len() {
                return Err(bad);
            }
            draft.lines.push(Line {
                description: input.description.trim().into(),
                category,
                qty: input.quantity,
                price: input.price,
                taxable: input.taxable,
                hours: 0,
                employee: String::new(),
                vehicle: None,
                service_package: None,
            });
            return data.save_estimate(draft).map_err(|_| bad);
        }
        let line = draft.lines.get_mut(input.index).ok_or(bad)?;
        if (
            line.description.as_str(),
            line.qty,
            line.price,
            line.taxable,
        ) == (
            input.description.trim(),
            input.quantity,
            input.price,
            input.taxable,
        ) {
            return Err(bad);
        }
        line.description = input.description.trim().into();
        line.qty = input.quantity;
        line.price = input.price;
        line.taxable = input.taxable;
        data.save_estimate(draft).map_err(|_| bad)
    })
    .await
}

async fn remove_draft_line(
    State(host): State<Host>,
    headers: HeaderMap,
    axum::extract::Path((id, index)): axum::extract::Path<(u64, usize)>,
    Json(input): Json<ConvertEstimate>,
) -> Result<StatusCode, StatusCode> {
    host.authorize(&headers, false)?;
    if !host.allow_invoices {
        return Err(StatusCode::FORBIDDEN);
    }
    let bad = StatusCode::UNPROCESSABLE_ENTITY;
    if !date_valid(&input.date) || registry::decode_hex::<32>(&input.fingerprint).is_none() {
        return Err(bad);
    }
    write_company(host, headers, input.date.clone(), move |data| {
        let mut draft = matching_draft(data, id, &input.date, &input.fingerprint)?.clone();
        if draft.lines.len() <= 1 || index >= draft.lines.len() {
            return Err(bad);
        }
        draft.lines.remove(index);
        data.save_estimate(draft).map_err(|_| bad)
    })
    .await
}

fn matching_draft<'a>(
    data: &'a Data,
    id: u64,
    date: &str,
    fingerprint: &str,
) -> Result<&'a Invoice, StatusCode> {
    let invoice = data
        .invoices
        .iter()
        .find(|invoice| invoice.id == id)
        .ok_or(StatusCode::CONFLICT)?;
    if invoice.status != "Draft"
        || data.is_estimate(invoice)
        || invoice.imported
        || invoice.date != date
        || estimate_fingerprint(data, invoice).as_deref() != Some(fingerprint)
    {
        return Err(StatusCode::CONFLICT);
    }
    Ok(invoice)
}

async fn post_draft(
    State(host): State<Host>,
    headers: HeaderMap,
    axum::extract::Path(id): axum::extract::Path<u64>,
    Json(input): Json<ConvertEstimate>,
) -> Result<StatusCode, StatusCode> {
    host.authorize(&headers, false)?;
    if !host.allow_invoices {
        return Err(StatusCode::FORBIDDEN);
    }
    let bad = StatusCode::UNPROCESSABLE_ENTITY;
    if !date_valid(&input.date) || registry::decode_hex::<32>(&input.fingerprint).is_none() {
        return Err(bad);
    }
    write_company(host, headers, input.date.clone(), move |data| {
        let invoice = matching_draft(data, id, &input.date, &input.fingerprint)?;
        data.publish_draft(id, invoice.clone())
            .map(|_| ())
            .map_err(|_| bad)
    })
    .await
}

async fn convert_estimate(
    State(host): State<Host>,
    headers: HeaderMap,
    axum::extract::Path(id): axum::extract::Path<u64>,
    Json(input): Json<ConvertEstimate>,
) -> Result<StatusCode, StatusCode> {
    host.authorize(&headers, false)?;
    if !host.allow_invoices {
        return Err(StatusCode::FORBIDDEN);
    }
    if !date_valid(&input.date) || registry::decode_hex::<32>(&input.fingerprint).is_none() {
        return Err(StatusCode::UNPROCESSABLE_ENTITY);
    }
    write_company(host, headers, input.date.clone(), move |data| {
        let estimate = data
            .invoices
            .iter()
            .find(|invoice| invoice.id == id && data.is_estimate(invoice))
            .ok_or(StatusCode::NOT_FOUND)?;
        if data.linked_invoice(id).is_some()
            || estimate_fingerprint(data, estimate).as_deref() != Some(&input.fingerprint)
        {
            return Err(StatusCode::CONFLICT);
        }
        if data.estimate_status(estimate, &crate::data::today()) == "Expired" {
            return Err(StatusCode::UNPROCESSABLE_ENTITY);
        }
        let due = data.customer_due_date(estimate.customer, &input.date);
        data.convert_estimate(id, &input.date, &due, "")
            .map(|_| ())
            .map_err(|_| StatusCode::UNPROCESSABLE_ENTITY)
    })
    .await
}

fn correctable(data: &Data, invoice: &Invoice) -> bool {
    invoice.status == "Posted"
        && !invoice.imported
        && !data.is_estimate(invoice)
        && !data.ops.imported_openings.contains(&invoice.id)
        && !invoice.lines.is_empty()
        && invoice.tax_override.is_none()
}

async fn correct_price(
    State(host): State<Host>,
    headers: HeaderMap,
    axum::extract::Path(id): axum::extract::Path<u64>,
    Json(input): Json<CorrectPrice>,
) -> Result<StatusCode, StatusCode> {
    host.authorize(&headers, false)?;
    if !host.allow_corrections {
        return Err(StatusCode::FORBIDDEN);
    }
    let bad = StatusCode::UNPROCESSABLE_ENTITY;
    if !date_valid(&input.date)
        || !(0..=100_000_000).contains(&input.price)
        || registry::decode_hex::<32>(&input.fingerprint).is_none()
        || input.reason.trim().is_empty()
        || input.reason.len() > 240
        || input.reason.chars().any(char::is_control)
    {
        return Err(bad);
    }
    write_company(host, headers, input.date.clone(), move |data| {
        let invoice = data
            .invoices
            .iter()
            .find(|invoice| invoice.id == id)
            .ok_or(StatusCode::NOT_FOUND)?;
        if !correctable(data, invoice)
            || estimate_fingerprint(data, invoice).as_deref() != Some(&input.fingerprint)
        {
            return Err(StatusCode::CONFLICT);
        }
        let mut revised = invoice.clone();
        let line = revised.lines.get_mut(input.line).ok_or(bad)?;
        line.price = input.price;
        data.correct_invoice(id, revised, &input.date, &input.reason)
            .map_err(|_| bad)
    })
    .await
}

async fn write_company(
    host: Host,
    headers: HeaderMap,
    date: String,
    action: impl FnOnce(&mut Data) -> Result<(), StatusCode> + Send + 'static,
) -> Result<StatusCode, StatusCode> {
    write_company_with_receipt(host, headers, date, move |data| action(data).map(|()| None)).await
}

async fn write_company_with_receipt(
    host: Host,
    headers: HeaderMap,
    date: String,
    action: impl FnOnce(&mut Data) -> Result<Option<(String, Vec<u8>)>, StatusCode> + Send + 'static,
) -> Result<StatusCode, StatusCode> {
    let path = host.company.clone().ok_or(StatusCode::NOT_FOUND)?;
    tokio::task::spawn_blocking(move || {
        let _writer = host.writes.try_lock().map_err(|_| StatusCode::CONFLICT)?;
        host.authorize(&headers, false)?;
        let unavailable = StatusCode::SERVICE_UNAVAILABLE;
        let store = Store::open(path.as_ref().clone()).map_err(|_| unavailable)?;
        let mut data = store.load().map_err(|_| unavailable)?.ok_or(unavailable)?;
        data.normalize();
        if !data.settings.lock_date.is_empty() && date <= data.settings.lock_date {
            return Err(StatusCode::FORBIDDEN);
        }
        let receipt = action(&mut data)?;
        // Back up the persisted books, not the staged mutation. A failed backup prevents the write.
        host.restore_point(&store)?;
        let _registry = registry::registry_lock(&host.directory).map_err(|_| unavailable)?;
        host.authorize(&headers, false)?;
        let receipt_path = if let Some((name, bytes)) = receipt {
            let folder = path.parent().ok_or(unavailable)?.join("receipts");
            if !folder.exists() {
                fs::create_dir(&folder).map_err(|_| unavailable)?;
            }
            if !fs::symlink_metadata(&folder).is_ok_and(|info| info.is_dir()) {
                return Err(unavailable);
            }
            let mut staged = tempfile::NamedTempFile::new_in(&folder).map_err(|_| unavailable)?;
            staged
                .write_all(&bytes)
                .and_then(|()| staged.as_file().sync_all())
                .map_err(|_| unavailable)?;
            let target = folder.join(name);
            staged.persist_noclobber(&target).map_err(|error| {
                if error.error.kind() == std::io::ErrorKind::AlreadyExists {
                    StatusCode::CONFLICT
                } else {
                    unavailable
                }
            })?;
            #[cfg(unix)]
            if fs::File::open(&folder)
                .and_then(|dir| dir.sync_all())
                .is_err()
            {
                let _ = fs::remove_file(&target);
                return Err(unavailable);
            }
            Some(target)
        } else {
            None
        };
        let saved = store.save(&data).map_err(|error| {
            if error.starts_with("Another window changed this company") {
                StatusCode::CONFLICT
            } else {
                unavailable
            }
        });
        if let Err(error) = saved {
            if let Some(path) = receipt_path {
                let _ = fs::remove_file(path);
            }
            return Err(error);
        }
        Ok(StatusCode::NO_CONTENT)
    })
    .await
    .map_err(|_| StatusCode::SERVICE_UNAVAILABLE)?
}

async fn no_store(request: Request, next: Next) -> Response {
    let mut response = next.run(request).await;
    response
        .headers_mut()
        .insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
    response
}

async fn enroll(
    State(host): State<Host>,
    Json(body): Json<Enrollment>,
) -> Result<StatusCode, StatusCode> {
    registry::checked_id(&body.request.id).map_err(|_| StatusCode::UNAUTHORIZED)?;
    let identity = host.check_password(body.username, body.password).await?;
    tokio::task::spawn_blocking(move || {
        registry::enroll_if(&host.directory, &body.request, chrono::Utc::now(), || {
            host.credentials()
                .is_ok_and(|(_, current)| current == identity)
        })
        .map_err(|_| StatusCode::UNAUTHORIZED)?;
        Ok(StatusCode::NO_CONTENT)
    })
    .await
    .map_err(|_| StatusCode::SERVICE_UNAVAILABLE)?
}

async fn challenge(
    State(host): State<Host>,
    Json(body): Json<DeviceId>,
) -> Result<Json<Challenge>, StatusCode> {
    if registry::active_device(&host.directory, &body.device).is_none() {
        return Err(StatusCode::UNAUTHORIZED);
    }
    let now = Instant::now();
    let challenge = registry::hex(&random::<32>().map_err(|_| StatusCode::SERVICE_UNAVAILABLE)?);
    let mut auth = host
        .auth
        .lock()
        .map_err(|_| StatusCode::SERVICE_UNAVAILABLE)?;
    auth.challenges
        .retain(|_, (_, time)| now.duration_since(*time) < CHALLENGE_TTL);
    if auth.challenges.len() >= 256 {
        return Err(StatusCode::TOO_MANY_REQUESTS);
    }
    auth.challenges
        .insert(challenge.clone(), (body.device, now));
    Ok(Json(Challenge { challenge }))
}

pub(crate) fn login_message(origin: &str, device: &str, challenge: &str) -> String {
    format!("shopledger-login-v1\n{origin}\n{device}\n{challenge}")
}

async fn login(
    State(host): State<Host>,
    Json(body): Json<Login>,
) -> Result<Json<Token>, StatusCode> {
    let denied = StatusCode::UNAUTHORIZED;
    registry::decode_hex::<32>(&body.challenge).ok_or(denied)?;
    let signature =
        Signature::from_bytes(&registry::decode_hex::<64>(&body.signature).ok_or(denied)?);
    let (device, issued) = host
        .auth
        .lock()
        .map_err(|_| StatusCode::SERVICE_UNAVAILABLE)?
        .challenges
        .remove(&body.challenge)
        .ok_or(denied)?;
    if device != body.device || issued.elapsed() >= CHALLENGE_TTL {
        return Err(denied);
    }
    let (origin, key) = registry::active_device(&host.directory, &device).ok_or(denied)?;
    key.verify_strict(
        login_message(&origin, &device, &body.challenge).as_bytes(),
        &signature,
    )
    .map_err(|_| denied)?;
    let credentials = host.check_password(body.username, body.password).await?;
    if host.writes_enabled() {
        let worker = host.clone();
        tokio::task::spawn_blocking(move || {
            let _writer = worker.writes.try_lock().map_err(|_| StatusCode::CONFLICT)?;
            let unavailable = StatusCode::SERVICE_UNAVAILABLE;
            let path = worker.company.as_ref().ok_or(unavailable)?;
            let store = Store::open_readonly(path).map_err(|_| unavailable)?;
            worker.restore_point(&store)
        })
        .await
        .map_err(|_| StatusCode::SERVICE_UNAVAILABLE)??;
    }
    if host.credentials()?.1 != credentials
        || registry::active_device(&host.directory, &device).is_none()
    {
        return Err(denied);
    }
    let token = random::<32>().map_err(|_| StatusCode::SERVICE_UNAVAILABLE)?;
    let now = Instant::now();
    let mut auth = host
        .auth
        .lock()
        .map_err(|_| StatusCode::SERVICE_UNAVAILABLE)?;
    auth.sessions.retain(|_, session| {
        session.valid(now) && session.credentials == credentials && session.device != device
    });
    if auth.sessions.len() >= 32 {
        return Err(StatusCode::TOO_MANY_REQUESTS);
    }
    auth.sessions.insert(
        Sha256::digest(token).into(),
        Session {
            device,
            credentials,
            created: now,
            last_used: now,
        },
    );
    Ok(Json(Token {
        token: registry::hex(&token),
    }))
}

async fn session(State(host): State<Host>, headers: HeaderMap) -> Result<StatusCode, StatusCode> {
    host.authorize(&headers, false)?;
    Ok(StatusCode::NO_CONTENT)
}

async fn logout(State(host): State<Host>, headers: HeaderMap) -> Result<StatusCode, StatusCode> {
    host.authorize(&headers, true)?;
    Ok(StatusCode::NO_CONTENT)
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::{
        body::{to_bytes, Body},
        http::Request,
    };
    use ed25519_dalek::{Signer, SigningKey};
    use serde_json::{json, Value};
    use tower::ServiceExt;

    #[test]
    fn desktop_lan_host_uses_stable_certificate_and_requires_tls_trust() {
        let directory = tempfile::tempdir().unwrap();
        let state = directory.path().join("private");
        let company = directory.path().join("books.sqlite");
        set_password(&state, "owner", "desktop-lan-test-password").unwrap();
        Store::open(company.clone()).unwrap().save(&Data::demo()).unwrap();
        assert!(DesktopHost::start_lan(&state, &company, Ipv4Addr::LOCALHOST, 0).is_err());

        // Test the same TLS path on loopback without relying on an available LAN interface.
        let ip = Ipv4Addr::LOCALHOST;
        let (tls, pin) = lan_certificate(&state, ip).unwrap();
        assert_eq!(lan_certificate(&state, ip).unwrap().1, pin);
        let certificate = fs::read(state.join(format!("lan-{ip}/cert.pem"))).unwrap();
        let host = DesktopHost::bind(&state, &company, ip, 0, Some((tls, pin.clone()))).unwrap();
        assert_eq!(host.pin.as_deref(), Some(pin.as_str()));
        let url = format!("https://{}/v1/company/overview", host.addr);
        let client = || reqwest::blocking::Client::builder().no_proxy().timeout(Duration::from_secs(3));
        assert!(client().build().unwrap().get(&url).send().is_err());
        let trusted = client().add_root_certificate(reqwest::Certificate::from_pem(&certificate).unwrap())
            .max_tls_version(reqwest::tls::Version::TLS_1_2).build().unwrap();
        assert_eq!(trusted.get(url).send().unwrap().status(), StatusCode::UNAUTHORIZED);
    }

    #[test]
    fn desktop_host_binds_only_to_loopback_and_stops_on_drop() {
        let directory = tempfile::tempdir().unwrap();
        let state = directory.path().join("private");
        let company = directory.path().join("books.sqlite");
        Store::open(company.clone()).unwrap().save(&Data::demo()).unwrap();
        assert!(DesktopHost::start(&state, &company, 0).is_err());
        set_password(&state, "owner", "desktop-host-test-password").unwrap();
        let host = DesktopHost::start(&state, &company, 0).unwrap();
        let addr = host.addr;
        assert_eq!(addr.ip(), Ipv4Addr::LOCALHOST);
        let client = reqwest::blocking::Client::builder().no_proxy()
            .timeout(Duration::from_secs(3)).build().unwrap();
        let response = client.get(format!("http://{addr}/v1/company/overview")).send().unwrap();
        assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
        assert!(DesktopHost::start(&state, &company, addr.port()).is_err());
        drop(host);
        assert!(std::net::TcpStream::connect_timeout(&addr, Duration::from_secs(1)).is_err());
    }

    async fn request(
        router: &Router,
        method: &str,
        action: &str,
        body: Value,
        token: Option<&str>,
    ) -> (StatusCode, Value) {
        let uri = if action.starts_with('/') {
            action.to_owned()
        } else {
            format!("/v1/auth/{action}")
        };
        let mut req = Request::builder()
            .method(method)
            .uri(uri)
            .header(header::CONTENT_TYPE, "application/json");
        if let Some(token) = token {
            req = req.header(header::AUTHORIZATION, format!("Bearer {token}"));
        }
        let response = router
            .clone()
            .oneshot(req.body(Body::from(body.to_string())).unwrap())
            .await
            .unwrap();
        let status = response.status();
        assert_eq!(response.headers()[header::CACHE_CONTROL], "no-store");
        let value =
            serde_json::from_slice(&to_bytes(response.into_body(), 512 * 1024).await.unwrap())
                .unwrap_or(Value::Null);
        (status, value)
    }

    #[tokio::test]
    async fn enrolled_device_and_password_are_required_and_sessions_are_revocable() {
        let dir = std::env::temp_dir().join(format!(
            "shopledger-auth-{}",
            registry::hex(&random::<16>().unwrap())
        ));
        let password = "fixture-password-only";
        let username = "owner";
        set_password(&dir, username, password).unwrap();
        let stored = fs::read_to_string(dir.join("credentials.json")).unwrap();
        assert!(!stored.contains(password));
        assert!(stored.contains("$argon2id$"));
        let origin = "https://books.example.com/";
        let (device, invite, _) =
            registry::issue(&dir, origin, "Test laptop", chrono::Utc::now()).unwrap();
        let decoded: Value = serde_json::from_str(&invite).unwrap();
        let secret = decoded["secret"].as_str().unwrap();
        let key = SigningKey::from_bytes(&[42; 32]);
        let pubkey = registry::hex(key.verifying_key().as_bytes());
        let proof = key.sign(
            format!("shopledger-enrollment-v1\n{origin}\n{device}\n{secret}\n{pubkey}").as_bytes(),
        );
        let company_path = dir.join("fixture.sqlite");
        let store = Store::open(company_path.clone()).unwrap();
        let mut company = crate::data::Data::demo();
        company.settings.shop = "Remote fixture shop".into();
        company.settings.lock_date = "2020-01-01".into();
        company.ops.smtp_email = "internal-config@example.test".into();
        company.ops.attachments.push(crate::ops::Attachment {
            expense: company.expenses[0].id,
            file: "receipt-fixture.png".into(),
            label: "Synthetic receipt".into(),
        });
        store.save(&company).unwrap();
        drop(store);
        fs::create_dir(dir.join("receipts")).unwrap();
        fs::write(
            dir.join("receipts/receipt-fixture.png"),
            b"synthetic receipt",
        )
        .unwrap();
        let mut host = Host::open(dir.clone()).unwrap();
        host.company = Some(Arc::new(company_path));
        let read_only = router(host.clone());
        host.allow_payments = true;
        host.allow_backups = true;
        host.allow_bills = true;
        host.allow_invoices = true;
        let app = router(host);
        let overview_uri = "/v1/company/overview";
        assert_eq!(
            request(&app, "GET", overview_uri, Value::Null, None)
                .await
                .0,
            StatusCode::UNAUTHORIZED
        );
        let mut enrollment = json!({"username": username, "password": "incorrect", "request": {
            "id": device, "secret": secret, "public_key": pubkey, "signature": registry::hex(&proof.to_bytes())
        }});
        assert_eq!(
            request(&app, "POST", "enroll", enrollment.clone(), None)
                .await
                .0,
            StatusCode::UNAUTHORIZED
        );
        enrollment["password"] = json!(password);
        assert_eq!(
            request(&app, "POST", "enroll", enrollment.clone(), None)
                .await
                .0,
            StatusCode::NO_CONTENT
        );
        assert_eq!(
            request(&app, "POST", "enroll", enrollment, None).await.0,
            StatusCode::UNAUTHORIZED
        );

        let login_body = || async {
            let (status, body) =
                request(&app, "POST", "challenge", json!({"device": device}), None).await;
            assert_eq!(status, StatusCode::OK);
            let challenge = body["challenge"].as_str().unwrap();
            let sig = key.sign(login_message(origin, &device, challenge).as_bytes());
            json!({"username": username, "password": password, "device": device,
                "challenge": challenge, "signature": registry::hex(&sig.to_bytes())})
        };
        let points = dir.join("restore-points");
        fs::write(&points, b"not a directory").unwrap();
        let (status, body) = request(&app, "POST", "login", login_body().await, None).await;
        assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE);
        assert!(body["token"].is_null());
        let (status, _) = request(&read_only, "POST", "login", login_body().await, None).await;
        assert_eq!(status, StatusCode::OK);
        fs::remove_file(&points).unwrap();

        let login = login_body().await;
        let (status, body) = request(&app, "POST", "login", login.clone(), None).await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(fs::read_dir(&points).unwrap().count(), 2);
        let token = body["token"].as_str().unwrap();
        let (status, overview) = request(&app, "GET", overview_uri, Value::Null, Some(token)).await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(overview["name"], "Remote fixture shop");
        assert_eq!(overview["mobile_workspaces"], true);
        assert_eq!(overview.as_object().unwrap().len(), 8);
        let documents = overview["documents"].as_array().unwrap();
        assert_eq!(documents.len(), company.invoices.len().min(50));
        assert!(!documents.is_empty());
        assert!(documents
            .windows(2)
            .all(|pair| pair[0]["date"].as_str() >= pair[1]["date"].as_str()));
        assert!(documents
            .iter()
            .all(|row| row.as_object().is_some_and(|row| row.len() == 8)));
        assert!(!overview
            .to_string()
            .contains("internal-config@example.test"));
        let backup_password = "separate-backup-fixture";
        let archive_request = || {
            Request::builder()
                .method("POST")
                .uri("/v1/company/backup")
                .header(header::AUTHORIZATION, format!("Bearer {token}"))
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(json!({"password": backup_password}).to_string()))
                .unwrap()
        };
        assert_eq!(
            read_only
                .clone()
                .oneshot(archive_request())
                .await
                .unwrap()
                .status(),
            StatusCode::FORBIDDEN
        );
        let archive = app.clone().oneshot(archive_request()).await.unwrap();
        assert_eq!(archive.status(), StatusCode::OK);
        assert_eq!(archive.headers()[header::CACHE_CONTROL], "no-store");
        let mut bytes = to_bytes(archive.into_body(), remote_backup::LIMIT)
            .await
            .unwrap()
            .to_vec();
        let archive_path = dir.join("download.slbackup");
        fs::write(&archive_path, &bytes).unwrap();
        let verified = dir.join("verified");
        assert!(remote_backup::unpack(&archive_path, &verified, "wrong-password-fixture").is_err());
        assert!(!verified.exists());
        remote_backup::unpack(&archive_path, &verified, backup_password).unwrap();
        assert_eq!(
            Store::read_backup(&verified.join("books.sqlite"))
                .unwrap()
                .settings
                .shop,
            company.settings.shop
        );
        assert_eq!(
            fs::read(verified.join("receipts/receipt-fixture.png")).unwrap(),
            b"synthetic receipt"
        );
        assert!(!verified.join("credentials.json").exists());
        assert!(remote_backup::unpack(&archive_path, &verified, backup_password).is_err());
        *bytes.last_mut().unwrap() ^= 1;
        fs::write(&archive_path, &bytes).unwrap();
        assert!(
            remote_backup::unpack(&archive_path, &dir.join("damaged"), backup_password).is_err()
        );
        let row = documents
            .iter()
            .find(|row| row["due"].as_i64().is_some_and(|due| due >= 100))
            .unwrap();
        let payments_uri = "/v1/company/payments";
        let payment = json!({"invoice": row["id"], "expected_due": row["due"],
            "expected_payment_count": row["payment_count"], "amount": 100,
            "method": "Cash", "date": crate::data::today(), "reference": "Remote fixture"});
        assert_eq!(
            request(
                &read_only,
                "POST",
                payments_uri,
                payment.clone(),
                Some(token)
            )
            .await
            .0,
            StatusCode::FORBIDDEN
        );
        assert_eq!(
            request(&app, "POST", payments_uri, payment.clone(), None)
                .await
                .0,
            StatusCode::UNAUTHORIZED
        );
        let mut closed = payment.clone();
        closed["date"] = json!(company.settings.lock_date);
        assert_eq!(
            request(&app, "POST", payments_uri, closed, Some(token))
                .await
                .0,
            StatusCode::FORBIDDEN
        );
        assert_eq!(fs::read_dir(&points).unwrap().count(), 2);
        let saved_points = dir.join("saved-points");
        fs::rename(&points, &saved_points).unwrap();
        fs::write(&points, b"not a directory").unwrap();
        assert_eq!(
            request(&app, "POST", payments_uri, payment.clone(), Some(token))
                .await
                .0,
            StatusCode::SERVICE_UNAVAILABLE
        );
        fs::remove_file(&points).unwrap();
        fs::rename(saved_points, &points).unwrap();
        let receipt = dir.join("receipts/receipt-fixture.png");
        let receipt_bytes = fs::read(&receipt).unwrap();
        fs::remove_file(&receipt).unwrap();
        assert_eq!(
            request(&app, "POST", payments_uri, payment.clone(), Some(token))
                .await
                .0,
            StatusCode::SERVICE_UNAVAILABLE
        );
        assert_eq!(fs::read_dir(&points).unwrap().count(), 2);
        assert_eq!(
            Store::read_backup(&dir.join("fixture.sqlite"))
                .unwrap()
                .payments
                .len(),
            company.payments.len()
        );
        fs::write(receipt, receipt_bytes).unwrap();
        assert_eq!(
            request(&app, "POST", payments_uri, payment.clone(), Some(token))
                .await
                .0,
            StatusCode::NO_CONTENT
        );
        assert_eq!(
            request(&app, "POST", payments_uri, payment, Some(token))
                .await
                .0,
            StatusCode::CONFLICT
        );
        let backups = fs::read_dir(&points)
            .unwrap()
            .map(|entry| entry.unwrap().path())
            .collect::<Vec<_>>();
        let backup = backups
            .iter()
            .find(|path| path.extension().is_some_and(|ext| ext == "sqlite"))
            .unwrap();
        assert_eq!(backups.len(), 4);
        let listed = remote_backup::list_restore_points(&dir).unwrap();
        assert_eq!(listed.len(), 2);
        assert!(listed.windows(2).all(|pair| pair[0] > pair[1]));
        assert!(listed.iter().all(|name| points.join(name).is_file()));
        let recovered = dir.join("recovered-point");
        let name = backup.file_name().unwrap().to_str().unwrap();
        remote_backup::recover_restore_point(&dir, name, &recovered).unwrap();
        assert_eq!(
            Store::read_backup(&recovered.join("books.sqlite"))
                .unwrap()
                .payments
                .len(),
            company.payments.len()
        );
        assert_eq!(
            fs::read(recovered.join("receipts/receipt-fixture.png")).unwrap(),
            b"synthetic receipt"
        );
        assert!(remote_backup::recover_restore_point(&dir, name, &recovered).is_err());
        assert!(remote_backup::recover_restore_point(
            &dir,
            "../fixture.sqlite",
            &dir.join("invalid")
        )
        .is_err());
        assert!(!recovered.join("credentials.json").exists());
        fs::remove_file(
            backup
                .with_extension("receipts")
                .join("receipt-fixture.png"),
        )
        .unwrap();
        let incomplete = dir.join("incomplete-point");
        assert!(
            remote_backup::recover_restore_point(&dir, name, &incomplete)
                .unwrap_err()
                .contains("receipt")
        );
        assert!(!incomplete.exists());
        assert_eq!(
            Store::read_backup(backup).unwrap().payments.len(),
            company.payments.len()
        );
        assert_eq!(
            Store::read_backup(&dir.join("fixture.sqlite"))
                .unwrap()
                .payments
                .len(),
            company.payments.len() + 1
        );
        assert_eq!(
            request(&app, "POST", overview_uri, Value::Null, Some(token))
                .await
                .0,
            StatusCode::METHOD_NOT_ALLOWED
        );
        assert_eq!(
            request(&app, "POST", "login", login, None).await.0,
            StatusCode::UNAUTHORIZED
        );
        assert_eq!(
            request(&app, "GET", "session", Value::Null, Some(token))
                .await
                .0,
            StatusCode::NO_CONTENT
        );
        let current = Store::read_backup(&dir.join("fixture.sqlite")).unwrap();
        let account = overview["bill_options"]["accounts"][0].as_str().unwrap();
        let mut bill = json!({"expected_next": current.next, "vendor": "Remote fixture supplier",
        "date": crate::data::today(), "due": "", "lines": [
            {"description": "Synthetic shop supplies", "account": account, "net": 1000, "hst": 130, "claimable": 100}
        ]});
        let bills = "/v1/company/bills";
        assert_eq!(
            request(&read_only, "POST", bills, bill.clone(), Some(token))
                .await
                .0,
            StatusCode::FORBIDDEN
        );
        assert_eq!(
            request(&app, "POST", bills, bill.clone(), None).await.0,
            StatusCode::UNAUTHORIZED
        );
        bill["lines"][0]["account"] = json!("Accounts receivable");
        assert_eq!(
            request(&app, "POST", bills, bill.clone(), Some(token))
                .await
                .0,
            StatusCode::UNPROCESSABLE_ENTITY
        );
        bill["lines"][0]["account"] = json!(account);
        assert_eq!(
            request(&app, "POST", bills, bill.clone(), Some(token))
                .await
                .0,
            StatusCode::NO_CONTENT
        );
        assert_eq!(
            request(&app, "POST", bills, bill, Some(token)).await.0,
            StatusCode::CONFLICT
        );
        let posted = Store::read_backup(&dir.join("fixture.sqlite")).unwrap();
        assert_eq!(posted.expenses.len(), current.expenses.len() + 1);
        let expense = posted.expenses.last().unwrap();
        assert_eq!(
            expense.due,
            current.vendor_due_date(&expense.vendor, &expense.date)
        );
        assert_eq!(posted.bill_balance(expense), 1130);
        assert_eq!(
            posted.ops.purchase_lines.last().unwrap().expense,
            expense.id
        );
        assert_eq!(
            posted
                .journal
                .last()
                .unwrap()
                .splits
                .iter()
                .map(|(_, amount)| amount)
                .sum::<i64>(),
            0
        );
        assert_eq!(
            fs::read_dir(&points)
                .unwrap()
                .filter(|e| e
                    .as_ref()
                    .unwrap()
                    .path()
                    .extension()
                    .is_some_and(|ext| ext == "sqlite"))
                .count(),
            3
        );

        let invoice_options = &overview["invoice_options"];
        let vehicle = &invoice_options["vehicles"][0];
        let date = crate::data::today();
        let invoice = json!({"expected_next":posted.next,"customer":vehicle["customer"],
            "vehicle":vehicle["index"],"fingerprint":vehicle["fingerprint"],"date":date,"due":"",
            "lines":[{"description":"Test service","category":"Labour","quantity":2,"unit_price":5000,"taxable":true},
            {"description":"Test part","category":"Parts","quantity":1,"unit_price":1200,"taxable":false}]});
        let invoices = "/v1/company/invoices";
        assert_eq!(
            request(&read_only, "POST", invoices, invoice.clone(), Some(token))
                .await
                .0,
            StatusCode::FORBIDDEN
        );
        assert_eq!(
            request(&app, "POST", invoices, invoice.clone(), None)
                .await
                .0,
            StatusCode::UNAUTHORIZED
        );
        let mut stale = invoice.clone();
        stale["fingerprint"] = json!("stale");
        assert_eq!(
            request(&app, "POST", invoices, stale, Some(token)).await.0,
            StatusCode::CONFLICT
        );
        assert_eq!(
            request(&app, "POST", invoices, invoice.clone(), Some(token))
                .await
                .0,
            StatusCode::NO_CONTENT
        );
        assert_eq!(
            request(&app, "POST", invoices, invoice, Some(token))
                .await
                .0,
            StatusCode::CONFLICT
        );
        let updated = Store::read_backup(&dir.join("fixture.sqlite")).unwrap();
        assert_eq!(updated.invoices.len(), posted.invoices.len() + 1);
        let invoice = updated.invoices.last().unwrap();
        assert_eq!(invoice.number, posted.next_document_number(false));
        assert_eq!(
            invoice.due,
            posted.customer_due_date(invoice.customer, &date)
        );
        assert_eq!(
            invoice.hst(),
            crate::data::tax(10000, posted.tax_rate(&date))
        );
        assert_eq!(
            updated
                .journal
                .last()
                .unwrap()
                .splits
                .iter()
                .map(|(_, amount)| amount)
                .sum::<i64>(),
            0
        );
        assert_eq!(
            fs::read_dir(&points)
                .unwrap()
                .filter(|e| e
                    .as_ref()
                    .unwrap()
                    .path()
                    .extension()
                    .is_some_and(|ext| ext == "sqlite"))
                .count(),
            4
        );

        set_password(&dir, username, password).unwrap();
        assert_eq!(
            request(&app, "GET", "session", Value::Null, Some(token))
                .await
                .0,
            StatusCode::UNAUTHORIZED
        );

        let (status, body) = request(&app, "POST", "login", login_body().await, None).await;
        assert_eq!(status, StatusCode::OK);
        let token = body["token"].as_str().unwrap();
        assert_eq!(
            request(&app, "DELETE", "session", Value::Null, Some(token))
                .await
                .0,
            StatusCode::NO_CONTENT
        );
        assert_eq!(
            request(&app, "GET", "session", Value::Null, Some(token))
                .await
                .0,
            StatusCode::UNAUTHORIZED
        );
        let (status, body) = request(&app, "POST", "login", login_body().await, None).await;
        assert_eq!(status, StatusCode::OK);
        let token = body["token"].as_str().unwrap();
        registry::revoke(&dir, &device).unwrap();
        assert_eq!(
            request(&app, "GET", overview_uri, Value::Null, Some(token))
                .await
                .0,
            StatusCode::UNAUTHORIZED
        );
        assert_eq!(
            request(&app, "GET", "session", Value::Null, Some(token))
                .await
                .0,
            StatusCode::UNAUTHORIZED
        );
        assert_eq!(
            request(&app, "POST", "challenge", json!({"device": device}), None)
                .await
                .0,
            StatusCode::UNAUTHORIZED
        );
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn preflight_validates_company_and_tls_without_binding_a_socket() {
        let dir = tempfile::tempdir().unwrap();
        let state = dir.path().join("private");
        let books = dir.path().join("sample.sqlite");
        let chain = dir.path().join("chain.pem");
        let key = dir.path().join("key.pem");
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port().to_string();
        let arg = |path: &Path| path.to_str().unwrap().to_owned();
        let local = vec!["check-local".into(), arg(&state), port.clone(), arg(&books)];
        assert!(run(&local).is_err());
        set_password(&state, "owner", "preflight-fixture-password").unwrap();
        assert!(run(&local).unwrap_err().contains("Cannot locate company"));
        Store::open(books.clone())
            .unwrap()
            .save(&Data::default())
            .unwrap();
        run(&local).unwrap();
        let mut tls = vec![
            "check-https".into(),
            arg(&state),
            port,
            arg(&chain),
            arg(&key),
            arg(&books),
            "--allow-payments".into(),
        ];
        assert!(run(&tls).is_err());
        let rcgen::CertifiedKey { cert, signing_key } =
            rcgen::generate_simple_self_signed(vec!["localhost".into()]).unwrap();
        fs::write(&chain, cert.pem()).unwrap();
        fs::write(&key, signing_key.serialize_pem()).unwrap();
        run(&tls).unwrap();
        tls.push("--unknown".into());
        assert!(run(&tls).is_err());
        assert!(!state.join("restore-points").exists());
    }

    #[test]
    fn session_has_idle_and_absolute_expiration() {
        let start = Instant::now();
        let session = Session {
            device: String::new(),
            credentials: [0; 32],
            created: start,
            last_used: start,
        };
        assert!(session.valid(start + SESSION_IDLE - Duration::from_secs(1)));
        assert!(!session.valid(start + SESSION_IDLE));
        let active = Session {
            last_used: start + SESSION_MAX,
            ..session
        };
        assert!(!active.valid(start + SESSION_MAX));
    }
}
