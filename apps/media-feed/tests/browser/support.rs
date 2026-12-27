use std::sync::Arc;

pub use app::{Fault, Feed, Photos};
pub use laravel::testing::Page;
pub use laravel::testing::prelude::*;

/// A feed that loads its next page only from the "Load more" button, so a test decides when.
pub fn paged_feed(app: &Application) -> Arc<Feed> {
    let feed = app.swap(Feed::default());
    feed.configure(|settings| settings.loads_on_scroll = false);

    feed
}

/// Return whether every image that matches has loaded at this moment.
pub async fn loaded(page: &Page, selector: &str) -> bool {
    page.script(&format!(
        "[...document.querySelectorAll({selector:?})].every((image) => image.complete && image.naturalWidth > 0)"
    ))
    .await
}
