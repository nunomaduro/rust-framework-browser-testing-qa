use std::sync::Arc;

pub use app::{Invoice, Invoices};
pub use laravel::testing::Page;
pub use laravel::testing::prelude::*;
use laravel::time::civil::date;
pub use serde_json::json;

/// Move the test to 1 March 2027 and give it invoices of its own.
pub fn march(app: &Application) -> Arc<Invoices> {
    app.travel_to(date(2027, 3, 1).at(9, 0, 0, 0).in_tz("UTC").expect("the date exists"));

    app.swap(Invoices::default())
}

/// The CSS for a field with a nested name, since a selector reads the name itself as CSS.
pub fn named(name: &str) -> String {
    format!("[name='{name}']")
}

/// The CSS for a field of the row at `index`.
pub fn item(index: usize, field: &str) -> String {
    named(&format!("items[{index}][{field}]"))
}

/// The script that reads a field of the editor's form by its name.
pub fn element(name: &str) -> String {
    format!("document.forms.invoice.elements[{name:?}]")
}

/// Open the editor and add `rows` empty rows.
pub async fn editor(app: &Application, rows: usize) -> Page {
    let page = app.visit("/invoices/new").await;
    for _ in 0..rows {
        page.press("Add item").await;
    }

    page
}

/// Fill what every invoice needs, apart from its items.
pub async fn fill_basics(page: &Page) {
    page.type_in_every(&named("number[prefix]"), "INV20270042", 1.milliseconds())
        .fill("client-name", "Acme")
        .fill(&named("dates[due]"), "2027-03-31")
        .select("currency", "EUR")
        .radio("terms", "net30")
        .await;
}

pub async fn fill_item(page: &Page, index: usize, description: &str, qty: &str, price: &str) {
    page.fill(&item(index, "description"), description)
        .fill(&item(index, "qty"), qty)
        .fill(&item(index, "price"), price)
        .await;
}

/// The invoice with `id`, as the server stored it.
pub fn saved(invoices: &Invoices, id: u32) -> Invoice {
    invoices.all().iter().find(|invoice| invoice.id == id).cloned().expect("the invoice is saved")
}

/// An invoice that someone saved earlier.
pub fn draft(id: u32) -> Invoice {
    Invoice {
        id,
        status: "Draft",
        posted_to: "/invoices/draft",
        number: format!("INV-2027-{id:04}"),
        total: "123.00".to_owned(),
        received: json!({
            "client": { "name": "Acme" },
            "currency": "EUR",
            "items": { "0": { "description": "Design", "qty": "1", "unit": "h", "price": "100" } },
        }),
        attachments: Vec::new(),
    }
}
