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

/// Close the helper popup with its own "Close me" button, and return to the tab that opened it.
pub async fn close_helper(page: Page) -> Page {
    page.click("Close me").assert_path_is("/").await
}
