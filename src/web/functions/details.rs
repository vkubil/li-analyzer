use std::num::ParseIntError;

use chrono::{Months, NaiveDate, ParseResult};
use thirtyfour::{
    By, WebDriver, WebElement, error::WebDriverError, extensions::query::ElementQueryable,
};

use crate::web::functions::util::extract_separated_items;

const WORKSPACE_ID: &str = "workspace";

pub async fn get_details_page(driver: &WebDriver) -> Result<DetailsPage, WebDriverError> {
    Ok(DetailsPage {
        element: driver
            .query(By::Id(WORKSPACE_ID))
            .desc("Pagrindinis detaliu (patirties) puslapio elementas")
            .single()
            .await?,
    })
}

pub struct DetailsPage {
    pub element: WebElement,
}

const WORKSPACE_ITEM_CSS: &str = "[componentkey^=\"entity-collection-item\"]";

impl DetailsPage {
    pub async fn get_items(&self) -> Result<Vec<DetailsItem>, WebDriverError> {
        let detail_elements = self
            .element
            .query(By::Css(WORKSPACE_ITEM_CSS))
            .any()
            .await?;

        Ok(detail_elements
            .iter()
            .map(|element| DetailsItem {
                element: element.clone(),
            })
            .collect::<Vec<_>>())
    }
}

pub struct DetailsItem {
    pub element: WebElement,
}

impl DetailsItem {
    const EXPERIENCE_TIMELINE_ITEMS: &str = "ul li div:nth-of-type(2)";
    const HEADLINE_SELECTOR: &str = "div:first-of-type a:not([componentkey])";

    async fn get_headline(&self) -> Result<WebElement, WebDriverError> {
        self.element
            .query(By::Css(DetailsItem::HEADLINE_SELECTOR))
            .desc("patirties laikas, pozicija, t.t.")
            .first()
            .await
    }
    async fn get_timeline_items(&self) -> Result<Vec<TimelineItem>, WebDriverError> {
        Ok(self
            .element
            .query(By::Css(DetailsItem::EXPERIENCE_TIMELINE_ITEMS))
            .desc("kelios patirtys vienoje kompanijoje")
            .any()
            .await?
            .iter()
            .map(|element| TimelineItem {
                element: element.clone(),
            })
            .collect::<Vec<_>>())
    }
    // TODO gauti ar tai freelance, t.t.

    pub async fn get_positions(&self) -> Result<Vec<FetchedPosition>, WebDriverError> {
        let headline = self.get_headline().await?;
        let headline_lines = headline.text().await?.split('\n').collect::<Vec<_>>();

        // Turi timelines
        // if headline_lines.len() < 3 {
        //     let company_name = headline_lines.first();
        // }
        // TODO
    }
}

#[derive(Debug, Clone)]
pub struct FetchedPosition {}

pub struct TimelineItem {
    pub element: WebElement,
}
impl TimelineItem {
    async fn get_headline(&self) -> Result<String, WebDriverError> {
        Ok(self
            .element
            .query(By::Tag("a"))
            .desc("patirties laikas, pozicija, t.t.")
            .first()
            .await?
            .text()
            .await?)
    }
}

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

        let split = first_part.split('-').collect::<Vec<&str>>();
        let from = parse_from_only_month_and_year(split.first().unwrap().trim_end())?;

        let to: Option<NaiveDate> = get_to_month(from, &mut extracted, split.last());

        Ok(DateRange { from, to })
    }
}

fn get_to_month<'a, T: Iterator<Item = &'a str>>(
    from: NaiveDate,
    dot_split_parts: &mut T,
    last: Option<&&str>,
) -> Option<NaiveDate> {
    match last {
        None => from.checked_add_months(Months::new(
            parse_duration_in_months(
                dot_split_parts
                    .next()
                    .expect("Negalėjo gauti iki kada dirba"),
            )
            .ok()?,
        )),
        Some(to_str) => match to_str.trim_start() {
            "Present" => None,
            to_str => parse_from_only_month_and_year(to_str).ok(),
        },
    }
}

fn parse_duration_in_months(second_part: &str) -> Result<u32, ParseIntError> {
    let second_part = second_part.split(' ').collect::<Vec<_>>();

    match &second_part[..] {
        [years, _, months, _] => {
            let years = str::parse::<u32>(years)?;
            let months = str::parse::<u32>(months)?;

            Ok(years * 12 + months)
        }
        [months, _] => {
            let months = str::parse::<u32>(months)?;

            Ok(months)
        }
        _ => Ok(0),
    }
}

fn parse_from_only_month_and_year(value: &str) -> ParseResult<NaiveDate> {
    NaiveDate::parse_from_str(format!("{} 01", value).as_str(), "%b %Y %d")
}
