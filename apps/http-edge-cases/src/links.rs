//! Short links: every way to send a visitor somewhere else.

use laravel::prelude::*;
use laravel::view::View;
use serde::Serialize;

/// Redirect to the landing page with the status the link names, such as `/go/307`.
pub async fn go(Params(status): Params<u16>) -> laravel::Result<Redirect> {
    laravel::abort_unless(matches!(status, 301 | 302 | 303 | 307 | 308), 404)?;

    Ok(Redirect::to(format!("/landing?via={status}")).status(status))
}

/// A chain of redirects, `left` hops long.
pub async fn hop(Params(left): Params<u8>) -> Redirect {
    match left {
        0 => Redirect::to("/landing?via=chain"),
        left => Redirect::to(format!("/hop/{}", left - 1)),
    }
}

#[derive(Serialize)]
struct Campaign {
    via: &'static str,
    campaign: &'static str,
}

pub async fn to(Params(place): Params<String>) -> laravel::Result<Redirect> {
    Ok(match place.as_str() {
        "fragment" => Redirect::to("/landing").with_fragment("pricing"),
        "query" => Redirect::to("/landing").with_query(Campaign {
            via: "query",
            campaign: "spring launch",
        }),
        // The docs live on a subdomain, which the same application answers...
        "docs" => Redirect::to("http://docs.localhost/landing?via=docs"),
        "mail" => Redirect::to("mailto:support@beacon.test?subject=Short%20link"),
        _ => laravel::abort!(404),
    })
}

pub async fn moved_by_header() -> View {
    view("moved", data! { how => "header" }).with_header("refresh", "0; url=/landing?via=refresh-header")
}

#[laravel::query]
pub struct Meta {
    after: Option<u8>,
}

pub async fn moved_by_meta(Query(meta): Query<Meta>) -> View {
    let after = meta.after.unwrap_or(0).min(3);

    view("moved", data! { how => "meta", after })
}

#[laravel::query]
pub struct Script {
    how: Option<String>,
    after: Option<String>,
}

/// A page whose script moves on with `location.assign` or `location.replace`, after a timer of
/// `after` milliseconds or after a `fetch`.
pub async fn moved_by_script(Query(script): Query<Script>) -> View {
    let how = if script.how.as_deref() == Some("replace") {
        "replace"
    } else {
        "assign"
    };
    let after = script.after.unwrap_or_else(|| "0".to_owned());

    view("moved", data! { how, after })
}

#[laravel::input]
pub struct Note {
    note: Option<String>,
}

/// Where the short links lead. It says how the request arrived, so a test can tell which redirects
/// kept the method and the body.
pub async fn landing(request: Request) -> laravel::Result<View> {
    let note: Note = request.parse()?;

    Ok(view(
        "landing",
        data! {
            method => request.method().to_string(),
            note => note.note.unwrap_or_else(|| "none".to_owned()),
            query => request.uri().query().unwrap_or_default().to_owned(),
            host => request.host(),
        },
    ))
}
