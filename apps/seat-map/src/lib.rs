//! A theatre's booking page: a seating chart drawn in SVG that zooms and pans, a canvas minimap, a
//! basket that seats are dragged into, and a checkout that reserves them.

use std::collections::BTreeSet;
use std::sync::{Mutex, MutexGuard, PoisonError};

use laravel::container::Inject;
use laravel::foundation::ApplicationBuilder;
use laravel::prelude::*;
use laravel::validation::ValidRequest;
use laravel::view::View;
use serde::Serialize;

pub mod testing;

pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .with_services(|services| {
            services.instance(Reservations::default());
        })
        .with_routing(|routing, _| {
            routing.web(routes);
        })
}

fn routes(route: &mut Router) {
    route.get("/", book);
    route.post("/checkout", checkout);
    route.get("/orders/{order}", order);
    route.get("/sections/{section}", section);
    route.get("/embed", embed);
    route.get("/partners", || async { view("partners", ()) });
    route.get("/seat-map.js", || async {
        Response::new(include_str!("../resources/js/seat-map.js")).with_header("content-type", "text/javascript")
    });
}

/// How the chart draws a seat.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Shape {
    Circle,
    /// A wheelchair space, drawn as an instance of a symbol.
    Space,
    /// A seat in a box, whose group is rotated and scaled.
    Box,
    /// A seat on the stage's moving platform.
    Stage,
    /// A bench seat that the chart draws only when it's zoomed in.
    Bench,
}

#[derive(Debug, Clone, Serialize)]
pub struct Seat {
    pub id: String,
    pub row: char,
    pub number: u8,
    pub section: &'static str,
    pub price: u32,
    pub x: i32,
    pub y: i32,
    pub shape: Shape,
    /// Whether the pillar hides most of the stage from the seat.
    pub restricted: bool,
}

pub const SECTIONS: [(&str, &str); 5] = [
    ("stalls", "Stalls"),
    ("circle", "Circle"),
    ("gallery", "Gallery"),
    ("boxes", "Boxes"),
    ("stage", "Stage"),
];

/// Every seat of the house, in the chart's coordinates.
pub fn seats() -> Vec<Seat> {
    let seat = |row: char, number: u8, section, price, x, y, shape| Seat {
        id: format!("{row}{number}"),
        row,
        number,
        section,
        price,
        x,
        y,
        shape,
        restricted: false,
    };
    let mut seats = Vec::new();

    for (row, y, price) in [('A', 112, 60), ('B', 152, 55), ('C', 192, 50)] {
        for number in 1..=8 {
            seats.push(seat(row, number, "stalls", price, 175 + 50 * i32::from(number), y, Shape::Circle));
        }
    }
    let behind_the_pillar = seats.iter_mut().find(|seat| seat.id == "C5").expect("C5 exists");
    behind_the_pillar.restricted = true;
    behind_the_pillar.price = 25;

    // Row D follows the curve of the circle, from the left to the right.
    for number in 1..=9 {
        let angle = f64::from(165 - 15 * i32::from(number)).to_radians();
        let (x, y) = (400.0 + 170.0 * angle.cos(), 250.0 + 170.0 * angle.sin());
        seats.push(seat('D', number, "circle", 40, x.round() as i32, y.round() as i32, Shape::Circle));
    }

    for number in 1..=10 {
        seats.push(seat('G', number, "gallery", 15, 155 + 45 * i32::from(number), 461, Shape::Bench));
    }

    // The seats of a box are in the coordinates of its group.
    for row in ['L', 'R'] {
        for number in 1..=3 {
            seats.push(seat(row, number, "boxes", 75, 40 * (i32::from(number) - 1), 0, Shape::Box));
        }
    }
    seats.push(seat('W', 1, "boxes", 50, 676, 203, Shape::Space));
    seats.push(seat('W', 2, "boxes", 50, 706, 203, Shape::Space));

    seats.push(seat('S', 1, "stage", 90, 385, 36, Shape::Stage));

    seats
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Order {
    pub id: u32,
    pub name: String,
    pub email: String,
    pub seats: Vec<String>,
    pub total: u32,
}

/// The orders, which the test reads as the server has them.
#[derive(Debug)]
pub struct Reservations(Mutex<Vec<Order>>);

impl Default for Reservations {
    /// The box office holds a few seats before the sale opens.
    fn default() -> Self {
        Self(Mutex::new(vec![Order {
            id: 1,
            name: "Box office".to_owned(),
            email: "boxoffice@orpheum.test".to_owned(),
            seats: ["B7", "B8", "D1", "L3", "G10"].map(str::to_owned).to_vec(),
            total: 0,
        }]))
    }
}

impl Reservations {
    pub fn orders(&self) -> MutexGuard<'_, Vec<Order>> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub fn taken(&self) -> BTreeSet<String> {
        self.orders().iter().flat_map(|order| order.seats.clone()).collect()
    }

    /// Reserve the seats for one order, or return the first seat that isn't free.
    fn reserve(&self, name: String, email: String, wanted: Vec<String>) -> Result<Order, String> {
        let house = seats();
        let mut orders = self.orders();
        let mut total = 0;
        for id in &wanted {
            let seat = house.iter().find(|seat| seat.id == *id).ok_or_else(|| id.clone())?;
            if orders.iter().any(|order| order.seats.contains(id)) {
                return Err(id.clone());
            }
            total += seat.price;
        }

        let order = Order {
            id: orders.len() as u32 + 1,
            name,
            email,
            seats: wanted,
            total,
        };
        orders.push(order.clone());

        Ok(order)
    }
}

