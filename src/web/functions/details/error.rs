use std::{fmt::Display, num::ParseIntError};

use chrono::ParseError;
use thirtyfour::error::WebDriverError;
use thiserror::Error;

use crate::web::functions::details::error::DetailsError::{
    DriverError, FailedDateParse, FailedIntegerParse,
};

#[derive(Debug, Error)]
pub enum DetailsError {
    FailedIntegerParse(ParseIntError),
    FailedDateParse(ParseError),
    DriverError(WebDriverError),
}
impl From<WebDriverError> for DetailsError {
    fn from(value: WebDriverError) -> Self {
        DetailsError::DriverError(value)
    }
}
impl From<ParseIntError> for DetailsError {
    fn from(value: ParseIntError) -> Self {
        DetailsError::FailedIntegerParse(value)
    }
}
impl From<ParseError> for DetailsError {
    fn from(value: ParseError) -> Self {
        DetailsError::FailedDateParse(value)
    }
}
impl Display for DetailsError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            FailedIntegerParse(error) => {
                write!(f, "klaida gaunant pozicijos kompaniją: {}", error)
            }
            FailedDateParse(error) => write!(
                f,
                "klaida gaunant pozicijos pradžios ar pabaigos datą: {}",
                error
            ),
            DriverError(error) => write!(f, "klaida gaunant poziciją per Selenium: {}", error),
        }
    }
}
