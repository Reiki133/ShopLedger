use super::*;
use crate::{remote_host, remote_invites};
use sha2::{Digest, Sha256};
use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::time::Duration;
use zeroize::{Zeroize, Zeroizing};

struct LanProcess {
    child: Child,
    addr: std::net::SocketAddr,
    pin: String,
    public: Option<std::net::Ipv4Addr>,
}

impl LanProcess {
    fn start(state: &Path, company: &Path, ip: std::net::Ipv4Addr, port: u16, writes: bool,
        outside: bool) -> Result<Self, String> {
        let mut command = Command::new(std::env::current_exe().map_err(|e| e.to_string())?);
        command.args(["remote-host", "serve-lan"]).arg(state).arg(ip.to_string())
            .arg(port.to_string()).arg(company).arg("--managed")
            .stdin(Stdio::piped()).stdout(Stdio::piped());
        if writes { command.arg("--allow-entry"); }
        if outside { command.arg("--public-ip=auto"); }
        let mut child = command.spawn().map_err(|e| format!("Could not launch server: {e}"))?;
        let stdout = child.stdout.take().unwrap();
        let (send, receive) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            let mut line = String::new();
            let _ = send.send(BufReader::new(stdout).read_line(&mut line).map(|_| line));
        });
        let wait = Duration::from_secs(if outside { 25 } else { 5 });
        if let Ok(Ok(line)) = receive.recv_timeout(wait) {
            let pieces: Vec<_> = line.split_whitespace().collect();
            let parsed = match pieces.as_slice() {
                ["READY", addr, pin] => addr.parse().ok()
                    .map(|addr| (addr, (*pin).into(), None)),
                ["READY", addr, pin, public] => addr.parse().ok()
                    .map(|addr| (addr, (*pin).into(), public.parse().ok())),
                _ => None,
            };
            if let Some((addr, pin, public)) = parsed {
                return Ok(Self { child, addr, pin, public });
            }
        }
        let _ = child.kill();
        let _ = child.wait();
        Err(if outside {
            "Server did not start. Check that the shop address and port are available and that this computer can reach the internet to detect its public address. See the launch terminal for details.".into()
        } else {
            "Server did not start. Set a remote password and check that the shop address and port are available. See the launch terminal for details.".into()
        })
    }

    fn stop(&mut self) -> Result<(), String> {
        drop(self.child.stdin.take());
        let status = self.child.wait().map_err(|e| e.to_string())?;
        if status.success() { Ok(()) } else { Err(format!("Server exited with {status}")) }
    }
}

impl Drop for LanProcess {
    fn drop(&mut self) { let _ = self.stop(); }
}

pub(super) struct HostControls {
    running: Option<LanProcess>,
    password: Zeroizing<String>,
    port: String,
    offsite: bool,
    outside_invite: bool,
    writes: bool,
    lan_ip: String,
    device: String,
    invitation: Option<Zeroizing<String>>,
    qr_texture: Option<TextureHandle>,
    devices: Option<Vec<remote_invites::InventoryRow>>,
    status: String,
}

impl Default for HostControls {
    fn default() -> Self {
        Self {
            running: None,
            password: Default::default(),
            port: "8765".into(),
            offsite: false,
            outside_invite: false,
            writes: false,
            lan_ip: String::new(),
            device: String::new(),
            invitation: None,
            qr_texture: None,
            devices: None,
            status: String::new(),
        }
    }
}

fn state_path(company: &Path) -> Result<(PathBuf, PathBuf), String> {
    let home =
        std::env::home_dir().ok_or("Cannot locate your home folder for private host settings")?;
    let base = home.join(".shopledger-desktop-host");
    let company = company
        .canonicalize()
        .map_err(|e| format!("Cannot locate the company file: {e}"))?;
    let key = Sha256::digest(company.as_os_str().as_encoded_bytes());
    let state = base.join(format!("{key:x}"));
    Ok((base, state))
}

fn qr_texture(ctx: &Context, text: &str) -> Option<TextureHandle> {
    let code = qrcode::QrCode::with_error_correction_level(text.as_bytes(), qrcode::EcLevel::M).ok()?;
    let image = code.render::<image::Luma<u8>>().min_dimensions(360, 360).build();
    let (width, height) = (image.width() as usize, image.height() as usize);
    let mut rgba = Vec::with_capacity(width * height * 4);
    for pixel in image.pixels() {
        rgba.extend_from_slice(&[pixel.0[0], pixel.0[0], pixel.0[0], 255]);
    }
    let color = ColorImage::from_rgba_unmultiplied([width, height], &rgba);
    Some(ctx.load_texture("shopledger-pairing-qr", color, TextureOptions::LINEAR))
}

