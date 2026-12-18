//! A four-step checkout kept in the session: account, shipping, payment, and review. A step
//! can't be skipped, the review links back to each step, and the total depends on the answers.

use laravel::foundation::ApplicationBuilder;
use laravel::prelude::*;
use laravel::view::View;
use serde::{Deserialize, Serialize};

pub mod testing;

pub fn configure() -> ApplicationBuilder {
    Application::configure().with_routing(|routing, _| {
        routing.web(routes);
    })
}

fn routes(route: &mut Router) {
    route.get("/", || async { Redirect::to("/checkout/account") });
    route.get("/checkout/account", account_form);
    route.post("/checkout/account", save_account);
    route.get("/checkout/shipping", shipping_form);
    route.post("/checkout/shipping", save_shipping);
    route.get("/checkout/payment", payment_form);
    route.post("/checkout/payment", save_payment);
    route.get("/checkout/review", review);
    route.post("/checkout/confirm", confirm);
    route.post("/checkout/reset", reset);
    route.get("/orders/{number}", placed);
}

/// The steps in order, with their paths and titles.
const STEPS: [(&str, &str); 4] = [
    ("account", "Account"),
    ("shipping", "Shipping"),
    ("payment", "Payment"),
    ("review", "Review"),
];

#[laravel::input]
#[validate(anyone)]
#[derive(Serialize, Clone)]
pub struct Account {
    #[validate(required, min_length(2), max_length(50))]
    name: String,
    #[transform(lowercase)]
    #[validate(required, email)]
    email: String,
}

#[laravel::input]
#[validate(anyone)]
#[derive(Serialize, Clone)]
pub struct Shipping {
    #[validate(required, min_length(5), max_length(100))]
    address: String,
    #[validate(required, regex(r"\A[A-Z0-9 -]{3,10}\z"))]
    #[transform(uppercase)]
    postcode: String,
    #[validate(required, one_of(["pt", "uk", "us", "jp"]))]
    country: String,
    #[validate(required, one_of(["standard", "express", "pickup"]))]
    method: String,
    #[serde(default)]
    gift: bool,
}

#[laravel::input]
#[validate(anyone)]
#[derive(Serialize, Clone)]
pub struct Payment {
    #[validate(required, one_of(["card", "invoice"]))]
    pay_with: String,
    #[validate(regex(r"\A[0-9]{16}\z"))]
    card: Option<String>,
    #[validate(regex(r"\A(0[1-9]|1[0-2])/[0-9]{2}\z"))]
    expiry: Option<String>,
    #[validate(max_length(30))]
    company: Option<String>,
}

#[derive(Serialize, Deserialize, Default)]
struct Answers {
    account: Option<serde_json::Value>,
    shipping: Option<serde_json::Value>,
    payment: Option<serde_json::Value>,
}

fn answers(session: &Session) -> Answers {
    session.get("checkout").unwrap_or_default()
}

/// The first step the user hasn't finished.
fn first_open_step(answers: &Answers) -> &'static str {
    if answers.account.is_none() {
        "account"
    } else if answers.shipping.is_none() {
        "shipping"
    } else if answers.payment.is_none() {
        "payment"
    } else {
        "review"
    }
}

/// Send the user back to the first unfinished step when they jump ahead of it.
fn guard(answers: &Answers, step: &str) -> Option<Redirect> {
    let open = first_open_step(answers);
    let index = |name: &str| STEPS.iter().position(|(path, _)| *path == name).unwrap_or(0);
    (index(step) > index(open))
        .then(|| Redirect::to(&format!("/checkout/{open}")).with("status", "Finish this step first."))
}

fn step_view(name: &str, step: &str, answers: &Answers, extra: serde_json::Value) -> View {
    let done: Vec<&str> = [
        answers.account.as_ref().map(|_| "account"),
        answers.shipping.as_ref().map(|_| "shipping"),
        answers.payment.as_ref().map(|_| "payment"),
    ]
    .into_iter()
    .flatten()
    .collect();
    view(name, data! { step, steps => STEPS, done, answers, extra })
}

async fn account_form(session: Session) -> View {
    step_view("account", "account", &answers(&session), serde_json::Value::Null)
}

async fn save_account(session: Session, Valid(form): Valid<Account>) -> Redirect {
    let mut answers = answers(&session);
    answers.account = Some(serde_json::to_value(form).unwrap_or_default());
    session.put("checkout", &answers);

    Redirect::to(next(&answers, "shipping"))
}

