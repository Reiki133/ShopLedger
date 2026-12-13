use super::*;
use crate::{remote_host, remote_invites};
use sha2::{Digest, Sha256};
use std::path::{Path, PathBuf};
use zeroize::{Zeroize, Zeroizing};

pub(super) struct HostControls {
    running: Option<remote_host::DesktopHost>,
    password: Zeroizing<String>,
    port: String,
    lan: bool,
    lan_ip: String,
    server: String,
    device: String,
    invitation: Option<Zeroizing<String>>,
    devices: Option<Vec<remote_invites::InventoryRow>>,
    status: String,
}

impl Default for HostControls {
    fn default() -> Self {
        Self {
            running: None,
            password: Default::default(),
            port: "8765".into(),
            lan: true,
            lan_ip: String::new(),
            server: String::new(),
            device: "Android phone".into(),
            invitation: None,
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

impl HostControls {
    pub(super) fn show(&mut self, ui: &mut Ui, store: Option<&Store>) {
        card().show(ui, |ui| {
            ui.heading("Host this company");
            muted(ui, "Share saved records with the Android app or desktop remote client. Hosting is read-only and stops when you close ShopLedger or switch companies.");
            let Some(store) = store else {
                muted(ui, "Open a saved company to start hosting.");
                return;
            };
            if self.running.as_ref().is_some_and(remote_host::DesktopHost::finished) {
                self.status = match self.running.take().unwrap().stop() {
                    Ok(()) => "Host stopped.".into(),
                    Err(e) => e,
                };
                self.invitation = None;
            }
            let (base, state) = match state_path(&store.path) {
                Ok(paths) => paths,
                Err(e) => { muted(ui, &e); return; }
            };
            let running = self.running.is_some();
            ui.label(if running { "Running on this computer" } else { "Stopped" });
            if running {
                let host = self.running.as_ref().unwrap();
                ui.monospace(format!("{}://{}", if host.pin.is_some() { "https" } else { "http" }, host.addr));
                if ui.button("Stop hosting").clicked() {
                    self.status = match self.running.take().unwrap().stop() {
                        Ok(()) => "Host stopped. Existing sessions ended.".into(),
                        Err(e) => e,
                    };
                    self.invitation = None;
                }
            } else {
                ui.checkbox(&mut self.lan, "Direct LAN connection (Android)");
                if self.lan {
                    muted(ui, "Connect the phone and computer to the same network. No proxy or domain is needed.");
                    if self.lan_ip.is_empty() {
                        self.lan_ip = std::net::UdpSocket::bind("0.0.0.0:0").ok()
                            .and_then(|s| { s.connect("192.0.2.1:9").ok()?; s.local_addr().ok() })
                            .and_then(|addr| match addr.ip() {
                                std::net::IpAddr::V4(ip) if ip.is_private() => Some(ip.to_string()),
                                _ => None,
                            }).unwrap_or_default();
                    }
                    field(ui, "Computer's LAN IPv4 address", &mut self.lan_ip);
                } else {
                    muted(ui, "Proxy mode: forward trusted HTTPS to the loopback backend. Do not expose the backend port directly.");
                }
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
                            let host = if self.lan {
                                let ip = self.lan_ip.trim().parse().map_err(|_| "Enter your computer's private IPv4 address.")?;
                                remote_host::DesktopHost::start_lan(&state, &store.path, ip, port)
                            } else {
                                remote_host::DesktopHost::start(&state, &store.path, port)
                            }?;
                            Ok((port, host))
                        });
                    match result {
                        Ok((port, host)) => {
                            self.port = port.to_string();
                            self.running = Some(host);
                            self.status = "Read-only host started.".into();
                        }
                        Err(e) => self.status = e,
                    }
                }
            }
            if let Some(host) = &self.running {
                ui.separator();
                if host.pin.is_none() {
                    field(ui, "Public HTTPS address (for example, https://books.example.com)", &mut self.server);
                }
                field(ui, "Device name", &mut self.device);
                if ui.button("Create device invitation").clicked() {
                    self.invitation = None;
                    let server = if host.pin.is_some() { format!("https://{}/", host.addr) } else { self.server.trim().to_owned() };
                    match remote_invites::issue(&state, &server, &self.device, chrono::Utc::now())
                        .and_then(|(id, invitation, expiry)| {
                            let invitation = Zeroizing::new(invitation);
                            remote_invites::pairing_link(&invitation, host.pin.as_deref()).map(|link| (id, link, expiry))
                        }) {
                        Ok((_, invitation, expiry)) => {
                            self.invitation = Some(Zeroizing::new(invitation));
                            self.status = format!("One-time invitation expires {} UTC. Keep it private.", expiry.format("%Y-%m-%d %H:%M"));
                            self.devices = remote_invites::inventory(&state, chrono::Utc::now()).ok();
                        }
                        Err(e) => self.status = e,
                    }
                }
                if self.invitation.is_some() && ui.button("Copy pairing link").clicked() {
                    if let Some(invitation) = self.invitation.take() {
                        ui.ctx().copy_text(invitation.to_string());
                        self.status = "Pairing link copied. Paste it into the remote app, not a browser, and enter the remote password.".into();
                    }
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
                self.devices = remote_invites::inventory(&state, chrono::Utc::now()).ok();
            }
            if !self.status.is_empty() { ui.label(&self.status); }
        });
    }
}
