mod heatmap_style;

use ruviz::prelude::*;
use std::time::Instant;

/// Scientific plotting showcase demonstrating publication-quality multi-panel figures
fn main() -> PlotResult<()> {
    println!("Scientific Plotting Showcase");
    std::fs::create_dir_all("results").ok();

    let start_time = Instant::now();

    // Generate realistic scientific datasets
    println!("Generating scientific datasets...");

    // Dataset 1: Time series experimental data with noise
    let time_points = 1000;
    let time: Vec<f64> = (0..time_points).map(|i| i as f64 * 0.01).collect();
    let signal: Vec<f64> = time
        .iter()
        .map(|&t| {
            let base_signal = 5.0 * (-t * 0.2).exp() * (t * 3.0).sin();
            let noise = (t * 137.0).sin() * 0.3;
            base_signal + noise
        })
        .collect();

    // Dataset 2: Scatter plot correlation data
    let sample_size = 500;
    let x_values: Vec<f64> = (0..sample_size)
        .map(|i| {
            let base = i as f64 * 0.02;
            base + (base * 23.0).sin() * 0.1
        })
        .collect();
    let y_values: Vec<f64> = x_values
        .iter()
        .map(|&x| 2.5 * x + 1.2 + (x * 17.0).cos() * 0.8)
        .collect();

    // Dataset 3: Distribution data
    let dist_samples = 2000;
    let distribution: Vec<f64> = (0..dist_samples)
        .map(|i| {
            let t = i as f64 / 100.0;
            if i % 3 == 0 {
                5.0 + (t * 7.0).sin() * 2.0
            } else {
                12.0 + (t * 11.0).cos() * 1.5
            }
        })
        .collect();

    // Dataset 4: Box plot group data
    let group_size = 100;
    let group1: Vec<f64> = (0..group_size)
        .map(|i| 8.0 + (i as f64 * 0.1).sin() * 2.0 + (i as f64 * 0.07).cos() * 1.0)
        .collect();

    println!("Scientific datasets generated");

    // Create 2x2 subplot layout
    println!("Creating publication-quality subplot figure...");
    let subplot_start = Instant::now();

    // The subplot canvas is specified in pixels at Ruviz's 100 DPI reference size.
    let figure_width = (heatmap_style::COLUMN_WIDTH_IN * 100.0).round() as u32;
    let figure_height = 405;
    let margin = 0.02;
    let spacing = 0.04;
    let grid = GridSpec::new(2, 2).with_hspace(spacing).with_wspace(spacing);
    let panel = grid.subplot_rect(0, figure_width, figure_height, margin, 0.0)?;
    let panel_scale = (panel.width().min(panel.height()) / 300.0).clamp(0.35, 1.0);
    let panel_theme = || heatmap_style::axis_typography_at_scale(Theme::seaborn(), panel_scale);

    let plot_a: Plot = Plot::new()
        .xlabel("X-Axis")
        .ylabel("Y-Axis")
        .theme(panel_theme())
        .line(&time, &signal)
        .into();

    let plot_b: Plot = Plot::new()
        .xlabel("X-Axis")
        .ylabel("Y-Axis")
        .theme(panel_theme())
        .xlim(-0.5, 10.5)
        .ylim(0.0, 28.0)
        .scatter(&x_values, &y_values)
        .into();

    let plot_c: Plot = Plot::new()
        .xlabel("X-Axis")
        .ylabel("Y-Axis")
        .theme(panel_theme())
        .major_ticks_x(4)
        .ylim(0.0, 550.0)
        .histogram(&distribution)
        .into();

    let plot_d: Plot = Plot::new()
        .xlabel("X-Axis")
        .ylabel("Y-Axis")
        .theme(panel_theme())
        .ylim(4.5, 11.5)
        .boxplot(&group1)
        .into();

    let figure = SubplotFigure::new(2, 2, figure_width, figure_height)?
        .margin(margin)
        .hspace(spacing)
        .wspace(spacing)
        .subplot(0, 0, plot_a)?
        .subplot(0, 1, plot_b)?
        .subplot(1, 0, plot_c)?
        .subplot(1, 1, plot_d)?;

    figure.save_with_dpi("results/scientific_analysis_figure.png", heatmap_style::PRINT_DPI as f32)?;

    let subplot_time = subplot_start.elapsed();
    println!("Scientific figure completed in {:?}", subplot_time);

    // Create individual high-resolution plots
    println!("\nCreating detailed individual plots...");

    Plot::new()
        .xlabel("X-Axis")
        .ylabel("Y-Axis")
        .size(heatmap_style::COLUMN_WIDTH_IN, heatmap_style::COLUMN_WIDTH_IN * 800.0 / 1400.0)
        .dpi(heatmap_style::PRINT_DPI)
        .theme(heatmap_style::axis_typography(Theme::seaborn()))
        .line(&time, &signal)
        .save("results/detailed_timeseries.png")?;

    Plot::new()
        .xlabel("X-Axis")
        .ylabel("Y-Axis")
        .size(heatmap_style::COLUMN_WIDTH_IN, heatmap_style::COLUMN_WIDTH_IN * 1000.0 / 1200.0)
        .dpi(heatmap_style::PRINT_DPI)
        .theme(heatmap_style::axis_typography(Theme::seaborn()))
        .scatter(&x_values, &y_values)
        .save("results/detailed_correlation.png")?;

    Plot::new()
        .xlabel("X-Axis")
        .ylabel("Y-Axis")
        .size(heatmap_style::COLUMN_WIDTH_IN, heatmap_style::COLUMN_WIDTH_IN * 800.0 / 1200.0)
        .dpi(heatmap_style::PRINT_DPI)
        .theme(heatmap_style::axis_typography(Theme::seaborn()))
        .histogram(&distribution)
        .save("results/detailed_distribution.png")?;

    let total_time = start_time.elapsed();

    println!("\nScientific Plotting Performance Report:");
    println!(
        "  Data: {} samples across 4 datasets",
        time_points + sample_size + dist_samples + group_size
    );
    println!("  Multi-panel figure: {:?}", subplot_time);
    println!("  Individual plots: 3 high-resolution figures");
    println!("  Total execution: {:?}", total_time);

    println!("\nGenerated Scientific Figures:");
    println!("  scientific_analysis_figure.png (2x2 multi-panel)");
    println!("  detailed_timeseries.png");
    println!("  detailed_correlation.png");
    println!("  detailed_distribution.png");

    Ok(())
}
