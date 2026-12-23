use std::sync::Arc;

pub use app::Article;
pub use laravel::testing::prelude::*;

/// Give the application an article, which the test reads as the server has it.
pub fn article(app: &Application, body: &str) -> Arc<Article> {
    app.swap(Article::new(body))
}
