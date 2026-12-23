//! A guesthouse: a calendar to pick the nights, a booking form whose fields have the names that a
//! form's own properties have, and pages whose scripts name their variables after browser globals.

use std::sync::{Mutex, MutexGuard, PoisonError};

use laravel::container::Inject;
use laravel::foundation::ApplicationBuilder;
use laravel::prelude::*;
use laravel::time::civil::Date;
use laravel::validation::ValidRequest;
use laravel::view::View;
use serde::Serialize;

pub mod testing;

pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .with_services(|services| {
            services.instance(Bookings::default());
        })
        .with_routing(|routing, _| {
            routing.web(routes);
        })
}

fn routes(route: &mut Router) {
    route.get("/", calendar);
    route.get("/book", booking_form);
    route.post("/book", book);
    route.get("/bookings", bookings);
    route.post("/bookings", change);
    route.get("/scripts/{globals}", scripts);
}

#[derive(Debug, Clone, Serialize)]
pub struct Booking {
    pub id: u32,
    pub name: String,
    pub arrival: Date,
    pub departure: Date,
    pub adults: u8,
    pub children: u8,
    pub status: &'static str,
}

#[derive(Debug, Default)]
pub struct Bookings(Mutex<Vec<Booking>>);

impl Bookings {
    pub fn all(&self) -> MutexGuard<'_, Vec<Booking>> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn are_free(&self, arrival: Date, departure: Date) -> bool {
        self.all()
            .iter()
            .filter(|booking| booking.status != "Cancelled")
            .all(|booking| departure <= booking.arrival || arrival >= booking.departure)
    }
}

/// The next two months, with the nights that are taken.
async fn calendar(bookings: Inject<Bookings>) -> laravel::Result<View> {
    let today = laravel::time::today();
    let mut months = Vec::new();
    for ahead in 0..2 {
        let first = today.first_of_month().checked_add(laravel::time::Span::new().months(ahead))?;
        let days: Vec<_> = first
            .series(laravel::time::Span::new().days(1))
            .take(first.days_in_month().unsigned_abs().into())
            .map(|day| {
                let taken = bookings
                    .all()
                    .iter()
                    .any(|booking| booking.status != "Cancelled" && booking.arrival <= day && day < booking.departure);

                data! { date => day.to_string(), number => day.day(), closed => taken || day < today }
            })
            .collect();
        months.push(data! { title => first.strftime("%B %Y").to_string(), days });
    }

    Ok(view("calendar", data! { months }))
}

#[laravel::query]
#[derive(Serialize)]
pub struct Nights {
    arrival: Option<Date>,
    departure: Option<Date>,
}

async fn booking_form(Query(nights): Query<Nights>) -> View {
    view("book", data! { nights, today => laravel::time::today() })
}

/// The hidden `id`, `action`, and `submit` fields hide the form's own `id`, `action`, and `submit()`.
#[laravel::input]
#[validate(anyone)]
pub struct Book {
    #[validate(required, max_length(50))]
    name: String,
    #[validate(required, today_or_after)]
    arrival: Date,
    #[validate(required, after(arrival), label = "departure")]
    departure: Date,
    #[validate(required, between(1, 4))]
    adults: u8,
    #[validate(required, between(0, 3))]
    children: u8,
    #[validate(required, one_of(["request", "instant"]))]
    action: String,
}

async fn book(bookings: Inject<Bookings>, input: ValidRequest<Book>) -> Redirect {
    let (form, request) = input.into_parts();
    if !bookings.are_free(form.arrival, form.departure) {
        return Redirect::back().with("problem", "Those nights are taken.").with_input(&request);
    }

    let mut all = bookings.all();
    let id = all.len() as u32 + 1;
    all.push(Booking {
        id,
        name: form.name,
        arrival: form.arrival,
        departure: form.departure,
        adults: form.adults,
        children: form.children,
        status: if form.action == "instant" { "Confirmed" } else { "Requested" },
    });

    Redirect::to("/bookings").with("status", format!("Booking {id} saved."))
}

async fn bookings(bookings: Inject<Bookings>) -> View {
    let bookings = bookings.all().clone();

    view("bookings", data! { bookings })
}

/// One form for each booking, whose buttons and fields are all named `id`, `action`, or `submit`.
#[laravel::input]
#[validate(anyone)]
pub struct Change {
    #[validate(required)]
    id: u32,
    #[validate(required, one_of(["cancel", "restore"]))]
    action: String,
}

async fn change(bookings: Inject<Bookings>, Valid(form): Valid<Change>) -> laravel::Result<Redirect> {
    let mut all = bookings.all();
    let booking = all.iter_mut().find(|booking| booking.id == form.id).or_abort(404)?;
    booking.status = if form.action == "cancel" { "Cancelled" } else { "Requested" };

    Ok(Redirect::to("/bookings"))
}

/// The declarations of each `/scripts` page, as a small script without modules writes them.
pub const GLOBALS: [(&str, &str); 6] = [
    ("const", "const navigation = document.querySelector('nav'), history = [], name = 'Guesthouse', status = null;"),
    ("var", "var navigation = document.querySelector('nav'), history = [], name = 'Guesthouse', event = {}, length = 9;"),
    ("classes", "class Event {} class Node {} class Element {} class Text {} class Map {} class Set {}"),
    ("functions", "function Event() {} function Node() {} function Map() {} function find() {} function stop() {}"),
    ("clock", "window.Date = class extends Date { static now() { return 0; } }; window.setTimeout = () => 0; window.requestAnimationFrame = () => 0;"),
    ("none", ""),
];

async fn scripts(Params(globals): Params<String>) -> laravel::Result<View> {
    let (_, script) = GLOBALS.iter().find(|(name, _)| *name == globals).or_abort(404)?;

    Ok(view("scripts", data! { script }))
}
