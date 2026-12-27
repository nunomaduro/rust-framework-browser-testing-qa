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
    /// The names of the modifier keys held during the event.
    pub fn keys(&self) -> Vec<&'static str> {
        [("Shift", self.shift_key), ("Control", self.ctrl_key), ("Alt", self.alt_key), ("Meta", self.meta_key)]
            .into_iter()
            .filter_map(|(name, held)| held.then_some(name))
            .collect()
    }
}

/// The middle of an element's box in the window.
pub async fn middle(page: &Page, selector: &str) -> (f64, f64) {
    page.script(&format!(
        "(({{ x, y, width, height }}) => [x + width / 2, y + height / 2])(document.querySelector({selector:?}).getBoundingClientRect())"
    ))
    .await
}
