//! The grid of service tiles, and the fleet's hosts with their alert thresholds.

use std::fmt::Write as _;

use laravel::prelude::*;
use laravel::view::{Html, View};

use crate::logs::SERVICES;

#[laravel::query]
pub struct Tiles {
    tiles: Option<usize>,
}

/// One `<service-tile>` for each instance of a service. The page's script gives each a shadow root.
pub async fn tiles(Query(query): Query<Tiles>) -> View {
    let tiles = query.tiles.unwrap_or(48).clamp(1, 5000);
    let mut body = String::with_capacity(tiles * 120);
    for number in 1..=tiles {
        let service = SERVICES[number % SERVICES.len()];
        // The first instance is retired, so its buttons are disabled.
        let status = match number {
            1 => "retired",
            _ if number % 50 == 0 => "degraded",
            _ => "healthy",
        };
        let _ = write!(
            body,
            r#"<service-tile id="tile-{number}" number="{number}" status="{status}" errors="{}">{service}-eu-{number}</service-tile>"#,
            number * 7 % 40,
        );
    }

    view("services", data! { tiles }).with_html("body", Html::raw(body))
}

#[laravel::query]
pub struct Fleet {
    hosts: Option<usize>,
    thresholds: Option<usize>,
}

pub fn host_name(number: usize) -> String {
    format!("web-{number:05}.eu-west-1")
}

/// A select of every host, and a threshold field for each of the first `thresholds` hosts. A field's
/// label wraps it for an even host, and points at it with `for` for an odd one.
pub async fn index(Query(query): Query<Fleet>) -> View {
    let hosts = query.hosts.unwrap_or(200).clamp(1, 20_000);
    let thresholds = query.thresholds.unwrap_or(50).clamp(1, 10_000);

    let mut options = String::with_capacity(hosts * 60);
    for number in 1..=hosts {
        let _ = write!(options, r#"<option value="h-{number:05}">{}</option>"#, host_name(number));
    }

    let mut fields = String::with_capacity(thresholds * 160);
    for number in 1..=thresholds {
        let value = 50 + number % 45;
        let _ = if number % 2 == 0 {
            write!(
                fields,
                r#"<li><label>Alert threshold for web-{number:05} <input type="number" name="threshold-{number:05}" value="{value}" min="1" max="100"></label></li>"#
            )
        } else {
            write!(
                fields,
                r#"<li><label for="threshold-{number:05}">Alert threshold for web-{number:05}</label> <input type="number" id="threshold-{number:05}" value="{value}" min="1" max="100"></li>"#
            )
        };
    }

    view("fleet", data! { hosts, thresholds })
        .with_html("options", Html::raw(options))
        .with_html("fields", Html::raw(fields))
}

#[laravel::query]
pub struct Chosen {
    host: String,
}

pub async fn host(Query(chosen): Query<Chosen>) -> laravel::Result<View> {
    let number: usize = chosen.host.strip_prefix("h-").and_then(|number| number.parse().ok()).or_abort(404)?;

    Ok(view("host", data! { name => host_name(number), id => chosen.host }))
}
