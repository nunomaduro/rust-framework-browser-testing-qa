//! Paying on Acme Pay's hosted checkout: the browser pays on another origin and returns on a
//! signed URL, while the test delivers the webhook that Acme Pay can't.

use app::billing::signature;
use serde_json::json;

use crate::support::*;

const SECRET: &str = "whsec_workbench";

/// Sign in and go to Acme Pay's checkout for the first order.
async fn at_checkout(app: &Application, outside: &Outside) -> Page {
    let page = app.visit("/").await;
    sign_in_at_acme(page.click("@sign-in"), ADA).press("Allow").assert_path_is("/dashboard")
        .assert_see_in("@plan", "Free")
        .press("Upgrade to Pro")
        .assert_title("Checkout · Acme Pay")
        .assert_url_is(&format!("http://127.0.0.1:{}/checkout/1", outside.payments))
        .assert_see_in("#summary", "Workbench Pro, monthly: $29.00")
        .await;

    page
}

fn pay<P: InteractsWithBrowser>(page: P, card: &str) -> Steps<P::On> {
    page.fill("Card number", card)
        .fill("Expiry", "12/30")
        .fill("cvc", "123")
        .select("Country", "Portugal")
        .assert_selected("country", "PT")
        .press("Pay $29.00")
}

#[laravel::test]
async fn paying_at_acme_pay_returns_on_a_signed_url_and_the_webhook_marks_it_paid(app: Application) {
    let outside = outside_at(&app, "127.0.0.1");
    let orders = app.swap(Orders::default());

    let page = at_checkout(&app, &outside).await;
    pay(page.check("Save this card for next time").assert_checked("save"), "4242 4242 4242 4242")
        .assert_url_is("http://localhost/billing/return/1")
        .assert_query_string_present("signature")
        .assert_see_in("#payment", "Waiting for Acme Pay to confirm your payment…")
        .await;

    // Acme Pay took the payment, but its webhook found no server: the application answers only
    // inside the test's browser...
    let payment = outside.world.payments.lock().unwrap()[0].clone();
    assert_eq!((payment.last_four.as_str(), payment.country.as_str(), payment.saves_card), ("4242", "PT", true));
    assert!(!payment.webhook.contains("200"), "{}", payment.webhook);
    assert_eq!(orders.all()[0].status, "pending");

    // So the test delivers it, while the page keeps asking...
    app.post("/api/webhooks/payments")
        .header("x-acme-signature", signature(SECRET, 1, "payment.succeeded"))
        .json(json!({ "order": 1, "event": "payment.succeeded" }))
        .await
        .assert_ok();
    page.assert_see_in("#payment", "Paid")
        .assert_data_attribute("#payment", "status", "paid")
        .refresh()
        .assert_see_in("#payment", "Paid")
        .click("Back to the dashboard")
        .assert_see_in("@plan", "Pro")
        .assert_dont_see("Upgrade to Pro")
        .await;
    assert_eq!(orders.all()[0].status, "paid");
}

#[laravel::test]
async fn a_webhook_with_another_signature_leaves_the_page_waiting(app: Application) {
    let outside = outside_at(&app, "127.0.0.1");

    let page = at_checkout(&app, &outside).await;
    pay(&page, "4242 4242 4242 4242").assert_see_in("#payment", "Waiting for Acme Pay").await;

    for forged in [signature("whsec_another", 1, "payment.succeeded"), signature(SECRET, 2, "payment.succeeded")] {
        app.post("/api/webhooks/payments")
            .header("x-acme-signature", forged)
            .json(json!({ "order": 1, "event": "payment.succeeded" }))
            .await
            .assert_status(401);
    }

    // The page has asked since, and the order is still unpaid...
    let checks = page.text("#checks").await;
    page.assert_script(&format!("document.getElementById('checks').textContent !== {checks:?}"), true)
        .assert_see_in("#payment", "Waiting for Acme Pay")
        .await;
}

#[laravel::test]
async fn a_declined_card_stays_at_acme_pay(app: Application) {
    let outside = outside_at(&app, "127.0.0.1");

    let page = at_checkout(&app, &outside).await;
    pay(&page, "4000 0000 0000 0002")
        .assert_url_is(&format!("http://127.0.0.1:{}/checkout/1", outside.payments))
        .assert_see_in("#problem", "Your card was declined.")
        .assert_value("card", "")
        .await;
    assert!(outside.world.payments.lock().unwrap().is_empty());

    pay(&page, "4242-4242-4242-4242").assert_url_is("http://localhost/billing/return/1").await;
    assert_eq!(outside.world.payments.lock().unwrap().len(), 1);
    assert!(!outside.world.payments.lock().unwrap()[0].saves_card);
}

#[laravel::test]
async fn cancelling_at_acme_pay_returns_without_a_charge(app: Application) {
    let outside = outside_at(&app, "127.0.0.1");
    let orders = app.swap(Orders::default());

    let page = at_checkout(&app, &outside).await;
    page.click("Cancel and return to Workbench")
        .assert_url_is("http://localhost/dashboard")
        .assert_see("You weren't charged.")
        .assert_see_in("@plan", "Free")
        .back()
        .assert_title("Checkout · Acme Pay")
        .assert_port_is(outside.payments)
        .await;

    assert!(outside.world.payments.lock().unwrap().is_empty());
    assert_eq!(orders.all()[0].status, "cancelled");
}

#[laravel::test]
async fn a_return_url_for_another_order_is_refused(app: Application) {
    let outside = outside_at(&app, "127.0.0.1");

    let page = at_checkout(&app, &outside).await;
    pay(&page, "4242 4242 4242 4242").assert_path_is("/billing/return/1").await;
    let returned = page.url().await;

    page.navigate(returned.replace("/return/1", "/return/2"))
        .assert_see("Invalid signature.")
        .navigate(format!("{returned}0"))
        .assert_see("Invalid signature.")
        .navigate(&returned)
        .assert_see_in("#payment", "Waiting for Acme Pay")
        .await;
}
