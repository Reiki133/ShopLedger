use crate::remote_host::{RecordBillLine, BILL_LINE_LIMIT, BILL_NET_LIMIT};
use crate::{
    data::{cents, date_valid, money, today},
    remote_host::{
        login_message, BillDetail, BillOptions, CompanyOverview, ConvertEstimate, CorrectPrice,
        DocumentDetail, InvoiceInput, InvoiceInputLine, InvoiceOptions, NewCustomer, RecordBill,
        RecordBillPayment, RecordPayment, INVOICE_CATEGORIES, PAYMENT_METHODS,
    },
    remote_invites as registry,
    runtime::keyring,
    ui::reporting_ui::ProfitSummary,
};
use ed25519_dalek::{Signer, SigningKey};
use eframe::egui::{self, CentralPanel, Context, TextEdit};
use reqwest::{
    blocking::{Client, RequestBuilder},
    Method, StatusCode,
};
use serde::{de::DeserializeOwned, Deserialize, Serialize};
use serde_json::json;
use sha2::{Digest, Sha256};
use std::{
    io::Read,
    sync::{mpsc, Arc},
    time::Duration,
};
use tokio_rustls::rustls::{
    self,
    client::{
        danger::{HandshakeSignatureValid, ServerCertVerified, ServerCertVerifier},
        Resumption, WebPkiServerVerifier,
    },
    crypto::{verify_tls12_signature, verify_tls13_signature, CryptoProvider},
    pki_types::{CertificateDer, ServerName, UnixTime},
    CertificateError, DigitallySignedStruct, RootCertStore, SignatureScheme,
};
use url::{Host, Url};
use zeroize::Zeroizing;

const PROFILE: &str = "remote-profile-v1";
const SCOPE: &str = "remote-client";

#[derive(Clone, Serialize, Deserialize)]
struct Profile {
    server: String,
    id: String,
    username: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pin: Option<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Invitation {
    version: u8,
    server: String,
    id: String,
    secret: String,
    #[serde(skip)]
    pin: Option<String>,
}

impl Invitation {
    fn parse(input: &str) -> Result<Self, String> {
        let input = input.trim();
        if input.len() > 4096 {
            return Err("Invitation is too large".into());
        }
        const INVALID_LINK: &str = "Paste the secret key, a pairing link, or scan the pairing QR payload";
        let invite: Self = if input.starts_with('{') {
            serde_json::from_str(input).map_err(|_| "Paste the full device invitation")?
        } else if let Some(qr) = input.strip_prefix("shopledger-pair-v1|") {
            let parts: Vec<&str> = qr.split('|').collect();
            if parts.len() != 6 {
                return Err("This is not a ShopLedger pairing QR payload".into());
            }
            let [mode, ip, port, id, secret, pin] = parts.as_slice() else { unreachable!() };
            let ip: std::net::Ipv4Addr = ip.parse().map_err(|_| "Invalid IP address in pairing QR payload")?;
            let port: u16 = port.parse().ok().filter(|p| *p != 0).ok_or("Invalid port in pairing QR payload")?;
            match *mode {
                "direct" => { crate::remote_host::public_ipv4(&ip.to_string())?; }
                "lan" => {
                    let [a, b, ..] = ip.octets();
                    if !(ip.is_private() || ip.is_loopback() || (a == 100 && (64..=127).contains(&b))) {
                        return Err("LAN pairing requires a private LAN or VPN IPv4 address".into());
                    }
                }
                _ => return Err("This is not a ShopLedger pairing QR payload".into()),
            }
            Self {
                version: 1,
                server: if port == 443 { format!("https://{ip}/") } else { format!("https://{ip}:{port}/") },
                id: (*id).into(),
                secret: (*secret).into(),
                pin: Some((*pin).into()),
            }
        } else if let Some((id, secret)) = input.split_once('-').filter(|(id, secret)| {
            registry::decode_hex::<16>(id).is_some() && registry::decode_hex::<32>(secret).is_some()
        }).or_else(|| {
            registry::decode_hex::<48>(input).map(|_| (&input[..32], &input[32..]))
        }) {
            // A bare secret key carries no address; IP and port are typed separately.
            Self {
                version: 1,
                server: String::new(),
                id: id.into(),
                secret: secret.into(),
                pin: None,
            }
        } else {
            let (server, fragment) = input.split_once('#').ok_or(INVALID_LINK)?;
            let (code, pin) = if let Some(pinned) = fragment
                .strip_prefix("shopledger-lan-v1-")
                .or_else(|| fragment.strip_prefix("shopledger-direct-v1-"))
            {
                let (code, pin) = pinned.split_once('-').ok_or(INVALID_LINK)?;
                (code, Some(pin.to_owned()))
            } else {
                (
                    fragment.strip_prefix("shopledger-v1-").ok_or(INVALID_LINK)?,
                    None,
                )
            };
            if registry::decode_hex::<48>(code).is_none() {
                return Err(INVALID_LINK.into());
            }
            Self {
                version: 1,
                server: server.into(),
                id: code[..32].into(),
                secret: code[32..].into(),
                pin,
            }
        };
        if invite.version != 1 || registry::decode_hex::<32>(&invite.secret).is_none() {
            return Err("Invalid device invitation".into());
        }
        registry::checked_id(&invite.id)?;
        if invite.server.is_empty() {
            if invite.pin.is_some() {
                return Err("Invalid device invitation".into());
            }
            return Ok(invite);
        }
        let url = origin(&invite.server)?;
        if let Some(pin) = &invite.pin {
            pinned_identity(&url, pin)?;
        }
        Ok(invite)
    }

    fn with_manual_address(mut self, ip: &str, port: &str) -> Result<Self, String> {
        if self.server.is_empty() {
            self.server = manual_origin(ip, port)?;
        }
        Ok(self)
    }
}

fn origin(server: &str) -> Result<Url, String> {
    let url = Url::parse(server).map_err(|_| "Invalid ShopLedger server address")?;
    if url.scheme() != "https"
        || !url.has_host()
        || !url.username().is_empty()
        || url.password().is_some()
        || url.path() != "/"
        || url.query().is_some()
        || url.fragment().is_some()
        || url.as_str() != server
    {
        return Err("ShopLedger requires a canonical HTTPS server origin".into());
    }
    Ok(url)
}

fn manual_origin(ip: &str, port: &str) -> Result<String, String> {
    let ip: std::net::Ipv4Addr = ip.trim().parse()
        .map_err(|_| "Enter the shop computer's IPv4 address".to_string())?;
    let [a, b, ..] = ip.octets();
    if crate::remote_host::public_ipv4(&ip.to_string()).is_err()
        && !ip.is_private() && !ip.is_loopback()
        && !(a == 100 && (64..=127).contains(&b))
    {
        return Err("Enter a private or public IPv4 address, not a reserved one".into());
    }
    let port: u16 = port.trim().parse().ok().filter(|p| *p != 0)
        .ok_or("Enter a port between 1 and 65535")?;
    Ok(if port == 443 { format!("https://{ip}/") } else { format!("https://{ip}:{port}/") })
}

fn pinned_identity(url: &Url, pin: &str) -> Result<([u8; 32], ServerName<'static>), String> {
    let pin = registry::decode_hex::<32>(pin).ok_or("Invalid ShopLedger certificate pin")?;
    let ip = match url.host() {
        Some(Host::Ipv4(ip)) => std::net::IpAddr::V4(ip),
        Some(Host::Ipv6(ip)) => std::net::IpAddr::V6(ip),
        _ => return Err("Pinned ShopLedger pairing requires an IP address".into()),
    };
    Ok((pin, ServerName::from(ip)))
}

#[derive(Debug)]
struct PinnedCertificate {
    pin: [u8; 32],
    name: ServerName<'static>,
    provider: Arc<CryptoProvider>,
}

impl ServerCertVerifier for PinnedCertificate {
    fn verify_server_cert(
        &self,
        leaf: &CertificateDer<'_>,
        _intermediates: &[CertificateDer<'_>],
        name: &ServerName<'_>,
        _ocsp: &[u8],
        now: UnixTime,
    ) -> Result<ServerCertVerified, rustls::Error> {
        if name != &self.name {
            return Err(CertificateError::NotValidForName.into());
        }
        if <[u8; 32]>::from(Sha256::digest(leaf.as_ref())) != self.pin {
            return Err(CertificateError::ApplicationVerificationFailure.into());
        }

        // The matching self-signed leaf is the only trust anchor. WebPKI still
        // checks its validity period, server usage, and IP subject alternative name.
        let mut roots = RootCertStore::empty();
        roots.add(leaf.clone())?;
        let verifier =
            WebPkiServerVerifier::builder_with_provider(Arc::new(roots), self.provider.clone())
                .build()
                .map_err(|_| CertificateError::ApplicationVerificationFailure)?;
        verifier.verify_server_cert(leaf, &[], name, &[], now)
    }

    fn verify_tls12_signature(
        &self,
        message: &[u8],
        cert: &CertificateDer<'_>,
        signature: &DigitallySignedStruct,
    ) -> Result<HandshakeSignatureValid, rustls::Error> {
        verify_tls12_signature(
            message,
            cert,
            signature,
            &self.provider.signature_verification_algorithms,
        )
    }

    fn verify_tls13_signature(
        &self,
        message: &[u8],
        cert: &CertificateDer<'_>,
        signature: &DigitallySignedStruct,
    ) -> Result<HandshakeSignatureValid, rustls::Error> {
        verify_tls13_signature(
            message,
            cert,
            signature,
            &self.provider.signature_verification_algorithms,
        )
    }

    fn supported_verify_schemes(&self) -> Vec<SignatureScheme> {
        self.provider
            .signature_verification_algorithms
            .supported_schemes()
    }
}

/// Accepts the first certificate seen for a typed address and remembers its
/// fingerprint so the profile can be pinned from then on.
#[derive(Debug)]
struct FirstUseCertificate {
    captured: Arc<std::sync::Mutex<Option<String>>>,
    provider: Arc<CryptoProvider>,
}

impl ServerCertVerifier for FirstUseCertificate {
    fn verify_server_cert(
        &self,
        leaf: &CertificateDer<'_>,
        _intermediates: &[CertificateDer<'_>],
        _name: &ServerName<'_>,
        _ocsp: &[u8],
        _now: UnixTime,
    ) -> Result<ServerCertVerified, rustls::Error> {
        if let Ok(mut slot) = self.captured.lock() {
            *slot = Some(registry::hex(&Sha256::digest(leaf.as_ref())));
        }
        Ok(ServerCertVerified::assertion())
    }

    fn verify_tls12_signature(
        &self,
        message: &[u8],
        cert: &CertificateDer<'_>,
        signature: &DigitallySignedStruct,
    ) -> Result<HandshakeSignatureValid, rustls::Error> {
        verify_tls12_signature(
            message,
            cert,
            signature,
            &self.provider.signature_verification_algorithms,
        )
    }

    fn verify_tls13_signature(
        &self,
        message: &[u8],
        cert: &CertificateDer<'_>,
        signature: &DigitallySignedStruct,
    ) -> Result<HandshakeSignatureValid, rustls::Error> {
        verify_tls13_signature(
            message,
            cert,
            signature,
            &self.provider.signature_verification_algorithms,
        )
    }

    fn supported_verify_schemes(&self) -> Vec<SignatureScheme> {
        self.provider
            .signature_verification_algorithms
            .supported_schemes()
    }
}

#[derive(Clone)]
struct RemoteHttp {
    client: Client,
    origin: Url,
}

impl RemoteHttp {
    fn new(profile: &Profile) -> Result<Self, String> {
        let origin = origin(&profile.server)?;
        let mut builder = Client::builder()
            .https_only(true)
            .redirect(reqwest::redirect::Policy::none())
            .timeout(Duration::from_secs(15));
        if let Some(pin) = &profile.pin {
            let (pin, name) = pinned_identity(&origin, pin)?;
            #[allow(deprecated)] // Match the host's ring TLS provider.
            let provider = Arc::new(rustls::crypto::ring::default_provider());
            let mut tls = rustls::ClientConfig::builder_with_provider(provider.clone())
                .with_safe_default_protocol_versions()
                .map_err(|_| "Could not initialize pinned HTTPS")?
                .dangerous()
                .with_custom_certificate_verifier(Arc::new(PinnedCertificate {
                    pin,
                    name,
                    provider,
                }))
                .with_no_client_auth();
            // Require a fresh certificate check on each new TLS connection.
            tls.resumption = Resumption::disabled();
            builder = builder.no_proxy().use_preconfigured_tls(tls);
        }
        let client = builder.build().map_err(|_| "Could not initialize HTTPS")?;
        Ok(Self { client, origin })
    }

    fn new_tofu(profile: &Profile) -> Result<(Self, Arc<std::sync::Mutex<Option<String>>>), String> {
        let origin = origin(&profile.server)?;
        let captured = Arc::new(std::sync::Mutex::new(None));
        #[allow(deprecated)]
        let provider = Arc::new(rustls::crypto::ring::default_provider());
        let mut tls = rustls::ClientConfig::builder_with_provider(provider.clone())
            .with_safe_default_protocol_versions()
            .map_err(|_| "Could not initialize HTTPS")?
            .dangerous()
            .with_custom_certificate_verifier(Arc::new(FirstUseCertificate {
                captured: captured.clone(),
                provider,
            }))
            .with_no_client_auth();
        tls.resumption = Resumption::disabled();
        let client = Client::builder()
            .https_only(true)
            .redirect(reqwest::redirect::Policy::none())
            .timeout(Duration::from_secs(15))
            .no_proxy()
            .use_preconfigured_tls(tls)
            .build()
            .map_err(|_| "Could not initialize HTTPS")?;
        Ok((Self { client, origin }, captured))
    }

