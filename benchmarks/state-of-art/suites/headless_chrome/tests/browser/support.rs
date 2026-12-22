//! One browser for the whole run, and a server and a browser context of its own for each test.
//! headless_chrome waits for elements, but doesn't assert, so the helpers for that are here.

use std::sync::LazyLock;
use std::time::{Duration, Instant};

use anyhow::{Context, ensure};
use headless_chrome::{Browser, LaunchOptions};
use serde_json::{Value, json};

pub use anyhow::Result;
pub use headless_chrome::Tab;
pub use server::{Server, fixture};

#[path = "../../../common/server.rs"]
mod server;

static BROWSER: LazyLock<Browser> = LazyLock::new(|| {
    let options = LaunchOptions { path: Some(server::chrome().into()), ..Default::default() };
    let browser = Browser::new(options).unwrap();
    unsafe { libc::atexit(close_browser) };
    browser
});

/// A static is never dropped, so nothing else closes the browser.
extern "C" fn close_browser() {
    unsafe { libc::kill(BROWSER.get_process_id().unwrap() as i32, libc::SIGTERM) };
}

pub fn run(test: impl FnOnce(&Server, &Tab) -> Result<()>) {
    let server = Server::start();
    let context = BROWSER.new_context().unwrap();
    let tab = context.new_tab().unwrap();
    tab.set_default_timeout(Duration::from_secs(5));
    let result = test(&server, &tab);
    tab.close(false).unwrap();
    if let Err(error) = result {
        panic!("{error:?}");
    }
}

/// Waits until a JavaScript expression has a value.
fn assert_js(tab: &Tab, script: String, expected: Value) -> Result<()> {
    let started = Instant::now();
    loop {
        let actual = tab.evaluate(&script, false).map(|result| result.value.unwrap_or(Value::Null));
        if actual.as_ref().is_ok_and(|actual| *actual == expected) {
            return Ok(());
        }
        if started.elapsed() > Duration::from_secs(5) {
            let actual = actual?;
            ensure!(actual == expected, "expected `{script}` to be {expected}, but it's {actual}");
        }
        std::thread::sleep(Duration::from_millis(25));
    }
}

fn click_labeled(tab: &Tab, tag: &str, label: &str) -> Result<()> {
    let xpath = format!("//{tag}[normalize-space()='{label}']");
    tab.wait_for_xpath(&xpath).context(xpath)?.click()?;
    Ok(())
}

pub fn visit(tab: &Tab, url: &str) -> Result<()> {
    tab.navigate_to(url)?.wait_until_navigated()?;
    Ok(())
}

pub fn reload(tab: &Tab) -> Result<()> {
    tab.reload(false, None)?.wait_until_navigated()?;
    Ok(())
}

pub fn click_link(tab: &Tab, label: &str) -> Result<()> {
    click_labeled(tab, "a", label)
}

pub fn press(tab: &Tab, label: &str) -> Result<()> {
    click_labeled(tab, "button", label)
}

pub fn fill(tab: &Tab, css: &str, text: &str) -> Result<()> {
    let field = tab.wait_for_element(css)?;
    field.call_js_fn("function() { this.value = '' }", vec![], false)?;
    field.click()?;
    // `type_into` makes two calls for each character, and a call takes 100 ms.
    tab.send_character(text)?;
    Ok(())
}

pub fn select(tab: &Tab, css: &str, value: &str) -> Result<()> {
    let script = "function(value) { this.value = value; this.dispatchEvent(new Event('change', { bubbles: true })) }";
    tab.wait_for_element(css)?.call_js_fn(script, vec![json!(value)], false)?;
    Ok(())
}

pub fn set_checked(tab: &Tab, css: &str, checked: bool) -> Result<()> {
    let field = tab.wait_for_element(css)?;
    if field.call_js_fn("function() { return this.checked }", vec![], false)?.value != Some(json!(checked)) {
        field.click()?;
    }
    Ok(())
}

pub fn attach(tab: &Tab, css: &str, path: &str) -> Result<()> {
    tab.wait_for_element(css)?.set_input_files(&[path])?;
    Ok(())
}

/// Presses a button, checks the dialog it opens, and answers it. The click ends when the dialog
/// does, so it runs on a thread of its own.
pub fn confirm(tab: &Tab, label: &str, message: &str, accept: bool) -> Result<()> {
    use headless_chrome::protocol::cdp::types::Event;
    let (sender, opened) = std::sync::mpsc::channel();
    let listener = tab.add_event_listener(std::sync::Arc::new(move |event: &Event| {
        if let Event::PageJavascriptDialogOpening(dialog) = event {
            let _ = sender.send(dialog.params.message.clone());
        }
    }))?;
    let shown = std::thread::scope(|scope| {
        let click = scope.spawn(|| press(tab, label));
        let shown = opened.recv_timeout(Duration::from_secs(5))?;
        if accept { tab.get_dialog().accept(None)? } else { tab.get_dialog().dismiss()? }
        click.join().unwrap()?;
        anyhow::Ok(shown)
    })?;
    tab.remove_event_listener(&listener)?;
    ensure!(shown == message, "expected the dialog {message:?}, but it says {shown:?}");
    Ok(())
}

pub fn assert_see(tab: &Tab, text: &str) -> Result<()> {
    assert_js(tab, format!("document.body.innerText.includes({})", json!(text)), json!(true))
}

pub fn assert_dont_see(tab: &Tab, text: &str) -> Result<()> {
    assert_js(tab, format!("document.body.innerText.includes({})", json!(text)), json!(false))
}

pub fn assert_see_in(tab: &Tab, css: &str, text: &str) -> Result<()> {
    let script = format!("document.querySelector({})?.innerText.includes({})", json!(css), json!(text));
    assert_js(tab, script, json!(true))
}

pub fn assert_url(tab: &Tab, url: &str) -> Result<()> {
    assert_js(tab, "location.href".to_owned(), json!(url))
}

pub fn assert_title(tab: &Tab, title: &str) -> Result<()> {
    assert_js(tab, "document.title".to_owned(), json!(title))
}

pub fn assert_value(tab: &Tab, css: &str, value: &str) -> Result<()> {
    assert_js(tab, format!("document.querySelector({})?.value", json!(css)), json!(value))
}

pub fn assert_checked(tab: &Tab, css: &str, checked: bool) -> Result<()> {
    assert_js(tab, format!("document.querySelector({})?.checked", json!(css)), json!(checked))
}

pub fn assert_count(tab: &Tab, css: &str, count: usize) -> Result<()> {
    assert_js(tab, format!("document.querySelectorAll({}).length", json!(css)), json!(count))
}
