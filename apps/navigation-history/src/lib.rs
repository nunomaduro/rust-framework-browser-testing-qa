//! A documentation site for moving around: links, fragments, query strings, redirects of every
//! kind, post-redirect-get, and pages that change the URL from JavaScript with `pushState`, the
//! hash, and `location.replace`.

use laravel::foundation::ApplicationBuilder;
use laravel::prelude::*;
use laravel::view::View;

pub mod testing;

pub fn configure() -> ApplicationBuilder {
    Application::configure().with_routing(|routing, _| {
        routing.web(routes);
    })
}

fn routes(route: &mut Router) {
    route.get("/", home);
    route.get("/docs/{section}", docs);
    route.get("/old-docs", || async { Redirect::to("/docs/intro").permanent() });
    route.get("/legacy/{section}", legacy);
    route.get("/chain/{hops}", chain);
    route.get("/go", go);
    route.get("/search", search);
    route.get("/articles/{slug}", article);
    route.get("/notes", notes);
    route.post("/notes", add_note);
    route.get("/gallery", || async { view("gallery", data! { photos => PHOTOS }) });
    route.get("/inbox", || async { view("inbox", data! {}) });
    route.get("/bounce", || async { view("bounce", data! {}) });
    route.get("/later", || async { view("later", data! {}) });
}

/// The documentation's sections, in reading order.
pub const SECTIONS: [(&str, &str); 3] = [("intro", "Introduction"), ("install", "Installation"), ("usage", "Usage")];

/// The gallery's photos, in order.
pub const PHOTOS: [&str; 4] = ["Lisbon", "Porto", "Sintra", "Madeira"];

/// The fruit the search looks through, with whether each is in stock.
const FRUIT: [(&str, bool); 23] = [
    ("Apple", true),
    ("Apricot", false),
    ("Avocado", true),
    ("Banana", true),
    ("Blackberry", false),
    ("Blueberry", true),
    ("Cherry", true),
    ("Clementine", false),
    ("Coconut", true),
    ("Cranberry", false),
    ("Date", true),
    ("Fig", true),
    ("Grape", true),
    ("Grapefruit", false),
    ("Guava", true),
    ("Kiwi", true),
    ("Lemon", true),
    ("Lime", false),
    ("Mango", true),
    ("Melon", true),
    ("Orange", true),
    ("Papaya", false),
    ("Peach", true),
];

const PER_PAGE: usize = 5;

async fn home() -> View {
    view("home", data! { sections => SECTIONS })
}

pub async fn docs(Params(section): Params<String>) -> laravel::Result<View> {
    let index = SECTIONS.iter().position(|(slug, _)| *slug == section).or_abort(404)?;
    let (slug, title) = SECTIONS[index];
    let previous = index.checked_sub(1).map(|i| SECTIONS[i]);
    let next = SECTIONS.get(index + 1).copied();

    Ok(view("docs", data! { slug, title, previous, next, sections => SECTIONS }))
}

async fn legacy(Params(section): Params<String>) -> Redirect {
    Redirect::to(&format!("/docs/{section}"))
}

/// Redirects `hops` times, one hop at a time, then lands on the end of the chain.
async fn chain(Params(hops): Params<u32>) -> laravel::Result<Response> {
    if hops > 5 {
        laravel::abort!(404);
    }
    if hops == 0 {
        return Ok(view("chain", data! {}).into_response());
    }
    Ok(Redirect::to(&format!("/chain/{}", hops - 1)).into_response())
}

#[laravel::query]
pub struct Go {
    to: Option<String>,
}

/// Follows `?to=` only to a path on this site, never to another host.
async fn go(Query(go): Query<Go>) -> Redirect {
    match go.to {
        Some(to) if to.starts_with('/') && !to.starts_with("//") && !to.starts_with("/\\") => Redirect::to(&to),
        _ => Redirect::to("/").with("status", "That link leaves the site, so it was blocked."),
    }
}

#[laravel::query]
pub struct Search {
    #[validate(max_length(30))]
    q: Option<String>,
    #[validate(min_value(1))]
    page: Option<usize>,
    #[validate(one_of(["name", "reverse"]))]
    sort: Option<String>,
    stock: Option<bool>,
}

async fn search(Query(search): Query<Search>) -> View {
    let q = search.q.clone().unwrap_or_default();
    let page = search.page.unwrap_or(1);
    let sort = search.sort.clone().unwrap_or_else(|| "name".to_owned());
    let stock = search.stock.unwrap_or(false);

    let mut found: Vec<&str> = FRUIT
        .iter()
        .filter(|(name, in_stock)| name.to_lowercase().contains(&q.to_lowercase()) && (!stock || *in_stock))
        .map(|(name, _)| *name)
        .collect();
    if sort == "reverse" {
        found.reverse();
    }
    let total = found.len();
    let pages = total.div_ceil(PER_PAGE).max(1);
    let shown: Vec<&str> = found.into_iter().skip((page - 1) * PER_PAGE).take(PER_PAGE).collect();
    // Pagination links keep the search, sort, and stock filter...
    let mut keep = format!("q={}&sort={sort}", urlencode(&q));
    if stock {
        keep.push_str("&stock=1");
    }

    view("search", data! { q, page, pages, total, sort, stock, shown, keep })
}

fn urlencode(text: &str) -> String {
    text.bytes()
        .map(|byte| match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => (byte as char).to_string(),
            _ => format!("%{byte:02X}"),
        })
        .collect()
}

pub async fn article(Params(slug): Params<String>) -> View {
    view("article", data! { slug })
}

async fn notes(session: Session) -> View {
    let notes: Vec<String> = session.get("notes").unwrap_or_default();
    view("notes", data! { notes })
}

#[laravel::input]
#[validate(anyone)]
pub struct Note {
    #[validate(required, max_length(40))]
    text: String,
}

/// Saves the note, then redirects so a refresh doesn't post it again.
async fn add_note(session: Session, Valid(note): Valid<Note>) -> Redirect {
    let mut notes: Vec<String> = session.get("notes").unwrap_or_default();
    notes.push(note.text);
    session.put("notes", &notes);

    Redirect::to(&format!("/notes?added={}", notes.len())).with("status", "Note saved.")
}
