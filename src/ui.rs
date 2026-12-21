#[derive(Default)]
pub struct App {
    count: usize,
}
pub fn draw(ui: &mut egui::Ui, app: &mut App) {
    egui::Panel::bottom("bottom_bar")
        .show_separator_line(true)
        .show_inside(ui, |ui| {
            ui.add_space(80.0);
            // ui.horizontal constrains the height to one row
            ui.horizontal(|ui| {
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.add_space(8.0);
                    let plus = egui::Button::new(egui::RichText::new("+").size(28.0));
                    if ui.add_sized([56.0, 56.0], plus).clicked() {
                        app.count += 1;
                    }

                    ui.label(format!("Clicked: {}", app.count));
                });
            });
            ui.add_space(8.0);
        });

    egui::CentralPanel::default().show(ui, |ui| {
        let button = egui::Button::new(egui::RichText::new("+").size(24.0));
        if ui.add_sized([48.0, 48.0], button).clicked() {
            app.count += 1;
        }

        ui.label(format!("Clicked: {}!", app.count));
    });
}
