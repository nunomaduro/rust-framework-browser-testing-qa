pub use laravel::testing::Page;
pub use laravel::testing::prelude::*;

/// Finish the account step.
pub async fn account(app: &Application) -> Page {
    app.visit("/checkout/account")
        .await
        .fill("name", "Taylor")
        .fill("email", "taylor@example.com")
        .press("Continue")
        .assert_path_is("/checkout/shipping")
        .await
}

/// Finish the account and shipping steps, shipping by `method` to `country`.
pub async fn shipped(app: &Application, country: &str, method: &str, gift: bool) -> Page {
    let mut page = account(app)
        .await
        .fill("address", "1 Main Street")
        .fill("postcode", "1000-001")
        .select("country", country)
        .radio("method", method);
    if gift {
        page = page.check("gift");
    }
    page.press("Continue").assert_path_is("/checkout/payment").await
}

/// Finish every step, paying by card, and land on the review.
pub async fn reviewed(app: &Application, country: &str, method: &str, gift: bool) -> Page {
    shipped(app, country, method, gift)
        .await
        .radio("pay_with", "card")
        .fill("card", "4242424242424242")
        .fill("expiry", "12/30")
        .press("Review order")
        .assert_path_is("/checkout/review")
        .await
}

/// Generate one test per row, each calling `$check` with the row's arguments.
macro_rules! cases {
    ($check:path { $($name:ident: ($($argument:expr),* $(,)?),)* }) => {
        $(
            #[laravel::test]
            async fn $name(app: Application) {
                $check(app, $($argument),*).await;
            }
        )*
    };
}
pub(crate) use cases;
