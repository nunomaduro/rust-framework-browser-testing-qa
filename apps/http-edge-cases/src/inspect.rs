//! The request inspector: what the application sees of a request, and endpoints slow enough to
//! queue up in the browser.

use laravel::container::Inject;
use laravel::http::sse::EventStream;
use laravel::prelude::*;
use laravel::view::View;
use serde_json::{Value, json};

use crate::Portal;

const SHOWN: [&str; 8] = [
    "host",
    "origin",
    "referer",
    "user-agent",
    "accept-language",
    "sec-fetch-site",
    "sec-fetch-mode",
    "sec-fetch-dest",
];

pub async fn show(request: Request) -> View {
    let headers: Vec<_> = SHOWN
        .iter()
        .map(|name| data! { name, value => request.header(*name).unwrap_or("(none)").to_owned() })
        .collect();

    view(
        "inspect",
        data! { headers, address => request.ip().to_string(), secure => request.is_secure(), url => request.full_url() },
    )
}

/// Say what arrived: the method after spoofing, the body's length, and its first and last bytes.
pub async fn echo(request: Request) -> Json<Value> {
    let body = request.content().cloned().unwrap_or_default();
    let text = String::from_utf8_lossy(&body);
    let edge = |from: usize, to: usize| text.get(from..to).unwrap_or_default().to_owned();

    Json(json!({
        "method": request.method().to_string(),
        "length": body.len(),
        "starts": edge(0, body.len().min(12)),
        "ends": edge(body.len().saturating_sub(12), body.len()),
        "type": request.header("content-type"),
        "origin": request.header("origin"),
        "site": request.header("sec-fetch-site"),
    }))
}

#[laravel::query]
pub struct Slow {
    ms: Option<i64>,
    id: Option<u32>,
}

/// An endpoint that takes `ms` milliseconds, and counts how many of its requests run at once.
pub async fn slow(portal: Inject<Portal>, Query(slow): Query<Slow>) -> Json<Value> {
    let at_once = {
        let mut state = portal.state();
        state.slow += 1;
        state.most_slow_at_once = state.most_slow_at_once.max(state.slow);
        state.slow
    };
    laravel::task::sleep(slow.ms.unwrap_or(500).clamp(0, 3000).milliseconds()).await;
    portal.state().slow -= 1;

    Json(json!({ "id": slow.id, "at_once": at_once }))
}

/// A stream of ticks that stays open until the browser closes it.
pub async fn ticks() -> EventStream {
    EventStream::channel(async |sender| {
        for tick in 1.. {
            sender.send(Json(json!({ "tick": tick }))).await?;
            laravel::task::sleep(200.milliseconds()).await;
        }

        Ok(())
    })
}
