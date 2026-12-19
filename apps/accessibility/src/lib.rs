//! Pages built for keyboards and screen readers: a skip link, a modal dialog that traps the focus,
//! a toolbar and a listbox with a roving tab stop, a menu button, a combobox, live regions, and a
//! form whose errors are summarized and linked to their fields.

use laravel::foundation::ApplicationBuilder;
use laravel::prelude::*;
use laravel::view::View;
use serde::Serialize;

pub mod testing;

pub fn configure() -> ApplicationBuilder {
    Application::configure().with_routing(|routing, _| {
        routing.web(routes);
    })
}

fn routes(route: &mut Router) {
    route.get("/", || async { page("home", "Home") });
    route.get("/dialog", || async { page("dialog", "Dialog") });
    route.get("/toolbar", || async { page("toolbar", "Toolbar") });
    route.get("/menu", || async { page("menu", "Menu") });
    route.get("/combobox", || async { page("combobox", "Combobox") });
    route.get("/live", || async { page("live", "Live regions") });
    route.get("/api/rooms", rooms);
    route.get("/booking", || async { page("booking", "Booking") });
    route.post("/booking", book);
}

/// A page, with its name for the navigation's `aria-current`.
fn page(name: &str, current: &str) -> View {
    view(name, data! { current })
}

#[laravel::query]
pub struct RoomsQuery {
    #[default]
    night: String,
}

#[derive(Serialize)]
struct Rooms {
    message: String,
}

/// Rooms left on a night. A Friday is sold out, and a night in the past is an error.
async fn rooms(Query(query): Query<RoomsQuery>) -> laravel::Result<Response> {
    tokio::time::sleep(std::time::Duration::from_millis(300)).await;
    let message = match query.night.as_str() {
        "friday" => "Sold out on Friday.".to_owned(),
        "saturday" => "1 room left on Saturday.".to_owned(),
        "yesterday" => laravel::abort!(422, "You can't book a night in the past."),
        night => format!("3 rooms left on {}.", capitalize(night)),
    };

    Ok(Json(Rooms { message }).into_response())
}

fn capitalize(word: &str) -> String {
    let mut characters = word.chars();
    characters
        .next()
        .map(|first| first.to_uppercase().chain(characters).collect())
        .unwrap_or_default()
}

#[laravel::input]
#[validate(anyone)]
pub struct Booking {
    #[validate(required, max_length(60))]
    name: String,
    #[validate(required, email)]
    email: String,
    #[validate(required, one_of(["email", "phone"]))]
    contact: String,
    #[validate(required_if(contact, "phone"))]
    phone: Option<String>,
    #[validate(accepted)]
    #[serde(default)]
    terms: bool,
}

async fn book(Valid(booking): Valid<Booking>) -> Redirect {
    Redirect::to("/booking").with("status", format!("Thanks, {}. We'll be in touch by {}.", booking.name, booking.contact))
}
