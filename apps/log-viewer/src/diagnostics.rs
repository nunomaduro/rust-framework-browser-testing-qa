//! Tools that load the browser and the server on purpose, to see how the viewer copes.

use laravel::container::Inject;
use laravel::http::Streamed;
use laravel::prelude::*;
use laravel::view::View;
use serde_json::json;

use crate::Load;

#[laravel::query]
pub struct Watch {
    watch: Option<bool>,
}

/// With `watch`, the page asks every 200 milliseconds how many live tails are open.
pub async fn index(Query(query): Query<Watch>) -> View {
    view("diagnostics", data! { watch => query.watch.unwrap_or(false) })
}

pub async fn ping(Params(host): Params<u32>) -> Json<serde_json::Value> {
    Json(json!({ "host": host, "ms": 1 + host % 40 }))
}

#[laravel::query]
pub struct Hold {
    ms: Option<u64>,
}

/// Answer after `ms` milliseconds, to any origin, since the page asks each of its subdomains.
pub async fn hold(load: Inject<Load>, Query(query): Query<Hold>) -> Response {
    let ms = query.ms.unwrap_or(1000).min(4000);
    let open = {
        let _held = load.held.enter();
        let open = load.held.open();
        laravel::task::sleep((ms as i64).milliseconds()).await;
        open
    };

    Response::new(json!({ "ms": ms, "open": open }).to_string())
        .with_header("content-type", "application/json")
        .with_header("access-control-allow-origin", "*")
}

/// The byte at `offset` of the archive, which the tests compare with what the browser received.
pub const fn archive_byte(offset: usize) -> u8 {
    (offset % 251) as u8
}

#[laravel::query]
pub struct Archive {
    mb: Option<usize>,
}

/// An archive of `mb` megabytes, sent in pieces of 48 KB.
pub async fn archive(Query(query): Query<Archive>) -> Streamed {
    const PIECE: usize = 48 * 1024;
    let size = query.mb.unwrap_or(1).clamp(1, 64) * 1024 * 1024;

    Streamed::channel(async move |sender| {
        for start in (0..size).step_by(PIECE) {
            let piece: Vec<u8> = (start..(start + PIECE).min(size)).map(archive_byte).collect();
            sender.send(piece).await?;
        }

        Ok(())
    })
    .content_type("application/octet-stream")
}

pub async fn streams(load: Inject<Load>) -> Json<serde_json::Value> {
    Json(json!({ "open": load.tails.open(), "total": load.tails.total() }))
}
