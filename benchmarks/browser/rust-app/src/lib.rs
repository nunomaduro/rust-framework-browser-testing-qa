//! The same pages as ../php-app/routes/web.php.

use std::collections::HashMap;

use laravel::axum::Form;
use laravel::axum::response::Html;
use laravel::cookie::EncryptCookies;
use laravel::foundation::ApplicationBuilder;
use laravel::http::Request;
use laravel::routing::{Params, Router};
use laravel::session::csrf_token;

pub mod testing;

pub fn configure() -> ApplicationBuilder {
    laravel::Application::configure()
        // The page script sets `leftover` in plain text, so /clean reads it as the PHP app does.
        .with_middleware(|middleware, _| {
            middleware.replace(EncryptCookies::except(["leftover"]));
        })
        .with_routing(|routing, _| {
            routing.web(routes);
        })
}

fn routes(route: &mut Router) {
    route.get("/", || async {
        Html("<!doctype html><title>Home</title><h1>Welcome</h1><p>Benchmark home</p>")
    });
    route.get("/form", form);
    route.post("/form", received);
    route.get("/nav/{n}", nav);
    route.get("/delayed", || async {
        Html(
            r#"<!doctype html><title>Delayed</title>
<div id="target">Waiting</div>
<script>setTimeout(() => { document.getElementById("target").textContent = "Loaded late"; }, 300);</script>"#,
        )
    });
    route.get("/clean", clean);
    route.get("/dirty", || async {
        Html(
            r#"<!doctype html><title>Dirty</title>
<p>Dirty</p>
<script>document.cookie = "leftover=1; path=/"; console.log("left behind"); throw new Error("left behind");</script>"#,
        )
    });
}

async fn form() -> laravel::Result<Html<String>> {
    Ok(Html(format!(
        r#"<!doctype html><title>Form</title>
<form method="post" action="/form">
<input type="hidden" name="_token" value="{}">
<label>Name <input type="text" name="name"></label>
<label>Color <select name="color"><option value="red">Red</option><option value="green">Green</option><option value="blue">Blue</option></select></label>
<label><input type="checkbox" name="terms" value="yes"> Terms</label>
<label>Bio <textarea name="bio"></textarea></label>
<button type="submit">Send</button>
</form>"#,
        csrf_token()?
    )))
}

async fn received(Form(input): Form<HashMap<String, String>>) -> Html<String> {
    let field = |name: &str| escape(input.get(name).map_or("", String::as_str));
    let terms = if input.get("terms").is_some_and(|terms| terms == "yes") {
        "accepted"
    } else {
        "declined"
    };
    Html(format!(
        r#"<!doctype html><title>Received</title>
<p id="name">Name: {}</p>
<p id="color">Color: {}</p>
<p id="terms">Terms: {terms}</p>
<p id="bio">Bio: {}</p>"#,
        field("name"),
        field("color"),
        field("bio"),
    ))
}

async fn nav(Params(n): Params<u32>) -> Html<String> {
    Html(format!(
        r#"<!doctype html><title>Page {n}</title>
<h1>Page {n}</h1><a href="/nav/{}">Next</a>"#,
        n + 1
    ))
}

async fn clean(request: Request) -> Html<String> {
    let leftover = request.cookie("leftover").is_some();
    Html(format!(
        r#"<!doctype html><title>Clean</title>
<p id="server">Leftover cookie: {}</p>"#,
        if leftover { "yes" } else { "none" }
    ))
}

fn escape(value: &str) -> String {
    value.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}
