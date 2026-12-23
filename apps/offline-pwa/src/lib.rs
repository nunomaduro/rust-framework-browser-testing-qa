//! Field notes that work offline: a service worker that caches the pages, an offline page, notes kept
//! in IndexedDB until the server is back, and a prompt when a new version of the app is ready.

use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::{Mutex, MutexGuard, PoisonError};

use laravel::container::Inject;
use laravel::foundation::ApplicationBuilder;
use laravel::http::{Next, middleware};
use laravel::prelude::*;
use laravel::view::View;
use serde::Serialize;
use serde_json::{Value, json};

pub mod testing;

const WORKER: &str = include_str!("../resources/js/worker.js");
const APP: &str = include_str!("../resources/js/app.js");

pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .with_services(|services| {
            services.instance(Server::default());
        })
        .with_routing(|routing, _| {
            routing.web(routes);
        })
}

fn routes(route: &mut Router) {
    route.middleware(reachable).group(|route| {
        route.get("/", || async { view("notes", ()) });
        route.get("/about", about);
        route.get("/gallery", || async { view("gallery", ()) });
        route.get("/offline", || async { view("offline", ()) });
        route.get("/app.js", || async { script(APP.to_owned()) });
        route.get("/worker.js", worker);
        route.get("/api/notes", notes);
        route.post("/api/notes", store);
    });
}

/// What the test controls as the server: whether the browser can reach it, and its version.
#[derive(Debug)]
pub struct Server {
    is_unreachable: AtomicBool,
    version: AtomicU32,
    notes: Mutex<Vec<Note>>,
}

impl Default for Server {
    fn default() -> Self {
        Self {
            is_unreachable: AtomicBool::new(false),
            version: AtomicU32::new(1),
            notes: Mutex::default(),
        }
    }
}

impl Server {
    pub fn go_down(&self) {
        self.is_unreachable.store(true, Ordering::SeqCst);
    }

    pub fn come_back(&self) {
        self.is_unreachable.store(false, Ordering::SeqCst);
    }

    pub fn release(&self, version: u32) {
        self.version.store(version, Ordering::SeqCst);
    }

    pub fn notes(&self) -> MutexGuard<'_, Vec<Note>> {
        self.notes.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

/// A note, with the ID that the browser gave it, so one that is sent twice is stored once.
#[laravel::input]
#[validate(anyone)]
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Note {
    #[validate(required)]
    pub id: String,
    #[validate(required, max_length(200))]
    pub text: String,
}

/// Answer as a gateway does when it can't reach the server, which the worker treats as offline.
#[middleware]
async fn reachable(server: Inject<Server>, request: Request, next: Next) -> Response {
    if server.is_unreachable.load(Ordering::SeqCst) {
        return "The server can't be reached.".into_response().with_status(503);
    }

    next.run(request).await
}

fn script(source: String) -> Response {
    Response::new(source)
        .with_header("content-type", "text/javascript")
        .with_header("cache-control", "no-cache")
}

async fn worker(server: Inject<Server>) -> Response {
    let version = server.version.load(Ordering::SeqCst);

    script(format!("const VERSION = {version};\n{WORKER}"))
}

async fn about(server: Inject<Server>) -> View {
    view("about", data! { version => server.version.load(Ordering::SeqCst) })
}

async fn notes(server: Inject<Server>) -> Json<Value> {
    Json(json!({ "notes": *server.notes() }))
}

async fn store(server: Inject<Server>, Valid(note): Valid<Note>) -> Json<Value> {
    let mut notes = server.notes();
    if !notes.contains(&note) {
        notes.push(note);
    }

    Json(json!({ "stored": true }))
}
