//! Articles in a rich text editor: a toolbar and shortcuts, mentions, paste, copy buttons, and
//! warnings before unsaved changes are lost.

use std::sync::{Mutex, MutexGuard, PoisonError};

use laravel::container::Inject;
use laravel::foundation::ApplicationBuilder;
use laravel::prelude::*;
use laravel::view::View;
use serde_json::{Value, json};

pub mod testing;

pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .with_services(|services| {
            services.instance(Article::default());
        })
        .with_routing(|routing, _| {
            routing.web(routes);
        })
}

fn routes(route: &mut Router) {
    route.get("/", show);
    route.get("/edit", edit);
    route.put("/article", save);
    route.get("/people", people);
    route.get("/framed", || async { view("framed", ()) });
    route.get("/editor.js", || async { script(include_str!("../resources/js/editor.js")) });
}

/// The article that a test writes, as text where `**` marks bold, `_` italics, and `@[Name]` a mention.
#[derive(Debug)]
pub struct Article(Mutex<String>);

impl Default for Article {
    fn default() -> Self {
        Self::new("Hello **world**.")
    }
}

impl Article {
    pub fn new(body: &str) -> Self {
        Self(Mutex::new(body.to_owned()))
    }

    pub fn body(&self) -> String {
        self.lock().clone()
    }

    fn lock(&self) -> MutexGuard<'_, String> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

async fn show(article: Inject<Article>) -> View {
    view("show", data! { body => article.body() })
}

async fn edit(article: Inject<Article>) -> View {
    view("edit", data! { body => article.body() })
}

#[laravel::input]
#[validate(anyone)]
pub struct Save {
    #[validate(max_length(5000))]
    body: String,
}

async fn save(article: Inject<Article>, Valid(form): Valid<Save>) -> Json<Value> {
    *article.lock() = form.body;

    Json(json!({ "saved": true }))
}

#[laravel::query]
pub struct Search {
    #[default]
    q: String,
}

async fn people(Query(search): Query<Search>) -> Json<Vec<&'static str>> {
    let found = ["Ada Lovelace", "Alan Turing", "Grace Hopper"]
        .into_iter()
        .filter(|name| name.to_lowercase().starts_with(&search.q.to_lowercase()));

    Json(found.collect())
}

fn script(source: &'static str) -> Response {
    Response::new(source).with_header("content-type", "text/javascript")
}
