//! Pages that reach past the one tab a test drives: links that open new tabs, a popup that talks to
//! its opener, iframes of the same and another origin, a sandboxed frame, and `postMessage`.

use laravel::foundation::ApplicationBuilder;
use laravel::http::middleware::SecurityHeaders;
use laravel::prelude::*;
use laravel::view::View;

pub mod testing;

pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .with_middleware(|middleware, _| {
            // The widget may show in another site's frame, so the security headers move to the `web` group,
            // where its route can leave them out...
            middleware.remove::<SecurityHeaders>().web(|web| {
                web.prepend(SecurityHeaders);
            });
        })
        .with_routing(|routing, _| {
            routing.web(routes);
        })
}

fn routes(route: &mut Router) {
    route.get("/", || async { view("home", ()) });
    route.get("/articles/{id}", article);
    route.get("/visits", visits);
    route.get("/popup", || async { view("popup", ()) });
    route.get("/frames", frames);
    route
        .get("/widget", || async { view("widget", ()) })
        .without_middleware::<SecurityHeaders>();
    route.get("/widget/locked", || async { view("widget", ()) });
}

/// Counts this session's visits, so a test can tell whether two tabs share a session.
async fn visits(session: Session) -> String {
    let visits = session.get::<u32>("visits").unwrap_or(0) + 1;
    session.put("visits", visits);

    format!("Visits in this session: {visits}")
}

async fn article(Params(id): Params<u32>) -> View {
    view("article", data! { id })
}

/// The frames page, whose second widget comes from another origin: `localhost` instead of
/// `127.0.0.1`, on the same port.
async fn frames(request: Request) -> View {
    let host = request.header("host").unwrap_or("127.0.0.1").to_owned();
    let other = if host.starts_with("127.0.0.1") {
        host.replacen("127.0.0.1", "localhost", 1)
    } else {
        host.replacen("localhost", "127.0.0.1", 1)
    };

    view("frames", data! { other_origin => format!("http://{other}") })
}
