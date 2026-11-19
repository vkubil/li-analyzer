use std::iter::Map;

pub fn extract_separated_items<'a>(
    value: &'a str,
) -> Map<core::str::Split<'a, char>, impl FnMut(&'a str) -> &'a str> {
    value.split('·').map(|value| value.trim())
}
