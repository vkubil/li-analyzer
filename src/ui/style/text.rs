use iced::{Theme, widget::text};

pub fn title(theme: &Theme) -> text::Style {
    let palette = theme.extended_palette();

    text::Style {
        color: Some(palette.background.strongest.text),
    }
}
pub fn normal(theme: &Theme) -> text::Style {
    let palette = theme.extended_palette();

    text::Style {
        color: Some(palette.background.base.text),
    }
}
pub fn dimmed(theme: &Theme) -> text::Style {
    let palette = theme.extended_palette();

    text::Style {
        color: Some(palette.background.weakest.text),
    }
}