#[laravel::query]
pub struct Chart {
    /// `rotated`, `balcony`, or `large`: another way to look at the same chart.
    view: Option<String>,
    /// Seats to choose when the page opens, as the embedded chart passes them on.
    seats: Option<String>,
}

/// A seat as the chart draws it.
#[derive(Debug, Serialize)]
struct Drawn {
    #[serde(flatten)]
    seat: Seat,
    taken: bool,
    section_name: &'static str,
}

fn drawn(reservations: &Reservations) -> Vec<Drawn> {
    let taken = reservations.taken();

    seats()
        .into_iter()
        .map(|seat| Drawn {
            taken: taken.contains(&seat.id),
            section_name: SECTIONS.iter().find(|(id, _)| *id == seat.section).map_or("", |(_, name)| name),
            seat,
        })
        .collect()
}

/// The seats that the page offers first, of which the box office already holds one.
const OFFERS: [&str; 10] = ["B4", "B5", "A4", "A5", "D5", "C3", "B7", "L2", "S1", "W1"];

async fn book(reservations: Inject<Reservations>, Query(query): Query<Chart>) -> View {
    let view_name = query.view.filter(|view| ["rotated", "balcony", "large"].contains(&view.as_str()));

    view(
        "book",
        data! { seats => drawn(&reservations), offers => OFFERS, view => view_name, preselected => query.seats },
    )
}

async fn embed(reservations: Inject<Reservations>) -> View {
    view("embed", data! { seats => drawn(&reservations) })
}

#[laravel::input]
#[validate(anyone)]
pub struct Checkout {
    #[validate(required, max_length(60))]
    name: String,
    #[validate(required, email)]
    email: String,
    #[validate(required, label = "seats")]
    seats: String,
}

async fn checkout(reservations: Inject<Reservations>, input: ValidRequest<Checkout>) -> Redirect {
    let (form, request) = input.into_parts();
    let wanted = form.seats.split(',').map(|seat| seat.trim().to_owned()).collect();

    match reservations.reserve(form.name, form.email, wanted) {
        Ok(order) => Redirect::to(format!("/orders/{}", order.id)),
        Err(seat) => Redirect::back().with("problem", format!("Seat {seat} was just taken.")).with_input(&request),
    }
}

async fn order(reservations: Inject<Reservations>, Params(id): Params<u32>) -> laravel::Result<View> {
    let order = reservations.orders().iter().find(|order| order.id == id).cloned().or_abort(404)?;

    Ok(view("order", data! { order }))
}

#[laravel::query]
pub struct From {
    seat: Option<String>,
}

async fn section(
    reservations: Inject<Reservations>,
    Params(id): Params<String>,
    Query(from): Query<From>,
) -> laravel::Result<View> {
    let (_, name) = SECTIONS.iter().find(|(section, _)| *section == id).or_abort(404)?;
    let taken = reservations.taken();
    let seats: Vec<_> = seats().into_iter().filter(|seat| seat.section == id).collect();
    let free = seats.iter().filter(|seat| !taken.contains(&seat.id)).count();
    let from = from.seat.filter(|id| seats.iter().any(|seat| seat.id == *id));

    Ok(view("section", data! { name, seats, free, from }))
}
