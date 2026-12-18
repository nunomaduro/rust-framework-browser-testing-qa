use crate::support::*;

/// A step ahead of the first unfinished one sends the user back to it.
async fn sends_back(app: Application, finished: usize, path: &str, lands: &str) {
    let page = match finished {
        0 => app.visit("/checkout/account").await,
        1 => account(&app).await,
        _ => shipped(&app, "pt", "standard", false).await,
    };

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
    shipped(&app, "pt", "standard", false)
        .await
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
    account(&app)
        .await
        .assert_see_in("@step-payment", "Payment")
        .assert_not_present("[data-test=step-payment] a")
        .assert_not_present("[data-test=step-review] a")
        .await;
}

#[laravel::test]
async fn confirming_without_the_steps_is_sent_back(app: Application) {
    let page = app.visit("/checkout/account").await;
    // A forged confirm form, as a user who saved the review page might send...
    page.script("() => { const f = document.querySelector('form[action=\"/checkout/reset\"]'); f.action = '/checkout/confirm'; f.insertAdjacentHTML('beforeend', '<input name=terms value=yes>'); }")
        .await;

    page.press("Start over")
        .assert_path_is("/checkout/account")
        .assert_see("Finish this step first.")
        .await;
}

#[laravel::test]
async fn each_test_starts_a_fresh_checkout(app: Application) {
    app.visit("/checkout/review")
        .await
        .assert_path_is("/checkout/account")
        .assert_value("name", "")
        .await;
}

#[laravel::test]
async fn an_unknown_order_is_not_found(app: Application) {
    app.visit("/orders/1001").await.assert_title_contains("404").await;
}

/// After the review is reached, every step stays open.
async fn reviewed_allows(app: Application, path: &str, title: &str) {
    reviewed(&app, "pt", "standard", false)
        .await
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
    account(&app)
        .await
        .press("Continue")
        .assert_present("#address-error")
        .navigate("/checkout/payment")
        .assert_path_is("/checkout/shipping")
        .await;
}
