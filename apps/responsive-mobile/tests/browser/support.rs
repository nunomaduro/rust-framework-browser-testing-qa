use std::sync::Arc;

pub use app::Downloads;
pub use laravel::testing::prelude::*;

pub const PHONE: (u32, u32) = (375, 667);
pub const TABLET: (u32, u32) = (800, 1000);
pub const DESKTOP: (u32, u32) = (1280, 800);

/// The test's record of the images the browser asks for.
pub fn downloads(app: &Application) -> Arc<Downloads> {
    app.swap(Downloads::default())
}

/// A script for the file name of the image that `selector` shows, once it has loaded.
pub fn shown_image(selector: &str) -> String {
    format!(
        "new Promise((resolve) => {{ const image = document.querySelector('{selector}'); \
         const done = () => resolve(image.currentSrc.split('/').pop()); \
         image.complete ? done() : image.addEventListener('load', done, {{ once: true }}); }})"
    )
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
