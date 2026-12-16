use ruviz::render::Theme;

pub const COLUMN_WIDTH_IN: f32 = 89.0 / 25.4;
pub const PRINT_DPI: u32 = 600;
pub const AXIS_LABEL_PT: f32 = 8.0;
pub const TICK_LABEL_PT: f32 = 7.0;

/// Set the final axis typography without replacing the plot's palette.
pub fn axis_typography(theme: Theme) -> Theme {
    axis_typography_at_scale(theme, 1.0)
}

/// SubplotFigure shrinks text in compact panels. Precompensate for that scale.
pub fn axis_typography_at_scale(mut theme: Theme, panel_scale: f32) -> Theme {
    theme.axis_label_font_size = AXIS_LABEL_PT / panel_scale;
    theme.tick_label_font_size = TICK_LABEL_PT / panel_scale;
    let typography = theme.to_typography_config();
    debug_assert!((typography.label_size() * panel_scale - AXIS_LABEL_PT).abs() < 0.001);
    debug_assert!((typography.tick_size() * panel_scale - TICK_LABEL_PT).abs() < 0.001);
    theme
}
