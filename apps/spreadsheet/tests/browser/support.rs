use std::future::IntoFuture;
use std::panic::AssertUnwindSafe;
use std::sync::Arc;

pub use app::{Ledger, Sheet};
use futures_util::FutureExt as _;
pub use laravel::testing::prelude::*;

/// Give the test a ledger of its own, which it reads as the server has it.
pub fn ledger(app: &Application) -> Arc<Ledger> {
    app.swap(Ledger::default())
}

/// Give the test a ledger that starts with another sheet.
pub fn ledger_with(app: &Application, sheet: Sheet) -> Arc<Ledger> {
    app.swap(Ledger::new(sheet))
}

/// Run steps that should fail, and return the first line of the failure.
///
/// A `#[should_panic]` test can't look at the page after the failure, and this can.
pub async fn failure(steps: impl IntoFuture) -> String {
    let panic = AssertUnwindSafe(async { drop(steps.await) })
        .catch_unwind()
        .await
        .expect_err("the steps should fail");
    let message = panic.downcast_ref::<String>().cloned().unwrap_or_default();

    message.lines().next().unwrap_or_default().to_owned()
}

/// A script that returns exactly what a cell shows, where `assert_see_in` would also find `100` in `1,100`.
pub fn cell(name: &str) -> String {
    format!("document.getElementById('{name}').textContent")
}

/// A script that returns what was typed into a cell, such as its formula.
pub fn typed(name: &str) -> String {
    format!("ledger.cell('{name}')")
}

/// A script that returns the names of the selected cells, in order.
pub const SELECTED: &str = "ledger.selected()";

/// What the save state says once the server has the sheet.
pub const SAVED: &str = "All changes saved";
