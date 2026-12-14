mod branding;
mod data;
mod estimates;
mod import;
mod ops;
mod pdf;
mod records;
mod remote_backup;
mod date_picker;
mod remote_client;
mod remote_invites;
mod remote_host;
mod mobile_accounting;
mod mobile_directories;
mod mobile_operations;
mod mobile_workspace;
mod runtime;
mod statement;
#[cfg(test)]
mod scenarios;
mod ui;
use eframe::egui;
fn main() -> eframe::Result<()> {
    let args: Vec<String> = std::env::args().collect();
    if args.get(1).is_some_and(|arg| arg == "remote-backup-unpack") {
        if let Err(error) = remote_backup::run(&args[2..]) {
            eprintln!("{error}");
            std::process::exit(1);
        }
        return Ok(());
    }
    if args.get(1).is_some_and(|arg| arg == "--remote") {
        return remote_client::launch();
    }
    if args.get(1).is_some_and(|arg| arg == "remote-host") {
        if let Err(error) = remote_host::run(&args[2..]) {
            eprintln!("{error}");
            std::process::exit(1);
        }
        return Ok(());
    }
    if args.get(1).is_some_and(|arg| arg == "remote-invite") {
        if let Err(error) = remote_invites::run(&args[2..]) {
            eprintln!("{error}");
            std::process::exit(1);
        }
        return Ok(());
    }
    let screenshot = args
        .iter()
        .position(|a| a == "--screenshot")
        .and_then(|i| args.get(i + 1))
        .cloned();
    let mut viewport = egui::ViewportBuilder::default()
        .with_title("ShopLedger · Auto shop accounting")
        .with_inner_size([1440., 940.])
        .with_min_inner_size([1080., 740.]);
    if screenshot.is_some() {
        viewport = viewport.with_active(false);
        #[cfg(target_os = "windows")]
        {
            viewport = viewport.with_window_level(egui::WindowLevel::AlwaysOnBottom);
        }
    }
    let options = eframe::NativeOptions {
        viewport,
        multisampling: 4,
        ..Default::default()
    };
    eframe::run_native(
        "ShopLedger",
        options,
        Box::new(move |cc| Ok(Box::new(ui::ShopApp::new(cc, screenshot)))),
    )
}
