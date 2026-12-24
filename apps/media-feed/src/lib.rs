//! A photo feed: posts whose photos load lazily, infinite scroll with a "Load more" button, a
//! lightbox, likes, a poller that finds new photos, comments that stream in, and analytics beacons.

use laravel::container::Inject;
use laravel::foundation::ApplicationBuilder;
use laravel::http::Streamed;
use laravel::http::middleware::SecurityHeaders;
use laravel::http::sse::EventStream;
use laravel::prelude::*;
use laravel::view::View;
use serde_json::json;

mod feed;
mod photos;
pub mod testing;

pub use feed::{Beacon, Comment, Feed, Post, Settings};
pub use photos::{Fault, Photos};

pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .with_services(|services| {
            services.instance(Feed::default());
            services.instance(Photos::default());
        })
        .with_middleware(|middleware, _| {
            // The sponsor's card shows in a frame on another subdomain, so the security headers move to
            // the `web` group, where that one route can leave them out...
            middleware.remove::<SecurityHeaders>().web(|web| {
                web.prepend(SecurityHeaders);
            });
        })
        .with_routing(|routing, _| {
            routing.web(routes).api(statistics);
        })
}

fn routes(route: &mut Router) {
    route.get("/", home);
    route.get("/explore", explore);
    route.get("/feed/posts", posts);
    route.get("/feed/pulse", pulse);
    route.get("/trending", trending);
    route.post("/beacons", beacon);

    route.get("/posts/{id}", show);
    route.post("/posts/{id}/like", like);
    route.delete("/posts/{id}/like", unlike);
    route.post("/posts/{id}/save", save);
    route.get("/posts/{id}/details", details);
    route.get("/posts/{id}/preview", preview);
    route.get("/posts/{id}/comments", comments);
    route.get("/posts/{id}/replies", replies);
    route.get("/posts/{id}/viewers", viewers);
    route.get("/posts/{id}/original", original);
    route.post("/comments/{id}/like", like_comment);

    route.get("/embeds/map/{id}", map);
    route.get("/embeds/map/{id}/directions", directions);
    route.get("/embeds/sponsor", sponsor).without_middleware::<SecurityHeaders>();

    route.get("/photos/{name}", photos::show);
    route.get("/avatars/{user}", photos::avatar);
    route.get("/brand/logo.svg", photos::logo);
    route.get("/js/{file}", script);
}

/// The statistics subdomain, which the pages call from another origin.
fn statistics(route: &mut Router) {
    route.post("/events", event);
}

async fn script(Params(file): Params<String>) -> Response {
    let source = match file.as_str() {
        "site.js" => include_str!("../resources/js/site.js"),
        "feed.js" => include_str!("../resources/js/feed.js"),
        "post.js" => include_str!("../resources/js/post.js"),
        "hd-worker.js" => include_str!("../resources/js/hd-worker.js"),
        _ => return StatusCode::NOT_FOUND.into_response(),
    };

    Response::new(source).with_header("content-type", "text/javascript")
}

async fn home(feed: Inject<Feed>) -> View {
    let (posts, next) = feed.page(None);
    let stories: Vec<_> = feed.posts().into_iter().rev().take(12).collect();

    view("feed", data! { posts, next, stories, newest => feed.newest(), settings => site(&feed) })
}

fn site(feed: &Feed) -> serde_json::Value {
    let settings = feed.settings();

    json!({
        "poll_every_ms": settings.poll_every_ms,
        "loads_on_scroll": settings.loads_on_scroll,
        "snippet": settings.snippet,
    })
}

#[laravel::query]
pub struct Range {
    before: Option<u32>,
    after: Option<u32>,
}

/// A page of posts as HTML, which the feed adds to its list.
async fn posts(feed: Inject<Feed>, Query(range): Query<Range>) -> Response {
    if feed.handle("posts").await {
        return "The feed is busy.".with_status(StatusCode::INTERNAL_SERVER_ERROR);
    }
    if feed.handle("posts-busy").await {
        return "The feed is busy.".with_status(StatusCode::SERVICE_UNAVAILABLE);
    }

    let (posts, next) = match range.after {
        Some(after) => (feed.newer(after), None),
        None => feed.page(range.before),
    };
    feed.serve("posts");

    view("posts", data! { posts })
        .with_header("x-next", next.map(|next| next.to_string()).unwrap_or_default())
        .into_response()
}

#[laravel::query]
pub struct After {
    after: u32,
}

/// What the poller asks for: how many photos are new, and how many likes each post has.
async fn pulse(feed: Inject<Feed>, Query(query): Query<After>) -> Json<serde_json::Value> {
    feed.handle("pulse").await;
    let likes: serde_json::Map<String, serde_json::Value> =
        feed.like_counts().into_iter().map(|(id, likes)| (id.to_string(), likes.into())).collect();
    feed.serve("pulse");

    Json(json!({ "fresh": feed.newer(query.after).len(), "likes": likes }))
}

/// The browser may keep the tags for a minute, so a second request within it never reaches the server.
async fn trending(feed: Inject<Feed>) -> Response {
    feed.handle("trending").await;
    feed.serve("trending");

    Json(json!(["#goldenhour", "#coast", "#alpine", "#streets"])).with_header("cache-control", "private, max-age=60")
}

#[laravel::query]
pub struct Report {
    event: String,
    post: Option<u32>,
    value: Option<u32>,
}

async fn beacon(feed: Inject<Feed>, Query(report): Query<Report>) -> StatusCode {
    feed.handle("beacons").await;
    feed.record(Beacon { event: report.event, post: report.post.unwrap_or(0), value: report.value.unwrap_or(0) });

    StatusCode::NO_CONTENT
}

#[laravel::input]
pub struct Tracked {
    name: String,
}

