//! An invoice editor whose form posts nested data: a client with an address, line items that the
//! user adds, removes, and reorders, a payment schedule, taxes, and tags. A saved invoice shows
//! exactly the structure the server received.

use std::sync::{Mutex, MutexGuard, PoisonError};

use laravel::container::Inject;
use laravel::foundation::ApplicationBuilder;
use laravel::http::UploadedFile;
use laravel::prelude::*;
use laravel::time::civil::Date;
use laravel::validation::ValidRequest;
use laravel::view::View;
use serde::Serialize;
use serde_json::{Map, Value};

pub mod testing;

pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .with_services(|services| {
            services.instance(Invoices::default());
        })
        .with_routing(|routing, _| {
            routing.web(routes);
        })
}

fn routes(route: &mut Router) {
    route.get("/", || async { Redirect::to("/invoices") });
    route.get("/invoices", index);
    route.get("/invoices/new", editor);
    route.get("/invoices/preview", preview);
    route.post("/invoices", store);
    route.post("/invoices/draft", draft);
    route.post("/invoices/send", send);
    route.get("/invoices/{id}", show);
    route.post("/invoices/{id}/attachments", attach);
    route.get("/clients/{vat}", client);
    route.get("/terms", || async { view("terms", data! {}) });
    route.get("/images/post.svg", || async {
        Response::new(POST_ICON).with_header("content-type", "image/svg+xml")
    });
}

const POST_ICON: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" width="40" height="28" viewBox="0 0 40 28"><rect width="40" height="28" rx="3" fill="#0a5bd3"/><path d="M4 5l16 11L36 5" fill="none" stroke="#fff" stroke-width="2"/></svg>"##;

/// The percentage each tax adds to the discounted subtotal. A withholding takes some away.
pub const TAXES: [(&str, f64); 5] = [
    ("vat", 23.0),
    ("city tax", 2.0),
    ("eco \"green\" levy", 1.0),
    ("withholding[11.5]", -11.5),
    ("reverse", 0.0),
];

#[derive(Debug, Clone, Serialize)]
pub struct Invoice {
    pub id: u32,
    pub status: &'static str,
    /// The path that the form was posted to, which the pressed button chooses.
    pub posted_to: &'static str,
    pub number: String,
    pub total: String,
    /// The form's input as the server read it, before any typing or defaults.
    pub received: Value,
    pub attachments: Vec<Attachment>,
}

#[derive(Debug, Clone, Serialize)]
pub struct Attachment {
    pub label: String,
    pub name: String,
    pub size: u64,
}

#[derive(Debug, Default)]
pub struct Invoices(Mutex<Vec<Invoice>>);

