//! A design system of web components, whose fields, buttons, and dialogs live in nested shadow
//! roots, and a page that books a workshop with them.

use laravel::foundation::ApplicationBuilder;
use laravel::prelude::*;

pub mod testing;

pub fn configure() -> ApplicationBuilder {
    Application::configure().with_routing(|routing, _| {
        routing.web(routes);
    })
}

fn routes(route: &mut Router) {
    route.get("/", || async { view("book", ()) });
    route.post("/book", book);
    route.get("/booked", || async { view("booked", ()) });
    route.get("/gallery", || async { view("gallery", ()) });
    route.get("/declarative", || async { view("declarative", ()) });
    route.get("/components.js", components);
}

#[laravel::input]
#[validate(anyone)]
pub struct Booking {
    #[validate(required, email)]
    email: String,
    #[validate(required, between(1, 5))]
    level: u8,
    lunch: Option<bool>,
    #[validate(required)]
    room: String,
}

async fn book(Valid(form): Valid<Booking>) -> Redirect {
    let lunch = if form.lunch == Some(true) { "with lunch" } else { "without lunch" };
    let summary = format!("{} booked {} at level {} {lunch}", form.email, form.room, form.level);

    Redirect::to("/booked").with("summary", summary)
}

async fn components() -> Response {
    Response::new(include_str!("../resources/js/components.js")).with_header("content-type", "text/javascript")
}
