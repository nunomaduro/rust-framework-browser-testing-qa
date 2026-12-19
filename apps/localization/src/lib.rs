//! A concert hall's site in five languages, one of them written right to left. The framework has
//! no translations of its own, so the app carries them: strings with an English fallback, plural
//! categories, numbers, prices, and dates in each locale's style, and validation messages built
//! per locale with `Rules`.
//!
//! The locale comes from the session, where a `?lang=` link or the switcher saves it, then a
//! `locale` cookie, then the browser's `Accept-Language`, then English.

use std::sync::{Mutex, PoisonError};

use laravel::container::Inject;
use laravel::foundation::ApplicationBuilder;
use laravel::prelude::*;
use laravel::validation::{Rule, Rules};
use serde::Serialize;
use serde_json::{Map, Value};

pub use crate::i18n::{LOCALES, Locale};

pub mod i18n;
pub mod testing;

pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .with_services(|services| {
            services.instance(Hall::default());
        })
        .with_routing(|routing, _| {
            routing.web(routes);
        })
}

fn routes(route: &mut Router) {
    route.get("/", home);
    route.get("/book", book_form);
    route.post("/book", book);
    route.post("/locale", switch_locale);
}

/// The hall: how many seats are left, which the tests set to see each plural form.
pub struct Hall(Mutex<u64>);

impl Default for Hall {
    fn default() -> Self {
        Self(Mutex::new(12))
    }
}

impl Hall {
    pub fn seats_left(&self) -> u64 {
        *self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub fn set_seats_left(&self, seats: u64) {
        *self.0.lock().unwrap_or_else(PoisonError::into_inner) = seats;
    }

    fn take(&self, seats: u64) {
        let mut left = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        *left = left.saturating_sub(seats);
    }
}

#[laravel::query]
pub struct Lang {
    lang: Option<String>,
}

/// Save a valid `?lang=` choice in the session, and send the browser to the same page without it,
/// so the address doesn't choose the language again after a later switch.
fn remember(session: &Session, request: &Request, lang: Option<&str>) -> Option<Redirect> {
    let lang = lang?;
    if let Some(locale) = Locale::parse(lang) {
        session.put("locale", locale.code());
    }

    Some(Redirect::to(request.path().to_owned()))
}

/// The request's locale, and the strings every page reads, shared with its views.
fn localize(session: &Session, request: &Request) -> Locale {
    let chosen = session.get::<String>("locale").and_then(|code| Locale::parse(&code));
    let cookie = || request.cookie("locale").and_then(|code| Locale::parse(&code));
    let browser = || {
        request
            .header("accept-language")
            .and_then(|header| header.split(',').next())
            .and_then(|tag| tag.split(['-', ';']).next())
            .and_then(|code| Locale::parse(code.trim()))
    };
    let locale = chosen.or_else(cookie).or_else(browser).unwrap_or(Locale::En);

    laravel::view::share("t", locale.strings());
    laravel::view::share("lang", locale.code());
    laravel::view::share("dir", locale.dir());
    laravel::view::share("locales", LOCALES.map(|locale| (locale.code(), locale.name())));
    laravel::view::share("accept_language", request.header("accept-language").unwrap_or_default());
    locale
}

#[derive(Serialize)]
struct Concert {
    title: &'static str,
    date: String,
    iso: &'static str,
}

#[derive(Serialize)]
struct Home {
    concerts: Vec<Concert>,
    seats: u64,
    seats_left: String,
    plural: &'static str,
    price: String,
    capacity: String,
    greeting: Option<String>,
}

async fn home(session: Session, hall: Inject<Hall>, Query(lang): Query<Lang>, request: Request) -> Response {
    if let Some(redirect) = remember(&session, &request, lang.lang.as_deref()) {
        return redirect.into_response();
    }
    let locale = localize(&session, &request);
    let seats = hall.seats_left();
    let concerts = [("Spring overture", (2027, 3, 5), "2027-03-05"), ("Summer nights", (2027, 7, 14), "2027-07-14"), ("New Year's Eve gala", (2027, 12, 31), "2027-12-31")]
        .into_iter()
        .map(|(title, (year, month, day), iso)| Concert { title, date: locale.date(year, month, day), iso })
        .collect();
    let greeting = session.get::<String>("name").map(|name| locale.text("greeting", &[("name", name)]));

    view(
        "home",
        Home {
            concerts,
            seats,
            seats_left: locale.choice("seats_left", seats, &[]),
            plural: locale.plural(seats),
            price: locale.price(123_450),
            capacity: locale.number(12_345),
            greeting,
        },
    )
    .into_response()
}

async fn book_form(session: Session, Query(lang): Query<Lang>, request: Request) -> Response {
    if let Some(redirect) = remember(&session, &request, lang.lang.as_deref()) {
        return redirect.into_response();
    }
    localize(&session, &request);

    view("book", ()).into_response()
}

/// The booking form's rules, with the locale's messages and field names.
fn rules(locale: Locale) -> Rules {
    let message = |key: &str| locale.text(key, &[]);

    Rules::new()
        .field("name", [Rule::required().message(message("rule.required"))])
        .field("seats", [Rule::required().message(message("rule.required")), Rule::between(1, 10).message(message("rule.between"))])
        .field("email", [Rule::required().message(message("rule.required")), Rule::email().message(message("rule.email"))])
        .label("name", message("field.name"))
        .label("seats", message("field.seats"))
        .label("email", message("field.email"))
}

async fn book(session: Session, hall: Inject<Hall>, request: Request) -> laravel::Result<Redirect> {
    let locale = localize(&session, &request);
    let input: Map<String, Value> = request.parse()?;
    rules(locale).validate(&input).await?;
    let name = input["name"].as_str().unwrap_or_default().trim().to_owned();
    let seats: u64 = input["seats"].as_str().and_then(|seats| seats.parse().ok()).unwrap_or(1);
    hall.take(seats);
    session.put("name", name.clone());

    Ok(Redirect::to("/").with("status", locale.choice("booked", seats, &[("name", name)])))
}

#[laravel::input]
#[validate(anyone)]
pub struct SwitchLocale {
    locale: String,
}

async fn switch_locale(session: Session, request: Request) -> laravel::Result<Redirect> {
    let current = localize(&session, &request);
    let input: SwitchLocale = request.parse()?;
    let Some(locale) = Locale::parse(&input.locale) else {
        laravel::validation::invalid!(locale => current.text("rule.locale", &[]));
    };
    session.put("locale", locale.code());

    Ok(Redirect::back())
}
