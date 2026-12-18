//! A preferences site built on cookies, plus pages that write to the console and throw. The
//! cookies cover encrypted ones, ones scripts read and write, a cookie limited to a path, and
//! deleting them; the console pages check what the browser tests see and that nothing leaks
//! from one test to the next.

use laravel::cookie::{Cookie, EncryptCookies};
use laravel::foundation::ApplicationBuilder;
use laravel::prelude::*;
use laravel::view::View;

pub mod testing;

/// Cookies that scripts read or write, so they're sent as plain text.
pub const PLAIN_COOKIES: [&str; 2] = ["theme", "tab"];

pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .with_middleware(|middleware, _| {
            middleware.replace(EncryptCookies::except(PLAIN_COOKIES));
        })
        .with_routing(|routing, _| {
            routing.web(routes);
        })
}

fn routes(route: &mut Router) {
    route.get("/", home);
    route.post("/theme", theme);
    route.post("/language", language);
    route.post("/consent", consent);
    route.post("/forget", forget);
    route.get("/admin", admin);
    route.post("/admin/pin", pin);
    route.get("/isolation", isolation);
    route.get("/console/{page}", console);
}

const THEMES: [&str; 3] = ["light", "dark", "contrast"];

/// The greeting for each language the site speaks.
const GREETINGS: [(&str, &str); 3] = [("en", "Hello"), ("pt", "Olá"), ("fr", "Bonjour")];

async fn home(request: Request) -> Response {
    let theme = request.cookie("theme").filter(|theme| THEMES.contains(&theme.as_str())).unwrap_or_else(|| "light".to_owned());
    let language = request.cookie("lang").unwrap_or_else(|| "en".to_owned());
    let greeting = GREETINGS.iter().find(|(code, _)| *code == language).map_or("Hello", |(_, greeting)| greeting);
    let consent = request.cookie("consent").is_some();
    let tab = request.cookie("tab").unwrap_or_default();
    let pinned = request.cookie("pinned").is_some();
    // An encrypted counter of the visitor's visits to the home page...
    let visits = request.cookie("visits").and_then(|visits| visits.parse::<u32>().ok()).unwrap_or(0) + 1;

    view("home", data! { theme, themes => THEMES, language, greeting, consent, tab, pinned, visits })
        .with_cookie(("visits", visits.to_string()))
        .into_response()
}

#[laravel::input]
#[validate(anyone)]
pub struct Theme {
    #[validate(required, one_of(["light", "dark", "contrast"]))]
    theme: String,
}

/// Scripts read the theme, so its cookie isn't encrypted or `HttpOnly`.
async fn theme(Valid(form): Valid<Theme>) -> Redirect {
    Redirect::to("/").with_cookie(Cookie::new("theme", form.theme).http_only(false).forever())
}

#[laravel::input]
#[validate(anyone)]
pub struct Language {
    #[validate(required, one_of(["en", "pt", "fr"]))]
    lang: String,
}

async fn language(Valid(form): Valid<Language>) -> Redirect {
    Redirect::to("/").with_cookie(("lang", form.lang))
}

async fn consent() -> Redirect {
    Redirect::to("/").with_cookie(Cookie::new("consent", "accepted").forever())
}

async fn forget() -> Redirect {
    Redirect::to("/")
        .without_cookie("theme")
        .without_cookie("lang")
        .without_cookie("consent")
        .without_cookie("visits")
        .without_cookie("tab")
        .with("status", "Your preferences were forgotten.")
}

async fn admin(request: Request) -> View {
    let pinned = request.cookie("pinned").is_some();
    view("admin", data! { pinned })
}

/// The pin's cookie only goes to `/admin` pages.
async fn pin() -> Redirect {
    Redirect::to("/admin").with_cookie(Cookie::new("pinned", "yes").path("/admin"))
}

/// Shows every kind of state a test could leave behind, so a test can check that it starts
/// clean: cookies, the session, and (from the page's script) web storage.
async fn isolation(session: Session, request: Request) -> View {
    let views = session.get::<u32>("views").unwrap_or(0) + 1;
    session.put("views", views);
    let theme = request.cookie("theme").unwrap_or_else(|| "none".to_owned());

    view("isolation", data! { views, theme })
}

/// Pages that use the console: they log, warn, report errors, or throw, at once or later.
async fn console(Params(page): Params<String>) -> laravel::Result<View> {
    const PAGES: [&str; 9] = ["clean", "log", "warn", "error", "throw", "reject", "later", "click", "info"];
    if !PAGES.contains(&page.as_str()) {
        laravel::abort!(404);
    }
    Ok(view("console", data! { page }))
}