    fn request(&self, method: Method, path: &str) -> Result<RequestBuilder, String> {
        let url = self
            .origin
            .join(path)
            .map_err(|_| "Invalid server endpoint")?;
        if url.origin() != self.origin.origin()
            || !url.username().is_empty()
            || url.password().is_some()
            || url.fragment().is_some()
        {
            return Err("Request does not match the approved ShopLedger server".into());
        }
        Ok(self.client.request(method, url))
    }
}

fn status(value: StatusCode) -> String {
    match value {
        StatusCode::UNAUTHORIZED => {
            "The server rejected the invitation, device, or sign-in details".into()
        }
        StatusCode::TOO_MANY_REQUESTS => "Too many sign-in attempts. Try again shortly.".into(),
        _ => format!("The ShopLedger server returned HTTP {}", value.as_u16()),
    }
}

fn send(request: RequestBuilder) -> Result<reqwest::blocking::Response, String> {
    request.send().map_err(|error| {
        if error.is_timeout() { "The server did not respond in time".into() }
        else { "Could not connect securely to the ShopLedger server. Check the address and HTTPS certificate.".into() }
    })
}

fn json_response<T: DeserializeOwned>(response: reqwest::blocking::Response) -> Result<T, String> {
    bounded_json_response(response, 4096)
}

fn bounded_json_response<T: DeserializeOwned>(
    response: reqwest::blocking::Response,
    limit: u64,
) -> Result<T, String> {
    if response.status() != StatusCode::OK {
        return Err(status(response.status()));
    }
    let mut bytes = Zeroizing::new(Vec::new());
    response
        .take(limit + 1)
        .read_to_end(&mut bytes)
        .map_err(|_| "Could not read server response")?;
    if bytes.len() as u64 > limit {
        return Err("Server response is too large".into());
    }
    serde_json::from_slice(&bytes).map_err(|_| "Invalid ShopLedger server response".into())
}

fn device_key(profile: &Profile, allow_new: bool) -> Result<SigningKey, String> {
    let name = registry::hex(&Sha256::digest(format!(
        "{}\n{}",
        profile.server, profile.id
    )));
    let mut raw = Zeroizing::new(match keyring(SCOPE, &name, None) {
        Ok(value) => {
            registry::decode_hex::<32>(&Zeroizing::new(value)).ok_or("Invalid saved device key")?
        }
        Err(error) if !allow_new => return Err(error),
        Err(_) => {
            let mut bytes = Zeroizing::new([0; 32]);
            getrandom::fill(bytes.as_mut()).map_err(|_| "Could not generate a device key")?;
            keyring(
                SCOPE,
                &name,
                Some(&Zeroizing::new(registry::hex(bytes.as_ref()))),
            )?;
            return Ok(SigningKey::from_bytes(&bytes));
        }
    });
    let key = SigningKey::from_bytes(&raw);
    raw.fill(0);
    Ok(key)
}

struct Connection {
    profile: Profile,
    http: RemoteHttp,
    token: Zeroizing<String>,
}

#[derive(Deserialize)]
struct Challenge {
    challenge: String,
}
#[derive(Deserialize)]
struct Token {
    token: String,
}

fn sign_in(
    http: &RemoteHttp,
    profile: &Profile,
    password: &str,
    key: &SigningKey,
) -> Result<Zeroizing<String>, String> {
    let challenge: Challenge = json_response(send(
        http.request(Method::POST, "v1/auth/challenge")?
            .json(&json!({"device":profile.id})),
    )?)?;
    registry::decode_hex::<32>(&challenge.challenge).ok_or("Invalid server challenge")?;
    let proof =
        key.sign(login_message(&profile.server, &profile.id, &challenge.challenge).as_bytes());
    let token: Token = json_response(send(
        http.request(Method::POST, "v1/auth/login")?.json(
            &json!({"device":profile.id,"username":profile.username,"password":password,
            "challenge":challenge.challenge,"signature":registry::hex(&proof.to_bytes())}),
        ),
    )?)?;
    let token = Zeroizing::new(token.token);
    registry::decode_hex::<32>(&token).ok_or("Invalid server session token")?;
    Ok(token)
}

fn connect(
    mut profile: Profile,
    invite: Option<Invitation>,
    password: &str,
) -> Result<Connection, String> {
    let key = device_key(&profile, invite.is_some())?;
    let first_use = invite.is_some() && profile.pin.is_none();
    let (mut http, captured) = if first_use {
        let (http, captured) = RemoteHttp::new_tofu(&profile)?;
        (http, Some(captured))
    } else {
        (RemoteHttp::new(&profile)?, None)
    };
    if let Some(invite) = invite {
        let response = enroll_device(&http, &profile, invite, password, &key)?;
        // An already-used invite can recover from a lost response only with the original device key.
        if !matches!(response, StatusCode::NO_CONTENT | StatusCode::UNAUTHORIZED) {
            return Err(status(response));
        }
        // A typed address pins the certificate it first connected to; the
        // sign-in below and every later session must present it.
        if let Some(slot) = &captured {
            if let Ok(guard) = slot.lock() {
                if let Some(pin) = guard.clone() {
                    profile.pin = Some(pin);
                    http = RemoteHttp::new(&profile)?;
                }
            }
        }
    }
    let token = sign_in(&http, &profile, password, &key)?;
    let saved = serde_json::to_string(&profile).map_err(|_| "Could not encode saved connection")?;
    keyring(SCOPE, PROFILE, Some(&saved))?;
    Ok(Connection {
        profile,
        http,
        token,
    })
}

fn enroll_device(
    http: &RemoteHttp,
    profile: &Profile,
    invite: Invitation,
    password: &str,
    key: &SigningKey,
) -> Result<StatusCode, String> {
    if invite.server != profile.server || invite.id != profile.id || invite.pin != profile.pin {
        return Err("Invitation does not match the selected device and server".into());
    }
    let secret = Zeroizing::new(invite.secret);
    let public = registry::hex(key.verifying_key().as_bytes());
    let message = Zeroizing::new(format!(
        "shopledger-enrollment-v1\n{}\n{}\n{}\n{public}",
        profile.server,
        profile.id,
        secret.as_str()
    ));
    let proof = key.sign(message.as_bytes());
    let response = send(http.request(Method::POST, "v1/auth/enroll")?.json(&json!({
            "username":profile.username,"password":password,"request":{
                "id":profile.id,"secret":secret.as_str(),"public_key":public,"signature":registry::hex(&proof.to_bytes())
            }
        })))?;
    Ok(response.status())
}

enum Outcome {
    BillSearch(Result<(String, crate::remote_host::BillSearchResults), String>),
    Search(Result<(String, crate::remote_host::DocumentSearchResults), String>),
    Receipt(Result<u64, String>),
    ProfitLoss(Result<ProfitSummary, String>),
    BillDetail(Result<BillDetail, String>),
    Download(Result<std::path::PathBuf, String>),
    Detail(Result<DocumentDetail, String>),
    Backup(Result<std::path::PathBuf, String>),
    Loaded(Option<Profile>),
    Connected(Result<Connection, String>),
    Disconnected(Result<(), String>),
    Overview(Result<Option<CompanyOverview>, String>),
    SessionExpired,
    Payment(Result<(), String>),
    Bill(Result<(), String>),
    Invoice(Result<(&'static str, ResetForm), String>),
}

enum ResetForm {
    ReloadDocument(u64),
    Invoice,
    Customer,
    None,
}

#[derive(Default)]
struct InvoiceForm {
    draft: bool,
    estimate: bool,
    vehicle: Option<(u64, usize, String)>,
    date: String,
    due: String,
    lines: Vec<InvoiceRow>,
}

struct InvoiceRow {
    description: String,
    category: String,
    quantity: i64,
    price: String,
    taxable: bool,
}

impl Default for InvoiceRow {
    fn default() -> Self {
        Self {
            description: String::new(),
            category: "Labour".into(),
            quantity: 1,
            price: String::new(),
            taxable: true,
        }
    }
}

impl InvoiceForm {
    fn show(&mut self, ui: &mut egui::Ui, options: &InvoiceOptions) -> Option<InvoiceInput> {
        ui.horizontal(|ui| {
            ui.selectable_value(&mut self.estimate, false, "Invoice");
            ui.selectable_value(&mut self.estimate, true, "Estimate");
        });
        if !self.estimate {
            ui.checkbox(&mut self.draft, "Save without posting");
        }
        if self.date.is_empty() {
            self.date = today();
        }
        if self.lines.is_empty() {
            self.lines.push(InvoiceRow::default());
        }
        let selection =
            |v: &crate::remote_host::VehicleOption| (v.customer, v.index, v.fingerprint.clone());
        let label = options
            .vehicles
            .iter()
            .find(|v| self.vehicle.as_ref() == Some(&selection(v)))
            .map_or("Choose customer and vehicle", |v| v.label.as_str());
        egui::ComboBox::from_id_salt("remote_invoice_vehicle")
            .selected_text(label)
            .show_ui(ui, |ui| {
                for vehicle in &options.vehicles {
                    ui.selectable_value(
                        &mut self.vehicle,
                        Some(selection(vehicle)),
                        &vehicle.label,
                    );
                }
            });
        ui.horizontal_wrapped(|ui| {
            ui.label("Document date");
            ui.add(TextEdit::singleline(&mut self.date).desired_width(95.));
            if self.estimate {
                ui.label("Uses the company's default estimate validity");
                return;
            }
            ui.label("Due date");
            ui.add(
                TextEdit::singleline(&mut self.due)
                    .hint_text("Customer terms")
                    .desired_width(110.),
            );
        });
        let mut remove = None;
        for (index, row) in self.lines.iter_mut().enumerate() {
            ui.push_id(index, |ui| {
                ui.add(
                    TextEdit::singleline(&mut row.description)
                        .hint_text("Line description")
                        .char_limit(120),
                );
                ui.horizontal_wrapped(|ui| {
                    egui::ComboBox::from_id_salt("category")
                        .selected_text(&row.category)
                        .show_ui(ui, |ui| {
                            for category in INVOICE_CATEGORIES {
                                ui.selectable_value(&mut row.category, category.into(), category);
                            }
                        });
                    ui.add(
                        egui::DragValue::new(&mut row.quantity)
                            .range(1..=10000)
                            .prefix("Qty "),
                    );
                    ui.add(
                        TextEdit::singleline(&mut row.price)
                            .hint_text("Unit price")
                            .desired_width(85.),
                    );
                    ui.checkbox(&mut row.taxable, "HST");
                    if ui.button("Remove").clicked() {
                        remove = Some(index);
                    }
                });
            });
        }
        if let Some(index) = remove {
            self.lines.remove(index);
        }
        if ui
            .add_enabled(self.lines.len() < 6, egui::Button::new("Add line"))
            .clicked()
        {
            self.lines.push(InvoiceRow::default());
        }
        let lines = self
            .lines
            .iter()
            .map(|row| {
                let price = cents(&row.price)
                    .ok()
                    .filter(|price| (0..=100_000_000).contains(price))?;
                let description = row.description.trim();
                if description.is_empty() || description.len() > 240 {
                    return None;
                }
                Some(InvoiceInputLine {
                    description: description.into(),
                    category: row.category.clone(),
                    quantity: row.quantity,
                    unit_price: Some(price),
                    taxable: row.taxable,
                    ..Default::default()
                })
            })
            .collect::<Option<Vec<_>>>();
        let request = self
            .vehicle
            .as_ref()
            .filter(|choice| options.vehicles.iter().any(|v| selection(v) == **choice))
            .zip(lines)
            .filter(|(_, lines)| {
                !lines.is_empty()
                    && lines.iter().any(|l| l.unit_price.is_some_and(|price| price > 0))
                    && date_valid(&self.date)
                    && (self.estimate
                        || self.due.is_empty()
                        || (date_valid(&self.due) && self.due >= self.date))
            })
            .map(|((customer, vehicle, fingerprint), lines)| InvoiceInput {
                draft: self.draft && !self.estimate,
                estimate: self.estimate,
                expected_next: options.next,
                customer: *customer,
                vehicle: *vehicle,
                fingerprint: fingerprint.clone(),
                date: self.date.clone(),
                due: if self.estimate {
                    String::new()
                } else {
                    self.due.clone()
                },
                lines,
                ..Default::default()
            });
        if ui
            .add_enabled(
                request.is_some(),
                egui::Button::new(if self.estimate {
                    "Save estimate"
                } else {
                    if self.draft {
                        "Save draft"
                    } else {
                        "Post invoice"
                    }
                }),
            )
            .clicked()
        {
            request
        } else {
            None
        }
    }
}

#[derive(Default)]
struct BillForm {
    vendor: String,
    date: String,
    due: String,
    lines: Vec<BillRow>,
}

#[derive(Default)]
struct BillRow {
    description: String,
    account: String,
    net: String,
    hst: String,
    claimable: i64,
}

impl BillForm {
    fn show(&mut self, ui: &mut egui::Ui, options: &BillOptions) -> Option<RecordBill> {
        if options.accounts.is_empty() {
            ui.label("No active expense accounts are available.");
            return None;
        }
        if self.date.is_empty() {
            self.date = today();
        }
        if self.lines.is_empty() {
            self.lines.push(BillRow::default());
        }
        ui.add(
            TextEdit::singleline(&mut self.vendor)
                .hint_text("Supplier")
                .char_limit(160),
        );
        ui.horizontal_wrapped(|ui| {
            ui.label("Bill date");
            ui.add(TextEdit::singleline(&mut self.date).desired_width(95.));
            ui.label("Due date");
            ui.add(
                TextEdit::singleline(&mut self.due)
                    .hint_text("Supplier terms")
                    .desired_width(115.),
            );
        });
        let mut remove = None;
        let can_remove = self.lines.len() > 1;
        egui::ScrollArea::vertical()
            .id_salt("remote_bill_lines")
            .max_height(230.)
            .show(ui, |ui| {
                for (index, row) in self.lines.iter_mut().enumerate() {
                    ui.push_id(index, |ui| {
                        ui.separator();
                        ui.horizontal_wrapped(|ui| {
                            ui.label(format!("Line {}", index + 1));
                            if can_remove && ui.small_button("Remove").clicked() {
                                remove = Some(index);
                            }
                        });
                        ui.add(
                            TextEdit::singleline(&mut row.description)
                                .hint_text("Line description")
                                .char_limit(160),
                        );
                        egui::ComboBox::from_id_salt("remote_bill_account")
                            .selected_text(if row.account.is_empty() {
                                "Choose expense account"
                            } else {
                                &row.account
                            })
                            .show_ui(ui, |ui| {
                                for account in &options.accounts {
                                    ui.selectable_value(&mut row.account, account.clone(), account);
                                }
                            });
                        ui.horizontal_wrapped(|ui| {
                            ui.label("Before tax");
                            ui.add(TextEdit::singleline(&mut row.net).desired_width(75.));
                            ui.label("HST");
                            ui.add(
                                TextEdit::singleline(&mut row.hst)
                                    .hint_text("0.00")
                                    .desired_width(65.),
                            );
                            ui.add(
                                egui::DragValue::new(&mut row.claimable)
                                    .range(0..=100)
                                    .suffix("% claimable"),
                            );
                        });
                    });
                }
            });
        if let Some(index) = remove {
            self.lines.remove(index);
        }
        if ui
            .add_enabled(
                self.lines.len() < BILL_LINE_LIMIT,
                egui::Button::new("Add bill line"),
            )
            .clicked()
        {
            self.lines.push(BillRow::default());
        }
        let lines: Option<Vec<_>> = self
            .lines
            .iter()
            .map(|row| {
                let net = cents(&row.net)
                    .ok()
                    .filter(|amount| (1..=BILL_NET_LIMIT).contains(amount))?;
                let hst = if row.hst.trim().is_empty() {
                    0
                } else {
                    cents(&row.hst).ok()?
                };
                let description = row.description.trim();
                if !(0..=net).contains(&hst)
                    || description.is_empty()
                    || description.len() > 160
                    || !options.accounts.contains(&row.account)
                {
                    return None;
                }
                Some(RecordBillLine {
                    description: description.into(),
                    account: row.account.clone(),
                    net,
                    hst,
                    claimable: row.claimable,
                })
            })
            .collect();
        let request = lines
            .filter(|lines| {
                !self.vendor.trim().is_empty()
                    && self.vendor.trim().len() <= 160
                    && lines.iter().map(|line| line.net).sum::<i64>() <= BILL_NET_LIMIT
                    && date_valid(&self.date)
                    && (self.due.is_empty() || (date_valid(&self.due) && self.due >= self.date))
            })
            .map(|lines| RecordBill {
                expected_next: options.next,
                vendor: self.vendor.clone(),
                date: self.date.clone(),
                due: self.due.clone(),
                lines,
            });
        if let Some(bill) = &request {
            ui.label(format!(
                "Bill total: {}",
                money(bill.lines.iter().map(|line| line.net + line.hst).sum())
            ));
        }
        if ui
            .add_enabled(request.is_some(), egui::Button::new("Post unpaid bill"))
            .clicked()
        {
            request
        } else {
            None
        }
    }
}

struct PaymentForm {
    number: String,
    request: RecordPayment,
    amount: String,
}

#[derive(Default)]
struct RemoteApp {
    draft_line: Option<(usize, InvoiceRow)>,
    document_query: String,
    document_search: Option<(String, crate::remote_host::DocumentSearchResults)>,
    new_customer: NewCustomer,
    correction_line: usize,
    correction_price: String,
    correction_reason: String,
    report_open: bool,
    report_from: String,
    report_to: String,
    profit_loss: Option<ProfitSummary>,
    bill_detail: Option<BillDetail>,
    bill_payment_amount: String,
    bill_payment_date: String,
    show_bills: bool,
    bill_search: String,
    bill_results: Option<(String, crate::remote_host::BillSearchResults)>,
    detail: Option<DocumentDetail>,
    backup_password: Zeroizing<String>,
    backup_confirm: Zeroizing<String>,
    backup_notice: String,
    profile: Option<Profile>,
    connection: Option<Connection>,
    overview: Option<CompanyOverview>,
    company_disabled: bool,
    payment: Option<PaymentForm>,
    bill: BillForm,
    invoice: InvoiceForm,
    invite: Zeroizing<String>,
    pair_ip: String,
    pair_port: String,
    pair_filled_server: String,
    password: Zeroizing<String>,
    username: String,
    error: String,
    work: Option<mpsc::Receiver<Outcome>>,
}

impl RemoteApp {
    fn search_records(&mut self, ctx: &Context, bills: bool) {
        let Some(connection) = &self.connection else {
            return;
        };
        let http = connection.http.clone();
        let token = connection.token.clone();
        let query = if bills {
            &self.bill_search
        } else {
            &self.document_query
        }
        .trim()
        .to_owned();
        self.error.clear();
        self.start(ctx, move || {
            let result = (|| {
                send(
                    http.request(Method::POST, if bills {
                        "v1/company/bills/search"
                    } else {
                        "v1/company/documents/search"
                    })?
                        .bearer_auth(token.as_str())
                        .json(&json!({"query": query})),
                )
            })();
            match result {
                Ok(response) if response.status() == StatusCode::UNAUTHORIZED => {
                    Outcome::SessionExpired
                }
                Ok(response) if bills => Outcome::BillSearch(
                    bounded_json_response(response, 512 * 1024).map(|results| (query, results)),
                ),
                Ok(response) => Outcome::Search(
                    bounded_json_response(response, 512 * 1024).map(|results| (query, results)),
                ),
                Err(error) if bills => Outcome::BillSearch(Err(error)),
                Err(error) => Outcome::Search(Err(error)),
            }
        });
    }
    fn upload_receipt(&mut self, ctx: &Context, id: u64, path: std::path::PathBuf) {
        let Some(connection) = &self.connection else {
            return;
        };
        let http = connection.http.clone();
        let token = connection.token.clone();
        self.error.clear();
        self.backup_notice.clear();
        self.start(ctx, move || {
            let result = (|| {
                let limit = crate::remote_host::RECEIPT_LIMIT;
                let mut image = Vec::new();
                std::fs::File::open(path).and_then(|file| file.take((limit + 1) as u64).read_to_end(&mut image))
                    .map_err(|e| format!("Could not read receipt: {e}"))?;
                if image.is_empty() || image.len() > limit { return Err("Choose a PNG or JPEG no larger than 8 MiB.".into()); }
                let response = send(http.request(Method::POST, &format!("v1/company/bills/{id}/receipts"))?.bearer_auth(token.as_str())
                    .header(reqwest::header::CONTENT_TYPE, "application/octet-stream").body(image))
                    .map_err(|e| format!("{e} Reopen the bill to check whether the receipt was attached."))?;
                match response.status() {
                    StatusCode::NO_CONTENT => Ok(Some(id)),
                    StatusCode::UNAUTHORIZED => Ok(None),
                    StatusCode::CONFLICT => Err("The receipt is already attached or the company changed. Reopen the bill before retrying.".into()),
                    StatusCode::UNPROCESSABLE_ENTITY | StatusCode::PAYLOAD_TOO_LARGE => Err("Choose a valid PNG or JPEG up to 8 MiB and 4096 pixels per side.".into()),
                    other => Err(status(other)),
                }
            })();
            match result {
                Ok(None) => Outcome::SessionExpired,
                Ok(Some(id)) => Outcome::Receipt(Ok(id)),
                Err(error) => Outcome::Receipt(Err(error)),
            }
        });
    }
    fn load_profit_loss(&mut self, ctx: &Context) {
        let Some(connection) = &self.connection else {
            return;
        };
        let http = connection.http.clone();
        let token = connection.token.clone();
        let from = self.report_from.clone();
        let to = self.report_to.clone();
        self.profit_loss = None;
        self.error.clear();
        self.start(ctx, move || {
            let response = (|| {
                send(http.request(Method::GET, &format!("v1/company/profit-loss/{from}/{to}"))?
                    .bearer_auth(token.as_str()))
            })();
            match response {
                Ok(response) if response.status() == StatusCode::UNAUTHORIZED => {
                    Outcome::SessionExpired
                }
                Ok(response) => Outcome::ProfitLoss(bounded_json_response(response, 16 * 1024)),
                Err(error) => Outcome::ProfitLoss(Err(error)),
            }
        });
    }

    fn save_download(
        &mut self,
        ctx: &Context,
        endpoint: String,
        path: std::path::PathBuf,
        pdf: bool,
    ) {
        let Some(connection) = &self.connection else {
            return;
        };
        let http = connection.http.clone();
        let token = connection.token.clone();
        self.error.clear();
        self.start(ctx, move || {
            let result = (|| {
                let response = send(http.request(Method::GET, &endpoint)?.bearer_auth(token.as_str()))?;
                if response.status() == StatusCode::UNAUTHORIZED {
                    return Ok(None);
                }
                if response.status() != StatusCode::OK {
                    return Err(status(response.status()));
                }
                let kind = response
                    .headers()
                    .get(reqwest::header::CONTENT_TYPE)
                    .and_then(|v| v.to_str().ok())
                    .unwrap_or_default()
                    .to_owned();
                if (pdf && kind != "application/pdf")
                    || (!pdf && !matches!(kind.as_str(), "image/png" | "image/jpeg"))
                {
                    return Err("The server returned an unexpected file type".into());
                }
                let limit = if pdf {
                    crate::remote_host::PDF_LIMIT
                } else {
                    crate::remote_host::RECEIPT_DOWNLOAD_LIMIT
                };
                let size = response
                    .content_length()
                    .filter(|n| (5..=limit).contains(n))
                    .ok_or("Invalid download size")?;
                let mut bytes = Vec::new();
                response
                    .take(size + 1)
                    .read_to_end(&mut bytes)
                    .map_err(|e| e.to_string())?;
                let valid = match kind.as_str() {
                    "application/pdf" => bytes.starts_with(b"%PDF-"),
                    "image/png" => {
                        receipt_image::guess_format(&bytes).ok()
                            == Some(receipt_image::ImageFormat::Png)
                    }
                    "image/jpeg" => {
                        receipt_image::guess_format(&bytes).ok()
                            == Some(receipt_image::ImageFormat::Jpeg)
                    }
                    _ => false,
                };
                if bytes.len() as u64 != size || !valid {
                    return Err("Incomplete or invalid download".into());
                }
                let folder = path
                    .parent()
                    .filter(|p| !p.as_os_str().is_empty())
                    .unwrap_or_else(|| std::path::Path::new("."));
                let mut file =
                    tempfile::NamedTempFile::new_in(folder).map_err(|e| e.to_string())?;
                std::io::Write::write_all(&mut file, &bytes).map_err(|e| e.to_string())?;
                file.as_file().sync_all().map_err(|e| e.to_string())?;
                file.persist_noclobber(&path).map_err(|e| {
                    format!(
                        "Could not save download without replacing an existing file: {}",
                        e.error
                    )
                })?;
                Ok(Some(path))
            })();
            match result {
                Ok(None) => Outcome::SessionExpired,
                Ok(Some(path)) => Outcome::Download(Ok(path)),
                Err(error) => Outcome::Download(Err(error)),
            }
        });
    }
    fn open_record(&mut self, ctx: &Context, id: u64, bill: bool) {
        self.draft_line = None;
        self.correction_line = 0;
        self.correction_price.clear();
        self.correction_reason.clear();
        let Some(connection) = &self.connection else {
            return;
        };
        let http = connection.http.clone();
        let token = connection.token.clone();
        self.detail = None;
        self.bill_detail = None;
        self.bill_payment_amount.clear();
        self.bill_payment_date = today();
        self.error.clear();
        self.start(ctx, move || {
            let response = (|| {
                send(http.request(Method::GET, &format!(
                        "v1/company/{}/{id}",
                        if bill { "bills" } else { "documents" }
                    ))?.bearer_auth(token.as_str()))
            })();
            match response {
                Ok(response) if response.status() == StatusCode::UNAUTHORIZED => {
                    Outcome::SessionExpired
                }
                Ok(response) if bill => {
                    Outcome::BillDetail(bounded_json_response(response, 512 * 1024))
                }
                Ok(response) => Outcome::Detail(bounded_json_response(response, 512 * 1024)),
                Err(error) if bill => Outcome::BillDetail(Err(error)),
                Err(error) => Outcome::Detail(Err(error)),
            }
        });
    }

    fn download_backup(&mut self, ctx: &Context, path: std::path::PathBuf) {
        let Some(connection) = &self.connection else {
            return;
        };
        let http = connection.http.clone();
        let token = connection.token.clone();
        let password = std::mem::take(&mut self.backup_password);
        self.backup_confirm = Zeroizing::new(String::new());
        self.error.clear();
        self.backup_notice.clear();
        self.start(ctx, move || {
            let result = (|| {
                let mut response = send(
                    http.request(Method::POST, "v1/company/backup")?
                        .bearer_auth(token.as_str())
                        .timeout(Duration::from_secs(180))
                        .json(&json!({"password": password.as_str()})),
                )?;
                if response.status() == StatusCode::UNAUTHORIZED {
                    return Ok(None);
                }
                if response.status() != StatusCode::OK {
                    return Err(status(response.status()));
                }
                if response
                    .headers()
                    .get(reqwest::header::CONTENT_TYPE)
                    .and_then(|v| v.to_str().ok())
                    != Some("application/octet-stream")
                {
                    return Err("The server did not return a backup archive".into());
                }
                let length = response
                    .content_length()
                    .filter(|n| (64..=crate::remote_backup::LIMIT as u64).contains(n))
                    .ok_or("Invalid backup download size")?;
                let folder = path
                    .parent()
                    .filter(|p| !p.as_os_str().is_empty())
                    .unwrap_or_else(|| std::path::Path::new("."));
                let mut pending =
                    tempfile::NamedTempFile::new_in(folder).map_err(|e| e.to_string())?;
                let copied = std::io::copy(&mut (&mut response).take(length + 1), &mut pending)
                    .map_err(|e| e.to_string())?;
                if copied != length {
                    return Err("Backup download was incomplete".into());
                }
                pending.as_file().sync_all().map_err(|e| e.to_string())?;
                pending.persist_noclobber(&path).map_err(|e| {
                    format!(
                        "Could not save backup without replacing an existing file: {}",
                        e.error
                    )
                })?;
                Ok(Some(path))
            })();
            match result {
                Ok(None) => Outcome::SessionExpired,
                Ok(Some(path)) => Outcome::Backup(Ok(path)),
                Err(error) => Outcome::Backup(Err(error)),
            }
        });
    }

    fn refresh(&mut self, ctx: &Context) {
        self.draft_line = None;
        let Some(connection) = &self.connection else {
            return;
        };
        let http = connection.http.clone();
        let token = connection.token.clone();
        self.overview = None;
        self.document_search = None;
        self.bill_results = None;
        self.bill_search.clear();
        self.document_query.clear();
        self.detail = None;
        self.bill_detail = None;
        self.company_disabled = false;
        self.payment = None;
        self.error.clear();
        self.start(ctx, move || {
            let response = (|| {
                send(
                    http.request(Method::GET, "v1/company/overview")?
                        .bearer_auth(token.as_str()),
                )
            })();
            match response {
                Ok(response) if response.status() == StatusCode::UNAUTHORIZED => {
                    Outcome::SessionExpired
                }
                Ok(response) if response.status() == StatusCode::NOT_FOUND => {
                    Outcome::Overview(Ok(None))
                }
                Ok(response) => {
                    Outcome::Overview(bounded_json_response(response, 512 * 1024).map(Some))
                }
                Err(error) => Outcome::Overview(Err(error)),
            }
        });
    }

    fn start(&mut self, ctx: &Context, work: impl FnOnce() -> Outcome + Send + 'static) {
        let (tx, rx) = mpsc::channel();
        self.work = Some(rx);
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            let _ = tx.send(work());
            ctx.request_repaint();
        });
    }

