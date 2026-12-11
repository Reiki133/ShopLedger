mod branding;
mod data;
mod estimates;
mod import;
mod ops;
mod pdf;
mod records;
mod runtime;
#[cfg(test)]
mod scenarios;
mod ui;
use eframe::egui;
fn main() -> eframe::Result<()> {
    let args: Vec<String> = std::env::args().collect();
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
