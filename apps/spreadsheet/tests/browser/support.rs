use std::future::IntoFuture;
use std::panic::AssertUnwindSafe;
pub use app::{Ledger, Sheet};
use futures_util::FutureExt as _;
pub use laravel::testing::prelude::*;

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

/// A script that returns the names of the selected cells, in order.
pub const SELECTED: &str = "ledger.selected()";

/// What the save state says once the server has the sheet.
pub const SAVED: &str = "All changes saved";
