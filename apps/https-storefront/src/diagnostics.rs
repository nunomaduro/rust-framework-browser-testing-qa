//! What the server saw of a request, for the support team, and a page that still has `http://` embeds.

use std::net::SocketAddr;

use laravel::auth::Auth;
use laravel::axum::extract::ConnectInfo;
use laravel::prelude::*;
use laravel::view::View;

use crate::account::Customer;
use crate::signed_in;

/// The names of the cookies that came with a request, apart from the session's own two.
pub fn cookie_names(request: &Request) -> Vec<String> {
    let header = request.header("cookie").unwrap_or_default();
    let mut names: Vec<String> = header
        .split(';')
        .filter_map(|pair| Some(pair.split_once('=')?.0.trim().to_owned()))
        .filter(|name| *name != laravel::config().session.cookie && name != "XSRF-TOKEN")
        .collect();
    names.sort_unstable();
    names.dedup();

    names
}

/// The cookies that came with a request, with the values that the application reads.
pub fn carried(request: &Request) -> Vec<(String, String)> {
    cookie_names(request)
        .into_iter()
        .map(|name| {
            let value = request.cookie(&name).unwrap_or_default();

            (name, value)
        })
        .collect()
}

pub async fn show(auth: Auth<Customer>, session: Session, request: Request) -> laravel::Result<View> {
    let visits = session.get::<u32>("visits").unwrap_or(0) + 1;
    session.put("visits", visits);

    let port = url::Url::parse(&request.origin())
        .ok()
        .and_then(|origin| origin.port_or_known_default())
        .unwrap_or(0);
    let peer = request.extension::<ConnectInfo<SocketAddr>>();

    Ok(view(
        "diagnostics",
        data! {
            scheme => request.uri().scheme_str().unwrap_or("none"),
            host => request.host(),
            port,
            secure => request.is_secure(),
            address => request.ip().to_string(),
            connection => peer.map_or(0, |peer| peer.0.port()),
            full_url => request.full_url(),
            visits,
            who => signed_in(&auth).await?.unwrap_or_else(|| "guest".to_owned()),
            carried => carried(&request),
            has_session => request.cookie(&laravel::config().session.cookie).is_some(),
            cart_url => laravel::url::to("/cart"),
            checkout_url => laravel::url::route(crate::shop::checkout, ())?,
            orders_url => laravel::url::route(crate::account::orders, ())?,
            tracking_url => laravel::url::signed_route(crate::shop::track, 1001)?,
        },
    ))
}

/// The press page, whose badge and news ticker were pasted in years ago with `http://` addresses.
pub async fn press(request: Request) -> View {
    view("press", data! { legacy => format!("http://{}/legacy", request.host()) })
}

pub async fn legacy(Params(file): Params<String>) -> laravel::Result<Response> {
    match file.as_str() {
        "badge.svg" => Ok(Response::new(
            r##"<svg xmlns="http://www.w3.org/2000/svg" width="160" height="40"><rect width="160" height="40" fill="#234"/><text x="10" y="25" fill="#fff">Kiln Monthly</text></svg>"##,
        )
        .with_header("content-type", "image/svg+xml")),
        "ticker.js" => Ok(Response::new("document.getElementById('ticker').textContent = 'Featured in Kiln Monthly, March issue';")
            .with_header("content-type", "text/javascript")),
        _ => Err(laravel::abort(404)),
    }
}