    fn send_payment(&mut self, ctx: &Context, request: RecordPayment) {
        self.post_payment(ctx, "v1/company/payments".into(), request);
    }

    fn post_payment(
        &mut self,
        ctx: &Context,
        endpoint: String,
        request: impl Serialize + Send + 'static,
    ) {
        let Some(connection) = &self.connection else {
            return;
        };
        let http = connection.http.clone();
        let token = connection.token.clone();
        self.error.clear();
        self.start(ctx, move || {
            let response = (|| send(http.request(Method::POST, &endpoint)?
                .bearer_auth(token.as_str()).json(&request)))();
            match response {
                Ok(r) if r.status() == StatusCode::NO_CONTENT => Outcome::Payment(Ok(())),
                Ok(r) if r.status() == StatusCode::UNAUTHORIZED => Outcome::SessionExpired,
                Ok(r) => Outcome::Payment(Err(match r.status() {
                    StatusCode::CONFLICT => "The company changed or is busy. Refresh the record before trying again.".into(),
                    StatusCode::FORBIDDEN => "The period is closed or the host has disabled remote payments.".into(),
                    StatusCode::UNPROCESSABLE_ENTITY => "The host rejected the payment. Check the amount, date, and payment account or method.".into(),
                    other => status(other),
                })),
                Err(e) => Outcome::Payment(Err(format!("{e} Refresh the record to check whether the payment posted before trying again."))),
            }
        });
    }

    fn send_bill(&mut self, ctx: &Context, request: RecordBill) {
        let Some(connection) = &self.connection else {
            return;
        };
        let http = connection.http.clone();
        let token = connection.token.clone();
        self.error.clear();
        self.start(ctx, move || {
            let response = (|| send(http.request(Method::POST, "v1/company/bills")?
                .bearer_auth(token.as_str()).json(&request)))();
            match response {
                Ok(r) if r.status() == StatusCode::NO_CONTENT => Outcome::Bill(Ok(())),
                Ok(r) if r.status() == StatusCode::UNAUTHORIZED => Outcome::SessionExpired,
                Ok(r) => Outcome::Bill(Err(match r.status() {
                    StatusCode::CONFLICT => "The company changed or is busy. Check the host's purchase records before refreshing and trying again.".into(),
                    StatusCode::FORBIDDEN => "The period is closed or the host has disabled remote bill entry.".into(),
                    StatusCode::UNPROCESSABLE_ENTITY => "The host rejected the bill. Check the dates, account, and amounts.".into(),
                    other => status(other),
                })),
                Err(e) => Outcome::Bill(Err(format!("{e} Check the host's purchase records before refreshing and trying again."))),
            }
        });
    }

    fn send_invoice(&mut self, ctx: &Context, request: InvoiceInput) {
        let notice = if request.estimate {
            "Estimate saved."
        } else if request.draft {
            "Invoice draft saved."
        } else {
            "Invoice posted."
        };
        self.post_document(
            ctx,
            "v1/company/invoices".into(),
            request,
            notice,
            ResetForm::Invoice,
        );
    }

