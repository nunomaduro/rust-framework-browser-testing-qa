pub use app::{Note, Server};
use laravel::testing::Page;
pub use laravel::testing::prelude::*;

/// Visit the notes and wait until the service worker controls the page.
pub async fn installed(app: &Application) -> Page {
    app.visit("/")
        .assert_see("Ready to work offline.")
        .assert_script("navigator.serviceWorker.controller !== null", true)
        .await
}