impl HostControls {
    pub(super) fn show(&mut self, ui: &mut Ui, store: Option<&Store>, archived: bool) {
        card().show(ui, |ui| {
            ui.heading("Host this company");
            muted(ui, "Start a server for approved devices. A server started here stops when ShopLedger closes or switches companies.");
            let Some(store) = store else {
                muted(ui, "Open a saved company to start hosting.");
                return;
            };
            if self.running.as_mut().is_some_and(|host| host.child.try_wait().ok().flatten().is_some()) {
                self.status = match self.running.take().unwrap().stop() {
                    Ok(()) => "Host stopped.".into(),
                    Err(e) => e,
                };
                self.invitation = None;
                self.qr_texture = None;
            }
            let (base, state) = match state_path(&store.path) {
                Ok(paths) => paths,
                Err(e) => { muted(ui, &e); return; }
            };
            let running = self.running.is_some();
            ui.label(if running { "Running on this computer" } else { "Stopped" });
            if running {
                let host = self.running.as_ref().unwrap();
                ui.label(format!("Shop address: {}", host.addr));
                if let Some(public) = host.public {
                    ui.label(format!("Outside address: {public}:{}", host.addr.port()));
                    muted(ui, &format!("On your router, forward TCP port {} to {}. Test from outside the shop network (for example, on mobile data).", host.addr.port(), host.addr));
                }
                if self.writes && !archived {
                    muted(ui, "Remote entry enabled: invoices, estimates, bills, payments and receipts.");
                }
                if ui.button("Stop hosting").clicked() {
                    self.status = match self.running.take().unwrap().stop() {
                        Ok(()) => "Host stopped. Existing sessions ended.".into(),
                        Err(e) => e,
                    };
                    self.invitation = None;
                    self.qr_texture = None;
                }
            } else {
                ui.checkbox(&mut self.offsite, "Connect from outside the shop");
                if self.offsite {
                    muted(ui, "Your router's public address is detected automatically when hosting starts — nothing to type. Forward the TCP port below to the shop address on your router, and allow that port through this computer's firewall. If your provider uses CGNAT, use a private VPN instead.");
                } else {
                    muted(ui, "Connect on the same network or a private VPN. No domain, proxy, or certificate setup is needed.");
                }
                    if self.lan_ip.is_empty() {
                        self.lan_ip = std::net::UdpSocket::bind("0.0.0.0:0").ok()
                            .and_then(|s| { s.connect("192.0.2.1:9").ok()?; s.local_addr().ok() })
                            .and_then(|addr| match addr.ip() {
                                std::net::IpAddr::V4(ip) if ip.is_private() => Some(ip.to_string()),
                                _ => None,
                            }).unwrap_or_default();
                    }
                field(ui, "Shop computer IP address", &mut self.lan_ip);
                ui.add_enabled(!archived, Checkbox::new(&mut self.writes, "Allow remote entry and posting"));
                if archived { muted(ui, "Archived companies are read-only."); }
                field(ui, "Local port", &mut self.port);
                ui.label("Remote password for owner (minimum 12 bytes)");
                ui.add(TextEdit::singleline(&mut *self.password).password(true).desired_width(f32::INFINITY));
                if ui.button("Set remote password").clicked() {
                    let result = remote_invites::private_directory(&base, true)
                        .and_then(|()| remote_host::set_password(&state, "owner", &self.password));
                    self.password.zeroize();
                    self.status = result.map_or_else(|e| e, |()| "Remote password saved for owner.".into());
                }
                if primary(ui, "Start hosting").clicked() {
                    self.password.zeroize();
                    let result = self.port.trim().parse::<u16>().ok().filter(|p| *p != 0)
                        .ok_or_else(|| "Enter a port between 1 and 65535.".to_string())
                        .and_then(|port| {
                            remote_invites::private_directory(&base, false)?;
                            let ip = self.lan_ip.trim().parse().map_err(|_| "Enter your computer's private IPv4 address.")?;
                            let host = LanProcess::start(&state, &store.path, ip, port, self.writes && !archived, self.offsite)?;
                            Ok((port, host))
                        });
                    match result {
                        Ok((port, host)) => {
                            self.port = port.to_string();
                            self.outside_invite = host.public.is_some();
                            self.running = Some(host);
                            self.status = "Server started. Create a separate pairing invitation for each device.".into();
                        }
                        Err(e) => self.status = e,
                    }
                }
            }
            if let Some(host) = &self.running {
                ui.separator();
                if host.public.is_some() {
                    ui.checkbox(&mut self.outside_invite, "Pair a device using the outside address");
                }
                field(ui, "Device name", &mut self.device);
                if ui.button("Create device invitation").clicked() {
                    self.invitation = None;
                    self.qr_texture = None;
                    let public = host.public.filter(|_| self.outside_invite);
                    let server = match public {
                        Some(ip) => format!("https://{ip}:{}/", host.addr.port()),
                        None => format!("https://{}/", host.addr),
                    };
                    let label = if self.device.trim().is_empty() { "Remote device" } else { self.device.trim() };
                    match remote_invites::issue(&state, &server, label, chrono::Utc::now())
                        .and_then(|(id, invitation, expiry)| {
                            let invitation = Zeroizing::new(invitation);
                            let secret = remote_invites::pairing_secret(&invitation)?;
                            let (ip, port) = match public {
                                Some(ip) => (ip, host.addr.port()),
                                None => (match host.addr.ip() {
                                    std::net::IpAddr::V4(ip) => ip,
                                    std::net::IpAddr::V6(_) => std::net::Ipv4Addr::LOCALHOST,
                                }, host.addr.port()),
                            };
                            let qr = remote_invites::pairing_qr(&invitation, ip, port, &host.pin, public.is_some())?;
                            Ok((id, secret, qr, expiry))
                        }) {
                        Ok((_, secret, qr, expiry)) => {
                            self.qr_texture = qr_texture(&ui.ctx(), &qr);
                            self.invitation = Some(Zeroizing::new(secret));
                            self.status = format!("One-time invitation expires {} UTC. Keep the secret private and share the password separately.", expiry.format("%Y-%m-%d %H:%M"));
                            self.devices = remote_invites::inventory(&state, chrono::Utc::now()).ok();
                        }
                        Err(e) => self.status = e,
                    }
                }
                if self.invitation.is_some() && ui.button("Copy secret key").clicked() {
                    ui.ctx().copy_text(self.invitation.as_ref().unwrap().to_string());
                    self.status = "Secret key copied. On the device, enter the shop IP address and port, paste this key, and sign in with the remote password. The key works once — keep it private until then.".into();
                }
                if let Some(texture) = &self.qr_texture {
                    ui.add_space(6.);
                    ui.image((texture.id(), vec2(260., 260.)));
                    muted(ui, "Scan this code with the Android app to fill the address, port and secret automatically — or copy the secret key and type the address and port yourself.");
                }
            }
            if state.is_dir() && ui.button("Refresh devices and invitations").clicked() {
                match remote_invites::inventory(&state, chrono::Utc::now()) {
                    Ok(rows) => self.devices = Some(rows),
                    Err(e) => self.status = e,
                }
            }
            let mut changed = false;
            if let Some(rows) = &self.devices {
                if rows.is_empty() { muted(ui, "No devices or invitations yet."); }
                for row in rows {
                    ui.push_id(&row.id, |ui| {
                        ui.horizontal_wrapped(|ui| {
                            ui.label(format!("{} ({})", row.label, row.status));
                            let result = match row.status {
                                "enrolled" if ui.small_button("Revoke").clicked() => Some(remote_invites::revoke(&state, &row.id)),
                                "pending" if ui.small_button("Cancel invitation").clicked() => Some(remote_invites::cancel(&state, &row.id)),
                                _ => None,
                            };
                            if let Some(result) = result {
                                changed = result.is_ok();
                                self.status = result.map_or_else(|e| e, |()| "Remote access removed.".into());
                            }
                        });
                    });
                }
            }
            if changed {
                self.invitation = None;
                self.qr_texture = None;
                self.devices = remote_invites::inventory(&state, chrono::Utc::now()).ok();
            }
            if !self.status.is_empty() { ui.label(&self.status); }
        });
    }
}
