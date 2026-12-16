//! Documentation example: Heatmap
//!
//! Generates docs/assets/rustdoc/heatmap.png for rustdoc

mod heatmap_style;

use ruviz::prelude::*;

fn main() -> PlotResult<()> {
    // Create sample 2D data
    let data: Vec<Vec<f64>> = (0..10)
        .map(|i| {
            (0..10)
                .map(|j| ((i as f64 - 5.0).powi(2) + (j as f64 - 5.0).powi(2)).sqrt())
                .collect()
        })
        .collect();

    Plot::with_theme(heatmap_style::axis_typography(Default::default()))
        .xlabel("X-Axis")
        .ylabel("Y-Axis")
        .size(heatmap_style::COLUMN_WIDTH_IN, heatmap_style::COLUMN_WIDTH_IN * 0.75)
        .dpi(heatmap_style::PRINT_DPI)
        .heatmap(&data)
        .save("results/heatmap.png")?;

    println!("✓ Generated results/heatmap.png");
    Ok(())
}
