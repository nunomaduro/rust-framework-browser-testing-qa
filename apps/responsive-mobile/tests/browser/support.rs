use std::sync::Arc;

pub use app::Downloads;
pub use laravel::testing::Page;
pub use laravel::testing::prelude::*;

pub const PHONE: (u32, u32) = (375, 667);
pub const TABLET: (u32, u32) = (800, 1000);
pub const DESKTOP: (u32, u32) = (1280, 800);

/// The test's record of the images the browser asks for.
pub fn downloads(app: &Application) -> Arc<Downloads> {
    app.swap(Downloads::default())
}

/// Open `url` in a window of `size` from the start, so the page never loads at another size.
/// The browser starts on a page without images, is resized there, then goes to `url`.
pub async fn open_at(app: &Application, (width, height): (u32, u32), url: &str) -> Page {
    app.visit("/blank").await.resize(width, height).navigate(url).assert_present("#layout-mode").await
}

/// The file name of the image that `selector` shows, once it has loaded.
pub async fn shown_image(page: &Page, selector: &str) -> String {
    let script = format!(
        "new Promise((resolve) => {{ const image = document.querySelector('{selector}'); \
         const done = () => resolve(image.currentSrc.split('/').pop()); \
         image.complete ? done() : image.addEventListener('load', done, {{ once: true }}); }})"
    );
    page.script(&script).await.as_str().unwrap().to_owned()
}

/// Read a value from the page's script.
pub async fn read(page: &Page, script: &str) -> serde_json::Value {
    page.script(script).await
}

/// Wait, so that something that would change later has had the time to.
pub async fn pause(page: Page, milliseconds: u64) -> Page {
    tokio::time::sleep(std::time::Duration::from_millis(milliseconds)).await;
    page
}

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
