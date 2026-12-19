//! A mountain hut's guide that adapts to the screen: art direction with `<picture>`, `srcset` and
//! `sizes` picking an image by width, lazy images, a table that turns into cards, container
//! queries, a bottom tab bar on phones, touch-sized targets, a sheet on phones and a popover on
//! desktops, layout changes from `matchMedia`, and a reduce-motion setting.
//!
//! The image route records each image the browser asks for, so tests check what a screen size
//! downloads, not only what it shows.

use std::sync::{Mutex, PoisonError};

use laravel::container::Inject;
use laravel::foundation::ApplicationBuilder;
use laravel::prelude::*;

pub mod testing;

pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .with_services(|services| {
            services.instance(Downloads::default());
        })
        .with_routing(|routing, _| {
            routing.web(routes);
        })
}

fn routes(route: &mut Router) {
    route.get("/", || async { view("home", ()) });
    route.get("/trails", || async { view("trails", ()) });
    route.get("/components", || async { view("components", ()) });
    route.get("/settings", || async { view("settings", ()) });
    route.get("/blank", || async { view("blank", ()) });
    route.get("/img/{name}", image);
}

/// The images the browser has asked for, in order.
#[derive(Default)]
pub struct Downloads(Mutex<Vec<String>>);

impl Downloads {
    pub fn all(&self) -> Vec<String> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner).clone()
    }

    fn record(&self, name: &str) {
        self.0.lock().unwrap_or_else(PoisonError::into_inner).push(name.to_owned());
    }
}

/// Each image's size. The names say what they are for.
const IMAGES: [(&str, u32, u32); 9] = [
    ("hero-portrait.svg", 600, 900),
    ("hero.svg", 1200, 600),
    ("hero-wide.svg", 2400, 800),
    ("card-400.svg", 400, 300),
    ("card-800.svg", 800, 600),
    ("card-1600.svg", 1600, 1200),
    ("lazy-1.svg", 400, 300),
    ("lazy-2.svg", 400, 300),
    ("lazy-3.svg", 400, 300),
];

/// A placeholder image that names itself, never cached, so each test's browser asks again.
async fn image(downloads: Inject<Downloads>, Params(name): Params<String>) -> laravel::Result<Response> {
    let (name, width, height) = IMAGES.iter().find(|(image, ..)| *image == name).copied().or_abort(404)?;
    downloads.record(name);
    let svg = format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="{width}" height="{height}" viewBox="0 0 {width} {height}"><rect width="100%" height="100%" fill="#8ab"/><text x="20" y="60" font-size="48">{name}</text></svg>"##
    );

    Ok(Response::new(svg)
        .with_header("content-type", "image/svg+xml")
        .with_header("cache-control", "no-store"))
}
