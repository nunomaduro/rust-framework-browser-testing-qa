//! A server and a WebDriver session, which is a browser of its own, for each test.

use std::time::{Duration, Instant};

use thirtyfour::components::SelectElement;
use thirtyfour::error::WebDriverError;
use thirtyfour::testing::{BrowserTestError, run_browser_test};

pub use server::{Server, fixture};
pub use thirtyfour::prelude::*;
pub use thirtyfour::stringmatch::StringMatchable;

#[path = "../../../common/server.rs"]
mod server;

pub type TestResult = Result<(), BrowserTestError>;

pub async fn run(test: impl AsyncFnOnce(&Server, WebDriver) -> WebDriverResult<()>) -> TestResult {
    let server = Server::start();
    let mut capabilities = DesiredCapabilities::chrome();
    capabilities.set_binary(&server::chrome())?;
    run_browser_test(WebDriver::managed(capabilities), async |driver| test(&server, driver).await).await
}

pub async fn button(driver: &WebDriver, label: &str) -> WebDriverResult<WebElement> {
    driver.query(By::Tag("button")).with_text(label.to_owned()).and_clickable().single().await
}

pub async fn fill(driver: &WebDriver, name: &str, text: &str) -> WebDriverResult<()> {
    let field = driver.query(By::Name(name)).and_clickable().single().await?;
    field.clear().await?;
    field.send_keys(text).await
}

pub async fn select(driver: &WebDriver, name: &str, value: &str) -> WebDriverResult<()> {
    let field = driver.query(By::Name(name)).and_clickable().single().await?;
    SelectElement::new(&field).await?.select_by_value(value).await
}

/// Presses a button, checks the dialog it opens, and answers it.
pub async fn confirm(driver: &WebDriver, label: &str, message: &str, accept: bool) -> WebDriverResult<()> {
    button(driver, label).await?.click().await?;
    let shown = driver.get_alert_text().await?;
    if shown != message {
        return Err(WebDriverError::FatalError(format!("expected the dialog {message:?}, but it says {shown:?}")));
    }
    if accept { driver.accept_alert().await } else { driver.dismiss_alert().await }
}

/// thirtyfour waits for elements, but not for a URL, a title, or a number of elements.
async fn eventually<T: PartialEq + std::fmt::Debug>(
    what: &str,
    expected: T,
    actual: impl AsyncFn() -> WebDriverResult<T>,
) -> WebDriverResult<()> {
    let started = Instant::now();
    loop {
        let actual = actual().await?;
        if actual == expected {
            return Ok(());
        }
        if started.elapsed() > Duration::from_secs(5) {
            return Err(WebDriverError::FatalError(format!("expected {what} {expected:?}, but got {actual:?}")));
        }
        tokio::time::sleep(Duration::from_millis(25)).await;
    }
}

pub async fn assert_url(driver: &WebDriver, url: &str) -> WebDriverResult<()> {
    eventually("the URL", url.to_owned(), async || Ok(driver.current_url().await?.to_string())).await
}

pub async fn assert_title(driver: &WebDriver, title: &str) -> WebDriverResult<()> {
    eventually("the title", title.to_owned(), async || driver.title().await).await
}

pub async fn assert_count(driver: &WebDriver, css: &str, count: usize) -> WebDriverResult<()> {
    eventually(css, count, async || Ok(driver.find_all(By::Css(css)).await?.len())).await
}
