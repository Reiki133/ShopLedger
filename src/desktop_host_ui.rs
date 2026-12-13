use super::*;
use crate::{remote_host, remote_invites};
use sha2::{Digest, Sha256};
use std::path::{Path, PathBuf};
use zeroize::{Zeroize, Zeroizing};

pub(super) struct HostControls {
    running: Option<remote_host::DesktopHost>,
    password: Zeroizing<String>,
    port: String,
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
            muted(ui, "For phones, point your HTTPS proxy or tunnel at the local address below. Do not expose the backend port directly.");
            if running {
                ui.monospace(format!("http://{}", self.running.as_ref().unwrap().addr));
                if ui.button("Stop hosting").clicked() {
                    self.status = match self.running.take().unwrap().stop() {
                        Ok(()) => "Host stopped. Existing sessions ended.".into(),
                        Err(e) => e,
                    };
                    self.invitation = None;
                }
            } else {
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
                            remote_host::DesktopHost::start(&state, &store.path, port)
                                .map(|host| (port, host))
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
            if self.running.is_some() {
                ui.separator();
                field(ui, "Public HTTPS address (for example, https://books.example.com)", &mut self.server);
                field(ui, "Device name", &mut self.device);
                if ui.button("Create device invitation").clicked() {
                    self.invitation = None;
                    match remote_invites::issue(&state, self.server.trim(), &self.device, chrono::Utc::now()) {
                        Ok((_, invitation, expiry)) => {
                            self.invitation = Some(Zeroizing::new(invitation));
                            self.status = format!("One-time invitation expires {} UTC. Keep it private.", expiry.format("%Y-%m-%d %H:%M"));
                            self.devices = remote_invites::inventory(&state, chrono::Utc::now()).ok();
                        }
                        Err(e) => self.status = e,
                    }
                }
                if self.invitation.is_some() && ui.button("Copy private invitation").clicked() {
                    if let Some(invitation) = self.invitation.take() {
                        ui.ctx().copy_text(invitation.to_string());
                        self.status = "Invitation copied. Paste it into the remote app and sign in as owner.".into();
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
                                "active" if ui.small_button("Revoke").clicked() => Some(remote_invites::revoke(&state, &row.id)),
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
