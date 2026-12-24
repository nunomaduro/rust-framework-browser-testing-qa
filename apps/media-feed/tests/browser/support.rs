use std::sync::Arc;

pub use app::{Fault, Feed, Photos};
pub use laravel::testing::Page;
pub use laravel::testing::prelude::*;

/// Give the test a feed of its own, with 30 posts of 3 comments each.
pub fn feed(app: &Application) -> Arc<Feed> {
    app.swap(Feed::default())
}

/// A feed that loads its next page only from the "Load more" button, so a test decides when.
pub fn paged_feed(app: &Application) -> Arc<Feed> {
    let feed = feed(app);
    feed.configure(|settings| settings.loads_on_scroll = false);

    feed
}

pub fn photos(app: &Application) -> Arc<Photos> {
    app.swap(Photos::default())
}

/// Count the elements at this moment. `assert_count` would wait for the number instead.
pub async fn count(page: &Page, selector: &str) -> usize {
    page.script(&format!("document.querySelectorAll({selector:?}).length")).await
}

/// Read an element's text at this moment, or nothing when the element isn't there.
pub async fn text_now(page: &Page, selector: &str) -> String {
    page.script(&format!("document.querySelector({selector:?})?.textContent.trim() ?? ''")).await
}

/// Return whether every image that matches has loaded at this moment.
pub async fn loaded(page: &Page, selector: &str) -> bool {
    page.script(&format!(
        "[...document.querySelectorAll({selector:?})].every((image) => image.complete && image.naturalWidth > 0)"
    ))
    .await
}
