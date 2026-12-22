//! One browser for the whole run, and a server and a browser context of its own for each test.
//! chromiumoxide neither waits nor asserts, so the helpers for both are here.

use std::sync::LazyLock;
use std::time::{Duration, Instant};

use anyhow::{Context, bail, ensure};
use chromiumoxide::cdp::browser_protocol::dom::SetFileInputFilesParams;
use chromiumoxide::cdp::browser_protocol::page::{EventJavascriptDialogOpening, HandleJavaScriptDialogParams};
use chromiumoxide::cdp::browser_protocol::target::{CreateBrowserContextParams, CreateTargetParams};
use chromiumoxide::{Browser, BrowserConfig, Element};
use futures::StreamExt;
use serde_json::{Value, json};
use tokio::runtime::Runtime;
use tokio::sync::OnceCell;

pub use anyhow::Result;
pub use chromiumoxide::Page;
pub use server::{Server, fixture};

#[path = "../../../common/server.rs"]
mod server;

/// The browser's connection lives on the runtime that opened it, so the tests share one.
static RUNTIME: LazyLock<Runtime> = LazyLock::new(|| Runtime::new().unwrap());
static BROWSER: OnceCell<Browser> = OnceCell::const_new();

/// A static is never dropped, so nothing else closes the browser.
extern "C" fn close_browser() {
    use chromiumoxide::cdp::browser_protocol::browser::CloseParams;
    let _ = RUNTIME.block_on(BROWSER.get().unwrap().execute(CloseParams::default()));
}

async fn browser() -> &'static Browser {
    let launch = async || {
        let profile = std::env::temp_dir().join(format!("chromiumoxide-{}", std::process::id()));
        let config = BrowserConfig::builder().chrome_executable(server::chrome()).user_data_dir(profile);
        let (browser, mut handler) = Browser::launch(config.build().unwrap()).await?;
        tokio::spawn(async move { while handler.next().await.is_some() {} });
        unsafe { libc::atexit(close_browser) };
        anyhow::Ok(browser)
    };
    BROWSER.get_or_try_init(launch).await.unwrap()
}

pub fn run(test: impl AsyncFnOnce(&Server, Page) -> Result<()>) {
    RUNTIME.block_on(async {
        let server = Server::start();
        let browser = browser().await;
        let context = browser.create_browser_context(CreateBrowserContextParams::default()).await.unwrap();
        let blank = CreateTargetParams::builder().url("about:blank").browser_context_id(context.clone());
        let page = browser.new_page(blank.build().unwrap()).await.unwrap();
        let result = test(&server, page).await;
        browser.dispose_browser_context(context).await.unwrap();
        if let Err(error) = result {
            panic!("{error:?}");
        }
    });
}

/// Runs `attempt` until it succeeds, for up to 5 seconds.
async fn eventually<T>(attempt: impl AsyncFn() -> Result<T>) -> Result<T> {
    let started = Instant::now();
    loop {
        match attempt().await {
            Err(_) if started.elapsed() < Duration::from_secs(5) => {
                tokio::time::sleep(Duration::from_millis(25)).await;
            }
            result => return result,
        }
    }
}

/// Waits until a JavaScript expression has a value.
async fn assert_js(page: &Page, script: String, expected: Value) -> Result<()> {
    eventually(async || {
        let actual = page.evaluate(script.as_str()).await?.value().cloned().unwrap_or(Value::Null);
        ensure!(actual == expected, "expected `{script}` to be {expected}, but it's {actual}");
        Ok(())
    })
    .await
}

async fn find(page: &Page, css: &str) -> Result<Element> {
    eventually(async || page.find_element(css).await.context(css.to_owned())).await
}

async fn click_labeled(page: &Page, tag: &str, label: &str) -> Result<()> {
    let xpath = format!("//{tag}[normalize-space()='{label}']");
    // An element can leave the page between finding it and clicking it, so both are in the attempt.
    let point = eventually(async || {
        let element = page.find_xpath(&xpath).await.context(xpath.clone())?;
        Ok(element.scroll_into_view().await?.clickable_point().await?)
    })
    .await?;
    page.click(point).await?.wait_for_navigation().await?;
    Ok(())
}

