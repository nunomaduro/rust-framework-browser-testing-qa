//! Widgets that live in the browser: tabs, a modal, an accordion, menus on hover and right
//! click, drag and drop, keyboard shortcuts, a layout that responds to the viewport, and a todo
//! list kept in `localStorage`. The server only serves the pages.

use laravel::foundation::ApplicationBuilder;
use laravel::prelude::*;

pub mod testing;

pub fn configure() -> ApplicationBuilder {
    Application::configure().with_routing(|routing, _| {
        routing.web(|route| {
            for page in ["tabs", "modal", "accordion", "menus", "board", "keyboard", "responsive", "todos", "counter"] {
                route.view(&format!("/{page}"), page);
            }
            route.get("/", || async { Redirect::to("/tabs") });
        });
    })
}