async fn event(feed: Inject<Feed>, request: Request) -> laravel::Result<Json<serde_json::Value>> {
    feed.handle("events").await;
    feed.track(request.parse::<Tracked>()?.name);

    Ok(Json(json!({ "ok": true })))
}

async fn show(feed: Inject<Feed>, Params(id): Params<u32>) -> laravel::Result<View> {
    let post = feed.post(id).or_abort(404)?;
    let related: Vec<_> = feed.posts().into_iter().filter(|other| other.id != id).take(10).collect();

    Ok(view("show", data! { post, related, settings => site(&feed) }))
}

async fn like(feed: Inject<Feed>, Params(id): Params<u32>) -> Response {
    change_like(&feed, id, true).await
}

async fn unlike(feed: Inject<Feed>, Params(id): Params<u32>) -> Response {
    change_like(&feed, id, false).await
}

async fn change_like(feed: &Feed, id: u32, liked: bool) -> Response {
    if feed.handle("likes").await {
        return Json(json!({ "message": "Likes are closed for this post." })).with_status(StatusCode::CONFLICT);
    }

    match feed.like(id, liked) {
        Some(likes) => {
            feed.serve(format!("like:{id}"));

            Json(json!({ "likes": likes })).into_response()
        }
        None => StatusCode::NOT_FOUND.into_response(),
    }
}

async fn save(feed: Inject<Feed>, Params(id): Params<u32>) -> StatusCode {
    feed.handle("saves").await;
    feed.save(id);

    StatusCode::NO_CONTENT
}

/// What the lightbox needs to show a post: its caption and the address of the large photo.
async fn details(feed: Inject<Feed>, Params(id): Params<u32>) -> Response {
    feed.handle("details").await;
    let Some(post) = feed.post(id) else {
        return StatusCode::NOT_FOUND.into_response();
    };
    feed.serve(format!("details:{id}"));

    Json(json!({
        "caption": post.caption,
        "author": post.author,
        "large": format!("/photos/{}?w=1200", post.photo),
        "hd": format!("/photos/{}?w=2400", post.photo),
    }))
    .into_response()
}

async fn preview(feed: Inject<Feed>, Params(id): Params<u32>) -> Json<Vec<Comment>> {
    feed.handle("preview").await;
    let comments = feed.comments(id).into_iter().take(2).collect();
    feed.serve(format!("preview:{id}"));

    Json(comments)
}

/// The comments of a post, one JSON object per line, sent as each is read from storage.
async fn comments(feed: Inject<Feed>, Params(id): Params<u32>) -> Streamed {
    let comments = feed.comments(id);
    let delay = feed.delay_of("comments");
    let cut_short = feed.handle("comments-cut").await;

    Streamed::channel(async move |sender| {
        for (index, comment) in comments.iter().enumerate() {
            if delay > 0 {
                laravel::task::sleep(laravel::time::Span::new().milliseconds(delay as i64)).await;
            }
            if cut_short && index == 2 {
                return Err(laravel::Error::msg("the comment store went away"));
            }
            sender.send(format!("{}\n", json!(comment))).await?;
        }
        feed.serve(format!("comments:{id}"));

        Ok(())
    })
    .content_type("application/x-ndjson")
}

/// A long poll: the answer comes when someone replies, which can take as long as the reader stays.
async fn replies(feed: Inject<Feed>, Params(id): Params<u32>) -> Json<Vec<Comment>> {
    let known = feed.comments(id).len();
    for _ in 0..100 {
        let comments = feed.comments(id);
        if comments.len() > known {
            return Json(comments.into_iter().skip(known).collect());
        }
        laravel::task::sleep(250.milliseconds()).await;
    }

    Json(Vec::new())
}

/// How many people are looking at a post, which the page follows for as long as it's open.
async fn viewers(Params(id): Params<u32>) -> EventStream {
    EventStream::channel(async move |sender| {
        for tick in 0_u32.. {
            sender.send(Json(json!({ "viewers": 2 + (id + tick) % 5 }))).await?;
            laravel::task::sleep(300.milliseconds()).await;
        }

        Ok(())
    })
}

async fn original(feed: Inject<Feed>, Params(id): Params<u32>) -> Response {
    let Some(post) = feed.post(id) else {
        return StatusCode::NOT_FOUND.into_response();
    };
    feed.serve(format!("original:{id}"));

    Response::new(format!("<svg xmlns=\"http://www.w3.org/2000/svg\"><title>{}</title></svg>", post.caption))
        .with_headers([
            ("content-type", "image/svg+xml".to_owned()),
            ("content-disposition", format!("attachment; filename=\"{}\"", post.photo)),
        ])
}

async fn like_comment(feed: Inject<Feed>, Params(id): Params<u32>) -> Response {
    feed.handle("comment-likes").await;

    match feed.like_comment(id) {
        Some(likes) => Json(json!({ "likes": likes })).into_response(),
        None => StatusCode::NOT_FOUND.into_response(),
    }
}

async fn explore(feed: Inject<Feed>) -> View {
    let mut posts = feed.posts();
    posts.reverse();
    let collections: Vec<_> = posts.iter().take(4).cloned().collect();
    let featured: Vec<_> = posts.iter().take(3).map(|post| post.photo.clone()).collect();

    view("explore", data! { posts, collections, featured, settings => site(&feed) })
}

async fn map(feed: Inject<Feed>, Params(id): Params<u32>) -> View {
    feed.handle("map").await;

    view("map", data! { id })
}

async fn directions(feed: Inject<Feed>, Params(id): Params<u32>) -> Json<serde_json::Value> {
    feed.handle("directions").await;
    feed.serve(format!("directions:{id}"));

    Json(json!({ "minutes": 10 + id % 7 }))
}

async fn sponsor() -> View {
    view("sponsor", ())
}
