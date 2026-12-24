use std::sync::Arc;

pub use app::{Order, Reservations};
pub use laravel::testing::Page;
pub use laravel::testing::prelude::*;
use serde::Deserialize;

/// One entry of the page's pointer log, which records every press, click, and drop.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Pointer {
    /// The id of the closest element with one, from the event's target up.
    pub target: String,
    /// The tag of the event's own target.
    pub tag: String,
    pub client_x: f64,
    pub client_y: f64,
    pub offset_x: f64,
    pub offset_y: f64,
    pub button: i8,
    pub buttons: u8,
    pub detail: i32,
    pub shift_key: bool,
    pub ctrl_key: bool,
    pub alt_key: bool,
    pub meta_key: bool,
    /// The text that a drop carries.
    pub data: Option<String>,
}

impl Pointer {
    /// The mouse events' place in the window, which the browser gives in whole pixels.
    pub fn at(&self) -> (f64, f64) {
        (self.client_x, self.client_y)
    }

    /// The names of the modifier keys held during the event.
    pub fn keys(&self) -> Vec<&'static str> {
        [("Shift", self.shift_key), ("Control", self.ctrl_key), ("Alt", self.alt_key), ("Meta", self.meta_key)]
            .into_iter()
            .filter_map(|(name, held)| held.then_some(name))
            .collect()
    }
}

/// The logged events of one type, in order.
pub async fn events(page: &Page, kind: &str) -> Vec<Pointer> {
    page.script(&format!("events.filter((event) => event.type === '{kind}')")).await
}

/// The last logged event of one type.
pub async fn last(page: &Page, kind: &str) -> Pointer {
    events(page, kind).await.pop().unwrap_or_else(|| panic!("the page logged no `{kind}` event"))
}

/// The types of the logged events among `kinds`, in order.
pub async fn kinds(page: &Page, kinds: &[&str]) -> Vec<String> {
    let all: Vec<String> = page.script("events.map((event) => event.type)").await;

    all.into_iter().filter(|kind| kinds.contains(&kind.as_str())).collect()
}

/// The seats in the basket, in its order.
pub async fn chosen(page: &Page) -> Vec<String> {
    page.script("seatMap.chosen").await
}

/// How far the chart is panned, as the page has it.
pub async fn pan(page: &Page) -> (f64, f64) {
    page.script("seatMap.pan").await
}

/// The middle of an element's box in the window, in the whole pixels that a mouse event has.
pub async fn pixel(page: &Page, selector: &str) -> (f64, f64) {
    let (x, y) = middle(page, selector).await;

    (x.floor(), y.floor())
}

/// The middle of an element's box in the window.
pub async fn middle(page: &Page, selector: &str) -> (f64, f64) {
    page.script(&format!(
        "(({{ x, y, width, height }}) => [x + width / 2, y + height / 2])(document.querySelector({selector:?}).getBoundingClientRect())"
    ))
    .await
}

/// The test's reservations, with the seats that the box office holds, which the test reads as the
/// server has them.
pub fn reservations(app: &Application) -> Arc<Reservations> {
    app.swap(Reservations::default())
}

/// Where the chart's own coordinates are in the window, while the page isn't scrolled or zoomed.
pub const fn in_window(x: f64, y: f64) -> (f64, f64) {
    (x + 24.0, y + 112.0)
}
