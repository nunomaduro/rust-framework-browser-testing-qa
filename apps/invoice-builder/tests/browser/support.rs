pub use app::{Invoice, Invoices};
pub use laravel::testing::Page;
pub use laravel::testing::prelude::*;
use laravel::time::civil::date;
pub use serde_json::json;

/// Open the editor on 1 March 2027 and add `rows` empty rows.
pub async fn editor(app: &Application, rows: usize) -> Page {
    app.travel_to(date(2027, 3, 1).at(9, 0, 0, 0).in_tz("UTC").expect("the date exists"));
    let page = app.visit("/invoices/new").await;
    for _ in 0..rows {
        page.press("Add item").await;
    }

    page
}

/// Fill what every invoice needs, apart from its items.
pub async fn fill_basics(page: &Page) {
    page.type_in_every("number[prefix]", "INV20270042", 1.milliseconds())
        .fill("client-name", "Acme")
        .fill("dates[due]", "2027-03-31")
        .select("currency", "EUR")
        .radio("terms", "net30")
        .await;
}

pub async fn fill_item(page: &Page, index: usize, description: &str, qty: &str, price: &str) {
    page.fill(&format!("items[{index}][description]"), description)
        .fill(&format!("items[{index}][qty]"), qty)
        .fill(&format!("items[{index}][price]"), price)
        .await;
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
