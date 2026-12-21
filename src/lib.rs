pub mod ui;

#[cfg(feature = "preview")]
#[cfg(feature = "apk")]
#[unsafe(no_mangle)]
fn android_main(app: winit::platform::android::activity::AndroidApp) {
    let options = eframe::NativeOptions {
        android_app: Some(app),
        ..Default::default()
    };
    let _ = eframe::run_native(
        "Todos",
        options,
        Box::new(|_cc| Ok(Box::new(ui::State::default()))),
    );
}

#[cfg(feature = "apk")]
impl eframe::App for ui::State {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        ui::draw(ui, self);
    }
}
