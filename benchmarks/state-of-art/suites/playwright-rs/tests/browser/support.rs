//! One browser for the whole run, and a server and a browser context of its own for each test.

use std::path::PathBuf;
use std::sync::{LazyLock, Mutex};

use anyhow::ensure;
use playwright_rs::protocol::{AriaRole, BrowserContextOptions, GetByRoleOptions, Locator};
use playwright_rs::{Browser, LaunchOptions, Playwright};
use tokio::runtime::Runtime;
use tokio::sync::{OnceCell, oneshot};

pub use anyhow::Result;
pub use playwright_rs::{Page, expect, expect_page};

#[path = "../../../common/server.rs"]
mod server;

/// The browser's connection lives on the runtime that opened it, so the tests share one.
static RUNTIME: LazyLock<Runtime> = LazyLock::new(|| Runtime::new().unwrap());
/// When the process exits, Playwright's server sees its input close, and closes the browser.
static BROWSER: OnceCell<(Playwright, Browser)> = OnceCell::const_new();

async fn browser() -> &'static Browser {
    let launch = async || {
        let playwright = Playwright::launch().await?;
        let options = LaunchOptions::default().executable_path(server::chrome());
        let browser = playwright.chromium().launch_with_options(options).await?;
        anyhow::Ok((playwright, browser))
    };
    &BROWSER.get_or_try_init(launch).await.unwrap().1
}

pub fn run(test: impl AsyncFnOnce(Page) -> Result<()>) {
    RUNTIME.block_on(async {
        let server = server::Server::start();
        let options = BrowserContextOptions::builder().base_url(server.url("")).build();
        let context = browser().await.new_context_with_options(options).await.unwrap();
        let result = test(context.new_page().await.unwrap()).await;
        context.close().await.unwrap();
        if let Err(error) = result {
            panic!("{error:?}");
        }
    });
}

pub fn fixture(name: &str) -> PathBuf {
    server::fixture(name).into()
}

fn by_role(page: &Page, role: AriaRole, name: &str) -> Locator {
    page.get_by_role(role, Some(GetByRoleOptions::default().name(name).exact(true)))
}

pub fn button(page: &Page, name: &str) -> Locator {
    by_role(page, AriaRole::Button, name)
}

pub fn link(page: &Page, name: &str) -> Locator {
    by_role(page, AriaRole::Link, name)
}

/// Presses a button, checks the dialog it opens, and answers it.
pub async fn confirm(page: &Page, name: &str, message: &str, accept: bool) -> Result<()> {
    let (sender, answered) = oneshot::channel();
    // A page keeps every handler it's given, so each one answers a single dialog...
    let sender = Mutex::new(Some(sender));
    page.on_dialog(move |dialog| {
        let sender = sender.lock().unwrap().take();
        async move {
            let Some(sender) = sender else { return Ok(()) };
            let _ = sender.send(dialog.message().to_owned());
            if accept { dialog.accept(None).await } else { dialog.dismiss().await }
        }
    })
    .await?;
    button(page, name).click(None).await?;
    let shown = answered.await?;
    ensure!(shown == message, "expected the dialog {message:?}, but it says {shown:?}");
    Ok(())
}
