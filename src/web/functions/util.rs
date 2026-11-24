use std::iter::Map;

pub const ITEM_SEPARATOR: char = '·';

pub fn extract_separated_items<'a>(
    value: &'a str,
) -> Map<core::str::Split<'a, char>, impl FnMut(&'a str) -> &'a str> {
    value.split(ITEM_SEPARATOR).map(|value| value.trim())
}

#[cfg(test)]
mod tests {
    use crate::web::functions::util::extract_separated_items;

    #[test]
    fn get_extracted_items() {
        assert_eq!(
            extract_separated_items("Yoki Labs · Freelance").collect::<Vec<_>>(),
            vec!["Yoki Labs", "Freelance"]
        );
    }
}
