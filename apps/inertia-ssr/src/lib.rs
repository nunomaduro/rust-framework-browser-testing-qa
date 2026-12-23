//! Recipes whose Inertia and React pages a Node server renders first: pages that hydrate, late or
//! wrongly, pages that only the browser can render, and an account whose history is encrypted.

use ::inertia::ssr::HttpGateway;
use laravel::foundation::ApplicationBuilder;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

pub mod testing;

/// The application, whose pages the server at `ssr_url` renders.
pub fn configure(ssr_url: &str) -> ApplicationBuilder {
    let ssr_url = ssr_url.to_owned();

    Application::configure()
        .with_middleware(move |middleware, _| {
            middleware.web(|web| {
                web.append(inertia::middleware(HandleInertiaRequests { ssr_url }));
            });
        })
        .with_routing(|routing, _| {
            routing.web(routes);
        })
}

fn routes(route: &mut Router) {
    route.get("/", recipes);
    route.get("/kitchen", || async { inertia::render("Kitchen", props! {}) });
    route.get("/clock", || async { inertia::render("Clock", props! {}) });
    route.get("/login", || async { inertia::render("Login", props! {}) });
    route.post("/login", login);
    route.get("/account", account);
    route.post("/logout", logout);
}

pub struct HandleInertiaRequests {
    ssr_url: String,
}

impl inertia::Middleware for HandleInertiaRequests {
    fn configure(&self, config: inertia::Config) -> inertia::Config {
        config.ssr(HttpGateway::new().url(&self.ssr_url))
    }
}

async fn recipes() -> Page {
    inertia::render("Recipes", props! { recipes => ["Apple pie", "Lentil soup", "Onion soup"] })
}

async fn login(session: Session) -> Redirect {
    session.put("name", "Ada");

    Redirect::to("/account")
}

async fn account(session: Session) -> Response {
    match session.get::<String>("name") {
        Some(name) => inertia::render("Account", props! { secret => format!("{name}'s secret sauce") })
            .encrypt_history(true)
            .into_response(),
        None => Redirect::to("/login").into_response(),
    }
}

async fn logout(session: Session) -> laravel::Result<Redirect> {
    session.forget("name");
    inertia::clear_history()?;

    Ok(Redirect::to("/login"))
}
