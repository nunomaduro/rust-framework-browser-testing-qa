//! The status page, its actions that answer without a body, its reports, and the pages that fail.

use laravel::container::Inject;
use laravel::http::{Download, Streamed};
use laravel::prelude::*;
use laravel::view::View;

use crate::Portal;

pub const COMPONENTS: [(&str, &str); 4] = [
    ("API", "Operational"),
    ("Dashboard", "Operational"),
    ("Webhooks", "Degraded"),
    ("Docs", "Operational"),
];

pub async fn show(portal: Inject<Portal>) -> View {
    let state = portal.state();
    let components: Vec<_> = COMPONENTS.iter().map(|(name, state)| data! { name, state }).collect();

    view(
        "status",
        data! { components, acknowledged => state.acknowledged, upstream => state.upstream.clone() },
    )
}

pub async fn ping() -> StatusCode {
    StatusCode::NO_CONTENT
}

pub async fn acknowledge(portal: Inject<Portal>) -> StatusCode {
    portal.state().acknowledged += 1;

    StatusCode::NO_CONTENT
}

pub async fn export() -> Download {
    let mut csv = String::from("component,state\n");
    for (name, state) in COMPONENTS {
        csv.push_str(&format!("{name},{state}\n"));
    }

    Download::new("status.csv", csv)
}

#[laravel::query]
pub struct Wait {
    wait: Option<i64>,
}

/// A report that takes `wait` milliseconds before its first byte.
pub async fn uptime(Query(wait): Query<Wait>) -> View {
    let wait = wait.wait.unwrap_or(0).clamp(0, 4000);
    laravel::task::sleep(wait.milliseconds()).await;

    view("uptime", data! { wait })
}

const LIVE_HEAD: &str = "<!doctype html><html lang=\"en\"><head><meta charset=\"utf-8\"><title>Live report</title></head>\
    <body><h1>Live report</h1><button id=\"details\" type=\"button\">Show details</button><p id=\"shown\">Details are hidden.</p><ol id=\"regions\">";
const REGIONS: [&str; 4] = ["us-east: 41 ms", "eu-west: 38 ms", "ap-south: 97 ms", "sa-east: 120 ms"];
// The button works only once this script at the end of the body has run...
const LIVE_FOOT: &str = "</ol><p id=\"done\">All regions answered.</p>\
    <script>document.getElementById('details').addEventListener('click', () => { document.getElementById('shown').textContent = 'Details are shown.'; });</script>\
    </body></html>";

/// A report whose body arrives in pieces over 2 seconds.
pub async fn live() -> Streamed {
    Streamed::channel(async |sender| {
        sender.send(LIVE_HEAD).await?;
        for region in REGIONS {
            laravel::task::sleep(500.milliseconds()).await;
            sender.send(format!("<li>{region}</li>")).await?;
        }
        sender.send(LIVE_FOOT).await?;

        Ok(())
    })
    .content_type("text/html; charset=utf-8")
}

/// A report that the server starts and never finishes.
pub async fn stuck() -> Streamed {
    Streamed::channel(async |sender| {
        sender.send(LIVE_HEAD).await?;
        sender.send(format!("<li>{}</li>", REGIONS[0])).await?;
        sender.closed().await;

        Ok(())
    })
    .content_type("text/html; charset=utf-8")
}

/// The billing ledger is down, and its error names a host that visitors shouldn't see.
pub async fn ledger() -> laravel::Result<View> {
    let rows: Vec<String> = Err(std::io::Error::other("connection refused by ledger-db-7.internal"))?;

    Ok(view("uptime", data! { rows }))
}

pub async fn admin() -> laravel::Result<View> {
    laravel::abort!(403, "Only Beacon staff can open the admin area.");
}

/// The key page keeps a one-time code in the session, which rotating the key must send back.
pub async fn keys(session: Session) -> View {
    let code = laravel::str::random(20);
    session.put("rotation", &code);

    view(
        "keys",
        data! { code, key => session.get::<String>("key").unwrap_or_else(|| "bk_live_3f9a".to_owned()) },
    )
}

#[laravel::input]
#[validate(anyone)]
pub struct Rotate {
    #[validate(required)]
    code: String,
}

pub async fn rotate(session: Session, Valid(form): Valid<Rotate>) -> laravel::Result<Redirect> {
    if session.get::<String>("rotation").as_deref() != Some(form.code.as_str()) {
        laravel::abort!(419, "Page Expired");
    }
    session.put("key", format!("bk_live_{}", laravel::str::random(4).to_lowercase()));

    Ok(Redirect::to("/keys").with("status", "Your key was rotated."))
}

pub async fn end_session(session: Session) -> laravel::Result<StatusCode> {
    session.invalidate()?;

    Ok(StatusCode::NO_CONTENT)
}
