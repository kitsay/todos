pub mod ui;

#[cfg(feature = "apk")]
mod android {
    use winit::platform::android::activity::AndroidApp;

    #[derive(Default)]
    struct App(crate::ui::State);

    impl eframe::App for App {
        fn ui(&mut self, root: &mut crate::ui::egui::Ui, _: &mut eframe::Frame) {
            crate::ui::draw(root, &mut self.0);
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
}
