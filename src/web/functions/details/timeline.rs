use log::info;
use thirtyfour::{By, WebElement, error::WebDriverError, extensions::query::ElementQueryable};

use crate::{
    database::enums::{EmploymentType, Parsable},
    web::functions::details::{
        error::DetailsError,
        info::{DateRange, Location},
    },
};

pub struct TimelineElement {
    pub element: WebElement,
}
impl TimelineElement {
    async fn get_headline(&self) -> Result<String, WebDriverError> {
        Ok(self
            .element
            .query(By::Css("& > *"))
            .desc("pozicijos darbo pokyčio patirties laikas, pozicija, t.t.")
            .first()
            .await?
            .text()
            .await?)
    }
    pub fn from_headline(headline: &str) -> Result<TimelineItem, DetailsError> {
        info!("Headline:\n{:?}", headline.split('\n').collect::<Vec<_>>());
        let mut headline_lines = headline.split('\n');
        let headline = headline_lines.next().unwrap().to_string();

        let second_value = headline_lines.next().unwrap();
        let position_type = EmploymentType::from_str(second_value);

        let date_range = DateRange::from_text(if position_type.is_some() {
            headline_lines.next().unwrap()
        } else {
            second_value
        })?;

        let location = headline_lines
            .next()
            .map(|value| Location::from_text(value));

        Ok(TimelineItem {
            headline,
            date_range,
            location,
            position_type,
        })
    }
    pub async fn with_context(
        &self,
        position: Option<EmploymentType>,
        existing: &Location,
    ) -> Result<TimelineItem, DetailsError> {
        let headline = self.get_headline().await?;

        let from_headline = TimelineElement::from_headline(&headline)?;

        Ok(TimelineItem {
            headline: from_headline.headline,
            date_range: from_headline.date_range,
            location: Some(
                from_headline
                    .location
                    .map_or_else(|| existing.clone(), |current| current.or(existing.clone())),
            ),
            position_type: from_headline.position_type.or_else(|| position),
        })
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct TimelineItem {
    pub headline: String,
    pub date_range: DateRange,
    pub location: Option<Location>,
    pub position_type: Option<EmploymentType>,
}
impl TimelineItem {
    pub async fn with_context(
        element: WebElement,
        position: Option<EmploymentType>,
        existing: &Location,
    ) -> Result<Self, DetailsError> {
        let element = TimelineElement { element };
        element.with_context(position, existing).await
    }
}

#[cfg(test)]
mod tests {
    use std::str::FromStr;

    use chrono::NaiveDate;

    use crate::{
        database::enums::{EmploymentType, LocationType},
        web::functions::{
            details::{
                info::{DateRange, Location},
                timeline::{TimelineElement, TimelineItem},
            },
            util::ITEM_SEPARATOR,
        },
    };

    #[test]
    fn darbo_pokyciu_headline_gavimas() {
        assert_eq!(
            TimelineElement::from_headline(&format!(
                "Pavyzdys abc\nPart-time\nJun 2025 - Jun 2026 {} 1 yr\nVilnius, Lithuania {} Hybrid",
                ITEM_SEPARATOR, ITEM_SEPARATOR
            ))
            .unwrap(),
            TimelineItem {
                headline: "Pavyzdys abc".to_string(),
                position_type: Some(EmploymentType::PartTime),
                location: Some(Location { r#type: Some(LocationType::Hybrid), location: Some("Vilnius, Lithuania".to_string()) }),
                date_range: DateRange {
                    from: NaiveDate::from_str("2025-06-01").unwrap(),
                    to: Some(NaiveDate::from_str("2026-06-01").unwrap()),
                }
            }
        );
        assert_eq!(
            TimelineElement::from_headline(&format!(
                "Pavyzdys abc\nJun 2025 - Jun 2026 {} 1 yr\nOn-site",
                ITEM_SEPARATOR
            ))
            .unwrap(),
            TimelineItem {
                headline: "Pavyzdys abc".to_string(),
                position_type: None,
                location: Some(Location {
                    location: None,
                    r#type: Some(LocationType::OnSite)
                }),
                date_range: DateRange {
                    from: NaiveDate::from_str("2025-06-01").unwrap(),
                    to: Some(NaiveDate::from_str("2026-06-01").unwrap()),
                }
            }
        );
        assert_eq!(
            TimelineElement::from_headline(&format!(
                "Pavyzdys abc\nJun 2025 - Jun 2026 {} 1 yr\nVilnius, Lithuania",
                ITEM_SEPARATOR
            ))
            .unwrap(),
            TimelineItem {
                headline: "Pavyzdys abc".to_string(),
                position_type: None,
                location: Some(Location {
                    location: Some("Vilnius, Lithuania".to_string()),
                    r#type: None
                }),
                date_range: DateRange {
                    from: NaiveDate::from_str("2025-06-01").unwrap(),
                    to: Some(NaiveDate::from_str("2026-06-01").unwrap()),
                }
            }
        );
        assert_eq!(
            TimelineElement::from_headline(&format!(
                "Pavyzdys abc\nJun 2025 - Jun 2026 {} 1 yr",
                ITEM_SEPARATOR
            ))
            .unwrap(),
            TimelineItem {
                headline: "Pavyzdys abc".to_string(),
                position_type: None,
                location: None,
                date_range: DateRange {
                    from: NaiveDate::from_str("2025-06-01").unwrap(),
                    to: Some(NaiveDate::from_str("2026-06-01").unwrap()),
                }
            }
        );
        assert_eq!(
            TimelineElement::from_headline(&format!(
                "Pavyzdys abc\nInternship\nJun 2025 - Jun 2026 {} 1 yr",
                ITEM_SEPARATOR
            ))
            .unwrap(),
            TimelineItem {
                headline: "Pavyzdys abc".to_string(),
                position_type: Some(EmploymentType::Internship),
                location: None,
                date_range: DateRange {
                    from: NaiveDate::from_str("2025-06-01").unwrap(),
                    to: Some(NaiveDate::from_str("2026-06-01").unwrap()),
                }
            }
        );
    }
}