    fn post_document(
        &mut self,
        ctx: &Context,
        endpoint: String,
        request: impl Serialize + Send + 'static,
        notice: &'static str,
        reset_form: ResetForm,
    ) {
        let Some(connection) = &self.connection else {
            return;
        };
        let http = connection.http.clone();
        let token = connection.token.clone();
        self.error.clear();
        self.start(ctx, move || {
            let response = (|| send(http.request(Method::POST, &endpoint)?
                .bearer_auth(token.as_str()).json(&request)))();
            match response {
                Ok(r) if r.status() == StatusCode::NO_CONTENT => Outcome::Invoice(Ok((notice, reset_form))),
                Ok(r) if r.status() == StatusCode::UNAUTHORIZED => Outcome::SessionExpired,
                Ok(r) => Outcome::Invoice(Err(match r.status() {
                    StatusCode::CONFLICT => "The company changed or is busy. Refresh and check the document before trying again.".into(),
                    StatusCode::FORBIDDEN => "The period is closed or remote document entry is disabled.".into(),
                    StatusCode::UNPROCESSABLE_ENTITY => "The host rejected the document. Check its status, dates, lines, and amounts.".into(),
                    other => status(other),
                })),
                Err(e) => Outcome::Invoice(Err(format!("{e} Refresh to check whether the document was saved before trying again."))),
            }
        });
    }
}

impl eframe::App for RemoteApp {
    fn update(&mut self, ctx: &Context, _: &mut eframe::Frame) {
        self.render(ctx);
    }
}

impl RemoteApp {
    fn render(&mut self, ctx: &Context) {
        if let Some(work) = &self.work {
            match work.try_recv() {
                Ok(outcome) => {
                    self.work = None;
                    match outcome {
                        Outcome::Loaded(profile) => {
                            if let Some(profile) = &profile {
                                self.username = profile.username.clone();
                            }
                            self.profile = profile;
                        }
                        Outcome::Connected(Ok(connection)) => {
                            self.profile = Some(connection.profile.clone());
                            self.connection = Some(connection);
                            self.invite = Zeroizing::new(String::new());
                            self.pair_filled_server.clear();
                            self.refresh(ctx);
                        }
                        Outcome::Connected(Err(error)) | Outcome::Disconnected(Err(error)) => {
                            self.error = error
                        }
                        Outcome::Disconnected(Ok(())) => {}
                        Outcome::Overview(Ok(overview)) => {
                            self.company_disabled = overview.is_none();
                            self.overview = overview;
                        }
                        Outcome::Overview(Err(error)) => self.error = error,
                        Outcome::Search(Ok(results)) => self.document_search = Some(results),
                        Outcome::Search(Err(error)) => self.error = error,
                        Outcome::BillSearch(Ok(results)) => self.bill_results = Some(results),
                        Outcome::BillSearch(Err(error)) => self.error = error,
                        Outcome::ProfitLoss(Ok(report)) => self.profit_loss = Some(report),
                        Outcome::ProfitLoss(Err(error)) => self.error = error,
                        Outcome::Detail(Ok(detail)) => self.detail = Some(detail),
                        Outcome::Detail(Err(error)) => self.error = error,
                        Outcome::BillDetail(Ok(detail)) => self.bill_detail = Some(detail),
                        Outcome::BillDetail(Err(error)) => self.error = error,
                        Outcome::Download(Ok(path)) => {
                            self.backup_notice = format!("File saved to {}", path.display())
                        }
                        Outcome::Download(Err(error)) => self.error = error,
                        Outcome::Receipt(Ok(id)) => {
                            self.open_record(ctx, id, true);
                            self.backup_notice = "Receipt attached.".into();
                        }
                        Outcome::Receipt(Err(error)) => self.error = error,
                        Outcome::Backup(Ok(path)) => {
                            self.backup_notice = format!("Backup saved to {}", path.display())
                        }
                        Outcome::Backup(Err(error)) => self.error = error,
                        Outcome::Payment(Err(error)) => self.error = error,
                        Outcome::Payment(Ok(())) => {
                            self.refresh(ctx);
                            self.backup_notice = "Payment recorded.".into();
                        }
                        Outcome::Bill(Err(error)) => self.error = error,
                        Outcome::Bill(Ok(())) => {
                            self.bill = BillForm::default();
                            self.show_bills = true;
                            self.bill_search.clear();
                            self.refresh(ctx);
                            self.backup_notice = "Supplier bill posted.".into();
                        }
                        Outcome::Invoice(Err(error)) => self.error = error,
                        Outcome::Invoice(Ok((notice, reset_form))) => {
                            if let ResetForm::ReloadDocument(id) = reset_form {
                                self.open_record(ctx, id, false);
                                self.backup_notice = notice.into();
                            } else {
                                match reset_form {
                                    ResetForm::Invoice => self.invoice = InvoiceForm::default(),
                                    ResetForm::Customer => {
                                        self.new_customer = NewCustomer::default()
                                    }
                                    ResetForm::None => {}
                                    ResetForm::ReloadDocument(_) => unreachable!(),
                                }
                                self.show_bills = false;
                                self.refresh(ctx);
                                self.backup_notice = notice.into();
                            }
                        }
                        Outcome::SessionExpired => {
                            self.draft_line = None;
                            self.bill_results = None;
                            self.document_search = None;
                            self.document_query.clear();
                            self.report_open = false;
                            self.profit_loss = None;
                            self.bill_detail = None;
                            self.bill_search.clear();
                            self.detail = None;
                            self.connection = None;
                            self.overview = None;
                            self.payment = None;
                            self.bill = BillForm::default();
                            self.invoice = InvoiceForm::default();
                            self.new_customer = NewCustomer::default();
                            self.backup_password = Zeroizing::new(String::new());
                            self.backup_confirm = Zeroizing::new(String::new());
                            self.error = "The remote session ended. Sign in again.".into();
                        }
                    }
                }
                Err(mpsc::TryRecvError::Disconnected) => {
                    self.work = None;
                    self.error = "Remote operation stopped unexpectedly".into();
                }
                Err(mpsc::TryRecvError::Empty) => {}
            }
        }
        CentralPanel::default().show(ctx, |ui| {
            let connected = self.connection.is_some();
            ui.horizontal_wrapped(|ui| {
                ui.heading(if connected { "Remote workspace" } else { "Connect to ShopLedger Server" });
                if self.work.is_some() {
                    ui.spinner();
                    ui.label("Working...");
                }
            });
            if !self.error.is_empty() {
                ui.colored_label(ui.visuals().error_fg_color, &self.error);
            } else if !self.backup_notice.is_empty() {
                ui.label(egui::RichText::new(&self.backup_notice).strong());
            }
            ui.separator();
            egui::ScrollArea::vertical().id_salt("remote_workspace_scroll").auto_shrink([false, false]).show(ui, |ui| {
            if let Some(connection) = &self.connection {
                ui.label(format!("Signed in to {}", connection.profile.server));
                let (refresh, disconnect) = ui
                    .horizontal_wrapped(|ui| {
                        (
                            ui.add_enabled(
                                self.work.is_none(),
                                egui::Button::new("Refresh company"),
                            )
                            .clicked(),
                            ui.add_enabled(self.work.is_none(), egui::Button::new("Disconnect"))
                                .clicked(),
                        )
                    })
                    .inner;
                if refresh {
                    self.refresh(ctx);
                }
                if disconnect {
                    self.draft_line = None;
                    self.bill_results = None;
                    self.document_search = None;
                    self.document_query.clear();
                    self.report_open = false;
                    self.profit_loss = None;
                    self.bill_detail = None;
                    self.bill_search.clear();
                    self.detail = None;
                    let connection = self.connection.take().unwrap();
                    self.overview = None;
                    self.payment = None;
                    self.bill = BillForm::default();
                    self.invoice = InvoiceForm::default();
                    self.new_customer = NewCustomer::default();
                    self.backup_password = Zeroizing::new(String::new());
                    self.backup_confirm = Zeroizing::new(String::new());
                    self.backup_notice.clear();
                    self.start(ctx, move || {
                        Outcome::Disconnected((|| {
                            let response = send(
                                connection.http.request(Method::DELETE, "v1/auth/session")?
                                    .bearer_auth(connection.token.as_str()),
                            )?;
                            match response.status() {
                                StatusCode::NO_CONTENT | StatusCode::UNAUTHORIZED => Ok(()),
                                other => Err(status(other)),
                            }
                        })())
                    });
                }
                if self.company_disabled {
                    ui.label("This host has not enabled company access.");
                }
                if self.overview.as_ref().is_some_and(|overview| overview.allow_backups) {
                    egui::CollapsingHeader::new("Save an encrypted backup copy").show(ui, |ui| {
                        ui.label("Includes books and receipts. Choose a separate backup password, at least 12 characters.");
                        ui.add(TextEdit::singleline(&mut *self.backup_password).password(true).hint_text("Backup password"));
                        ui.add(TextEdit::singleline(&mut *self.backup_confirm).password(true).hint_text("Confirm backup password"));
                        let ready = self.work.is_none() && crate::remote_backup::valid_password(&self.backup_password)
                            && *self.backup_password == *self.backup_confirm;
                        if ui.add_enabled(ready, egui::Button::new("Save backup as...")).clicked() {
                            match crate::runtime::file_picker(true, "Save encrypted ShopLedger backup") {
                                Ok(Some(mut path)) => {
                                    if path.extension().and_then(|v| v.to_str()) != Some("slbackup") {
                                        let mut name = path.into_os_string();
                                        name.push(".slbackup");
                                        path = name.into();
                                    }
                                    self.download_backup(ctx, path);
                                }
                                Ok(None) => {},
                                Err(error) => self.error = error,
                            }
                        }
                    });
                }
                if let Some(options) = self.overview.as_ref().and_then(|overview| overview.bill_options.as_ref()) {
                    let request = egui::CollapsingHeader::new("New supplier bill").show(ui, |ui| {
                        ui.add_enabled_ui(self.work.is_none(), |ui| self.bill.show(ui, options)).inner
                    }).body_returned.flatten();
                    if let Some(request) = request { self.send_bill(ctx, request); }
                }
                if let Some(options) = self.overview.as_ref().and_then(|overview| overview.invoice_options.as_ref()) {
                    let add_customer = egui::CollapsingHeader::new("New customer and vehicle").show(ui, |ui| {
                        let form = &mut self.new_customer;
                        ui.add_enabled_ui(self.work.is_none(), |ui| {
                            for (text, hint, limit) in [
                                (&mut form.name, "Customer name (required)", 160),
                                (&mut form.vehicle, "Vehicle name (required)", 160),
                                (&mut form.plate, "Plate", 32),
                                (&mut form.phone, "Phone", 64),
                                (&mut form.email, "Email", 254),
                            ] {
                                ui.add(TextEdit::singleline(text).hint_text(hint).char_limit(limit));
                            }
                            ui.add_enabled(!form.name.trim().is_empty() && !form.vehicle.trim().is_empty(), egui::Button::new("Save customer and vehicle")).clicked()
                        }).inner
                    }).body_returned.unwrap_or(false);
                    let next = options.next;
                    let request = egui::CollapsingHeader::new("New invoice or estimate").show(ui, |ui| {
                        egui::ScrollArea::vertical().max_height(230.).show(ui, |ui| {
                            ui.add_enabled_ui(self.work.is_none(), |ui| self.invoice.show(ui, options)).inner
                        }).inner
                    }).body_returned.flatten();
                    if add_customer {
                        let form = &self.new_customer;
                        let request = NewCustomer { expected_next: next, name: form.name.clone(), vehicle: form.vehicle.clone(), plate: form.plate.clone(), phone: form.phone.clone(), email: form.email.clone() };
                        self.post_document(ctx, "v1/company/customers".into(), request, "Customer and vehicle saved. Select them on the invoice or estimate.", ResetForm::Customer);
                    } else if let Some(request) = request { self.send_invoice(ctx, request); }
                }
                let mut submit = None;
                let mut cancel = false;
                if let Some(form) = &mut self.payment {
                    ui.group(|ui| {
                        ui.heading(format!("Record payment for {}", form.number));
                        ui.label(format!("Balance due: {}", money(form.request.expected_due)));
                        ui.add_enabled_ui(self.work.is_none(), |ui| {
                            ui.horizontal_wrapped(|ui| {
                                ui.label("Amount");
                                ui.add(TextEdit::singleline(&mut form.amount).desired_width(85.));
                                ui.label("Date");
                                ui.add(
                                    TextEdit::singleline(&mut form.request.date).desired_width(95.),
                                );
                                egui::ComboBox::from_id_salt("remote_payment_method")
                                    .selected_text(&form.request.method)
                                    .show_ui(ui, |ui| {
                                        for method in PAYMENT_METHODS {
                                            ui.selectable_value(
                                                &mut form.request.method,
                                                method.into(),
                                                method,
                                            );
                                        }
                                    });
                            });
                            ui.add(
                                TextEdit::singleline(&mut form.request.reference)
                                    .hint_text("Reference (optional)"),
                            );
                            let amount = cents(&form.amount).ok().filter(|amount| {
                                *amount > 0 && *amount <= form.request.expected_due
                            });
                            ui.horizontal(|ui| {
                                if ui
                                    .add_enabled(
                                        amount.is_some() && date_valid(&form.request.date),
                                        egui::Button::new("Post payment"),
                                    )
                                    .clicked()
                                {
                                    form.request.amount = amount.unwrap();
                                    submit = Some(());
                                }
                                cancel = ui.button("Cancel").clicked();
                            });
                        });
                    });
                }
                if cancel {
                    self.payment = None;
                }
                if submit.is_some() {
                    let payment = self.payment.take().unwrap().request;
                    self.send_payment(ctx, payment);
                }
                let mut open = None;
                let mut search_documents = false;
                let mut search_bills = false;
                if let Some(overview) = &self.overview {
                    ui.separator();
                    ui.heading(&overview.name);
                    if ui.button("Profit & Loss").clicked() {
                        self.report_open = true;
                        if self.report_from.is_empty() {
                            self.report_to = today();
                            self.report_from = format!("{}-01", &self.report_to[..7]);
                        }
                    }
                    ui.horizontal(|ui| {
                        ui.selectable_value(&mut self.show_bills, false, "Invoices and estimates");
                        ui.selectable_value(&mut self.show_bills, true, "Supplier bills");
                    });
                    if self.show_bills {
                        ui.horizontal_wrapped(|ui| {
                            let input = ui.add_enabled(self.work.is_none(), TextEdit::singleline(&mut self.bill_search)
                                .hint_text("Supplier, bill number, or memo").char_limit(160));
                            let query = self.bill_search.trim();
                            let valid = self.work.is_none() && !query.is_empty() && query.len() <= 160;
                            search_bills = ui.add_enabled(valid, egui::Button::new("Search all bills")).clicked()
                                || (valid && input.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)));
                            if ui.add_enabled(self.work.is_none() && self.bill_results.is_some(), egui::Button::new("Show recent")).clicked() {
                                self.bill_results = None;
                                self.bill_search.clear();
                                search_bills = false;
                            }
                        });
                        let matches = if let Some((query, results)) = &self.bill_results {
                            ui.label(format!("Search results for: {query}"));
                            if results.has_more { ui.label("Showing the 50 most recently recorded matches. Narrow your search to find older matches."); }
                            &results.bills
                        } else {
                            ui.label("50 most recently recorded purchases and bills");
                            &overview.bills
                        };
                        if matches.is_empty() { ui.label("No matching supplier bills."); }
                        egui::ScrollArea::horizontal().id_salt("remote_bill_scroll").show(ui, |ui| {
                            egui::Grid::new("remote_bill_grid").striped(true).show(ui, |ui| {
                                for heading in ["Bill", "Supplier", "Memo", "Date", "Due date", "Total", "Balance", "Status"] { ui.strong(heading); }
                                ui.end_row();
                                for bill in matches {
                                    if ui.add_enabled(self.work.is_none() && bill.id != 0, egui::Link::new(&bill.number)).clicked() {
                                        open = Some((bill.id, true));
                                    }
                                    ui.label(&bill.supplier);
                                    ui.label(&bill.memo);
                                    ui.label(&bill.date);
                                    ui.label(&bill.due);
                                    ui.label(money(bill.total));
                                    ui.label(money(bill.balance));
                                    ui.label(if bill.voided { "Voided" } else if bill.balance > 0 { "Open" } else { "Settled" });
                                    ui.end_row();
                                }
                            });
                        });
                    } else {
                    ui.horizontal_wrapped(|ui| {
                        let input = ui.add_enabled(self.work.is_none(), TextEdit::singleline(&mut self.document_query)
                            .hint_text("Invoice number or customer").char_limit(160));
                        let query = self.document_query.trim();
                        let valid = self.work.is_none() && !query.is_empty() && query.len() <= 160;
                        search_documents = ui.add_enabled(valid, egui::Button::new("Search all documents")).clicked()
                            || (valid && input.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)));
                        if ui.add_enabled(self.work.is_none() && self.document_search.is_some(), egui::Button::new("Show recent")).clicked() {
                            self.document_search = None;
                            self.document_query.clear();
                            search_documents = false;
                        }
                    });
                    let documents = if let Some((query, results)) = &self.document_search {
                        ui.label(format!("Search results for: {query}"));
                        if results.has_more { ui.label("Showing the 50 most recent matches. Narrow your search to find older matches."); }
                        &results.documents
                    } else {
                        ui.label("Recent invoices and estimates");
                        &overview.documents
                    };
                    if documents.is_empty() {
                        ui.label("There are no documents to show.");
                    }
                     egui::ScrollArea::horizontal().id_salt("remote_document_scroll").show(ui, |ui| {
                        egui::Grid::new("remote_documents")
                            .striped(true)
                            .show(ui, |ui| {
                                for heading in
                                    ["Document", "Date", "Customer", "Status", "Total", "Due", ""]
                                {
                                    ui.strong(heading);
                                }
                                ui.end_row();
                                for document in documents {
                                    if ui.add_enabled(self.work.is_none() && document.id != 0, egui::Link::new(&document.number)).clicked() {
                                        open = Some((document.id, false));
                                    }
                                    ui.label(&document.date);
                                    ui.label(&document.customer);
                                    ui.label(&document.status);
                                    ui.label(money(document.total));
                                    ui.label(document.due.map_or_else(|| "-".into(), money));
                                    if let Some(due) = document
                                        .due
                                        .filter(|due| *due > 0 && overview.allow_payments)
                                    {
                                        if ui
                                            .add_enabled(
                                                self.work.is_none(),
                                                egui::Button::new("Record payment"),
                                            )
                                            .clicked()
                                        {
                                            self.payment = Some(PaymentForm {
                                                number: document.number.clone(),
                                                amount: String::new(),
                                                request: RecordPayment {
                                                    invoice: document.id,
                                                    expected_due: due,
                                                    expected_payment_count: document.payment_count,
                                                    amount: 0,
                                                    method: "Debit".into(),
                                                    date: today(),
                                                    reference: String::new(),
                                                },
                                            });
                                        }
                                    } else {
                                        ui.label("");
                                    }
                                    ui.end_row();
                                }
                            });
                    });
                    }
                }
                if let Some((id, bill)) = open { self.open_record(ctx, id, bill); }
                else if search_documents || search_bills { self.search_records(ctx, search_bills); }
            } else {
                ui.set_max_width(460.);
                ui.add_enabled_ui(self.work.is_none(), |ui| {
                    if self.profile.is_some() {
                        egui::CollapsingHeader::new("Pair with a different server or device invitation")
                            .default_open(!self.invite.is_empty())
                            .show(ui, |ui| {
                                ui.label("Shop IP address");
                                ui.text_edit_singleline(&mut self.pair_ip);
                                ui.label("Port");
                                ui.add(TextEdit::singleline(&mut self.pair_port).hint_text("8765"));
                                ui.label("Secret key or pairing link");
                                ui.add(TextEdit::singleline(&mut *self.invite).password(true)
                                    .hint_text("Secret key").desired_width(ui.available_width()));
                            });
                        if !self.invite.is_empty() && ui.button("Use saved connection instead").clicked() {
                            self.invite = Zeroizing::new(String::new());
                            self.pair_filled_server.clear();
                        }
                    } else {
                        ui.label("Enter the shop IP address and port, paste the secret key from your ShopLedger host, then sign in. A pairing link or QR payload fills the address in automatically.");
                        ui.label("Shop IP address");
                        ui.text_edit_singleline(&mut self.pair_ip);
                        ui.label("Port");
                        ui.add(TextEdit::singleline(&mut self.pair_port).hint_text("8765"));
                        ui.label("Secret key");
                        ui.add(TextEdit::singleline(&mut *self.invite).password(true)
                            .hint_text("Secret key").desired_width(ui.available_width()));
                    }
                    let parsed = (!self.invite.is_empty()).then(|| Invitation::parse(&self.invite))
                        .map(|result| result.and_then(|invite| {
                            if invite.server.is_empty() {
                                let port = if self.pair_port.trim().is_empty() { "8765" } else { self.pair_port.as_str() };
                                invite.with_manual_address(&self.pair_ip, port)
                            } else {
                                Ok(invite)
                            }
                        }));
                    // A full link or QR payload autofills the address fields once.
                    if let Some(Ok(inv)) = &parsed {
                        if !inv.server.is_empty() && self.pair_filled_server != inv.server {
                            if let Ok(url) = origin(&inv.server) {
                                if let Some(Host::Ipv4(ip)) = url.host() {
                                    self.pair_ip = ip.to_string();
                                    self.pair_port = url.port().map(|p| p.to_string())
                                        .unwrap_or_else(|| "443".into());
                                }
                            }
                            self.pair_filled_server = inv.server.clone();
                        }
                    }
                    let server = match parsed.as_ref() {
                        Some(Ok(invite)) => Some(invite.server.as_str()),
                        Some(Err(_)) => None,
                        None => self.profile.as_ref().map(|profile| profile.server.as_str()),
                    };
                    if let Some(server) = server {
                        ui.label(format!("Server: {server}"));
                    }
                    if let Some(Err(error)) = &parsed {
                        ui.label(error);
                    }
                    ui.label("Remote username");
                    ui.text_edit_singleline(&mut self.username);
                    ui.label("Remote password");
                    let password_field = ui.add(TextEdit::singleline(&mut *self.password).password(true));
                    let ready = self.work.is_none() && server.is_some()
                        && !self.username.trim().is_empty() && !self.password.is_empty();
                    if ui
                        .add_enabled(
                            ready,
                            egui::Button::new("Connect"),
                        )
                        .clicked() || (ready && password_field.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)))
                    {
                        let invite = parsed.and_then(Result::ok);
                        let mut profile = match &invite {
                            Some(invite) => Profile {
                                server: invite.server.clone(),
                                id: invite.id.clone(),
                                username: String::new(),
                                pin: invite.pin.clone(),
                            },
                            None => self.profile.clone().unwrap(),
                        };
                        profile.username = self.username.trim().to_owned();
                        let password = std::mem::take(&mut self.password);
                        self.error.clear();
                        self.start(ctx, move || {
                            Outcome::Connected(connect(profile, invite, &password))
                        });
                    }
                });
            }
            });
        });
        if self.report_open {
            let mut open = true;
            let mut run = false;
            egui::Window::new("Profit & Loss")
                .open(&mut open)
                .default_width(480.)
                .vscroll(true)
                .show(ctx, |ui| {
                    ui.horizontal_wrapped(|ui| {
                        ui.label("From");
                        ui.add(TextEdit::singleline(&mut self.report_from).desired_width(100.));
                        ui.label("To");
                        ui.add(TextEdit::singleline(&mut self.report_to).desired_width(100.));
                        let valid = date_valid(&self.report_from)
                            && date_valid(&self.report_to)
                            && self.report_from <= self.report_to;
                        run = ui
                            .add_enabled(
                                valid && self.work.is_none(),
                                egui::Button::new("Run report"),
                            )
                            .clicked();
                    });
                    if let Some(report) = &self.profit_loss {
                        ui.label(format!("Selected: {} to {}", report.from, report.to));
                        if let Some((from, to)) = &report.previous {
                            ui.label(format!("Previous: {from} to {to}"));
                        }
                        egui::Grid::new("remote_profit_loss")
                            .striped(true)
                            .show(ui, |ui| {
                                ui.strong("Profit & Loss");
                                ui.strong("Selected period");
                                if report.previous.is_some() {
                                    ui.strong("Previous period");
                                }
                                ui.end_row();
                                for row in &report.rows {
                                    ui.label(&row.label);
                                    ui.monospace(&row.selected);
                                    if let Some(previous) = &row.previous {
                                        ui.monospace(previous);
                                    }
                                    ui.end_row();
                                }
                            });
                    }
                });
            self.report_open = open;
            if run {
                self.load_profit_loss(ctx);
            }
        }
        if let Some(detail) = &self.bill_detail {
            let mut open = true;
            let mut payment = None;
            let mut attach = false;
            let mut save_receipt = None;
            let bill = &detail.summary;
            let id = bill.id;
            egui::Window::new(&bill.number)
                .id(egui::Id::new("remote_bill_detail"))
                .open(&mut open)
                .default_width(500.)
                .vscroll(true)
                .show(ctx, |ui| {
                    ui.heading(&bill.supplier);
                    ui.label(format!("Bill date: {} | Due date: {}", bill.date, bill.due));
                    if bill.voided {
                        ui.strong("Voided");
                    }
                    if !bill.memo.is_empty() {
                        ui.label(&bill.memo);
                    }
                    ui.separator();
                    if detail.lines.is_empty() {
                        ui.label("No separate purchase lines were recorded.");
                    }
                    for line in &detail.lines {
                        ui.strong(&line.description);
                        ui.label(format!(
                            "{} | Before tax: {} | HST: {} | {}% claimable",
                            line.account,
                            money(line.net),
                            money(line.hst),
                            line.claimable
                        ));
                    }
                    if detail.remaining_lines > 0 {
                        ui.label(format!("{} more lines not shown", detail.remaining_lines));
                    }
                    ui.separator();
                    ui.label(format!("Before tax: {}", money(detail.net)));
                    ui.label(format!("HST: {}", money(detail.hst)));
                    ui.strong(format!("Total: {}", money(bill.total)));
                    ui.strong(format!("Outstanding balance: {}", money(bill.balance)));
                    ui.horizontal(|ui| {
                        ui.label(format!("Receipts attached: {}", detail.receipt_count));
                        if detail.can_attach_receipt {
                            attach = ui
                                .add_enabled(
                                    self.work.is_none(),
                                    egui::Button::new("Attach receipt..."),
                                )
                                .on_hover_text("Choose a PNG or JPEG up to 8 MiB")
                                .clicked();
                        }
                    });
                    for receipt in &detail.receipts {
                        if ui
                            .add_enabled(
                                self.work.is_none(),
                                egui::Link::new(if receipt.label.is_empty() {
                                    &receipt.name
                                } else {
                                    &receipt.label
                                }),
                            )
                            .on_hover_text("Save receipt image")
                            .clicked()
                        {
                            save_receipt = Some(receipt.name.clone());
                        }
                    }
                    if let Some(account) = detail
                        .payment_account
                        .as_ref()
                        .filter(|_| !bill.voided && bill.balance > 0)
                    {
                        egui::CollapsingHeader::new("Record supplier payment")
                            .id_salt(id)
                            .show(ui, |ui| {
                                ui.label(format!("Payment account: {account}"));
                                ui.add_enabled_ui(self.work.is_none(), |ui| {
                                    ui.horizontal(|ui| {
                                        ui.label("Amount");
                                        ui.add(
                                            TextEdit::singleline(&mut self.bill_payment_amount)
                                                .desired_width(85.),
                                        );
                                        ui.label("Date");
                                        ui.add(
                                            TextEdit::singleline(&mut self.bill_payment_date)
                                                .desired_width(100.),
                                        );
                                    });
                                    let amount = cents(&self.bill_payment_amount)
                                        .ok()
                                        .filter(|amount| (1..=bill.balance).contains(amount));
                                    let valid = date_valid(&self.bill_payment_date)
                                        && self.bill_payment_date >= bill.date;
                                    if ui
                                        .add_enabled(
                                            valid && amount.is_some(),
                                            egui::Button::new("Post payment"),
                                        )
                                        .clicked()
                                    {
                                        payment = amount.map(|amount| RecordBillPayment {
                                            expected_balance: bill.balance,
                                            expected_payment_count: detail.payment_count,
                                            account: account.clone(),
                                            amount,
                                            date: self.bill_payment_date.clone(),
                                        });
                                    }
                                });
                            });
                    }
                });
            if !open {
                self.bill_detail = None;
            }
            if let Some(payment) = payment {
                self.post_payment(ctx, format!("v1/company/bills/{id}/payments"), payment);
            } else if attach {
                match crate::runtime::file_picker(false, "Choose a receipt image") {
                    Ok(Some(path)) => self.upload_receipt(ctx, id, path),
                    Ok(None) => {}
                    Err(error) => self.error = error,
                }
            } else if let Some(name) =
                save_receipt.filter(|name| crate::remote_backup::receipt_name(name))
            {
                match crate::runtime::file_picker(true, "Save receipt image") {
                    Ok(Some(mut path)) => {
                        if path.extension().is_none() {
                            path.set_extension(name.rsplit_once('.').unwrap().1);
                        }
                        self.save_download(
                            ctx,
                            format!("v1/company/bills/{id}/receipts/{name}"),
                            path,
                            false,
                        );
                    }
                    Ok(None) => {}
                    Err(error) => self.error = error,
                }
            }
        }
        if let Some(detail) = &self.detail {
            let mut open = true;
            let mut save = false;
            let mut convert = None;
            let mut publish = None;
            let mut edit = None;
            let mut remove = None;
            let mut correct = None;
            let id = detail.id;
            egui::Window::new(&detail.number)
                .id(egui::Id::new("remote_document_detail"))
                .open(&mut open)
                .default_width(500.)
                .vscroll(true)
                .show(ctx, |ui| {
                    ui.heading(&detail.customer);
                    save = ui
                        .add_enabled(self.work.is_none(), egui::Button::new("Save PDF..."))
                        .clicked();
                    ui.label(&detail.vehicle);
                    ui.label(format!("{} | {}", detail.date, detail.status));
                    if !detail.due_date.is_empty() {
                        ui.label(format!("Due date: {}", detail.due_date));
                    }
                    if let Some(until) = &detail.valid_until { ui.label(format!("Valid through: {until}")); }
                    if let Some(fingerprint) = &detail.conversion_token {
                        egui::CollapsingHeader::new("Convert to invoice").id_salt(id).show(ui, |ui| {
                            let date = today();
                            ui.label(format!("Posts an invoice dated {date} using the customer's payment terms."));
                            if ui.add_enabled(self.work.is_none(), egui::Button::new("Post invoice from estimate")).clicked() {
                                convert = Some(ConvertEstimate { fingerprint: fingerprint.clone(), date });
                            }
                        });
                    }
                    if let Some(fingerprint) = &detail.draft_token {
                        egui::CollapsingHeader::new("Post saved draft").id_salt(id).show(ui, |ui| {
                            ui.label(format!("Posts this invoice using its saved date ({}) and terms.", detail.date));
                            if ui.add_enabled(self.work.is_none(), egui::Button::new("Post draft as invoice")).clicked() {
                                publish = Some(ConvertEstimate { fingerprint: fingerprint.clone(), date: detail.date.clone() });
                            }
                        });
                    }
                    ui.separator();
                    for index in 0..=detail.lines.len() {
                        if let Some(line) = detail.lines.get(index) {
                        ui.label(&line.description);
                        ui.label(format!(
                            "{} x {} = {}{}",
                            line.quantity,
                            money(line.price),
                            money(line.amount),
                            if line.taxable { " + HST" } else { "" }
                        ));
                        if detail.draft_token.is_some()
                            && ui.add_enabled(self.work.is_none(), egui::Button::new("Edit line").small()).clicked() {
                            self.draft_line = Some((index, InvoiceRow {
                                description: line.description.clone(), quantity: line.quantity,
                                price: format!("{}.{:02}", line.price / 100, line.price % 100),
                                taxable: line.taxable, ..Default::default()
                            }));
                        }
                        if let Some(fingerprint) = detail.draft_token.as_ref().filter(|_| detail.lines.len() > 1) {
                            ui.push_id(("remove_draft_line", index), |ui| {
                                ui.menu_button("Remove line", |ui| {
                                    if ui.add_enabled(self.work.is_none(), egui::Button::new("Confirm removal")).clicked() {
                                        remove = Some((index, ConvertEstimate { fingerprint: fingerprint.clone(), date: detail.date.clone() }));
                                        ui.close_menu();
                                    }
                                });
                            });
                        }
                        } else if detail.draft_token.is_some() && detail.lines.len() < 6 && detail.remaining_lines == 0
                            && ui.add_enabled(self.work.is_none(), egui::Button::new("Add draft line")).clicked() {
                            self.draft_line = Some((index, InvoiceRow::default()));
                        }
                        if let (Some(fingerprint), Some((selected, row))) = (&detail.draft_token, &mut self.draft_line) {
                            if *selected == index {
                                ui.push_id(index, |ui| {
                                    ui.add_enabled_ui(self.work.is_none(), |ui| {
                                        ui.add(TextEdit::singleline(&mut row.description).hint_text("Description").char_limit(240));
                                        let append = index == detail.lines.len();
                                        if append {
                                            egui::ComboBox::from_id_salt("new_line_category").selected_text(&row.category).show_ui(ui, |ui| {
                                                for category in INVOICE_CATEGORIES { ui.selectable_value(&mut row.category, category.into(), category); }
                                            });
                                        }
                                        ui.horizontal_wrapped(|ui| {
                                            ui.add(egui::DragValue::new(&mut row.quantity).range(1..=10000).prefix("Qty "));
                                            ui.add(TextEdit::singleline(&mut row.price).hint_text("Unit price").desired_width(90.));
                                            ui.checkbox(&mut row.taxable, "HST");
                                        });
                                        let price = cents(&row.price).ok().filter(|price| (0..=100_000_000).contains(price));
                                        let description = row.description.trim();
                                        if ui.add_enabled(price.is_some() && !description.is_empty() && description.len() <= 240,
                                            egui::Button::new("Save draft line")).clicked() {
                                            edit = price.map(|price| crate::remote_host::EditDraftLine {
                                                fingerprint: fingerprint.clone(), date: detail.date.clone(), index,
                                                description: description.into(), quantity: row.quantity, price, taxable: row.taxable,
                                                append_category: append.then(|| row.category.clone()),
                                                ..Default::default()
                                            });
                                        }
                                    });
                                });
                            }
                        }
                    }
                    if detail.remaining_lines > 0 {
                        ui.label(format!("{} more lines not shown", detail.remaining_lines));
                    }
                    ui.separator();
                    ui.label(format!(
                        "Subtotal after discount: {}",
                        money(detail.subtotal)
                    ));
                    if detail.discount != 0 {
                        ui.label(format!("Discount included: {}", money(detail.discount)));
                    }
                    ui.label(format!("HST: {}", money(detail.tax)));
                    ui.strong(format!("Total: {}", money(detail.total)));
                    if let Some(balance) = detail.balance {
                        ui.strong(format!("Balance due: {}", money(balance)));
                    }
                    if let Some(fingerprint) = &detail.correction_token {
                        egui::CollapsingHeader::new("Correct a line price").id_salt(id).show(ui, |ui| {
                            ui.label("Posts a credit memo and replacement; the original stays in history.");
                            let label = detail.lines.get(self.correction_line).map_or("Choose line", |line| line.description.as_str());
                            egui::ComboBox::from_id_salt("correction_line").selected_text(label).show_ui(ui, |ui| {
                                for (index, line) in detail.lines.iter().enumerate() {
                                    ui.selectable_value(&mut self.correction_line, index, format!("{}. {} ({})", index + 1, line.description, money(line.price)));
                                }
                            });
                            ui.add(TextEdit::singleline(&mut self.correction_price).hint_text("New unit price"));
                            ui.add(TextEdit::singleline(&mut self.correction_reason).hint_text("Reason (required)").char_limit(240));
                            let date = today();
                            let price = cents(&self.correction_price).ok().filter(|price| (0..=100_000_000).contains(price)
                                && detail.lines.get(self.correction_line).is_some_and(|line| line.price != *price));
                            if ui.add_enabled(self.work.is_none() && price.is_some() && !self.correction_reason.trim().is_empty()
                                && self.correction_reason.len() <= 240, egui::Button::new(format!("Post correction dated {date}"))).clicked() {
                                correct = price.map(|price| CorrectPrice { fingerprint: fingerprint.clone(), line: self.correction_line,
                                    price, date, reason: self.correction_reason.clone() });
                            }
                        });
                    }
                });
            if !open {
                self.detail = None;
                self.draft_line = None;
            }
            if save {
                match crate::runtime::file_picker(true, "Save ShopLedger document PDF") {
                    Ok(Some(mut path)) => {
                        if !path
                            .extension()
                            .and_then(|ext| ext.to_str())
                            .is_some_and(|ext| ext.eq_ignore_ascii_case("pdf"))
                        {
                            let mut name = path.into_os_string();
                            name.push(".pdf");
                            path = name.into();
                        }
                        self.save_download(
                            ctx,
                            format!("v1/company/documents/{id}/pdf"),
                            path,
                            true,
                        );
                    }
                    Ok(None) => {}
                    Err(error) => self.error = error,
                }
            }
            if let Some(request) = edit {
                self.post_document(
                    ctx,
                    format!("v1/company/documents/{id}/draft-line"),
                    request,
                    "Draft line saved. No journal entry was posted.",
                    ResetForm::ReloadDocument(id),
                );
            } else if let Some((index, request)) = remove {
                self.post_document(
                    ctx,
                    format!("v1/company/documents/{id}/draft-line/{index}/remove"),
                    request,
                    "Draft line removed. No journal entry was posted.",
                    ResetForm::ReloadDocument(id),
                );
            } else if let Some(request) = publish {
                self.post_document(
                    ctx,
                    format!("v1/company/documents/{id}/post-draft"),
                    request,
                    "Draft posted as an invoice.",
                    ResetForm::None,
                );
            } else if let Some(request) = convert {
                self.post_document(
                    ctx,
                    format!("v1/company/documents/{id}/convert"),
                    request,
                    "Estimate converted to an invoice.",
                    ResetForm::None,
                );
            } else if let Some(request) = correct {
                self.post_document(
                    ctx,
                    format!("v1/company/documents/{id}/correct-price"),
                    request,
                    "Invoice correction posted.",
                    ResetForm::None,
                );
            }
        }
    }
}

