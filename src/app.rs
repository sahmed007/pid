mod controls;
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

    fn header_title(&self, ui: &mut egui::Ui) {
        ui.label(egui::RichText::new("PID Explorer").size(22.0).strong());
        ui.add_space(4.0);
        ui.weak("Temperature control simulator");
        ui.add_space(10.0);
        ui.label(
            egui::RichText::new(format!("{} samples", self.samples.len()))
                .size(12.0)
                .weak(),
        );
    }

    fn header(&self, ui: &mut egui::Ui) {
        let width = ui.available_width();
        if width >= 660.0 {
            let scorecard_width = 380.0;
            let gap = 24.0;
            ui.horizontal_top(|ui| {
                ui.spacing_mut().item_spacing.x = gap;
                ui.allocate_ui_with_layout(
                    egui::vec2(width - scorecard_width - gap, 0.0),
                    egui::Layout::top_down(egui::Align::Min),
                    |ui| {
                        ui.add_space(12.0);
                        self.header_title(ui);
                    },
                );
                ui.allocate_ui_with_layout(
                    egui::vec2(scorecard_width, 0.0),
                    egui::Layout::top_down(egui::Align::Min),
                    |ui| {
                        ui.spacing_mut().item_spacing.x = 12.0;
                        self.scorecard(ui);
                    },
                );
            });
        } else {
            self.header_title(ui);
            ui.add_space(16.0);
            self.scorecard(ui);
        }
    }
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        egui::Panel::left("gain_controls")
            .exact_size(260.0)
            .resizable(false)
            .frame(egui::Frame::central_panel(ui.style()).inner_margin(0))
            .show(ui, |ui| {
                ui.spacing_mut().slider_width = 150.0;
                egui::ScrollArea::vertical()
                    .id_salt("sidebar_scroll")
                    .show(ui, |ui| {
                        self.controls(ui);
                    });
            });

        egui::CentralPanel::default()
            .frame(egui::Frame::central_panel(ui.style()).inner_margin(24))
            .show(ui, |ui| {
                self.header(ui);

                ui.add_space(12.0);
                ui.separator();
                ui.add_space(12.0);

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
