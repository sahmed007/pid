mod controls;
mod icons;
mod plots;
mod scorecard;
use crate::simulation::{Sample, SimulationSettings, simulate};
use eframe::egui;

pub(crate) struct App {
    settings: SimulationSettings,
    samples: Vec<Sample>,
    reference_samples: Option<Vec<Sample>>,
}

impl App {
    pub(crate) fn new() -> Self {
        let settings = SimulationSettings::default();
        let samples = simulate(&settings);

        Self {
            settings,
            samples,
            reference_samples: None,
        }
    }
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let sidebar_background = egui::Color32::from_gray(18);

        egui::Panel::left("gain_controls")
            .exact_size(280.0)
            .resizable(false)
            .frame(
                egui::Frame::central_panel(ui.style())
                    .fill(sidebar_background)
                    .inner_margin(0),
            )
            .show(ui, |ui| {
                ui.spacing_mut().slider_width = 170.0;
                ui.spacing_mut().item_spacing.y = 6.0;
                egui::Panel::bottom("sidebar_actions")
                    .resizable(false)
                    .frame(
                        egui::Frame::central_panel(ui.style())
                            .fill(sidebar_background)
                            .inner_margin(16),
                    )
                    .show(ui, |ui| self.control_actions(ui));
                egui::ScrollArea::vertical()
                    .id_salt("sidebar_scroll")
                    .show(ui, |ui| {
                        self.controls(ui);
                    });
            });

        egui::CentralPanel::default()
            .frame(egui::Frame::central_panel(ui.style()).inner_margin(24))
            .show(ui, |ui| {
                self.scorecard(ui);

                ui.add_space(24.0);

                egui::ScrollArea::vertical().show(ui, |ui| {
                    self.temperature_plot(ui);
                    ui.add_space(16.0);
                    self.heater_response_plot(ui);
                    ui.add_space(16.0);
                    self.command_plot(ui);
                    ui.add_space(16.0);
                    self.contributions_plot(ui);
                });
            });
    }
}
