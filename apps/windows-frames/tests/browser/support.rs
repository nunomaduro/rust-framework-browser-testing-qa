pub use laravel::testing::Page;
pub use laravel::testing::prelude::*;

/// Generate one test per row, each calling `$check` with the row's arguments.
macro_rules! cases {
    ($check:path { $($name:ident: ($($argument:expr),* $(,)?),)* }) => {
        $(
            #[laravel::test]
            async fn $name(app: Application) {
                $check(app, $($argument),*).await;
            }
        )*
    };
}
pub(crate) use cases;

/// Wait, so that a later negative assertion shows something never happened.
pub async fn pause(page: Page, milliseconds: u32) -> Page {
    page.script(&format!("new Promise((resolve) => setTimeout(resolve, {milliseconds}))")).await;
    page
}

/// Run `body` inside the same-origin frame `frame`, with `doc` as the frame's document. Steps can't
/// find elements inside a frame, so this is the only way in.
pub async fn in_frame(page: Page, frame: &str, body: &str) -> Page {
    page.script(&format!("() => {{ const doc = document.getElementById({frame:?}).contentDocument; {body} }}")).await;
    page
}

/// Close the helper popup, as its own "Close me" button would, and return to the tab that opened it.
///
/// A browser command that is running when its tab closes can hang for 15 seconds, as clicking the
/// button shows in `popup::closing_with_the_button_*`. So the helper closes on a timer while the
/// test waits without sending the browser anything.
pub async fn close_helper(page: Page) -> Page {
    page.script("void setTimeout(() => window.close(), 100)").await;
    tokio::time::sleep(std::time::Duration::from_millis(400)).await;
    page.assert_path_is("/").await
}