impl Invoices {
    pub fn all(&self) -> MutexGuard<'_, Vec<Invoice>> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

#[laravel::query]
pub struct Search {
    q: Option<String>,
}

async fn index(invoices: Inject<Invoices>, Query(search): Query<Search>) -> View {
    let q = search.q.unwrap_or_default();
    let needle = q.to_lowercase();
    let invoices: Vec<_> = invoices
        .all()
        .iter()
        .filter(|invoice| {
            let client = invoice.received["client"]["name"].as_str().unwrap_or_default();

            client.to_lowercase().contains(&needle) || invoice.number.to_lowercase().contains(&needle)
        })
        .cloned()
        .collect();

    view("index", data! { invoices, q })
}

async fn editor() -> View {
    view("editor", data! { today => laravel::time::today() })
}

/// The clients the registry knows: a VAT number, a name, a street, a city, and a country.
const CLIENTS: [[&str; 5]; 2] = [
    ["PT501234567", "Acme, Lda", "Rua Augusta 12", "Lisbon", "Portugal"],
    ["ES123456789", "Molinos \"El Viento\" SL", "Calle Mayor 3", "Madrid", "Spain"],
];

/// Look a client up by VAT number. The registry is slow to answer.
async fn client(Params(vat): Params<String>) -> laravel::Result<Json<Value>> {
    laravel::task::sleep(300.milliseconds()).await;
    let [_, name, street, city, country] = CLIENTS.iter().find(|client| client[0] == vat).or_abort(404)?;

    Ok(Json(serde_json::json!({ "name": name, "street": street, "city": city, "country": country })))
}

async fn preview() -> View {
    view("preview", data! {})
}

#[laravel::input]
#[validate(anyone)]
pub struct InvoiceForm {
    number: Number,
    client: Client,
    #[validate(email)]
    email: Option<String>,
    dates: Dates,
    #[validate(required, one_of(["EUR", "GBP", "CHF", "USD", "CAD"]))]
    currency: String,
    #[validate(required)]
    terms: String,
    #[serde(default)]
    taxes: Vec<String>,
    #[serde(default)]
    #[validate(max_items(3))]
    tags: Vec<String>,
    discount: Discount,
    late_fee: Option<LateFee>,
    #[serde(default)]
    #[validate(required, max_items(20))]
    items: Vec<Item>,
    #[serde(default)]
    schedule: Vec<Installment>,
    deposit: Option<String>,
    #[validate(max_length(200))]
    notes: Option<String>,
}

#[laravel::input]
pub struct Number {
    #[validate(required, alpha, max_length(3), label = "prefix")]
    prefix: String,
    #[validate(required, between(2000, 2100), label = "year")]
    year: u16,
    #[validate(required, label = "sequence")]
    sequence: String,
}

#[laravel::input]
pub struct Client {
    #[validate(required, max_length(60), label = "client name")]
    name: String,
    #[validate(email, label = "billing email")]
    email: Option<String>,
    #[validate(max_length(12))]
    vat: Option<String>,
    address: Option<Address>,
}

#[laravel::input]
pub struct Address {
    street: Option<String>,
    #[validate(required_with(street), label = "city")]
    city: Option<String>,
    country: Option<String>,
}

#[laravel::input]
pub struct Dates {
    #[validate(required, label = "issue date")]
    issued: Date,
    #[validate(required, after_or_equal(issued), label = "due date")]
    due: Date,
}

#[laravel::input]
pub struct Discount {
    #[validate(required, between(0, 100), label = "discount")]
    percent: f64,
}

#[laravel::input]
pub struct LateFee {
    #[validate(between(0, 25), label = "late fee")]
    percent: Option<f64>,
}

#[laravel::input]
pub struct Item {
    #[validate(required, max_length(80), label = "description")]
    description: String,
    #[validate(required, min_value(1), label = "quantity")]
    qty: u32,
    #[validate(required, min_value(0), label = "price")]
    price: f64,
}

#[laravel::input]
pub struct Installment {
    #[validate(required, label = "installment")]
    label: String,
    #[validate(required, between(1, 100), label = "share")]
    percent: f64,
}

impl InvoiceForm {
    /// What the client owes, which the editor's script computes the same way.
    fn total(&self) -> f64 {
        let subtotal: f64 = self.items.iter().map(|item| f64::from(item.qty) * item.price).sum();
        let discounted = subtotal * (1.0 - self.discount.percent / 100.0);
        let rate: f64 = TAXES
            .iter()
            .filter(|(tax, _)| self.taxes.iter().any(|chosen| chosen == tax))
            .map(|(_, rate)| rate)
            .sum();
        let deposit: f64 = self
            .deposit
            .as_deref()
            .and_then(|deposit| deposit.replace(',', "").parse().ok())
            .unwrap_or_default();

        discounted * (1.0 + rate / 100.0) - deposit
    }
}

async fn store(invoices: Inject<Invoices>, input: ValidRequest<InvoiceForm>) -> laravel::Result<Redirect> {
    save(&invoices, input, "Draft", "/invoices")
}

async fn draft(invoices: Inject<Invoices>, input: ValidRequest<InvoiceForm>) -> laravel::Result<Redirect> {
    save(&invoices, input, "Draft", "/invoices/draft")
}

async fn send(invoices: Inject<Invoices>, input: ValidRequest<InvoiceForm>) -> laravel::Result<Redirect> {
    save(&invoices, input, "Sent", "/invoices/send")
}

fn save(
    invoices: &Invoices,
    input: ValidRequest<InvoiceForm>,
    status: &'static str,
    posted_to: &'static str,
) -> laravel::Result<Redirect> {
    let (form, request) = input.into_parts();
    let shares: f64 = form.schedule.iter().map(|installment| installment.percent).sum();
    if !form.schedule.is_empty() && (shares - 100.0).abs() > f64::EPSILON {
        let last = form.schedule.len() - 1;

        laravel::validation::invalid!(format!("schedule.{last}.percent") => "The shares must add up to 100%.");
    }

    let mut received: Map<String, Value> = request.parse()?;
    received.remove("_token");

    let mut all = invoices.all();
    let id = all.len() as u32 + 1;
    all.push(Invoice {
        id,
        status,
        posted_to,
        number: format!("{}-{}-{}", form.number.prefix, form.number.year, form.number.sequence),
        total: format!("{:.2}", form.total()),
        received: Value::Object(received),
        attachments: Vec::new(),
    });

    Ok(Redirect::to(format!("/invoices/{id}")).with("status", format!("Invoice saved as {}.", status.to_lowercase())))
}

async fn show(invoices: Inject<Invoices>, Params(id): Params<u32>) -> laravel::Result<View> {
    let invoice = invoices.all().iter().find(|invoice| invoice.id == id).cloned().or_abort(404)?;
    let received_json = serde_json::to_string_pretty(&invoice.received)?;
    // Without a type to read them into, the rows stay a map from each row's index to its fields.
    let mut lines: Vec<(usize, Value)> = invoice.received["items"]
        .as_object()
        .into_iter()
        .flatten()
        .map(|(index, line)| (index.parse().unwrap_or(usize::MAX), line.clone()))
        .collect();
    lines.sort_by_key(|(index, _)| *index);
    let lines: Vec<Value> = lines.into_iter().map(|(_, line)| line).collect();

    Ok(view("show", data! { invoice, lines, received_json }))
}

#[laravel::input]
#[validate(anyone)]
pub struct Attach {
    attachment: NewAttachment,
}

#[laravel::input]
pub struct NewAttachment {
    #[validate(required, max_length(40), label = "label")]
    label: String,
    #[validate(required, max_kilobytes(64), label = "file")]
    file: UploadedFile,
}

async fn attach(invoices: Inject<Invoices>, Params(id): Params<u32>, Valid(form): Valid<Attach>) -> laravel::Result<Redirect> {
    let mut all = invoices.all();
    let invoice = all.iter_mut().find(|invoice| invoice.id == id).or_abort(404)?;
    invoice.attachments.push(Attachment {
        label: form.attachment.label,
        name: form.attachment.file.client_name().to_owned(),
        size: form.attachment.file.size(),
    });

    Ok(Redirect::to(format!("/invoices/{id}")).with("status", "Attachment added."))
}
