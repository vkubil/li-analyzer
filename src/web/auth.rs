use std::{thread, time::Duration};

use const_format::concatcp;
use futures::future::join_all;
use log::{info, warn};
use thirtyfour::{
    By, WebDriver, WebElement,
    error::{WebDriverError, WebDriverErrorInner},
    extensions::query::ElementQueryable,
};

use crate::{
    config::ConfigCredentials,
    web::{URL, util::elements::wait_until_element_gone},
};

const EMAIL_INPUT: &str = "input[type=\"email\"]";
const PASSWORD_INPUT: &str = "input[type=\"password\"]";
const SIGN_IN_BUTTON: &str = "button[type=\"button\"]";
const LOGIN_PAGE_ROUTE: &str = "/login/";
const LOGIN_PAGE: &'static str = concatcp!(URL, LOGIN_PAGE_ROUTE);
const SIGN_IN_BUTTON_TEXT: &str = "Sign in";

const CHECKPOINT_URL: &str = "/checkpoint/challenge";
const FLAGSHIP_URL: &str = "/flagship-web/";
const PAGE_ID: &str = "root";
const WORKSPACE_ID: &str = "workspace";
const CHALLENGE_PAGE_ID: &str = "app__container";

#[derive(thiserror::Error, Debug)]
pub enum LoginError {
    #[error("Nebuvo rastas prisijungimo mygtukas")]
    SignInButtonNotFound,
}

pub async fn authenticate_in_driver(
    driver: &WebDriver,
    credentials: &ConfigCredentials,
) -> anyhow::Result<()> {
    driver.goto(LOGIN_PAGE).await?;

    send_to_input(driver, EMAIL_INPUT, &credentials.email, "el. pasto ivestis").await?;
    send_to_input(
        driver,
        PASSWORD_INPUT,
        &credentials.password,
        "slaptazodzio ivestis",
    )
    .await?;

    info!("Prisijungimo duomenys suvesti");

    // Nes sunku suzinoti, kuris is ju yra prisijungimo mygtukas, tai mums reikes perziureti visus mygtukus
    // ir rasti kuris is ju yra 'Sign in'
    let sign_ins = driver
        .query(By::Css(SIGN_IN_BUTTON))
        .and_displayed()
        .desc("prisijungimo mygtukas")
        .any()
        .await?;

    let sign_in = find_actual_sign_in(&sign_ins)
        .await
        .ok_or(LoginError::SignInButtonNotFound)
        .inspect_err(|e| log::error!("{}", e))?;

    info!("Spaudžiamas prisijungimo mygtukas");
    sign_in.click().await?;

    info!("Laukiama, kada pasikeis puslapis");
    wait_for_auth(driver).await?;

    // Gauti URL po paspaudimo
    let url = driver.current_url().await?;
    info!("Puslapis pasikeite. Naujas URL: {}", url);

    if url.path().starts_with(CHECKPOINT_URL) {
        warn!(
            "Prašoma įvykdyti paskyros patvirtinimą per telefoninę programėlę ar, kad nesate robotas."
        );
        // Kad nereiketu ir cia paspausti enter ar panasiai
        thread::sleep(Duration::from_secs(30));
        wait_until_element_gone(driver, By::Id(CHALLENGE_PAGE_ID)).await?;

        info!("Įvykdytas patvirtinimas");
        wait_for_flagship(driver).await?;
    }

    Ok(())
}

// Nes LinkedIn turi buti keistas
pub async fn wait_for_flagship(driver: &WebDriver) -> Result<(), anyhow::Error> {
    let url = driver.current_url().await?;

    info!("URL po patvirtinimo: {}", url);
    if url.path().starts_with(FLAGSHIP_URL) {
        info!("Flagship puslapis rastas");

        match wait_until_element_gone(driver, By::Id(PAGE_ID)).await {
            Err(e) => match e.into_inner() {
                WebDriverErrorInner::Timeout(_) => {
                    info!("Flagship elementas nerastas");
                }
                other => {
                    return Err(other.into());
                }
            },
            Ok(_) => {}
        }
    }

    Ok(())
}

pub async fn wait_for_auth(driver: &WebDriver) -> Result<(), anyhow::Error> {
    let url = driver.current_url().await?;

    if url.path() != LOGIN_PAGE_ROUTE {
        warn!("Per greitai pasikeitė puslapis: {}", url);
        thread::sleep(Duration::from_millis(100));
        return Ok(());
    }

    // Nera kaip kitaip suzinoti, kada puslapis pasikeicia
    wait_until_element_gone(driver, By::Id(WORKSPACE_ID)).await?;
    thread::sleep(Duration::from_millis(200));

    Ok(())
}

pub async fn return_if_element(elem: &WebElement) -> Option<WebElement> {
    let text = elem.text().await.ok()?;

    if text == SIGN_IN_BUTTON_TEXT {
        Some(elem.clone())
    } else {
        None
    }
}

pub async fn find_actual_sign_in(sign_ins: &Vec<WebElement>) -> Option<WebElement> {
    let sign_in = join_all(sign_ins.iter().map(return_if_element)).await;

    sign_in.iter().find_map(|x| x.clone())
}

async fn send_to_input(
    driver: &WebDriver,
    query: &str,
    value: &str,
    desc: &str,
) -> anyhow::Result<(), WebDriverError> {
    let input = driver
        .query(By::Css(query))
        .and_displayed()
        .desc(desc)
        .first()
        .await?;

    input.send_keys(value).await
}
