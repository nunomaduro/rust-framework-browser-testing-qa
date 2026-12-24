//! The documentation of Lantern, a feature-flag service: articles for two versions, a table of
//! contents for each, and a search that marks what it found.

use std::fmt::Write as _;

use laravel::container::Inject;
use laravel::foundation::ApplicationBuilder;
use laravel::prelude::*;
use laravel::view::{Html, View};
use serde::Serialize;

pub mod content;
pub mod library;
pub mod testing;

pub use library::{Article, Library, VERSIONS, escape};

pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .with_services(|services| {
            services.instance(content::shipped());
        })
        .with_routing(|routing, _| {
            routing.web(routes);
        })
}

fn routes(route: &mut Router) {
    route.get("/", || async { Redirect::to("/docs/2.1") });
    route.get("/docs/{version}", index);
    route.get("/docs/{version}/{slug}", article);
    route.get("/search", search);
    route.get("/embed/rollout", rollout);
    route.get("/media/dashboard.svg", screenshot);
}

/// An entry of the version select, which leads to the same article in that version.
#[derive(Serialize)]
struct VersionOption {
    number: &'static str,
    href: String,
}

fn versions(slug: Option<&str>) -> Vec<VersionOption> {
    VERSIONS
        .iter()
        .map(|number| VersionOption {
            number,
            href: match slug {
                Some(slug) => format!("/docs/{number}/{slug}"),
                None => format!("/docs/{number}"),
            },
        })
        .collect()
}

/// Articles that changed lately. Their badge shows once the reader has been here before.
const UPDATED: [&str; 2] = ["glossary", "changelog"];

fn navigation(library: &Library, version: &str, current: Option<&str>) -> Html {
    let mut html = String::new();
    for article in library.of(version) {
        let here = if current == Some(article.slug) {
            r#" aria-current="page""#
        } else {
            ""
        };
        let badge = if UPDATED.contains(&article.slug) {
            r#"<span class="badge" hidden>Updated</span>"#
        } else {
            ""
        };
        write!(
            html,
            r#"<li><a href="/docs/{version}/{}"{here}>{}{badge}</a></li>"#,
            article.slug,
            escape(&article.label)
        )
        .expect("a string takes any text");
    }

    Html::raw(html)
}

async fn index(library: Inject<Library>, Params(version): Params<String>) -> laravel::Result<View> {
    let version = *VERSIONS.iter().find(|known| **known == version).or_abort(404)?;
    let mut cards = String::new();
    for article in library.of(version) {
        write!(
            cards,
            r#"<li class="card" data-test="card-{slug}"><h2><a href="/docs/{version}/{slug}">{}</a></h2><p class="summary">{}</p></li>"#,
            escape(&article.title),
            escape(&article.summary),
            slug = article.slug,
        )
        .expect("a string takes any text");
    }

    Ok(view("index", data! { version, versions => versions(None), q => "" })
        .with_html("navigation", navigation(&library, version, None))
        .with_html("cards", Html::raw(cards)))
}

async fn article(
    library: Inject<Library>,
    Params((version, slug)): Params<(String, String)>,
) -> laravel::Result<Response> {
    let version = *VERSIONS.iter().find(|known| **known == version).or_abort(404)?;
    let Some(article) = library.find(version, &slug) else {
        // The version select leads here when the other version has no such article.
        let title = VERSIONS
            .iter()
            .find_map(|other| library.find(other, &slug))
            .map(|article| article.label.clone())
            .or_abort(404)?;

        return Ok(Redirect::to(format!("/docs/{version}"))
            .with("notice", format!("The v{version} docs have no page called “{title}”."))
            .into_response());
    };

    let mut contents = String::new();
    for (id, heading) in article.sections() {
        write!(contents, r##"<li><a href="#{id}">{heading}</a></li>"##).expect("a string takes any text");
    }

    let channel = if version == VERSIONS[0] { "stable" } else { "old" };

    Ok(view(
        "article",
        data! { version, versions => versions(Some(article.slug)), article, channel, q => "" },
    )
    .with_html("navigation", navigation(&library, version, Some(article.slug)))
    .with_html("contents", Html::raw(contents))
    .with_html("body", Html::raw(article.body.clone()))
    .into_response())
}

#[laravel::query]
pub struct Search {
    q: Option<String>,
    version: Option<String>,
}

async fn search(library: Inject<Library>, Query(search): Query<Search>) -> View {
    let version = VERSIONS
        .iter()
        .find(|known| Some(**known) == search.version.as_deref())
        .copied()
        .unwrap_or(VERSIONS[0]);
    let q = search.q.unwrap_or_default().trim().to_owned();
    let hits = library.search(version, &q);
    let mut results = String::new();
    for hit in &hits {
        write!(
            results,
            r#"<li class="result" data-test="result-{slug}"><a href="/docs/{version}/{slug}">{}</a><p>{}</p></li>"#,
            hit.title,
            hit.excerpt,
            slug = hit.article.slug,
        )
        .expect("a string takes any text");
    }

    view(
        "search",
        data! { version, versions => versions(None), q, count => hits.len() },
    )
    .with_html("navigation", navigation(&library, version, None))
    .with_html("results", Html::raw(results))
}

/// The page inside the frame of the rollout figure. It has no `<title>` of its own.
async fn rollout() -> Html {
    let mut rows = String::new();
    for (day, share) in [5, 25, 50, 100].iter().enumerate() {
        write!(rows, "<tr><td>Day {}</td><td>{share}%</td></tr>", day + 1).expect("a string takes any text");
    }

    Html::raw(format!(
        r##"<!doctype html><html lang="en"><head><meta charset="utf-8"><style>body{{font:12px sans-serif;margin:4px}}</style></head><body><svg role="img" width="80" height="20" viewBox="0 0 80 20"><title>Rollout sparkline</title><polyline points="0,19 26,15 52,10 80,0" fill="none" stroke="#0a5bd3"/></svg><table id="days"><tr><th>Day</th><th>Share</th></tr>{rows}</table></body></html>"##
    ))
}

async fn screenshot() -> Response {
    Html::raw(r##"<svg xmlns="http://www.w3.org/2000/svg" width="160" height="90"><rect width="160" height="90" fill="#f3f5f8"/><rect x="10" y="15" width="140" height="15" fill="#0a5bd3"/><rect x="10" y="38" width="90" height="15" fill="#7aa7e8"/><rect x="10" y="61" width="40" height="15" fill="#c3d6f3"/></svg>"##)
        .with_header("content-type", "image/svg+xml")
        .into_response()
}
