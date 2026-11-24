use thirtyfour::{
    By, WebDriver, WebElement, error::WebDriverError, extensions::query::ElementQueryable,
};

use crate::web::functions::details::items::DetailsItem;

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

pub mod error;
pub mod info;
pub mod items;
pub mod timeline;
