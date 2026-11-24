use std::num::ParseIntError;

use chrono::{Months, NaiveDate, ParseResult};

use crate::{
    database::enums::{LocationType, Parsable},
    web::functions::util::extract_separated_items,
};

#[derive(PartialEq, Debug, Clone)]
pub struct Location {
    pub location: Option<String>,
    pub r#type: Option<LocationType>,
}

impl Location {
    pub fn from_text(value: &str) -> Self {
        let extracted = extract_separated_items(value).collect::<Vec<_>>();

        if extracted.len() == 1 {
            let position = LocationType::from_str(value);

            Self {
                r#type: position.clone(),
                location: position.map_or_else(|| Some(value.to_string()), |_| None),
            }
        } else {
            Self {
                location: extracted.first().map(|value| value.to_string()),
                r#type: extracted
                    .last()
                    .map(|value| LocationType::from_str(value))
                    .flatten(),
            }
        }
    }
    pub fn or(self, another: Location) -> Self {
        Location {
            location: self.location.or(another.location),
            r#type: self.r#type.or(another.r#type),
        }
    }
    pub fn or_optional(self, another: Option<Location>) -> Self {
        match another {
            None => self,
            Some(another) => self.or(another),
        }
    }
}

#[derive(PartialEq, Debug, Clone)]
pub struct DateRange {
    pub from: NaiveDate,
    pub to: Option<NaiveDate>,
}

impl DateRange {
    pub fn from_text(range: &str) -> ParseResult<DateRange> {
        let mut extracted = extract_separated_items(range);
        let first_part = extracted
            .next()
            .expect(format!("Negalėjo gauti data iš {:?}", range).as_str());

        let mut split = first_part.split('-');
        let from = parse_from_only_month_and_year(split.next().unwrap().trim_end())?;

        let to: Option<NaiveDate> = get_to_month(
            from,
            &mut extracted,
            split.next().map(|value| value.trim_start()),
        );

        Ok(DateRange { from, to })
    }
}

fn get_to_month<'a, T: Iterator<Item = &'a str>>(
    from: NaiveDate,
    dot_split_parts: &mut T,
    last: Option<&str>,
) -> Option<NaiveDate> {
    match last {
        None => {
            let months = parse_duration_in_months(
                dot_split_parts
                    .next()
                    .expect("Negalėjo gauti iki kada dirba"),
            )
            .ok()?;

            from.checked_add_months(Months::new(months))
        }
        Some(to_str) => match to_str.trim_start() {
            "Present" => None,
            to_str => parse_from_only_month_and_year(to_str).ok(),
        },
    }
}

fn parse_duration_in_months(second_part: &str) -> Result<u32, ParseIntError> {
    let parts = second_part.split(' ').collect::<Vec<_>>();

    match &parts[..] {
        [years, "yr" | "yrs", months, "mos" | "mo"] => {
            let years = str::parse::<u32>(years)?;
            let months = str::parse::<u32>(months)?;

            Ok(years * 12 + months)
        }
        [months, "mos" | "mo"] => {
            let months = str::parse::<u32>(months)?;

            Ok(months)
        }
        [years, "yr" | "yrs"] => {
            let years = str::parse::<u32>(years)?;

            Ok(years * 12)
        }
        _ => Ok(0),
    }
}

fn parse_from_only_month_and_year(value: &str) -> ParseResult<NaiveDate> {
    NaiveDate::parse_from_str(format!("{} 01", value).as_str(), "%b %Y %d")
}

#[cfg(test)]
mod tests {
    use std::str::FromStr;

    use chrono::NaiveDate;

    use crate::{
        database::enums::LocationType,
        web::functions::{
            details::info::{DateRange, Location},
            util::ITEM_SEPARATOR,
        },
    };

    #[test]
    fn gali_gauti_menesiu_laikotarpi() {
        use crate::web::functions::details::info::parse_duration_in_months;

        assert_eq!(parse_duration_in_months("2 yrs 10 mos"), Ok(34));
        assert_eq!(parse_duration_in_months("1 yr 1 mo"), Ok(13));
        assert_eq!(parse_duration_in_months("2 yrs 1 mo"), Ok(25));
        assert_eq!(parse_duration_in_months("1 yr 2 mos"), Ok(14));
        assert_eq!(parse_duration_in_months("10 mos"), Ok(10));
        assert_eq!(parse_duration_in_months("1 mo"), Ok(1));
        assert_eq!(parse_duration_in_months("nieko"), Ok(0));
    }
    #[test]
    fn vieta_ir_pozicijos_rusis_is_teksto() {
        assert_eq!(
            Location::from_text(&format!("Vilnius, Lithuania {} On-site", ITEM_SEPARATOR)),
            Location {
                location: Some("Vilnius, Lithuania".to_string()),
                r#type: Some(LocationType::OnSite)
            }
        );
        assert_eq!(
            Location::from_text("Vilnius, Lithuania"),
            Location {
                location: Some("Vilnius, Lithuania".to_string()),
                r#type: None
            }
        );
        assert_eq!(
            Location::from_text("Hybrid"),
            Location {
                location: None,
                r#type: Some(LocationType::Hybrid)
            }
        );
    }
    #[test]
    fn datos_is_teksto() {
        assert_eq!(
            DateRange::from_text(&format!("Feb 2026 - Present {} 10 mos", ITEM_SEPARATOR)).unwrap(),
            DateRange {
                from: NaiveDate::from_str("2026-02-01").unwrap(),
                to: None
            }
        );
        assert_eq!(
            DateRange::from_text(&format!("Jun 2023 - May 2024 {} 1 yr", ITEM_SEPARATOR)).unwrap(),
            DateRange {
                from: NaiveDate::from_str("2023-06-01").unwrap(),
                to: Some(NaiveDate::from_str("2024-05-01").unwrap()),
            }
        );
        assert_eq!(
            DateRange::from_text(&format!("Jun 2023 {} 1 yr", ITEM_SEPARATOR)).unwrap(),
            DateRange {
                from: NaiveDate::from_str("2023-06-01").unwrap(),
                to: Some(NaiveDate::from_str("2024-06-01").unwrap()),
            }
        );
    }
}
