use crate::support::*;

#[laravel::test]
async fn subscribing_shows_a_status(app: Application) {
    app.visit("/newsletter")
        .await
        .fill("#subscribe-email", "taylor@example.com")
        .press("Subscribe")
        .assert_path_is("/newsletter")
        .assert_see_in("[role=status]", "Subscribed taylor@example.com.")
        .await;
}

#[laravel::test]
async fn unsubscribing_shows_a_status(app: Application) {
    app.visit("/newsletter")
        .await
        .fill("reason", "Too many emails")
        .press("Unsubscribe")
        .assert_see_in("[role=status]", "Unsubscribed because: Too many emails.")
        .await;
}

async fn subscribe_error_stays_in_its_form(app: Application, email: &str, message: &str) {
    app.visit("/newsletter")
        .await
        .fill("#subscribe-email", email)
        .press("Subscribe")
        .assert_see_in("#subscribe-error", message)
        .assert_not_present("#unsubscribe-error")
        .assert_see("0 unnamed errors")
        .assert_value("#subscribe-email", email)
        .await;
}

cases!(subscribe_error_stays_in_its_form {
    an_empty_subscription_email: ("", "The email field is required."),
    an_invalid_subscription_email: ("not-an-email", "valid email"),
});

async fn unsubscribe_error_stays_in_its_form(app: Application, reason: &str, message: &str) {
    app.visit("/newsletter")
        .await
        .fill("reason", reason)
        .press("Unsubscribe")
        .assert_see_in("#unsubscribe-error", message)
        .assert_not_present("#subscribe-error")
        .assert_see("0 unnamed errors")
        .await;
}

cases!(unsubscribe_error_stays_in_its_form {
    an_empty_reason: ("", "The reason field is required."),
    a_short_reason: ("no", "at least 3 characters"),
});

#[laravel::test]
async fn each_form_shows_only_its_latest_error(app: Application) {
    app.visit("/newsletter")
        .await
        .press("Subscribe")
        .assert_present("#subscribe-error")
        .press("Unsubscribe")
        .assert_present("#unsubscribe-error")
        .assert_not_present("#subscribe-error")
        .await;
}

#[laravel::test]
async fn an_error_then_a_success(app: Application) {
    app.visit("/newsletter")
        .await
        .press("Subscribe")
        .assert_present("#subscribe-error")
        .fill("#subscribe-email", "ok@example.com")
        .press("Subscribe")
        .assert_not_present("#subscribe-error")
        .assert_see("Subscribed ok@example.com.")
        .await;
}

#[laravel::test]
async fn the_headings_and_labels(app: Application) {
    app.visit("/newsletter")
        .await
        .assert_title("Newsletter")
        .assert_see_in("#subscribe", "Subscribe")
        .assert_see_in("#unsubscribe", "Reason")
        .assert_count(":is(form)", 2)
        .assert_count("input[name=_token]", 2)
        .await;
}
