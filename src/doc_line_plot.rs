//! Documentation example: Line plot
//!
//! Generates docs/assets/rustdoc/line_plot.png for rustdoc

mod heatmap_style;

use ruviz::prelude::*;

fn main() -> PlotResult<()> {
    let x: Vec<f64> = (0..100).map(|i| i as f64 * 0.1).collect();
    let y: Vec<f64> = x.iter().map(|&v| v.sin()).collect();

    Plot::with_theme(heatmap_style::axis_typography(Default::default()))
        .xlabel("X-Axis")
        .ylabel("Y-Axis")
        .size(heatmap_style::COLUMN_WIDTH_IN, heatmap_style::COLUMN_WIDTH_IN * 0.75)
        .dpi(heatmap_style::PRINT_DPI)
        .line(&x, &y)
        .save("results/line_plot.png")?;

    println!("✓ Generated results/line_plot.png");
    Ok(())
}
