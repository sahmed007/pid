use super::App;
use eframe::egui;
use egui_plot::{Legend, Line, LineStyle, Plot};

const DEMAND_COLOR: egui::Color32 = egui::Color32::from_rgb(245, 190, 85);
const ACTUAL_COLOR: egui::Color32 = egui::Color32::from_rgb(95, 180, 250);
const SENSOR_COLOR: egui::Color32 = egui::Color32::from_rgb(115, 175, 160);
const REFERENCE_COLOR: egui::Color32 = egui::Color32::from_rgb(190, 155, 235);
const PROPORTIONAL_COLOR: egui::Color32 = egui::Color32::from_rgb(100, 205, 170);
const INTEGRAL_COLOR: egui::Color32 = egui::Color32::from_rgb(245, 165, 95);
const DERIVATIVE_COLOR: egui::Color32 = egui::Color32::from_rgb(220, 135, 190);

const TIME_AXIS_GROUP: &str = "simulation_time_axis";
const TIME_CURSOR_GROUP: &str = "simulation_time_cursor";

impl App {
    pub(super) fn temperature_plot(&self, ui: &mut egui::Ui) {
        let temperatures: Vec<[f64; 2]> = self
            .samples
            .iter()
            .map(|sample| [sample.time, sample.temperature])
            .collect();

        let targets: Vec<[f64; 2]> = self
            .samples
            .iter()
            .map(|sample| [sample.time, sample.target])
            .collect();

        let measurements: Vec<[f64; 2]> = self
            .samples
            .iter()
            .map(|sample| [sample.time, sample.measured_temperature])
            .collect();

        ui.label(
            egui::RichText::new("Temperature tracking")
                .size(15.0)
                .strong(),
        );
        ui.add_space(10.0);

        let plot = Plot::new("temperature_plot")
            .link_axis(egui::Id::unique(TIME_AXIS_GROUP), [true, false])
            .link_cursor(egui::Id::unique(TIME_CURSOR_GROUP), [true, false])
            .height(270.0)
            .legend(Legend::default())
            .x_axis_label("Time (seconds)")
            .y_axis_label("Temperature (°C)")
            .show(ui, |plot_ui| {
                plot_ui.line(
                    Line::new("Sensor reading", measurements)
                        .color(SENSOR_COLOR)
                        .width(1.0),
                );
                plot_ui.line(
                    Line::new("Actual temperature", temperatures)
                        .color(ACTUAL_COLOR)
                        .width(2.0),
                );
                plot_ui.line(Line::new("Target", targets).color(DEMAND_COLOR).width(1.5));

                if let Some(reference) = &self.reference_samples {
                    let points: Vec<[f64; 2]> = reference
                        .iter()
                        .map(|sample| [sample.time, sample.temperature])
                        .collect();
                    plot_ui.line(
                        Line::new("Reference temperature", points)
                            .color(REFERENCE_COLOR)
                            .width(2.0)
                            .style(LineStyle::dashed_loose()),
                    );
                }
            });
        consume_plot_scroll(ui, &plot.response);
    }

    pub(super) fn heater_response_plot(&self, ui: &mut egui::Ui) {
        let desired_rates: Vec<[f64; 2]> = self
            .samples
            .iter()
            .map(|sample| [sample.time, sample.desired_warming_rate])
            .collect();

        let actual_rates: Vec<[f64; 2]> = self
            .samples
            .iter()
            .map(|sample| [sample.time, sample.actual_warming_rate])
            .collect();

        ui.label(egui::RichText::new("Heater response").size(15.0).strong());
        ui.add_space(10.0);
        let plot = Plot::new("heater_response_plot")
            .link_axis(egui::Id::unique(TIME_AXIS_GROUP), [true, false])
            .link_cursor(egui::Id::unique(TIME_CURSOR_GROUP), [true, false])
            .height(240.0)
            .legend(Legend::default())
            .x_axis_label("Time (seconds)")
            .y_axis_label("Warming rate (°C/s)")
            .show(ui, |plot_ui| {
                plot_ui.line(
                    Line::new("Desired", desired_rates)
                        .color(DEMAND_COLOR)
                        .width(1.5),
                );
                plot_ui.line(
                    Line::new("Actual", actual_rates)
                        .color(ACTUAL_COLOR)
                        .width(2.0),
                );
            });
        consume_plot_scroll(ui, &plot.response);
    }

    pub(super) fn command_plot(&self, ui: &mut egui::Ui) {
        let requested_outputs: Vec<[f64; 2]> = self
            .samples
            .iter()
            .map(|sample| [sample.time, sample.output.requested])
            .collect();

        let applied_outputs: Vec<[f64; 2]> = self
            .samples
            .iter()
            .map(|sample| [sample.time, sample.output.applied])
            .collect();

        ui.label(egui::RichText::new("Heater command").size(15.0).strong());
        ui.add_space(10.0);
        let plot = Plot::new("command_plot")
            .link_axis(egui::Id::unique(TIME_AXIS_GROUP), [true, false])
            .link_cursor(egui::Id::unique(TIME_CURSOR_GROUP), [true, false])
            .height(240.0)
            .legend(Legend::default())
            .x_axis_label("Time (seconds)")
            .y_axis_label("Command units")
            .show(ui, |plot_ui| {
                plot_ui.line(
                    Line::new("Requested", requested_outputs)
                        .color(DEMAND_COLOR)
                        .width(1.5),
                );
                plot_ui.line(
                    Line::new("Applied", applied_outputs)
                        .color(ACTUAL_COLOR)
                        .width(2.0),
                );
            });
        consume_plot_scroll(ui, &plot.response);
    }

    pub(super) fn contributions_plot(&self, ui: &mut egui::Ui) {
        let proportionals: Vec<[f64; 2]> = self
            .samples
            .iter()
            .map(|sample| [sample.time, sample.output.proportional])
            .collect();

        let integrals: Vec<[f64; 2]> = self
            .samples
            .iter()
            .map(|sample| [sample.time, sample.output.integral])
            .collect();

        let derivatives: Vec<[f64; 2]> = self
            .samples
            .iter()
            .map(|sample| [sample.time, sample.output.derivative])
            .collect();

        ui.label(
            egui::RichText::new("P, I, and D contributions")
                .size(15.0)
                .strong(),
        );
        ui.add_space(10.0);
        let plot = Plot::new("contributions_plot")
            .link_axis(egui::Id::unique(TIME_AXIS_GROUP), [true, false])
            .link_cursor(egui::Id::unique(TIME_CURSOR_GROUP), [true, false])
            .height(240.0)
            .legend(Legend::default())
            .x_axis_label("Time (seconds)")
            .y_axis_label("Command units")
            .show(ui, |plot_ui| {
                plot_ui.line(
                    Line::new("P — Proportional", proportionals)
                        .color(PROPORTIONAL_COLOR)
                        .width(1.5),
                );
                plot_ui.line(
                    Line::new("I — Integral", integrals)
                        .color(INTEGRAL_COLOR)
                        .width(1.5),
                );
                plot_ui.line(
                    Line::new("D — Derivative", derivatives)
                        .color(DERIVATIVE_COLOR)
                        .width(1.5),
                );
            });
        consume_plot_scroll(ui, &plot.response);
    }
}

fn consume_plot_scroll(ui: &mut egui::Ui, response: &egui::Response) {
    if response.contains_pointer() {
        // The plot has already handled this gesture. Prevent the enclosing
        // ScrollArea from also using it to move the page.
        ui.input_mut(|input| input.smooth_scroll_delta = egui::Vec2::ZERO);
    }
}
