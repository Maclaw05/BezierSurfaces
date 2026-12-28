use bezier_surfaces::app::App;

fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("BezierSurfaces")
            .with_inner_size([1280.0, 800.0]),
        ..Default::default()
    };

    eframe::run_native(
        "bezier_surfaces",
        options,
        Box::new(|cc| Ok(Box::new(App::new(cc)))),
    )
}
