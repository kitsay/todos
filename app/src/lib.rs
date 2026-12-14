use winit::platform::android::activity::AndroidApp;

#[derive(Default)]
struct App(ui::State);

impl eframe::App for App {
    fn ui(&mut self, root: &mut ui::egui::Ui, _: &mut eframe::Frame) {
        ui::draw(root, &mut self.0);
    }
}

#[unsafe(no_mangle)]
fn android_main(android_app: AndroidApp) {
    let options = eframe::NativeOptions {
        android_app: Some(android_app),
        ..Default::default()
    };
    eframe::run_native("app", options, Box::new(|_| Ok(Box::new(App::default())))).unwrap();
}
