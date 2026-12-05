use eframe::egui;

pub(super) fn section_heading(ui: &mut egui::Ui, icon: &str, title: &str, text_size: f32) {
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 8.0;
        ui.add_sized(
            [18.0, 18.0],
            egui::Label::new(egui::RichText::new(icon).size(18.0)),
        );
        ui.label(egui::RichText::new(title).size(text_size).strong());
    });
}
