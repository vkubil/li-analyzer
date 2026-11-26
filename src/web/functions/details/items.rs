use std::num::ParseIntError;

use futures::future::try_join_all;
use thirtyfour::{By, WebElement, error::WebDriverError, extensions::query::ElementQueryable};

use crate::{
    database::enums::{Parsable, EmploymentType},
    web::{
        URL,
        functions::{
            details::{
                error::DetailsError,
                info::{DateRange, Location},
                timeline::TimelineItem,
            },
            util::extract_separated_items,
        },
    },
};

pub struct DetailsItem {
    pub element: WebElement,
}

impl DetailsItem {
    const EXPERIENCE_TIMELINE_ITEMS: &str = "li > div:nth-of-type(2)";
    const HEADLINE_SELECTOR: &str =
        ":is(a:not([componentkey]), :is(figure ~ div) > div:first-of-type)";

    async fn get_headline(&self) -> Result<WebElement, WebDriverError> {
        self.element
            .query(By::Css(DetailsItem::HEADLINE_SELECTOR))
            .desc("patirties laikas, pozicija, t.t.")
            .first()
            .await
    }
    async fn get_positions_with_timelines(
        &self,
        company_id: Option<i32>,
        headline_lines: &mut impl Iterator<Item = &str>,
        timeline: &WebElement,
    ) -> Result<FetchedPosition, DetailsError> {
        let company_name = headline_lines.next().unwrap().to_string();
        let mut secondary_info = extract_separated_items(headline_lines.next().unwrap());
        let position_type = EmploymentType::from_str(secondary_info.next().unwrap());
        let location = headline_lines
            .next()
            .map(|location| Location::from_text(location))
            .unwrap_or_else(|| Location {
                location: None,
                r#type: None,
            });

        let timeline_items = timeline
            .query(By::Css(DetailsItem::EXPERIENCE_TIMELINE_ITEMS))
            .desc("pozicijos pokytis kompanijoje")
            .any()
            .await?;

        let timeline_items = timeline_items.into_iter().map(|element| {
            TimelineItem::with_context(element.clone(), position_type.clone(), &location)
        });

        let timeline = try_join_all(timeline_items).await?;

        Ok(FetchedPosition {
            company_id,
            company_name,
            timeline,
        })
    }

    async fn get_positions_single(
        &self,
        company_id: Option<i32>,
        headline_lines: &mut impl Iterator<Item = &str>,
    ) -> Result<FetchedPosition, DetailsError> {
        let position_headline = headline_lines.next().unwrap();
        let secondary_item = headline_lines.next();
        let mut secondary_info = extract_separated_items(secondary_item.unwrap());
        let company_name = secondary_info.next().unwrap().to_string();
        let position_type = secondary_info
            .next()
            .map(|info| EmploymentType::from_str(info))
            .flatten();

        let datetime = DateRange::from_text(headline_lines.next().unwrap())?;

        let location = headline_lines
            .next()
            .map(|value| Location::from_text(value));

        Ok(FetchedPosition {
            company_id,
            company_name,
            timeline: vec![TimelineItem {
                headline: position_headline.to_string(),
                date_range: datetime,
                location: location.clone(),
                position_type: position_type,
            }],
        })
    }

    pub async fn get_positions(&self) -> Result<FetchedPosition, DetailsError> {
        let headline = self.get_headline().await?;
        let headline_text = headline.text().await?;
        let headline_lines = headline_text.split('\n');

        let timeline = self
            .element
            .query(By::Tag("ul"))
            .desc("pozicijos kompanijoje pokyčiai")
            .any()
            .await?;
        let timeline = timeline.first();
        let href = headline.attr("href").await?;

        let company_id = if let Some(href) = href {
            Some(get_company_id(&href)?)
        } else {
            None
        };

        // Turi timelines
        if let Some(timeline) = timeline {
            self.get_positions_with_timelines(company_id, &mut headline_lines.into_iter(), timeline)
                .await
        } else {
            self.get_positions_single(company_id, &mut headline_lines.into_iter())
                .await
        }
    }
}

const HREF_TRIM: usize = URL.len() + 1;

fn get_company_id(href: &str) -> Result<i32, ParseIntError> {
    let url = (&href[HREF_TRIM..]).split('/');
    let id = url.skip(1).next().unwrap();

    id.parse::<i32>()
}

#[derive(Debug, Clone)]
pub struct FetchedPosition {
    pub company_id: Option<i32>,
    pub company_name: String,
    pub timeline: Vec<TimelineItem>,
}
