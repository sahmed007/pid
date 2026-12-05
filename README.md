# PID Explorer

[![Rust edition 2024](https://img.shields.io/badge/Rust-2024-orange?logo=rust)](https://doc.rust-lang.org/edition-guide/rust-2024/)
[![egui 0.38](https://img.shields.io/badge/egui-0.38-blue)](https://docs.rs/egui/0.38.0/egui/)
[![egui_plot 0.39](https://img.shields.io/badge/egui__plot-0.39-purple)](https://docs.rs/egui_plot/0.39.0/egui_plot/)

PID Explorer is a Rust desktop app for experimenting with PID temperature control. Adjust controller gains, heater response, sensor noise, and outdoor conditions, then inspect the results through linked plots and performance metrics.

Built as a project to learn Rust and the practical behavior of PID controllers. The app simulates a heated room locally; no hardware or external services are required.

[Quick start](#quick-start) · [Controls](#controls) · [Experiments](#experiments) · [Plots and metrics](#plots-and-metrics) · [Development](#development)

![PID Explorer showing sidebar controls, four performance cards, and linked temperature, heater response, command, and PID contribution plots](docs/images/pid-explorer.png)

## Quick start

### 1. Build and run

Requirements: a current stable Rust toolchain with Cargo, Git, and a desktop environment. From a terminal:

```sh
git clone https://github.com/sahmed007/pid.git
cd pid
cargo run --locked --release
```

The first build downloads and compiles the dependencies. Subsequent launches reuse the compiled app.

### 2. Adjust the controller

The default experiment starts at **19°C** with a **22°C target**. The outdoor temperature begins at **12°C** and drops to **2°C after 100 seconds**.

Change **Kp**, **Ki**, or **Kd** in the sidebar to rerun the simulation immediately. Each run starts from the same initial conditions, using the selected settings. The plots show the complete simulated run rather than advancing in real time.

### 3. Compare a change

Click **Save reference**, then adjust one setting. The saved temperature appears as a dashed lavender line, and each metric card shows its reference value beneath the current result.

Saving again replaces the reference. **Clear** removes it; **Reset all settings** restores the defaults and clears it. References are kept in memory for the current session.

## Controls

| Control | Range | Effect |
| --- | --- | --- |
| Samples | 10–2,000 | Sets the run length with a fixed one-second step. |
| Kp · Proportional | 0–10 | Scales the response to the current temperature error. |
| Ki · Integral | 0–5 | Scales accumulated error to address a persistent offset from the target. |
| Kd · Derivative | 0–5 | Responds to the rate of change of the measured temperature. |
| Anti-windup | On / off | Prevents integration when it would push the command farther beyond an output limit. |
| Change at | Within the run | Sets when the outdoor temperature changes. |
| New outdoor temperature | −10–30°C | Sets the outdoor temperature after the disturbance. |
| Heater time constant | 0.5–20 s | Higher values make heater output respond more slowly. |
| Noise amplitude | ±0–1°C | Adds uniform noise to the temperature measurement. Zero disables noise. |
| D filter time constant | 0–5 s | Smooths the temperature rate used by the derivative term. Zero disables filtering. |

The heater command is limited to **0–10**. Sensor noise uses a fixed random seed so repeated runs with the same settings produce the same results.

## Experiments

Change one setting at a time and save a reference before each comparison.

### Observe proportional-only control

Set **Ki**, **Kd**, and noise amplitude to zero. Try different **Kp** values and look for the tradeoff between response speed and the remaining temperature error. Then introduce **Ki** and watch how the integral contribution changes the response.

### Explore thermal lag and windup

Increase the heater time constant and compare the temperature response with your reference. The heater continues releasing heat while its output gradually falls, which can contribute to overshoot.

With a nonzero **Ki**, turn anti-windup off. Compare the integral contribution and requested command while the applied command is limited. Turn it back on and observe how recovery changes.

### See why derivative filtering matters

Use a nonzero **Kd**, increase sensor noise, and leave the D filter at zero. Inspect the derivative contribution and heater command. Then increase the filter time constant to explore the tradeoff between a smoother derivative signal and a slower response.

## Plots and metrics

| Plot | What it shows |
| --- | --- |
| Temperature tracking | Actual temperature, noisy sensor reading, target, and optional saved reference. |
| Heater response | Desired warming rate compared with the heater's actual warming rate. |
| Heater command | Requested PID output compared with the command applied after clamping. |
| P, I, and D contributions | Each term's contribution to the requested command. |

Gold represents the target or requested response; blue represents the actual or applied response. Sensor readings are muted teal, and the saved reference is dashed lavender.

The plots share their time-axis range and vertical hover guide. Panning or zooming the time axis in one plot updates the others; each plot retains its own vertical scale. Scroll over a graph to interact with it, or use the gaps between plots and the scrollbar to move through the page.

| Metric | Calculation |
| --- | --- |
| Maximum overshoot | Largest actual temperature minus target, with a minimum of zero. |
| Mean absolute error | Average absolute difference between actual temperature and target. |
| Final absolute error | Absolute difference between the last recorded temperature and its target. |
| Time at output limits | Percentage of samples where the applied command equals 0 or 10. |

Metrics use the **entire recorded run**, regardless of the visible plot range. Temperature metrics use the actual temperature, not the noisy sensor reading. Lower time at output limits is not automatically better: full power can be appropriate during warm-up. Keep the run length and conditions the same when comparing controller tuning.

## Development

The interface uses `eframe` / `egui`, `egui_plot`, and the Phosphor icon font. The controller and simulation are separate from the UI.

From the repository directory:

```sh
cargo run --locked
cargo check --locked
cargo fmt --check
```

| File | Responsibility |
| --- | --- |
| `src/main.rs` | Native window, dark theme, and font setup. |
| `src/pid.rs` | PID state, output limits, conditional integration, and derivative filtering. |
| `src/simulation.rs` | Room temperature, heater lag, outdoor disturbance, and sensor noise. |
| `src/metrics.rs` | Performance calculations from recorded samples. |
| `src/app.rs` | App state and overall layout. |
| `src/app/` | Sidebar controls, plots, metric cards, and icon headings. |

The simulation models heat loss in proportion to the difference between indoor and outdoor temperature, and heater lag as a first-order response. Derivative control operates on the measured temperature. The target temperature, initial temperature, time step, and physical coefficients are constants in `src/simulation.rs`.

Samples record the temperature at the beginning of each step. With 200 samples and a one-second step, the plotted timestamps run from 0 to 199 seconds; the final-error card uses that last recorded temperature.
