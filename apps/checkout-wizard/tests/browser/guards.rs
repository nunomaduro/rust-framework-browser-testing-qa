use crate::support::*;

/// A step ahead of the first unfinished one sends the user back to it.
async fn sends_back(app: Application, finished: usize, path: &str, lands: &str) {
    let page = app.visit("/checkout/account").await;
    if finished >= 1 {
        page.fill("name", "Taylor")
            .fill("email", "taylor@example.com")
            .press("Continue")
            .assert_path_is("/checkout/shipping")
            .await;
    }
    if finished >= 2 {
        page.fill("address", "1 Main Street")
            .fill("postcode", "1000-001")
            .select("country", "pt")
            .radio("method", "standard")
            .press("Continue")
            .assert_path_is("/checkout/payment")
            .await;
    }

    page.navigate(path)
        .assert_path_is(lands)
        .assert_see_in("[role=status]", "Finish this step first.")
        .await;
}

cases!(sends_back {
    shipping_needs_the_account: (0, "/checkout/shipping", "/checkout/account"),
    payment_needs_the_account: (0, "/checkout/payment", "/checkout/account"),
    review_needs_the_account: (0, "/checkout/review", "/checkout/account"),
    payment_needs_shipping: (1, "/checkout/payment", "/checkout/shipping"),
    review_needs_shipping: (1, "/checkout/review", "/checkout/shipping"),
    review_needs_payment: (2, "/checkout/review", "/checkout/payment"),
});

/// Steps already finished, and the current one, stay open.
async fn allows(app: Application, path: &str, title: &str) {
    app.visit("/checkout/account")
        .fill("name", "Taylor")
        .fill("email", "taylor@example.com")
        .press("Continue")
        .assert_path_is("/checkout/shipping")
        .fill("address", "1 Main Street")
        .fill("postcode", "1000-001")
        .select("country", "pt")
        .radio("method", "standard")
        .press("Continue")
        .assert_path_is("/checkout/payment")
        .navigate(path)
        .assert_path_is(path)
        .assert_title(title)
        .assert_dont_see("Finish this step first.")
        .await;
}

cases!(allows {
    a_finished_account_stays_open: ("/checkout/account", "Step 1: Account"),
    finished_shipping_stays_open: ("/checkout/shipping", "Step 2: Shipping"),
    the_current_payment_step_is_open: ("/checkout/payment", "Step 3: Payment"),
});

#[laravel::test]
async fn a_step_a_user_hasnt_reached_has_no_link(app: Application) {
    app.visit("/checkout/account")
        .fill("name", "Taylor")
        .fill("email", "taylor@example.com")
        .press("Continue")
        .assert_path_is("/checkout/shipping")
        .assert_see_in("@step-payment", "Payment")
        .assert_not_present("[data-test=step-payment] a")
        .assert_not_present("[data-test=step-review] a")
        .await;
}

#[laravel::test]
async fn confirming_without_the_steps_is_sent_back(app: Application) {
    // A forged confirm form, as a user who saved the review page might send...
    app.visit("/checkout/account")
        .execute("() => { const f = document.querySelector('form[action=\"/checkout/reset\"]'); f.action = '/checkout/confirm'; f.insertAdjacentHTML('beforeend', '<input name=terms value=yes>'); }")
        .press("Start over")
        .assert_path_is("/checkout/account")
        .assert_see("Finish this step first.")
        .await;
}

#[laravel::test]
async fn each_test_starts_a_fresh_checkout(app: Application) {
    app.visit("/checkout/review")
        .assert_path_is("/checkout/account")
        .assert_value("name", "")
        .await;
}

#[laravel::test]
async fn an_unknown_order_is_not_found(app: Application) {
    app.visit("/orders/1001").assert_title_contains("404").await;
}

/// After the review is reached, every step stays open.
async fn reviewed_allows(app: Application, path: &str, title: &str) {
    app.visit("/checkout/account")
        .fill("name", "Taylor")
        .fill("email", "taylor@example.com")
        .press("Continue")
        .assert_path_is("/checkout/shipping")
        .fill("address", "1 Main Street")
        .fill("postcode", "1000-001")
        .select("country", "pt")
        .radio("method", "standard")
        .press("Continue")
        .assert_path_is("/checkout/payment")
        .radio("pay_with", "card")
        .fill("card", "4242424242424242")
        .fill("expiry", "12/30")
        .press("Review order")
        .assert_path_is("/checkout/review")
        .navigate(path)
        .assert_path_is(path)
        .assert_title(title)
        .assert_count("#progress li.done", 3)
        .await;
}

cases!(reviewed_allows {
    the_review_keeps_the_account_open: ("/checkout/account", "Step 1: Account"),
    the_review_keeps_shipping_open: ("/checkout/shipping", "Step 2: Shipping"),
    the_review_keeps_payment_open: ("/checkout/payment", "Step 3: Payment"),
    the_review_is_open: ("/checkout/review", "Step 4: Review"),
});

#[laravel::test]
async fn a_failed_step_doesnt_unlock_the_next(app: Application) {
    app.visit("/checkout/account")
        .fill("name", "Taylor")
        .fill("email", "taylor@example.com")
        .press("Continue")
        .assert_path_is("/checkout/shipping")
        .press("Continue")
        .assert_present("#address-error")
        .navigate("/checkout/payment")
        .assert_path_is("/checkout/shipping")
        .await;
}