pub fn launch() -> eframe::Result<()> {
    eframe::run_native(
        "ShopLedger Remote",
        eframe::NativeOptions {
            viewport: egui::ViewportBuilder::default()
                .with_inner_size([1000., 680.])
                .with_min_inner_size([380., 300.]),
            ..Default::default()
        },
        Box::new(|cc| {
            let mut app = RemoteApp {
                username: "owner".into(),
                ..Default::default()
            };
            app.start(&cc.egui_ctx, || {
                Outcome::Loaded(keyring(SCOPE, PROFILE, None).ok().and_then(|data| {
                    let profile: Profile = serde_json::from_str(&data).ok()?;
                    let url = origin(&profile.server).ok()?;
                    if let Some(pin) = &profile.pin {
                        pinned_identity(&url, pin).ok()?;
                    }
                    registry::checked_id(&profile.id).ok()?;
                    Some(profile)
                }))
            });
            Ok(Box::new(app))
        }),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compact_remote_workspace_keeps_feedback_above_the_document_list() {
        let ctx = Context::default();
        let profile = Profile {
            server: "https://books.example.com/".into(),
            id: "ab".repeat(16),
            username: "owner".into(),
            pin: None,
        };
        let mut app = RemoteApp {
            connection: Some(Connection {
                http: RemoteHttp::new(&profile).unwrap(),
                profile,
                token: Zeroizing::new(String::new()),
            }),
            overview: Some(CompanyOverview {
                entry_options: false,
                mobile_workspaces: false,
                name: "Sample shop".into(),
                documents: (1..=50)
                    .map(|id| crate::remote_host::DocumentSummary {
                        id,
                        number: format!("INV-{id}"),
                        date: "2026-12-11".into(),
                        customer: "Sample customer".into(),
                        status: "Posted".into(),
                        total: 1000,
                        due: Some(1000),
                        payment_count: 0,
                    })
                    .collect(),
                bills: Vec::new(),
                allow_payments: true,
                allow_backups: false,
                bill_options: None,
                invoice_options: None,
            }),
            error: "Sample connection error".into(),
            ..Default::default()
        };
        let output = ctx.run(
            egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(380., 300.),
                )),
                ..Default::default()
            },
            |ctx| app.render(ctx),
        );
        let y = |label: &str| {
            output
                .shapes
                .iter()
                .find_map(|shape| match &shape.shape {
                    egui::Shape::Text(text) if text.galley.job.text == label => Some(text.pos.y),
                    _ => None,
                })
                .unwrap_or_else(|| panic!("Missing label: {label}"))
        };
        assert!(y("Remote workspace") < y("Sample connection error"));
        assert!(y("Sample connection error") < y("Recent invoices and estimates"));
    }

    #[test]
    fn desktop_sign_in_reads_company_over_verified_loopback_https() {
        use crate::remote_host::{load_tls, serve_https};

        let directory = tempfile::tempdir().unwrap();
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        listener.set_nonblocking(true).unwrap();
        let server = format!(
            "https://localhost:{}/",
            listener.local_addr().unwrap().port()
        );
        let key = SigningKey::from_bytes(&[37; 32]);
        let (router, invite) = crate::remote_host::tls_fixture_router(directory.path(), &server);
        let invitation = || Invitation::parse(&invite).unwrap();
        let id = invitation().id;
        let rcgen::CertifiedKey { cert, signing_key } =
            rcgen::generate_simple_self_signed(vec!["localhost".into()]).unwrap();
        let root = reqwest::Certificate::from_der(cert.der()).unwrap();
        let chain_path = directory.path().join("chain.pem");
        let key_path = directory.path().join("key.pem");
        std::fs::write(&chain_path, cert.pem()).unwrap();
        std::fs::write(&key_path, signing_key.serialize_pem()).unwrap();
        assert!(load_tls(&chain_path, &chain_path).is_err());
        let tls = load_tls(&chain_path, &key_path).unwrap();
        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap();
        let (stop, stopped) = tokio::sync::oneshot::channel::<()>();
        let worker = std::thread::spawn(move || {
            runtime.block_on(async move {
                let listener = tokio::net::TcpListener::from_std(listener).unwrap();
                tokio::select! { _ = stopped => {}, result = serve_https(listener, router, tls) => result.unwrap() }
            })
        });
        let profile = Profile {
            server,
            id,
            username: "owner".into(),
            pin: None,
        };
        let rejected = RemoteHttp::new(&profile)
            .unwrap()
            .request(Method::GET, "/")
            .unwrap()
            .send()
            .is_err();
        let result = (|| {
            let client = Client::builder()
                .https_only(true)
                .no_proxy()
                .add_root_certificate(root)
                .timeout(Duration::from_secs(10))
                .build()
                .map_err(|e| e.to_string())?;
            let http = RemoteHttp {
                client: client.clone(),
                origin: origin(&profile.server)?,
            };
            let password = "tls-fixture-password";
            assert!(sign_in(&http, &profile, password, &key).is_err());
            assert_eq!(
                enroll_device(&http, &profile, invitation(), "incorrect-password", &key)?,
                StatusCode::UNAUTHORIZED
            );
            assert_eq!(
                enroll_device(&http, &profile, invitation(), password, &key)?,
                StatusCode::NO_CONTENT
            );
            let other_key = SigningKey::from_bytes(&[38; 32]);
            assert_eq!(
                enroll_device(&http, &profile, invitation(), password, &other_key)?,
                StatusCode::UNAUTHORIZED
            );
            assert!(sign_in(&http, &profile, password, &other_key).is_err());
            let token = sign_in(&http, &profile, password, &key)?;
            let workspace = |kind: &str, offset| {
                client.post(origin(&profile.server).unwrap()
                    .join(&format!("v1/company/workspaces/{kind}")).unwrap())
                    .json(&json!({"query": "", "offset": offset}))
            };
            assert_eq!(send(workspace("customers", 0))?.status(), StatusCode::UNAUTHORIZED);
            assert_eq!(send(workspace("customers", 1).bearer_auth(token.as_str()))?.status(), StatusCode::UNPROCESSABLE_ENTITY);
            assert_eq!(send(workspace("no-such-workspace", 0).bearer_auth(token.as_str()))?.status(), StatusCode::NOT_FOUND);
            for kind in ["customers", "suppliers", "items", "employees", "banking", "journals", "accounts", "dashboard", "operations", "reports", "business-settings"] {
                let response = send(workspace(kind, 0).bearer_auth(token.as_str()))?;
                assert_eq!(response.status(), StatusCode::OK, "workspace {kind}");
                let page: serde_json::Value = bounded_json_response(response, 512 * 1024)?;
                assert!(page["title"].is_string(), "workspace {kind}");
                assert!(page["rows"].as_array().is_some_and(|rows| rows.len() <= 25), "workspace {kind}");
            }
            let search_url = origin(&profile.server)?
                .join("v1/company/documents/search")
                .unwrap();
            let search = |query: &str| {
                client
                    .post(search_url.clone())
                    .json(&json!({"query": query}))
            };
            assert_eq!(
                send(search("EST-FIXTURE-0001"))?.status(),
                StatusCode::UNAUTHORIZED
            );
            assert_eq!(
                send(search(" ").bearer_auth(token.as_str()))?.status(),
                StatusCode::UNPROCESSABLE_ENTITY
            );
            let matches: crate::remote_host::DocumentSearchResults = bounded_json_response(
                send(search("est-fixture").bearer_auth(token.as_str()))?,
                512 * 1024,
            )?;
            assert_eq!(matches.documents.len(), 50);
            assert!(matches.has_more);
            assert!(!matches
                .documents
                .iter()
                .any(|row| row.number == "EST-FIXTURE-0001"));
            let older: crate::remote_host::DocumentSearchResults = bounded_json_response(
                send(search(" est-fixture-0001 ").bearer_auth(token.as_str()))?,
                512 * 1024,
            )?;
            assert_eq!(older.documents.len(), 1);
            assert_eq!(older.documents[0].number, "EST-FIXTURE-0001");
            assert!(!older.has_more);
            let bill_search_url = origin(&profile.server)?
                .join("v1/company/bills/search")
                .unwrap();
            let bill_search = |query: &str| {
                client
                    .post(bill_search_url.clone())
                    .json(&json!({"query": query}))
            };
            assert_eq!(
                send(bill_search("Archive charge 0001"))?.status(),
                StatusCode::UNAUTHORIZED
            );
            assert_eq!(
                send(bill_search(" ").bearer_auth(token.as_str()))?.status(),
                StatusCode::UNPROCESSABLE_ENTITY
            );
            let matched: crate::remote_host::BillSearchResults = bounded_json_response(
                send(bill_search("fixture archive supplier").bearer_auth(token.as_str()))?,
                512 * 1024,
            )?;
            assert_eq!(matched.bills.len(), 50);
            assert!(matched.has_more);
            assert!(!matched
                .bills
                .iter()
                .any(|bill| bill.memo == "Archive charge 0001"));
            let older: crate::remote_host::BillSearchResults = bounded_json_response(
                send(bill_search(" archive charge 0001 ").bearer_auth(token.as_str()))?,
                512 * 1024,
            )?;
            assert_eq!(older.bills.len(), 1);
            assert!(!older.has_more);
            let bill = &older.bills[0];
            let detail_url = origin(&profile.server)?
                .join(&format!("v1/company/bills/{}", bill.id))
                .unwrap();
            let detail: BillDetail = bounded_json_response(
                send(client.get(detail_url).bearer_auth(token.as_str()))?,
                512 * 1024,
            )?;
            assert_eq!(detail.summary.number, bill.number);
            let url = origin(&profile.server)?
                .join("v1/company/overview")
                .unwrap();
            let overview: CompanyOverview = bounded_json_response(
                send(client.get(url.clone()).bearer_auth(token.as_str()))?,
                512 * 1024,
            )?;
            let options = overview
                .invoice_options
                .ok_or("Missing fixture invoice options")?;
            let vehicle = options.vehicles.first().ok_or("Missing fixture vehicle")?;
            let invoice = InvoiceInput {
                draft: false,
                estimate: false,
                expected_next: options.next,
                customer: vehicle.customer,
                vehicle: vehicle.index,
                fingerprint: vehicle.fingerprint.clone(),
                date: today(),
                due: String::new(),
                lines: vec![InvoiceInputLine {
                    description: "HTTPS fixture service".into(),
                    category: "Labour".into(),
                    quantity: 1,
                    unit_price: Some(2000),
                    taxable: true,
                    ..Default::default()
                }],
                ..Default::default()
            };
            let invoice_url = origin(&profile.server)?
                .join("v1/company/invoices")
                .unwrap();
            for expected in [StatusCode::NO_CONTENT, StatusCode::CONFLICT] {
                let response = send(
                    client
                        .post(invoice_url.clone())
                        .bearer_auth(token.as_str())
                        .json(&invoice),
                )?;
                if response.status() != expected {
                    return Err(status(response.status()));
                }
            }
            let updated = bounded_json_response::<CompanyOverview>(
                send(client.get(url.clone()).bearer_auth(token.as_str()))?,
                512 * 1024,
            )?;
            let posted = updated.documents.first().ok_or("Missing posted invoice")?;
            let detail_url = origin(&profile.server)?
                .join(&format!("v1/company/documents/{}", posted.id))
                .unwrap();
            assert_eq!(
                send(client.get(detail_url.clone()))?.status(),
                StatusCode::UNAUTHORIZED
            );
            let detail: DocumentDetail = bounded_json_response(
                send(client.get(detail_url).bearer_auth(token.as_str()))?,
                512 * 1024,
            )?;
            assert_eq!(detail.number, posted.number);
            assert_eq!(detail.lines.len(), 1);
            assert_eq!(detail.lines[0].description, "HTTPS fixture service");
            assert_eq!(detail.subtotal, 2000);
            assert_eq!(detail.total, posted.total);
            assert_eq!(detail.balance, Some(detail.total));
            let pdf_url = origin(&profile.server)?
                .join(&format!("v1/company/documents/{}/pdf", detail.id))
                .unwrap();
            assert_eq!(
                send(client.get(pdf_url.clone()))?.status(),
                StatusCode::UNAUTHORIZED
            );
            let pdf = send(client.get(pdf_url).bearer_auth(token.as_str()))?;
            assert_eq!(pdf.status(), StatusCode::OK);
            assert_eq!(
                pdf.headers()[reqwest::header::CONTENT_TYPE],
                "application/pdf"
            );
            assert_eq!(pdf.headers()[reqwest::header::CACHE_CONTROL], "no-store");
            let mut bytes = Vec::new();
            pdf.take(crate::remote_host::PDF_LIMIT + 1)
                .read_to_end(&mut bytes)
                .map_err(|e| e.to_string())?;
            assert!(bytes.starts_with(b"%PDF-"));
            assert!(bytes.ends_with(b"%%EOF\n") || bytes.ends_with(b"%%EOF"));
            let options = updated.bill_options.ok_or("Missing fixture bill options")?;
            let bill = RecordBill {
                expected_next: options.next,
                vendor: "HTTPS fixture supplier".into(),
                date: "2001-01-02".into(),
                due: "2001-02-02".into(),
                lines: vec![
                    RecordBillLine {
                        description: "Backdated fixture bill".into(),
                        account: options.accounts[0].clone(),
                        net: 500,
                        hst: 65,
                        claimable: 100,
                    },
                    RecordBillLine {
                        description: "Second fixture charge".into(),
                        account: options.accounts[1].clone(),
                        net: 500,
                        hst: 65,
                        claimable: 0,
                    },
                ],
            };
            let status = send(
                client
                    .post(origin(&profile.server)?.join("v1/company/bills").unwrap())
                    .bearer_auth(token.as_str())
                    .json(&bill),
            )?
            .status();
            assert_eq!(status, StatusCode::NO_CONTENT);
            let refreshed: CompanyOverview = bounded_json_response(
                send(client.get(url).bearer_auth(token.as_str()))?,
                512 * 1024,
            )?;
            let posted = refreshed.bills.first().ok_or("Missing posted bill")?;
            assert_eq!(posted.supplier, bill.vendor);
            assert_eq!(posted.memo, bill.lines[0].description);
            assert_eq!(posted.due, bill.due);
            assert_eq!(posted.total, 1130);
            assert_eq!(posted.balance, 1130);
            let bill_url = origin(&profile.server)?
                .join(&format!("v1/company/bills/{}", posted.id))
                .unwrap();
            assert_eq!(
                send(client.get(bill_url.clone()))?.status(),
                StatusCode::UNAUTHORIZED
            );
            let detail: BillDetail = bounded_json_response(
                send(client.get(bill_url.clone()).bearer_auth(token.as_str()))?,
                512 * 1024,
            )?;
            assert_eq!(detail.summary.number, posted.number);
            assert_eq!(
                (detail.net, detail.hst, detail.summary.balance),
                (1000, 130, 1130)
            );
            assert_eq!(detail.lines.len(), 2);
            for (saved, input) in detail.lines.iter().zip(&bill.lines) {
                assert_eq!(
                    (
                        &saved.description,
                        &saved.account,
                        saved.net,
                        saved.hst,
                        saved.claimable
                    ),
                    (
                        &input.description,
                        &input.account,
                        input.net,
                        input.hst,
                        input.claimable
                    )
                );
            }
            let payment = RecordBillPayment {
                expected_balance: detail.summary.balance,
                expected_payment_count: detail.payment_count,
                account: detail
                    .payment_account
                    .ok_or("Missing fixture payment account")?,
                amount: 500,
                date: today(),
            };
            let payment_url = format!("{bill_url}/payments");
            assert_eq!(
                send(client.post(&payment_url).json(&payment))?.status(),
                StatusCode::UNAUTHORIZED
            );
            let mut outdated = serde_json::to_value(&payment).unwrap();
            outdated["account"] = json!("Stale bank account");
            assert_eq!(
                send(
                    client
                        .post(&payment_url)
                        .bearer_auth(token.as_str())
                        .json(&outdated)
                )?
                .status(),
                StatusCode::CONFLICT
            );
            for expected in [StatusCode::NO_CONTENT, StatusCode::CONFLICT] {
                assert_eq!(
                    send(
                        client
                            .post(&payment_url)
                            .bearer_auth(token.as_str())
                            .json(&payment)
                    )?
                    .status(),
                    expected
                );
            }
            let paid: BillDetail = bounded_json_response(
                send(client.get(bill_url).bearer_auth(token.as_str()))?,
                512 * 1024,
            )?;
            assert_eq!(paid.summary.balance, 630);
            assert_eq!(paid.payment_count, detail.payment_count + 1);
            let points = directory.path().join("private/restore-points");
            assert!(std::fs::read_dir(&points).unwrap().any(|entry| {
                let path = entry.unwrap().path();
                path.extension().is_some_and(|ext| ext == "sqlite")
                    && crate::data::Store::read_backup(&path).is_ok_and(|data| {
                        data.expenses
                            .iter()
                            .any(|bill| bill.id == posted.id && data.bill_balance(bill) == 1130)
                    })
            }));
            let invoice_url = origin(&profile.server)?
                .join("v1/company/invoices")
                .unwrap();
            let overview_url = origin(&profile.server)?
                .join("v1/company/overview")
                .unwrap();
            let latest: CompanyOverview = bounded_json_response(
                send(client.get(overview_url.clone()).bearer_auth(token.as_str()))?,
                512 * 1024,
            )?;
            let mut estimate = invoice;
            estimate.estimate = true;
            estimate.expected_next = latest
                .invoice_options
                .ok_or("Missing invoice options")?
                .next;
            let books = directory.path().join("fixture.sqlite");
            let journal_before = crate::data::Store::read_backup(&books)?.journal.len();
            assert_eq!(
                send(
                    client
                        .post(invoice_url)
                        .bearer_auth(token.as_str())
                        .json(&estimate)
                )?
                .status(),
                StatusCode::NO_CONTENT
            );
            let saved = crate::data::Store::read_backup(&books)?;
            assert_eq!(saved.journal.len(), journal_before);
            let estimate = saved.invoices.last().unwrap();
            assert_eq!(estimate.status, "Estimate");
            let estimate_url = origin(&profile.server)?
                .join(&format!("v1/company/documents/{}", estimate.id))
                .unwrap();
            let detail: DocumentDetail = bounded_json_response(
                send(client.get(estimate_url.clone()).bearer_auth(token.as_str()))?,
                512 * 1024,
            )?;
            assert_eq!(detail.valid_until, Some(saved.estimate_expiry(estimate)));
            let conversion_url = format!("{estimate_url}/convert");
            let conversion = ConvertEstimate {
                fingerprint: detail.conversion_token.ok_or("Expected conversion token")?,
                date: today(),
            };
            let stale = ConvertEstimate {
                fingerprint: "00".repeat(32),
                date: today(),
            };
            assert_eq!(
                send(client.post(&conversion_url).json(&conversion))?.status(),
                StatusCode::UNAUTHORIZED
            );
            assert_eq!(
                send(
                    client
                        .post(&conversion_url)
                        .bearer_auth(token.as_str())
                        .json(&stale)
                )?
                .status(),
                StatusCode::CONFLICT
            );
            for expected in [StatusCode::NO_CONTENT, StatusCode::CONFLICT] {
                assert_eq!(
                    send(
                        client
                            .post(&conversion_url)
                            .bearer_auth(token.as_str())
                            .json(&conversion)
                    )?
                    .status(),
                    expected
                );
            }
            let converted = crate::data::Store::read_backup(&books)?;
            assert_eq!(converted.journal.len(), journal_before + 1);
            assert_eq!(
                converted.linked_invoice(estimate.id),
                converted.invoices.last().map(|invoice| invoice.id)
            );
            let report_url = origin(&profile.server)?
                .join("v1/company/profit-loss/2001-01-02/2001-01-02")
                .unwrap();
            assert_eq!(
                send(client.get(report_url.clone()))?.status(),
                StatusCode::UNAUTHORIZED
            );
            let invalid = origin(&profile.server)?
                .join("v1/company/profit-loss/2001-01-03/2001-01-02")
                .unwrap();
            assert_eq!(
                send(client.get(invalid).bearer_auth(token.as_str()))?.status(),
                StatusCode::UNPROCESSABLE_ENTITY
            );
            let report: ProfitSummary = bounded_json_response(
                send(client.get(report_url).bearer_auth(token.as_str()))?,
                16 * 1024,
            )?;
            assert_eq!(
                report.previous,
                Some(("2001-01-01".into(), "2001-01-01".into()))
            );
            let net = report
                .rows
                .iter()
                .find(|row| row.label == "Net profit")
                .unwrap();
            assert_eq!(net.selected, money(-1065));
            assert_eq!(net.previous.as_deref(), Some(money(0).as_str()));
            let report_json = serde_json::to_value(&report).map_err(|e| e.to_string())?;
            assert_eq!(report_json["monthly"][0]["month"], "2001-01");
            assert_eq!(report_json["monthly"][0]["net"], -1065);
            let receipts_url = origin(&profile.server)?
                .join(&format!("v1/company/bills/{}/receipts", posted.id))
                .unwrap();
            let upload = |bytes: Vec<u8>| client.post(receipts_url.clone()).body(bytes);
            assert_eq!(send(upload(vec![0]))?.status(), StatusCode::UNAUTHORIZED);
            assert_eq!(
                send(upload(vec![0]).bearer_auth(token.as_str()))?.status(),
                StatusCode::UNPROCESSABLE_ENTITY
            );
            assert_eq!(
                send(
                    upload(vec![0; crate::remote_host::RECEIPT_LIMIT + 1])
                        .bearer_auth(token.as_str())
                )?
                .status(),
                StatusCode::PAYLOAD_TOO_LARGE
            );
            let mut receipt = std::io::Cursor::new(Vec::new());
            receipt_image::DynamicImage::new_rgb8(16, 12)
                .write_to(&mut receipt, receipt_image::ImageFormat::Png)
                .unwrap();
            for expected in [StatusCode::NO_CONTENT, StatusCode::CONFLICT] {
                assert_eq!(
                    send(upload(receipt.get_ref().clone()).bearer_auth(token.as_str()))?.status(),
                    expected
                );
            }
            let with_receipt = crate::data::Store::read_backup(&books)?;
            assert_eq!(with_receipt.journal.len(), converted.journal.len());
            let attachment = with_receipt
                .ops
                .attachments
                .iter()
                .find(|attachment| attachment.expense == posted.id)
                .unwrap();
            let archive_url = origin(&profile.server)?.join("v1/company/backup").unwrap();
            let receipt_url = format!("{receipts_url}/{}", attachment.file);
            assert_eq!(
                send(client.get(&receipt_url))?.status(),
                StatusCode::UNAUTHORIZED
            );
            let wrong_bill = origin(&profile.server)?
                .join(&format!("v1/company/bills/0/receipts/{}", attachment.file))
                .unwrap();
            assert_eq!(
                send(client.get(wrong_bill).bearer_auth(token.as_str()))?.status(),
                StatusCode::NOT_FOUND
            );
            let receipt_response = send(client.get(&receipt_url).bearer_auth(token.as_str()))?;
            assert_eq!(receipt_response.status(), StatusCode::OK);
            assert_eq!(
                receipt_response.headers()[reqwest::header::CONTENT_TYPE],
                "image/png"
            );
            assert_eq!(
                receipt_response.headers()[reqwest::header::CACHE_CONTROL],
                "no-store"
            );
            assert_eq!(
                receipt_response.bytes().unwrap().as_ref(),
                std::fs::read(directory.path().join("receipts").join(&attachment.file)).unwrap()
            );
            let password = "fixture-backup-password";
            let mut response = send(
                client
                    .post(archive_url)
                    .bearer_auth(token.as_str())
                    .json(&json!({"password": password})),
            )?;
            assert_eq!(response.status(), StatusCode::OK);
            let archive = directory.path().join("receipt.slbackup");
            std::io::copy(
                &mut response,
                &mut std::fs::File::create_new(&archive).unwrap(),
            )
            .unwrap();
            let recovered = directory.path().join("recovered-receipt");
            crate::remote_backup::unpack(&archive, &recovered, password)?;
            assert_eq!(
                std::fs::read(recovered.join("receipts").join(&attachment.file)).unwrap(),
                std::fs::read(directory.path().join("receipts").join(&attachment.file)).unwrap()
            );
            let corrected_id = converted.linked_invoice(estimate.id).unwrap();
            let detail_url = origin(&profile.server)?
                .join(&format!("v1/company/documents/{corrected_id}"))
                .unwrap();
            let detail: DocumentDetail = bounded_json_response(
                send(client.get(detail_url).bearer_auth(token.as_str()))?,
                512 * 1024,
            )?;
            let correction = CorrectPrice {
                fingerprint: detail.correction_token.ok_or("Missing correction token")?,
                line: 0,
                price: 2500,
                date: today(),
                reason: "Fixture price adjustment".into(),
            };
            let correction_url = origin(&profile.server)?
                .join(&format!(
                    "v1/company/documents/{corrected_id}/correct-price"
                ))
                .unwrap();
            assert_eq!(
                send(client.post(correction_url.clone()).json(&correction))?.status(),
                StatusCode::UNAUTHORIZED
            );
            for expected in [StatusCode::NO_CONTENT, StatusCode::CONFLICT] {
                assert_eq!(
                    send(
                        client
                            .post(correction_url.clone())
                            .bearer_auth(token.as_str())
                            .json(&correction)
                    )?
                    .status(),
                    expected
                );
            }
            let updated = crate::data::Store::read_backup(&books)?;
            let invoice = updated
                .invoices
                .iter()
                .find(|invoice| invoice.id == corrected_id)
                .unwrap();
            assert_eq!(invoice.lines[0].price, 2500);
            assert_eq!(invoice.number, detail.number);
            let history = updated.ops.invoice_corrections.last().unwrap();
            assert_eq!(history.reason, correction.reason);
            assert_eq!(updated.journal.len(), converted.journal.len() + 2);
            assert!(updated
                .journal
                .iter()
                .any(|entry| entry.reference == history.credit_memo));
            assert!(updated
                .journal
                .iter()
                .any(|entry| entry.reference == history.replacement));
            assert!(std::fs::read_dir(&points).unwrap().any(|entry| {
                let path = entry.unwrap().path();
                path.extension().is_some_and(|ext| ext == "sqlite")
                    && crate::data::Store::read_backup(&path).is_ok_and(|data| {
                        data.invoices.iter().any(|invoice| {
                            invoice.id == corrected_id && invoice.lines[0].price == 2000
                        })
                    })
            }));
            let latest: CompanyOverview = bounded_json_response(
                send(client.get(overview_url.clone()).bearer_auth(token.as_str()))?,
                512 * 1024,
            )?;
            let customer = NewCustomer {
                expected_next: latest.invoice_options.unwrap().next,
                name: "Fixture new customer".into(),
                vehicle: "Fixture new vehicle".into(),
                plate: "TEST123".into(),
                ..Default::default()
            };
            let customers_url = origin(&profile.server)?
                .join("v1/company/customers")
                .unwrap();
            assert_eq!(
                send(client.post(customers_url.clone()).json(&customer))?.status(),
                StatusCode::UNAUTHORIZED
            );
            for expected in [StatusCode::NO_CONTENT, StatusCode::CONFLICT] {
                assert_eq!(
                    send(
                        client
                            .post(customers_url.clone())
                            .bearer_auth(token.as_str())
                            .json(&customer)
                    )?
                    .status(),
                    expected
                );
            }
            let latest: CompanyOverview = bounded_json_response(
                send(client.get(overview_url).bearer_auth(token.as_str()))?,
                512 * 1024,
            )?;
            let options = latest.invoice_options.unwrap();
            let vehicle = options.vehicles.first().unwrap();
            assert!(vehicle
                .label
                .starts_with("Fixture new customer / Fixture new vehicle"));
            let new_invoice = InvoiceInput {
                draft: true,
                estimate: false,
                expected_next: options.next,
                customer: vehicle.customer,
                vehicle: vehicle.index,
                fingerprint: vehicle.fingerprint.clone(),
                date: today(),
                due: String::new(),
                lines: vec![InvoiceInputLine {
                    description: "Fixture new customer service".into(),
                    category: "Labour".into(),
                    quantity: 1,
                    unit_price: Some(2000),
                    taxable: true,
                    ..Default::default()
                }],
                ..Default::default()
            };
            assert_eq!(
                send(
                    client
                        .post(
                            origin(&profile.server)?
                                .join("v1/company/invoices")
                                .unwrap()
                        )
                        .bearer_auth(token.as_str())
                        .json(&new_invoice)
                )?
                .status(),
                StatusCode::NO_CONTENT
            );
            let saved = crate::data::Store::read_backup(&books)?;
            assert_eq!(saved.invoices.last().unwrap().customer, vehicle.customer);
            assert_eq!(saved.customers.last().unwrap().vehicles[0].plate, "TEST123");
            assert_eq!(saved.journal.len(), updated.journal.len());
            let draft = saved.invoices.last().unwrap();
            assert_eq!(draft.status, "Draft");
            let draft_url = origin(&profile.server)?
                .join(&format!("v1/company/documents/{}", draft.id))
                .unwrap();
            let detail: DocumentDetail = bounded_json_response(
                send(client.get(draft_url.clone()).bearer_auth(token.as_str()))?,
                512 * 1024,
            )?;
            let initial = detail.draft_token.ok_or("Missing draft token")?;
            let edit = crate::remote_host::EditDraftLine {
                append_category: None,
                fingerprint: initial.clone(),
                date: draft.date.clone(),
                index: 0,
                description: "Revised fixture service".into(),
                quantity: 2,
                price: 2300,
                taxable: false,
                ..Default::default()
            };
            let edit_url = format!("{draft_url}/draft-line");
            assert_eq!(
                send(client.post(&edit_url).json(&edit))?.status(),
                StatusCode::UNAUTHORIZED
            );
            for expected in [StatusCode::NO_CONTENT, StatusCode::CONFLICT] {
                assert_eq!(
                    send(
                        client
                            .post(&edit_url)
                            .bearer_auth(token.as_str())
                            .json(&edit)
                    )?
                    .status(),
                    expected
                );
            }
            let edited = crate::data::Store::read_backup(&books)?;
            assert_eq!(edited.journal.len(), saved.journal.len());
            let line = &edited
                .invoices
                .iter()
                .find(|invoice| invoice.id == draft.id)
                .unwrap()
                .lines[0];
            assert_eq!(
                (
                    line.description.as_str(),
                    line.qty,
                    line.price,
                    line.taxable
                ),
                (edit.description.as_str(), 2, 2300, false)
            );
            let detail: DocumentDetail = bounded_json_response(
                send(client.get(draft_url.clone()).bearer_auth(token.as_str()))?,
                512 * 1024,
            )?;
            let publish = ConvertEstimate {
                date: draft.date.clone(),
                fingerprint: detail.draft_token.ok_or("Missing draft token")?,
            };
            assert_ne!(publish.fingerprint, initial);
            let remove_url = format!("{draft_url}/draft-line/0/remove");
            let authenticated = |url: &str| client.post(url).bearer_auth(token.as_str());
            assert_eq!(
                send(authenticated(&remove_url).json(&publish))?.status(),
                StatusCode::UNPROCESSABLE_ENTITY
            );
            let add = crate::remote_host::EditDraftLine {
                fingerprint: publish.fingerprint.clone(),
                date: publish.date.clone(),
                index: 1,
                description: "Fixture part".into(),
                quantity: 1,
                price: 1500,
                taxable: true,
                append_category: Some("Parts".into()),
                ..Default::default()
            };
            assert_eq!(
                send(authenticated(&edit_url).json(&add))?.status(),
                StatusCode::NO_CONTENT
            );
            assert_eq!(
                send(authenticated(&edit_url).json(&add))?.status(),
                StatusCode::CONFLICT
            );
            assert_eq!(
                send(authenticated(&remove_url).json(&publish))?.status(),
                StatusCode::CONFLICT
            );
            let added: DocumentDetail = bounded_json_response(
                send(client.get(draft_url.clone()).bearer_auth(token.as_str()))?,
                512 * 1024,
            )?;
            assert_eq!(added.lines.len(), 2);
            assert_eq!(added.lines[1].description, add.description);
            let removal = ConvertEstimate {
                fingerprint: added.draft_token.unwrap(),
                date: publish.date.clone(),
            };
            let remove_url = format!("{draft_url}/draft-line/1/remove");
            assert_eq!(
                send(authenticated(&remove_url).json(&removal))?.status(),
                StatusCode::NO_CONTENT
            );
            assert_eq!(
                send(authenticated(&remove_url).json(&removal))?.status(),
                StatusCode::CONFLICT
            );
            let after_removal = crate::data::Store::read_backup(&books)?;
            assert_eq!(after_removal.journal.len(), saved.journal.len());
            let publish_url = format!("{draft_url}/post-draft");
            assert_eq!(
                send(client.post(&publish_url).json(&publish))?.status(),
                StatusCode::UNAUTHORIZED
            );
            let wrong_date = ConvertEstimate {
                date: "2099-01-01".into(),
                fingerprint: publish.fingerprint.clone(),
            };
            assert_eq!(
                send(
                    client
                        .post(&publish_url)
                        .bearer_auth(token.as_str())
                        .json(&wrong_date)
                )?
                .status(),
                StatusCode::CONFLICT
            );
            for expected in [StatusCode::NO_CONTENT, StatusCode::CONFLICT] {
                assert_eq!(
                    send(
                        client
                            .post(&publish_url)
                            .bearer_auth(token.as_str())
                            .json(&publish)
                    )?
                    .status(),
                    expected
                );
            }
            let published = crate::data::Store::read_backup(&books)?;
            assert_eq!(published.journal.len(), saved.journal.len() + 1);
            assert!(!published
                .invoices
                .iter()
                .any(|invoice| invoice.id == draft.id));
            let invoice = published.invoices.last().unwrap();
            assert_eq!(invoice.total(), 4600);
            assert_eq!(
                (&invoice.number, invoice.customer, invoice.status.as_str()),
                (&draft.number, vehicle.customer, "Posted")
            );
            registry::revoke(&directory.path().join("private"), &profile.id)?;
            let session_url = origin(&profile.server)?.join("v1/auth/session").unwrap();
            assert_eq!(
                send(client.get(session_url).bearer_auth(token.as_str()))?.status(),
                StatusCode::UNAUTHORIZED
            );
            assert!(sign_in(&http, &profile, password, &key).is_err());
            Ok::<_, String>(refreshed)
        })();
        let _ = stop.send(());
        worker.join().unwrap();
        assert!(
            rejected,
            "the standard client accepted the untrusted certificate"
        );
        assert_eq!(result.unwrap().name, "Synthetic HTTPS company");
        assert_eq!(
            std::fs::read_dir(directory.path().join("private/restore-points"))
                .unwrap()
                .filter(|entry| entry
                    .as_ref()
                    .unwrap()
                    .path()
                    .extension()
                    .is_some_and(|ext| ext == "sqlite"))
                .count(),
            14
        );
    }

    #[test]
    fn invitation_and_endpoints_require_an_exact_https_origin() {
        let mut invite = json!({"version":1,"server":"https://books.example.com:8443/",
            "id":"ab".repeat(16),"secret":"01".repeat(32)});
        let parsed = Invitation::parse(&invite.to_string()).unwrap();
        assert!(parsed.pin.is_none());
        assert_eq!(
            origin(&parsed.server)
                .unwrap()
                .join("v1/auth/login")
                .unwrap()
                .as_str(),
            "https://books.example.com:8443/v1/auth/login"
        );
        for server in [
            "http://books.example.com/",
            "https://user@books.example.com/",
            "https://books.example.com/x",
            "https://books.example.com/?key=x",
        ] {
            invite["server"] = json!(server);
            assert!(Invitation::parse(&invite.to_string()).is_err());
        }
        let legacy: Profile = serde_json::from_value(json!({
            "server":parsed.server,"id":parsed.id,"username":"owner"
        })).unwrap();
        assert!(legacy.pin.is_none());
        let http = RemoteHttp::new(&legacy).unwrap();
        assert!(http.request(Method::GET, "http://127.0.0.1/").is_err());
        assert!(http.request(Method::GET, "https://books.example.com:8444/").is_err());
        assert!(http.request(Method::GET, "//other.example.com:8443/").is_err());
    }

    #[test]
    fn pinned_links_require_a_canonical_ip_origin_and_full_pin() {
        let id = "ab".repeat(16);
        let secret = "cd".repeat(32);
        let pin = "12".repeat(32);
        for marker in ["lan", "direct"] {
            for server in ["https://127.0.0.1:8443/", "https://[::1]:8443/"] {
                let link = format!("{server}#shopledger-{marker}-v1-{id}{secret}-{pin}");
                let invite = Invitation::parse(&link).unwrap();
                assert_eq!(invite.server, server);
                assert_eq!(invite.id, id);
                assert_eq!(invite.secret, secret);
                assert_eq!(invite.pin.as_deref(), Some(pin.as_str()));
                let profile = Profile {
                    server: invite.server,
                    id: invite.id,
                    username: "owner".into(),
                    pin: invite.pin,
                };
                let saved = serde_json::to_string(&profile).unwrap();
                let loaded: Profile = serde_json::from_str(&saved).unwrap();
                assert_eq!(loaded.pin, profile.pin);
            }
        }
        for server in [
            "https://localhost:8443/",
            "https://127.1:8443/",
            "https://127.0.0.1:8443",
            "https://127.0.0.1:8443/?q=1",
            "https://user@127.0.0.1:8443/",
            "http://127.0.0.1:8443/",
        ] {
            assert!(Invitation::parse(&format!("{server}#shopledger-direct-v1-{id}{secret}-{pin}")).is_err());
        }
        for invalid_pin in ["", &pin[..63], &"AB".repeat(32), &format!("{pin}-extra")] {
            assert!(Invitation::parse(&format!("https://127.0.0.1:8443/#shopledger-lan-v1-{id}{secret}-{invalid_pin}")).is_err());
        }
        let trusted = Invitation::parse(&format!("https://books.example.com/#shopledger-v1-{id}{secret}")).unwrap();
        assert!(trusted.pin.is_none());
    }

    #[test]
    fn qr_payload_fills_the_address_and_bare_secret_key_takes_typed_address() {
        let id = "ab".repeat(16);
        let secret = "cd".repeat(32);
        let pin = "12".repeat(32);
        let qr = format!("shopledger-pair-v1|lan|192.168.1.20|8765|{id}|{secret}|{pin}");
        let invite = Invitation::parse(&qr).unwrap();
        assert_eq!(invite.server, "https://192.168.1.20:8765/");
        assert_eq!(invite.pin.as_deref(), Some(pin.as_str()));
        assert!(Invitation::parse(&qr.replace("|lan|", "|direct|")).is_err());
        assert!(Invitation::parse(&qr.replace("8765", "0")).is_err());

        for key in [format!("{id}-{secret}"), format!("{id}{secret}")] {
            let bare = Invitation::parse(&key).unwrap();
            assert!(bare.server.is_empty() && bare.pin.is_none());
            let manual = bare.with_manual_address("192.168.1.20", "8765").unwrap();
            assert_eq!(manual.server, "https://192.168.1.20:8765/");
            assert_eq!(manual.id, id);
        }
        assert_eq!(manual_origin("8.8.4.4", "443").unwrap(), "https://8.8.4.4/");
        assert!(manual_origin("999.1.1.1", "8765").is_err());
        assert!(manual_origin("192.168.1.20", "0").is_err());
        assert!(manual_origin("224.0.0.1", "8765").is_err());
    }

    #[test]
    fn pinned_https_checks_leaf_pin_ip_and_expiry_before_sending_credentials() {
        use axum::{http::HeaderMap, routing::post, Router};
        use std::sync::atomic::{AtomicUsize, Ordering};

        for (san, expired) in [
            ("127.0.0.1", false),
            ("127.0.0.2", false),
            ("127.0.0.1", true),
        ] {
            let directory = tempfile::tempdir().unwrap();
            let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
            listener.set_nonblocking(true).unwrap();
            let server = format!("https://{}/", listener.local_addr().unwrap());
            let mut params = rcgen::CertificateParams::new(vec![san.into()]).unwrap();
            if expired {
                params.not_after = rcgen::date_time_ymd(2020, 1, 1);
            }
            let key = rcgen::KeyPair::generate().unwrap();
            let cert = params.self_signed(&key).unwrap();
            let profile = Profile {
                server,
                id: "ab".repeat(16),
                username: "owner".into(),
                pin: Some(registry::hex(&Sha256::digest(cert.der().as_ref()))),
            };
            let chain_path = directory.path().join("chain.pem");
            let key_path = directory.path().join("key.pem");
            std::fs::write(&chain_path, cert.pem()).unwrap();
            std::fs::write(&key_path, key.serialize_pem()).unwrap();
            let tls = crate::remote_host::load_tls(&chain_path, &key_path).unwrap();
            let received = Arc::new(AtomicUsize::new(0));
            let received_by_server = received.clone();
            let router = Router::new()
                .route(
                    "/receive",
                    post(move |headers: HeaderMap, body: String| async move {
                        received_by_server.fetch_add(1, Ordering::Relaxed);
                        if headers.get("authorization").is_some_and(|h| h == "Bearer test-token")
                            && body == "test-password"
                        {
                            StatusCode::NO_CONTENT
                        } else {
                            StatusCode::BAD_REQUEST
                        }
                    }),
                )
                .route(
                    "/redirect",
                    post(|| async { axum::response::Redirect::temporary("/receive") }),
                );
            let (stop, stopped) = tokio::sync::oneshot::channel::<()>();
            let worker = std::thread::spawn(move || {
                tokio::runtime::Builder::new_current_thread()
                    .enable_all()
                    .build()
                    .unwrap()
                    .block_on(async move {
                        let listener = tokio::net::TcpListener::from_std(listener).unwrap();
                        tokio::select! {
                            _ = stopped => {},
                            result = crate::remote_host::serve_https(listener, router, tls) => result.unwrap(),
                        }
                    })
            });
            let request = |http: &RemoteHttp, path| {
                send(
                    http.request(Method::POST, path)
                        .unwrap()
                        .bearer_auth("test-token")
                        .body("test-password"),
                )
                .map(|response| response.status())
            };
            let valid = san == "127.0.0.1" && !expired;
            let mut other_pin = profile.clone();
            other_pin.pin = Some("00".repeat(32));
            let bad_pin = request(&RemoteHttp::new(&other_pin).unwrap(), "/receive");
            let http = RemoteHttp::new(&profile).unwrap();
            let matching_pin = request(&http, "/receive");
            let redirect = valid.then(|| request(&http, "/redirect"));
            stop.send(()).unwrap();
            worker.join().unwrap();
            assert!(bad_pin.is_err());
            if valid {
                assert_eq!(matching_pin.unwrap(), StatusCode::NO_CONTENT);
                assert_eq!(redirect.unwrap().unwrap(), StatusCode::TEMPORARY_REDIRECT);
            } else {
                assert!(matching_pin.is_err(), "accepted certificate with SAN {san}, expired={expired}");
            }
            assert_eq!(received.load(Ordering::Relaxed), usize::from(valid));
        }
    }
}
