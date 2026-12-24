//! Beacon's developer portal: a status page, short links, an API explorer, a changelog, legal
//! documents, a release podcast, and a contact page. Its routes answer in every way HTTP allows:
//! without a body, with redirects of each kind, with documents that aren't HTML, in pieces, from
//! the cache, and with errors.

use std::collections::HashMap;
use std::sync::{Mutex, MutexGuard, PoisonError};

use laravel::container::Inject;
use laravel::foundation::ApplicationBuilder;
use laravel::http::middleware::{CacheHeaders, LimitBody, Throttle};
use laravel::http::{Next, middleware};
use laravel::prelude::*;

mod caching;
mod contact;
mod documents;
mod inspect;
mod links;
mod status;
pub mod testing;

pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .with_services(|services| {
            services.instance(Portal::default());
        })
        .with_middleware(|middleware, _| {
            middleware.web(|web| {
                web.append(record);
            });
        })
        .with_routing(|routing, _| {
            routing.web(routes);
        })
}

fn routes(route: &mut Router) {
    route.get("/", status::show);
    route.get("/ping", status::ping);
    route.get("/ping/reset", || async { StatusCode::RESET_CONTENT });
    route.post("/acknowledge", status::acknowledge);
    route.post("/acknowledge/reset", || async { StatusCode::RESET_CONTENT });
    route.get("/status.csv", status::export);
    route.get("/reports/print", || async { view("print", ()) });
    route.get("/reports/uptime", status::uptime);
    route.get("/reports/live", status::live);
    route.get("/reports/stuck", status::stuck);
    route.get("/reports/ledger", status::ledger);
    route.get("/admin", status::admin);
    route.get("/keys", status::keys);
    route.post("/keys", status::rotate);
    route.post("/session/end", status::end_session);

    route.get("/links", || async { view("links", ()) });
    route.any("/go/{status}", links::go);
    route.get("/hop/{left}", links::hop);
    route.get("/loop", || async { Redirect::to("/loop") });
    route.get("/to/{place}", links::to);
    route.get("/moved/header", links::moved_by_header);
    route.get("/moved/meta", links::moved_by_meta);
    route.get("/moved/script", links::moved_by_script);
    route.any("/landing", links::landing);

    route.get("/explorer", || async { view("explorer", ()) });
    route.get("/api/v1/status.json", documents::json);
    route.get("/api/v1/status.txt", documents::text);
    route.get("/api/v1/incidents.csv", documents::csv);
    route.get("/api/v1/status.xml", documents::xml);
    route.get("/api/v1/events.json", documents::events);
    route.get("/api/v1/empty", || async { "" });
    route
        .get("/api/v1/quota", documents::quota)
        .middleware(Throttle::per_minute(3).bucket("quota"));
    route.get("/api/v1/slow", inspect::slow);
    route.get("/api/v1/ticks", inspect::ticks);
    route.get("/changelog.rss", documents::rss);
    route.get("/logo.svg", documents::svg);
    route.get("/logo.png", documents::png);
    route.get("/embed/badge.xhtml", documents::xhtml);
    route.get("/embed/snippet", documents::snippet);
    route.get("/embed/widget", || async { view("widget", ()) });
    route.get("/embed/widget.js", documents::widget_script);
    route.get("/legal/{document}", documents::legal);

    route
        .get("/changelog", caching::changelog)
        .middleware(CacheHeaders::new().private().no_cache().etag());
    route
        .get("/pricing", caching::pricing)
        .middleware(CacheHeaders::new().private().max_age(10.minutes()));
    route
        .get("/pricing/live", caching::live_pricing)
        .middleware(CacheHeaders::new().no_store());
    route.get("/pricing/archive", caching::archived_pricing);
    route.get("/preferences", caching::preferences);
    route.post("/preferences", caching::save_preferences);
    route.get("/podcast", || async { view("podcast", ()) });
    route.get("/podcast/episode-12.wav", caching::episode);

    route.get("/contact", contact::show);
    route.post("/contact", contact::send);

    route.get("/inspect", inspect::show);
    route
        .any("/inspect/echo", inspect::echo)
        .middleware(LimitBody::megabytes(8));
}

/// One request, as the application saw it, and the status it answered with.
#[derive(Debug, Clone)]
pub struct Seen {
    pub method: String,
    pub path: String,
    pub query: String,
    pub version: String,
    pub address: String,
    pub headers: HashMap<String, String>,
    pub status: u16,
}

impl Seen {
    pub fn header(&self, name: &str) -> Option<&str> {
        self.headers.get(name).map(String::as_str)
    }
}

/// A message from the contact form.
#[derive(Debug, Clone)]
pub struct Message {
    pub email: String,
    pub topic: String,
    pub body: String,
}

/// What the portal keeps in memory.
#[derive(Debug, Default)]
pub struct State {
    pub seen: Vec<Seen>,
    pub maintenance: bool,
    /// The health check of the EU region, which another server answers.
    pub upstream: Option<String>,
    pub acknowledged: u32,
    pub messages: Vec<Message>,
    pub slow: u32,
    pub most_slow_at_once: u32,
}

#[derive(Debug, Default)]
pub struct Portal(Mutex<State>);

impl Portal {
    pub fn state(&self) -> MutexGuard<'_, State> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// The requests for `path`, in the order they arrived.
    pub fn seen(&self, path: &str) -> Vec<Seen> {
        self.state()
            .seen
            .iter()
            .filter(|seen| seen.path == path)
            .cloned()
            .collect()
    }

    /// The statuses of the answers for `path`.
    pub fn statuses(&self, path: &str) -> Vec<u16> {
        self.seen(path).iter().map(|seen| seen.status).collect()
    }
}

/// Keep what each request looked like, and answer `503` to all of them during maintenance.
#[middleware]
async fn record(portal: Inject<Portal>, request: Request, next: Next) -> laravel::Result<Response> {
    let address = request.ip().to_string();
    // The version is on the `http` request only...
    let request = request.into_http();
    let version = format!("{:?}", request.version());
    let request = Request::from_http(request);

    let mut seen = Seen {
        method: request.method().to_string(),
        path: request.path().to_owned(),
        query: request.uri().query().unwrap_or_default().to_owned(),
        version,
        address,
        headers: request
            .headers()
            .iter()
            .map(|(name, value)| (name.to_string(), value.to_str().unwrap_or("(not text)").to_owned()))
            .collect(),
        status: 0,
    };

    if portal.state().maintenance {
        seen.status = 503;
        portal.state().seen.push(seen);

        return Err(laravel::abort_with(503, "Beacon is down for maintenance.").with_header("retry-after", "120"));
    }

    let response = next.run(request).await;
    seen.status = response.status().as_u16();
    portal.state().seen.push(seen);

    Ok(response)
}