pub async fn visit(page: &Page, url: &str) -> Result<()> {
    page.goto(url).await?;
    Ok(())
}

pub async fn reload(page: &Page) -> Result<()> {
    page.reload().await?;
    Ok(())
}

pub async fn click_link(page: &Page, label: &str) -> Result<()> {
    click_labeled(page, "a", label).await
}

pub async fn press(page: &Page, label: &str) -> Result<()> {
    click_labeled(page, "button", label).await
}

pub async fn fill(page: &Page, css: &str, text: &str) -> Result<()> {
    let field = find(page, css).await?;
    field.call_js_fn("function() { this.value = '' }", false).await?;
    field.click().await?.type_str(text).await?;
    Ok(())
}

pub async fn select(page: &Page, css: &str, value: &str) -> Result<()> {
    let script = format!(
        "function() {{ this.value = {}; this.dispatchEvent(new Event('change', {{ bubbles: true }})) }}",
        json!(value)
    );
    find(page, css).await?.call_js_fn(script, false).await?;
    Ok(())
}

pub async fn set_checked(page: &Page, css: &str, checked: bool) -> Result<()> {
    let field = find(page, css).await?;
    if field.property("checked").await? != Some(json!(checked)) {
        field.click().await?;
    }
    Ok(())
}

pub async fn attach(page: &Page, css: &str, path: &str) -> Result<()> {
    let field = find(page, css).await?;
    let files = SetFileInputFilesParams::builder().file(path).backend_node_id(field.backend_node_id);
    page.execute(files.build().unwrap()).await?;
    Ok(())
}

/// Presses a button, checks the dialog it opens, and answers it. The click ends when the dialog does.
pub async fn confirm(page: &Page, label: &str, message: &str, accept: bool) -> Result<()> {
    let mut dialogs = page.event_listener::<EventJavascriptDialogOpening>().await?;
    let answer = async {
        let Some(dialog) = dialogs.next().await else { bail!("no dialog opened") };
        page.execute(HandleJavaScriptDialogParams::new(accept)).await?;
        ensure!(dialog.message == message, "expected the dialog {message:?}, but it says {:?}", dialog.message);
        Ok(())
    };
    tokio::try_join!(press(page, label), answer)?;
    Ok(())
}

pub async fn assert_see(page: &Page, text: &str) -> Result<()> {
    assert_js(page, format!("document.body.innerText.includes({})", json!(text)), json!(true)).await
}

pub async fn assert_dont_see(page: &Page, text: &str) -> Result<()> {
    assert_js(page, format!("document.body.innerText.includes({})", json!(text)), json!(false)).await
}

pub async fn assert_see_in(page: &Page, css: &str, text: &str) -> Result<()> {
    let script = format!("document.querySelector({})?.innerText.includes({})", json!(css), json!(text));
    assert_js(page, script, json!(true)).await
}

pub async fn assert_url(page: &Page, url: &str) -> Result<()> {
    assert_js(page, "location.href".to_owned(), json!(url)).await
}

pub async fn assert_title(page: &Page, title: &str) -> Result<()> {
    assert_js(page, "document.title".to_owned(), json!(title)).await
}

pub async fn assert_value(page: &Page, css: &str, value: &str) -> Result<()> {
    assert_js(page, format!("document.querySelector({})?.value", json!(css)), json!(value)).await
}

pub async fn assert_checked(page: &Page, css: &str, checked: bool) -> Result<()> {
    assert_js(page, format!("document.querySelector({})?.checked", json!(css)), json!(checked)).await
}

pub async fn assert_count(page: &Page, css: &str, count: usize) -> Result<()> {
    assert_js(page, format!("document.querySelectorAll({}).length", json!(css)), json!(count)).await
}
