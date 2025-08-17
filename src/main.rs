#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
mod gui;
mod numbobulate;
use gui::*;

fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([240.0, 240.0]),
        ..Default::default()
    };
    eframe::run_native(
        "Numbobulate solver",
        options,
        Box::new(|cc| {
            // This gives us image support:
            egui_extras::install_image_loaders(&cc.egui_ctx);

            Ok(Box::<MyApp>::default())
        }),
    )

    // let result = numbobulate([1, 2, 6, 9], 71);
    // print_result(result);
}