/// After a step, go on to `step`, or straight back to the review when every step is done.
fn next(answers: &Answers, step: &str) -> String {
    if first_open_step(answers) == "review" {
        "/checkout/review".to_owned()
    } else {
        format!("/checkout/{step}")
    }
}

async fn shipping_form(session: Session) -> laravel::Result<Response> {
    let answers = answers(&session);
    if let Some(redirect) = guard(&answers, "shipping") {
        return Ok(redirect.into_response());
    }
    Ok(step_view("shipping", "shipping", &answers, serde_json::Value::Null).into_response())
}

async fn save_shipping(session: Session, Valid(form): Valid<Shipping>) -> Redirect {
    let mut answers = answers(&session);
    if let Some(redirect) = guard(&answers, "shipping") {
        return redirect;
    }
    answers.shipping = Some(serde_json::to_value(form).unwrap_or_default());
    session.put("checkout", &answers);

    Redirect::to(next(&answers, "payment"))
}

async fn payment_form(session: Session) -> laravel::Result<Response> {
    let answers = answers(&session);
    if let Some(redirect) = guard(&answers, "payment") {
        return Ok(redirect.into_response());
    }
    Ok(step_view("payment", "payment", &answers, serde_json::Value::Null).into_response())
}

async fn save_payment(session: Session, Valid(form): Valid<Payment>) -> laravel::Result<Redirect> {
    let mut answers = answers(&session);
    if let Some(redirect) = guard(&answers, "payment") {
        return Ok(redirect);
    }
    if form.pay_with == "card" && (form.card.is_none() || form.expiry.is_none()) {
        laravel::validation::invalid!(card => "Enter the card number and its expiry date.");
    }
    if form.pay_with == "invoice" && form.company.is_none() {
        laravel::validation::invalid!(company => "Invoices need a company name.");
    }
    answers.payment = Some(serde_json::to_value(form).unwrap_or_default());
    session.put("checkout", &answers);

    Ok(Redirect::to("/checkout/review"))
}

/// The order's price in cents: a 40.00 subtotal, shipping, and a 3.50 gift wrap.
fn prices(shipping: &serde_json::Value) -> (u32, u32, u32) {
    let method = shipping["method"].as_str().unwrap_or_default();
    let country = shipping["country"].as_str().unwrap_or_default();
    let base = match method {
        "express" => 1500,
        "pickup" => 0,
        _ => 500,
    };
    let abroad = match (method, country) {
        ("pickup", _) | (_, "pt") => 0,
        (_, "uk") => 300,
        _ => 1000,
    };
    let gift = if shipping["gift"].as_bool() == Some(true) { 350 } else { 0 };

    (4000, base + abroad, gift)
}

fn money(cents: u32) -> String {
    format!("€{}.{:02}", cents / 100, cents % 100)
}

async fn review(session: Session) -> laravel::Result<Response> {
    let answers = answers(&session);
    if let Some(redirect) = guard(&answers, "review") {
        return Ok(redirect.into_response());
    }
    let (subtotal, shipping, gift) = prices(answers.shipping.as_ref().unwrap_or(&serde_json::Value::Null));
    let extra = serde_json::json!({
        "subtotal": money(subtotal),
        "shipping": money(shipping),
        "gift": money(gift),
        "total": money(subtotal + shipping + gift),
    });
    Ok(step_view("review", "review", &answers, extra).into_response())
}

#[laravel::input]
#[validate(anyone)]
pub struct Confirm {
    #[validate(accepted)]
    #[serde(default)]
    terms: String,
}

async fn confirm(session: Session, Valid(_form): Valid<Confirm>) -> laravel::Result<Redirect> {
    let answers = answers(&session);
    if let Some(redirect) = guard(&answers, "review") {
        return Ok(redirect);
    }
    let orders = session.get::<u32>("orders").unwrap_or(0) + 1;
    session.put("orders", orders);
    let number = 1000 + orders;
    session.put(&format!("order_{number}"), serde_json::to_value(&answers).unwrap_or_default());
    session.forget("checkout");

    Ok(Redirect::to(&format!("/orders/{number}")).with("status", "Thank you for your order!"))
}

async fn reset(session: Session) -> Redirect {
    session.forget("checkout");

    Redirect::to("/checkout/account").with("status", "Started over.")
}

async fn placed(session: Session, Params(number): Params<u32>) -> laravel::Result<View> {
    let order: serde_json::Value = session.get(&format!("order_{number}")).or_abort(404)?;

    Ok(view("placed", data! { number, order }))
}
