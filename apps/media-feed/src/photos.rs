//! The photos, which the routes draw, so a test can make one slow, missing, or of the wrong type.

use std::collections::HashMap;
use std::sync::{Mutex, MutexGuard, PoisonError};

use laravel::container::Inject;
use laravel::prelude::*;
use laravel::view::Html;

/// An 8 by 8 pixel PNG of one color.
const PNG: [u8; 74] = [
    0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a, 0x00, 0x00, 0x00, 0x0d, 0x49, 0x48, 0x44, 0x52, 0x00, 0x00, 0x00,
    0x08, 0x00, 0x00, 0x00, 0x08, 0x08, 0x02, 0x00, 0x00, 0x00, 0x4b, 0x6d, 0x29, 0xdc, 0x00, 0x00, 0x00, 0x11, 0x49,
    0x44, 0x41, 0x54, 0x78, 0xda, 0x63, 0xd0, 0xcf, 0xdf, 0x8a, 0x15, 0x31, 0x0c, 0x2d, 0x09, 0x00, 0xfc, 0x28, 0x54,
    0xc1, 0x0b, 0x90, 0x3b, 0xbf, 0x00, 0x00, 0x00, 0x00, 0x49, 0x45, 0x4e, 0x44, 0xae, 0x42, 0x60, 0x82,
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Fault {
    /// A `404` with an HTML page, as the application answers for any missing file.
    Missing,
    /// A `404` whose body is still an image, as some image servers answer.
    MissingWithImage,
    /// A `200` with the photo, sent as `text/plain`.
    Mistyped,
}

#[derive(Debug, Default)]
struct State {
    faults: HashMap<String, Fault>,
    delays: HashMap<String, u64>,
    served: Vec<String>,
}

#[derive(Debug, Default)]
pub struct Photos(Mutex<State>);

impl Photos {
    fn state(&self) -> MutexGuard<'_, State> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub fn slow_down(&self, name: &str, milliseconds: u64) {
        self.state().delays.insert(name.to_owned(), milliseconds);
    }

    pub fn break_with(&self, name: &str, fault: Fault) {
        self.state().faults.insert(name.to_owned(), fault);
    }

    /// How many times the photo was sent, in any size.
    pub fn served(&self, name: &str) -> usize {
        self.state().served.iter().filter(|served| *served == name).count()
    }
}

#[laravel::query]
pub struct Size {
    w: Option<u32>,
}

pub(crate) async fn show(photos: Inject<Photos>, Params(name): Params<String>, Query(size): Query<Size>) -> Response {
    let (delay, fault) = {
        let state = photos.state();

        (state.delays.get(&name).copied().unwrap_or(0), state.faults.get(&name).copied())
    };
    if delay > 0 {
        laravel::task::sleep(laravel::time::Span::new().milliseconds(delay as i64)).await;
    }
    photos.state().served.push(name.clone());

    let width = size.w.unwrap_or(640).clamp(16, 2400);
    let (body, kind) = if name.ends_with(".png") {
        (PNG.to_vec(), "image/png")
    } else {
        (draw(&name, width).into_bytes(), "image/svg+xml")
    };

    match fault {
        Some(Fault::Missing) => Html::raw("<!doctype html><title>Not found</title><h1>This photo is gone</h1>")
            .with_status(StatusCode::NOT_FOUND)
            .into_response(),
        Some(Fault::MissingWithImage) => {
            Response::new(body).with_header("content-type", kind).with_status(StatusCode::NOT_FOUND)
        }
        Some(Fault::Mistyped) => Response::new(body).with_header("content-type", "text/plain"),
        None => Response::new(body).with_headers([("content-type", kind), ("cache-control", "private, max-age=300")]),
    }
}

/// A photo of `width` pixels in a 4 to 3 frame, in a color that depends on its name.
fn draw(name: &str, width: u32) -> String {
    let hue = name.bytes().fold(0_u32, |hue, byte| (hue * 31 + u32::from(byte)) % 360);
    let height = width * 3 / 4;
    let label = name.split('.').next().unwrap_or(name);

    format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="{width}" height="{height}" viewBox="0 0 400 300">
<defs><linearGradient id="sky" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="hsl({hue} 70% 78%)"/><stop offset="1" stop-color="hsl({hue} 55% 42%)"/></linearGradient></defs>
<rect width="400" height="300" fill="url(#sky)"/>
<circle cx="310" cy="80" r="34" fill="hsl({sun} 90% 88%)"/>
<path d="M0 300 L120 150 L210 240 L290 170 L400 300 Z" fill="hsl({hue} 45% 28%)"/>
<text x="16" y="284" font-family="sans-serif" font-size="18" fill="#fff">{label}</text>
</svg>"##,
        sun = (hue + 40) % 360,
    )
}

/// Each person's picture is a photo too, so the browser follows a redirect to it.
pub(crate) async fn avatar(Params(user): Params<String>) -> Redirect {
    Redirect::to(format!("/photos/avatar-{user}.svg?w=96"))
}

/// The logo has a `viewBox` but no size of its own, since the page gives it one.
pub(crate) async fn logo() -> Response {
    Response::new(
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 32 32"><circle cx="16" cy="16" r="14" fill="#f4b740"/><circle cx="16" cy="16" r="6" fill="#fff"/></svg>"##,
    )
    .with_headers([("content-type", "image/svg+xml"), ("cache-control", "private, max-age=300")])
}
