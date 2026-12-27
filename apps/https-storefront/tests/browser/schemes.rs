//! HTTP beside HTTPS: the checkout's redirect, HSTS, mixed content, and a login across the redirect.

use crate::support::*;

#[laravel::test]
async fn the_checkout_sends_http_to_https_and_finds_the_cart_there(app: Application) {
    let log = app.swap(AccessLog::default());

    app.visit("/products/1")
        .press("Add to cart")
        .navigate("http://shop.test/checkout?gift=1")
        .assert_url_is("https://shop.test/checkout")
        .assert_scheme_is("https")
        .assert_port_is(443)
        .assert_query_string_has("gift", "1")
        .assert_see_in("#summary", "1 piece, €12.00")
        .back()
        .assert_path_is("/products/1")
        .await;

    let checkout: Vec<_> = log
        .under("/checkout")
        .into_iter()
        .map(|hit| (hit.scheme, hit.has_session))
        .collect();
    assert_eq!(checkout, [("http".to_owned(), false), ("https".to_owned(), true)]);
}

/// Chrome obeys `Strict-Transport-Security` only from a connection whose certificate it trusts, and
/// the test's certificate isn't trusted, only let through.
#[laravel::test]
async fn a_later_http_visit_is_upgraded_once_the_checkout_sent_hsts(app: Application) {
    let log = app.swap(AccessLog::default());

    let page = app
        .visit("/products/1")
        .press("Add to cart")
        .navigate("/checkout")
        .assert_see("Place order")
        .assert_script(
            "fetch('/checkout').then((response) => response.headers.get('strict-transport-security'))",
            "max-age=31536000",
        )
        .navigate("http://shop.test/diagnostics")
        .assert_scheme_is("https")
        .await;

    assert_eq!(page.text("#secure").await, "yes");
    assert_eq!(log.under("/diagnostics").into_iter().map(|hit| (hit.scheme, hit.path)).collect::<Vec<_>>(), [("https".to_owned(), "/diagnostics".to_owned())]);
}

/// The header doesn't name subdomains, and a host that never sent it stays on HTTP.
#[laravel::test]
async fn the_checkouts_hsts_header_leaves_other_hosts_on_http(app: Application) {
    app.visit("/products/1")
        .press("Add to cart")
        .navigate("/checkout")
        .assert_see("Place order")
        .navigate("http://account.shop.test/diagnostics")
        .assert_scheme_is("http")
        .assert_host_is("account.shop.test")
        .await;
}

#[laravel::test]
async fn an_http_image_on_an_https_page_is_upgraded_and_an_http_script_is_blocked(app: Application) {
    let log = app.swap(AccessLog::default());

    let page = app
        .visit("/press")
        .assert_attribute("#badge", "src", "http://shop.test/legacy/badge.svg")
        .assert_no_broken_images()
        .assert_script("document.querySelector('#badge').currentSrc", "https://shop.test/legacy/badge.svg")
        .assert_script("document.querySelector('#badge').naturalWidth", 160)
        .wait_for_network_idle()
        .assert_see_in("#ticker", "No news yet")
        .await;
    assert_eq!(log.under("/legacy").into_iter().map(|hit| (hit.scheme, hit.path)).collect::<Vec<_>>(), [("https".to_owned(), "/legacy/badge.svg".to_owned())]);

    // Over HTTP nothing is mixed, so both load as they are...
    page.navigate("http://shop.test/press")
        .assert_see_in("#ticker", "Featured in Kiln Monthly, March issue")
        .assert_no_broken_images()
        .await;
    assert_eq!(
        log.under("/legacy/ticker.js").into_iter().map(|hit| (hit.scheme, hit.path)).collect::<Vec<_>>(),
        [("http".to_owned(), "/legacy/ticker.js".to_owned())]
    );
}

#[laravel::test]
#[should_panic(expected = "requested an insecure script 'http://shop.test/legacy/ticker.js'")]
async fn a_blocked_http_script_is_in_the_console(app: Application) {
    app.visit("/press").wait_for_network_idle().assert_no_console_logs().await;
}

#[laravel::test]
async fn acting_as_survives_a_redirect_over_https(app: Application) {
    app.visit("/checkout")
        .acting_as(&Customers::default().by_email("ada@example.com").expect("Ada is a customer"))
        // The cart is empty, so the checkout sends the customer back to it...
        .assert_url_is("https://shop.test/cart")
        .assert_see("Your cart is empty.")
        .assert_see_in("#customer", "Signed in as Ada Lovelace")
        .navigate("/")
        .assert_see_in("#customer", "Signed in as Ada Lovelace")
        .await;
}

#[laravel::test]
async fn acting_as_survives_the_redirect_from_http_to_https(app: Application) {
    app.visit("http://shop.test/checkout")
        .acting_as(&Customers::default().by_email("ada@example.com").expect("Ada is a customer"))
        .assert_url_is("https://shop.test/cart")
        .assert_see_in("#customer", "Signed in as Ada Lovelace")
        .await;
}
