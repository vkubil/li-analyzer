use iced::{Border, Color, Shadow, Theme, Vector, border::Radius, widget::container};

pub fn card(theme: &Theme) -> container::Style {
    let palette = theme.extended_palette();

    container::Style {
        background: Some(palette.background.weaker.color.into()),
        text_color: Some(palette.background.weaker.text.into()),
        border: Border {
            radius: Radius::new(8),
            color: palette.background.weak.color.into(),
            width: 1f32,
            ..Border::default()
        },
        shadow: Shadow {
            color: Color::BLACK.scale_alpha(0.25),
            offset: Vector { x: 2f32, y: 2f32 },
            blur_radius: 12f32,
        },
        ..Default::default()
    }
}
pub fn circle(theme: &Theme) -> container::Style {
    let palette = theme.extended_palette();

    container::Style {
        background: Some(palette.background.strong.color.into()),
        border: Border {
            radius: Radius::new(16),
            ..Border::default()
        },
        ..Default::default()
    }
}
pub fn line(theme: &Theme) -> container::Style {
    let palette = theme.extended_palette();

    container::Style {
        background: Some(palette.background.weak.color.into()),
        border: Border {
            radius: Radius::new(4),
            ..Border::default()
        },
        ..Default::default()
    }
}
