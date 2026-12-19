//! A cookbook whose forms work as plain HTML and get better with JavaScript: search that updates
//! as you type, "Load more" that appends, likes and bookmarks that show at once and roll back when
//! the server fails, and comments added and deleted without a reload. Without JavaScript the same
//! forms post, redirect, and flash.
//!
//! The browser can't turn JavaScript off, so a `js=off` cookie makes the pages leave their scripts
//! out, which is what a browser without JavaScript would run.

use laravel::container::Inject;
use laravel::foundation::ApplicationBuilder;
use laravel::prelude::*;
use laravel::validation::ValidRequest;
use laravel::view::View;
use serde::Serialize;
use serde_json::json;

pub use crate::kitchen::{Kitchen, PER_PAGE, Refused};

pub mod kitchen;
pub mod testing;

pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .with_services(|services| {
            services.instance(Kitchen::default());
        })
        .with_routing(|routing, _| {
            routing.web(routes);
        })
}

fn routes(route: &mut Router) {
    route.get("/", index);
    route.get("/recipes/{id}", show);
    route.post("/recipes/{id}/like", like);
    route.post("/recipes/{id}/save", save);
    route.post("/recipes/{id}/comments", comment);
    route.post("/recipes/{recipe}/comments/{id}/delete", delete_comment);
}

/// Whether the page should carry its scripts.
fn enhanced(request: &Request) -> bool {
    request.cookie("js").as_deref() != Some("off")
}

const BUSY: &str = "The kitchen is busy. Nothing changed, so try again.";

#[laravel::query]
pub struct Search {
    q: Option<String>,
    page: Option<usize>,
}

#[derive(Serialize)]
struct Listing {
    recipes: Vec<kitchen::Recipe>,
    total: usize,
    next: Option<usize>,
    next_url: Option<String>,
    q: String,
    js: bool,
}

/// The recipe list. A script asking for `X-Fragment: results` gets only the list's items and the
/// next page's link, to put in the page it has.
async fn index(kitchen: Inject<Kitchen>, Query(search): Query<Search>, request: Request) -> Response {
    let q = search.q.unwrap_or_default();
    let found = kitchen.search(&q);
    let total = found.len();
    let page = search.page.unwrap_or(1).max(1);
    let recipes: Vec<_> = found.into_iter().skip((page - 1) * PER_PAGE).take(PER_PAGE).collect();
    let next = (page * PER_PAGE < total).then_some(page + 1);
    let next_url = next.map(|next| if q.is_empty() { format!("/?page={next}") } else { format!("/?q={}&page={next}", encode(&q)) });
    let data = Listing { recipes, total, next, next_url, q, js: enhanced(&request) };

    if request.header("x-fragment") == Some("results") {
        view("results", data).into_response()
    } else {
        view("index", data).into_response()
    }
}

/// Percent-encode a query value.
fn encode(value: &str) -> String {
    value
        .bytes()
        .map(|byte| if byte.is_ascii_alphanumeric() || b"-_.~".contains(&byte) { (byte as char).to_string() } else { format!("%{byte:02X}") })
        .collect()
}

async fn show(kitchen: Inject<Kitchen>, Params(id): Params<u64>, request: Request) -> laravel::Result<View> {
    let recipe = kitchen.recipe(id).or_abort(404)?;
    let comments = kitchen.comments(id);

    Ok(view("recipe", data! { recipe, comments, js => enhanced(&request) }))
}

/// Answer a change: JSON for a script, a redirect back with a flash for a plain form.
fn answer(request: &Request, outcome: Result<serde_json::Value, Refused>, done: &str) -> laravel::Result<Response> {
    match outcome {
        Err(Refused::NotFound) => Err(laravel::abort(404)),
        Err(Refused::Busy) if request.wants_json() => {
            Ok((StatusCode::SERVICE_UNAVAILABLE, Json(json!({ "message": BUSY }))).into_response())
        }
        // Keep what was typed, as the script does when it leaves the form alone...
        Err(Refused::Busy) => Ok(Redirect::back().with("error", BUSY).with_input(request).into_response()),
        Ok(body) if request.wants_json() => Ok(Json(body).into_response()),
        Ok(_) => Ok(Redirect::back().with("status", done).into_response()),
    }
}

async fn like(kitchen: Inject<Kitchen>, Params(id): Params<u64>, request: Request) -> laravel::Result<Response> {
    let outcome = match kitchen.ready().await {
        Ok(()) => kitchen.like(id).map(|recipe| json!({ "likes": recipe.likes })),
        Err(refused) => Err(refused),
    };
    let title = kitchen.recipe(id).map(|recipe| recipe.title).unwrap_or_default();

    answer(&request, outcome, &format!("You liked {title}."))
}

async fn save(kitchen: Inject<Kitchen>, Params(id): Params<u64>, request: Request) -> laravel::Result<Response> {
    let outcome = match kitchen.ready().await {
        Ok(()) => kitchen.toggle_saved(id).map(|recipe| json!({ "saved": recipe.saved })),
        Err(refused) => Err(refused),
    };
    let saved = kitchen.recipe(id).is_some_and(|recipe| recipe.saved);

    answer(&request, outcome, if saved { "Saved to your cookbook." } else { "Removed from your cookbook." })
}

#[laravel::input]
#[validate(anyone)]
pub struct NewComment {
    #[validate(required, max_length(30))]
    author: String,
    #[validate(required, min_length(3), max_length(500))]
    body: String,
}

/// A new comment. A script gets the comment rendered by the same template the page uses, so
/// both ways show it alike.
async fn comment(kitchen: Inject<Kitchen>, Params(id): Params<u64>, form: ValidRequest<NewComment>) -> laravel::Result<Response> {
    let (form, request) = form.into_parts();
    let outcome = match kitchen.ready().await {
        Ok(()) => kitchen.comment(id, form.author.trim(), form.body.trim()),
        Err(refused) => Err(refused),
    };
    let outcome = match outcome {
        Ok(comment) => {
            let html = view("comment", data! { comment, recipe => data! { id }, js => true }).render()?.into_string();
            Ok(json!({ "html": html, "count": kitchen.comments(id).len() }))
        }
        Err(refused) => Err(refused),
    };

    answer(&request, outcome, "Thanks for your comment.")
}

async fn delete_comment(kitchen: Inject<Kitchen>, Params((recipe, id)): Params<(u64, u64)>, request: Request) -> laravel::Result<Response> {
    let outcome = match kitchen.ready().await {
        Ok(()) => kitchen.delete_comment(recipe, id).map(|()| json!({ "count": kitchen.comments(recipe).len() })),
        Err(refused) => Err(refused),
    };

    answer(&request, outcome, "Comment deleted.")
}
