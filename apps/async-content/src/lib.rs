//! Content that arrives late: slow pages and redirects from the server, data fetched after the
//! page loads, polling, server-sent events, timers, a debounced search, and a request that fails
//! once before a retry succeeds. Every delay stays under the browser tests' 5-second wait.

use laravel::foundation::ApplicationBuilder;
use laravel::http::sse::EventStream;
use laravel::prelude::*;
use laravel::view::View;
use serde_json::json;

pub mod testing;

pub fn configure() -> ApplicationBuilder {
    Application::configure().with_routing(|routing, _| {
        routing.web(routes);
    })
}

fn routes(route: &mut Router) {
    route.get("/", || async { view("home", data! {}) });
    route.get("/slow", slow);
    route.post("/slow-save", slow_save);
    route.get("/saved", || async { view("saved", data! {}) });
    route.get("/feed", || async { view("feed", data! {}) });
    route.get("/api/items", items);
    route.get("/poll", || async { view("poll", data! {}) });
    route.get("/api/job", job);
    route.get("/stream", || async { view("stream", data! {}) });
    route.get("/api/stream", stream);
    route.get("/timers", || async { view("timers", data! {}) });
    route.get("/search", || async { view("search", data! {}) });
    route.get("/api/search", search);
    route.get("/flaky", || async { view("flaky", data! {}) });
    route.get("/api/flaky", flaky);
    route.post("/api/sign", sign);
}

/// The longest delay a request may ask for, in milliseconds.
const MAX_DELAY: u64 = 4000;

async fn pause(ms: u64) {
    laravel::task::sleep((ms.min(MAX_DELAY) as i64).milliseconds()).await;
}

#[laravel::query]
pub struct Delay {
    ms: Option<u64>,
}

/// A page the server takes `ms` milliseconds to render.
async fn slow(Query(delay): Query<Delay>) -> View {
    let ms = delay.ms.unwrap_or(1000).min(MAX_DELAY);
    pause(ms).await;
    view("slow", data! { ms })
}

#[laravel::input]
#[validate(anyone)]
pub struct Save {
    #[validate(required, max_length(30))]
    title: String,
}

/// Saves after a pause, then redirects after another.
async fn slow_save(session: Session, Valid(save): Valid<Save>) -> Redirect {
    pause(800).await;
    session.put("title", &save.title);
    Redirect::to("/saved").with("status", format!("Saved {}.", save.title))
}

#[laravel::query]
pub struct Page {
    page: Option<u32>,
    ms: Option<u64>,
}

/// Three pages of five items, each after a delay.
async fn items(Query(page): Query<Page>) -> Json<serde_json::Value> {
    let number = page.page.unwrap_or(1).clamp(1, 3);
    pause(page.ms.unwrap_or(400)).await;
    let items: Vec<String> = (1..=5).map(|i| format!("Item {}", (number - 1) * 5 + i)).collect();
    Json(json!({ "items": items, "more": number < 3 }))
}

/// A job that moves 25% further each time it's asked about, kept in the session per visitor.
async fn job(session: Session) -> Json<serde_json::Value> {
    let percent = (session.get::<u32>("job").unwrap_or(0) + 25).min(100);
    session.put("job", percent);
    Json(json!({ "percent": percent, "done": percent == 100 }))
}

#[laravel::query]
pub struct Count {
    count: Option<u32>,
}

/// Sends `count` events, 150 milliseconds apart.
async fn stream(Query(count): Query<Count>) -> EventStream {
    let count = count.count.unwrap_or(5).min(20);
    EventStream::channel(async move |sender| {
        for n in 1..=count {
            sender.send(Json(json!({ "n": n, "text": format!("Update {n}") }))).await?;
            pause(150).await;
        }
        Ok(())
    })
}

const FRUIT: [&str; 12] = [
    "Apple", "Apricot", "Banana", "Blueberry", "Cherry", "Grape", "Kiwi", "Lemon", "Lime", "Mango", "Melon", "Peach",
];

#[laravel::query]
pub struct Search {
    q: Option<String>,
}

/// A slow search: shorter queries take longer, so an older, slower answer can arrive last.
async fn search(Query(search): Query<Search>) -> Json<serde_json::Value> {
    let q = search.q.unwrap_or_default().to_lowercase();
    pause(match q.len() {
        0 | 1 => 900,
        2 => 500,
        _ => 200,
    })
    .await;
    let found: Vec<&str> = FRUIT.iter().copied().filter(|fruit| fruit.to_lowercase().starts_with(&q)).collect();
    Json(json!({ "q": q, "found": found }))
}

/// Fails the first request of each visitor, then answers.
async fn flaky(session: Session) -> Response {
    let tries = session.get::<u32>("tries").unwrap_or(0) + 1;
    session.put("tries", tries);
    pause(300).await;
    if tries == 1 {
        return (StatusCode::SERVICE_UNAVAILABLE, Json(json!({ "error": "Try again" }))).into_response();
    }
    Json(json!({ "message": format!("Loaded on try {tries}") })).into_response()
}

/// A slow signature over `fetch`, which the page follows to the saved page.
async fn sign(session: Session) -> Json<serde_json::Value> {
    pause(500).await;
    session.put("title", "Signed");
    Json(json!({ "next": "/saved" }))
}
