//! One long sign-up form with every kind of field and rule, a page of disabled and read-only
//! fields, and a page with two forms whose errors stay apart.

use laravel::foundation::ApplicationBuilder;
use laravel::prelude::*;
use laravel::time::civil::Date;
use laravel::view::View;
use serde::Serialize;

pub mod testing;

pub fn configure() -> ApplicationBuilder {
    Application::configure().with_routing(|routing, _| {
        routing.web(routes);
    })
}

fn routes(route: &mut Router) {
    route.get("/", || async { Redirect::to("/signup") });
    route.get("/signup", signup_form);
    route.post("/signup", signup);
    route.get("/fields", || async { view("fields", ()) });
    route.get("/newsletter", || async { view("newsletter", ()) });
    route.post("/newsletter/subscribe", subscribe);
    route.post("/newsletter/unsubscribe", unsubscribe);
}

async fn signup_form() -> View {
    view("signup", ())
}

#[laravel::input]
#[validate(anyone)]
#[derive(Serialize)]
pub struct Signup {
    #[validate(required, min_length(2), max_length(40))]
    name: String,
    #[transform(lowercase)]
    #[validate(required, email)]
    email: String,
    #[validate(required, between(13, 120))]
    age: u32,
    #[validate(url)]
    website: Option<String>,
    #[validate(before_today)]
    birthday: Option<Date>,
    #[validate(required, hex_color)]
    color: String,
    #[validate(required, one_of(["free", "pro", "team"]))]
    plan: String,
    #[serde(default)]
    #[validate(max_items(2), distinct, each(one_of(["admin", "editor", "viewer"])))]
    roles: Vec<String>,
    #[serde(default)]
    #[validate(required, each(one_of(["rust", "php", "go", "js"])))]
    interests: Vec<String>,
    #[validate(required, one_of(["email", "phone"]))]
    contact: String,
    #[validate(regex(r"\A[0-9]{7,12}\z"))]
    phone: Option<String>,
    #[validate(max_length(200))]
    bio: Option<String>,
    #[transform(uppercase)]
    #[validate(regex(r"\A[A-Z]{3}[0-9]{2}\z"))]
    coupon: Option<String>,
    #[validate(accepted)]
    #[serde(default)]
    terms: String,
}

async fn signup(Valid(form): Valid<Signup>) -> laravel::Result<View> {
    if form.contact == "phone" && form.phone.is_none() {
        laravel::validation::invalid!(phone => "A phone number is needed to contact you by phone.");
    }

    Ok(view("welcome", data! { form }))
}

#[laravel::input]
#[validate(anyone, form = "subscribe")]
pub struct Subscribe {
    #[validate(required, email)]
    email: String,
}

async fn subscribe(Valid(form): Valid<Subscribe>) -> Redirect {
    Redirect::to("/newsletter").with("status", format!("Subscribed {}.", form.email))
}

#[laravel::input]
#[validate(anyone, form = "unsubscribe")]
pub struct Unsubscribe {
    #[validate(required, min_length(3))]
    reason: String,
}

async fn unsubscribe(Valid(form): Valid<Unsubscribe>) -> Redirect {
    Redirect::to("/newsletter").with("status", format!("Unsubscribed because: {}.", form.reason))
}
