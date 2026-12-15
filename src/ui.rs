pub use egui;
use egui::{vec2, Button, Color32, CornerRadius, Frame, Margin, RichText, Stroke};

const BG: Color32 = Color32::from_rgb(15, 17, 23);
const CARD: Color32 = Color32::from_rgb(27, 30, 40);
const ACCENT: Color32 = Color32::from_rgb(124, 108, 255);
const MUTED: Color32 = Color32::from_rgb(150, 155, 170);

const HABITS: [&str; 4] = ["Drink water", "Read 10 pages", "Write some Rust", "Take a walk"];

#[derive(Default)]
pub struct State {
    done: [bool; 4],
}

pub fn draw(ui: &mut egui::Ui, s: &mut State) {
    let page = Frame::new().fill(BG).inner_margin(Margin::same(20));

    egui::CentralPanel::default().frame(page).show_inside(ui, |ui| {
        ui.visuals_mut().override_text_color = Some(Color32::WHITE);
        ui.spacing_mut().item_spacing = vec2(8.0, 12.0);

        ui.add_space(24.0);
        ui.label(RichText::new("Today").size(32.0).strong());
        ui.label(RichText::new("Small steps, every day").color(MUTED));

        let count = s.done.iter().filter(|d| **d).count();
        Frame::new()
            .fill(CARD)
            .corner_radius(CornerRadius::same(20))
            .inner_margin(Margin::same(18))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.label(RichText::new(format!("{count} of 4 done")).size(20.0));
                ui.add(egui::ProgressBar::new(count as f32 / 4.0)
                    .desired_height(10.0)
                    .fill(ACCENT));
            });

        for (name, done) in HABITS.iter().zip(s.done.iter_mut()) {
            let label = if *done { format!("✔  {name}") } else { name.to_string() };
            let button = Button::new(RichText::new(label).size(17.0).color(Color32::WHITE))
                .fill(if *done { ACCENT } else { CARD })
                .stroke(Stroke::NONE)
                .corner_radius(CornerRadius::same(16))
                .min_size(vec2(ui.available_width(), 56.0));

            if ui.add(button).clicked() {
                *done = !*done;
            }
        }
    });
}
