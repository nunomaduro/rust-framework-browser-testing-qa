//! What browsers allow only on a secure page: `crypto.subtle`, the clipboard, and service workers.

use crate::support::*;

#[laravel::test]
async fn a_receipts_checksum_matches_one_computed_outside_the_browser(app: Application) {
    let orders = app.swap(Orders::default());

    let page = app
        .visit("/products/7")
        .fill("quantity", "2")
        .press("Add to cart")
        .assert_see("Added Blue Teapot to your cart.")
        .click("#cart-link")
        .assert_see_in("#total", "€69.00")
        .click("Go to checkout")
        .assert_url_is("https://shop.test/checkout")
        .fill("name", "Ada Lovelace")
        .fill("email", "ada@example.com")
        .press("Place order")
        .assert_url_is("https://shop.test/orders/1001/receipt")
        .assert_see("Thank you. Your order is in.")
        .assert_script("isSecureContext", true)
        .await;

    let order = orders.find(1001).expect("the order was placed");
    assert_eq!(order.total, 6900);
    assert_eq!(page.text("#receipt").await, order.receipt());
    // The receipt has a `€`, so the page and the test must both hash its UTF-8 bytes...
    page.assert_see_in("#checksum", &checksum(order.receipt().as_bytes())).await;
}

#[laravel::test]
async fn a_page_over_http_has_no_checksum_clipboard_or_service_worker(app: Application) {
    let orders = app.swap(Orders::default());
    let order = orders.place("Ada Lovelace".to_owned(), "ada@example.com".to_owned(), Vec::new(), 0);

    app.visit(format!("http://shop.test/orders/{}/receipt", order.id))
        .assert_script("isSecureContext", false)
        .assert_script("typeof crypto.subtle", "undefined")
        .assert_see_in("#checksum", "unavailable on an insecure connection")
        .assert_see_in("#offline", "Offline mode needs a secure connection")
        .navigate("http://shop.test/cart")
        .press("Copy coupon")
        .assert_see_in("#copied", "Copying needs a secure connection")
        .assert_no_javascript_errors()
        .await;
}

#[laravel::test]
async fn a_copied_coupon_pastes_into_the_form(app: Application) {
    let page = app
        .visit("/products/1")
        .press("Add to cart")
        .navigate("/cart")
        .assert_see_in("#total", "€12.00")
        .press("Copy coupon")
        .assert_see_in("#copied", "Copied")
        .assert_script("navigator.clipboard.readText()", "WELCOME10")
        .keys("coupon", "Control+v")
        .assert_value("coupon", "WELCOME10")
        .press("Apply coupon")
        .assert_see("Coupon applied: 10% off.")
        .assert_see_in("#total", "€10.80")
        .await;

    page.fill("coupon", "WELCOME11")
        .press("Apply coupon")
        .assert_see("WELCOME11 isn't a coupon we know.")
        .await;
}

#[laravel::test]
async fn a_service_worker_registers_on_each_host(app: Application) {
    let state = "navigator.serviceWorker.ready.then((registration) => registration.active.scriptURL)";

    app.visit("/")
        .assert_see_in("#offline", "Ready offline for shop.test")
        .assert_script(state, "https://shop.test/sw.js")
        .navigate("account.shop.test/login")
        .assert_see_in("#offline", "Ready offline for account.shop.test")
        .assert_script(state, "https://account.shop.test/sw.js")
        .await;
}
