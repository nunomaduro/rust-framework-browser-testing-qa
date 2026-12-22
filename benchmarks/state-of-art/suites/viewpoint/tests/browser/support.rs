//! One browser for the whole run, and a server and a browser context of its own for each test.

use std::sync::{LazyLock, Mutex};

use anyhow::ensure;
use tokio::runtime::Runtime;
use tokio::sync::{OnceCell, oneshot};
use viewpoint_core::Browser;
use viewpoint_test::TestHarness;

pub use anyhow::Result;
pub use server::{Server, fixture};
pub use viewpoint_core::Page;
pub use viewpoint_core::page::locator::AriaRole;
pub use viewpoint_test::{expect, expect_page};

#[path = "../../../common/server.rs"]
mod server;

/// The browser's connection lives on the runtime that opened it, so the tests share one.
static RUNTIME: LazyLock<Runtime> = LazyLock::new(|| Runtime::new().unwrap());
static BROWSER: OnceCell<Browser> = OnceCell::const_new();

/// A static is never dropped, so nothing else closes the browser.
extern "C" fn close_browser() {
    let _ = RUNTIME.block_on(BROWSER.get().unwrap().close());
}

async fn browser() -> &'static Browser {
    let launch = async || {
        let browser = Browser::launch().executable_path(server::chrome()).launch().await;
        unsafe { libc::atexit(close_browser) };
        browser
    };
    BROWSER.get_or_try_init(launch).await.unwrap()
}

pub fn run(test: impl AsyncFnOnce(&Server, &Page) -> Result<()>) {
    RUNTIME.block_on(async {
        let server = Server::start();
        let harness = TestHarness::from_browser(browser().await).await.unwrap();
        let result = test(&server, harness.page()).await;
        harness.close().await.unwrap();
        if let Err(error) = result {
            panic!("{error:?}");
        }
    });
}

/// viewpoint's `fill` clears a field with Control+A, which selects nothing on macOS, so it would add
/// to the text that's there.
pub async fn fill(page: &Page, label: &str, text: &str) -> Result<()> {
    let field = page.get_by_label(label);
    field.evaluate::<String>("element.value = ''").await?;
    Ok(field.fill(text).await?)
}

/// Presses a button, checks the dialog it opens, and answers it.
pub async fn confirm(page: &Page, name: &str, message: &str, accept: bool) -> Result<()> {
    let (sender, answered) = oneshot::channel();
    let sender = Mutex::new(Some(sender));
    page.on_dialog(move |dialog| {
        let sender = sender.lock().unwrap().take();
        async move {
            if let Some(sender) = sender {
                let _ = sender.send(dialog.message().to_owned());
            }
            if accept { dialog.accept().await } else { dialog.dismiss().await }
        }
    })
    .await;
    page.get_by_role(AriaRole::Button).with_name(name).build().click().await?;
    let shown = answered.await?;
    ensure!(shown == message, "expected the dialog {message:?}, but it says {shown:?}");
    Ok(())
}
