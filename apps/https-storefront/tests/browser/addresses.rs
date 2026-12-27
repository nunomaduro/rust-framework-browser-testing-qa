//! The address of an HTTPS page, as the URL assertions read it and as the application saw it.

use crate::support::*;

#[laravel::test]
async fn the_shop_opens_over_https_on_port_443(app: Application) {
    let page = app
        .visit("/diagnostics")
        .assert_scheme_is("https")
        .assert_scheme_is("http*")
        .assert_scheme_is_not("http")
        .assert_port_is(443)
        .assert_port_is_not(80)
        .assert_host_is("shop.test")
        .assert_host_is("*.test")
        .assert_host_is_not("account.shop.test")
        .await;

    assert_eq!(page.text("#scheme").await, "https");
    assert_eq!(page.text("#host").await, "shop.test");
    assert_eq!(page.text("#port").await, "443");
    assert_eq!(page.text("#secure").await, "yes");
    assert_eq!(page.text("#address").await, "127.0.0.1");
    assert_eq!(page.text("#url").await, "https://shop.test/diagnostics");
}

#[laravel::test]
async fn plain_http_opens_on_port_80_and_the_application_sees_it(app: Application) {
    let page = app
        .visit("http://shop.test/diagnostics?from=email")
        .assert_scheme_is("http")
        .assert_scheme_is_not("https")
        .assert_port_is(80)
        .assert_port_is_not(443)
        .assert_url_is("http://shop.test/diagnostics")
        .assert_see_in("#lock", "Connection not secure")
        .await;

    assert_eq!(page.text("#scheme").await, "http");
    assert_eq!(page.text("#port").await, "80");
    assert_eq!(page.text("#secure").await, "no");
    assert_eq!(page.text("#url").await, "http://shop.test/diagnostics?from=email");

    // Either port takes either scheme, since the test's server tells them apart by the first byte...
    page.navigate("http://shop.test:443/diagnostics")
        .assert_scheme_is("http")
        .assert_port_is(443)
        .await;
    assert_eq!(
        (page.text("#scheme").await.as_str(), page.text("#port").await.as_str(), page.text("#secure").await.as_str()),
        ("http", "443", "no")
    );
    page.navigate("https://shop.test:80/diagnostics")
        .assert_scheme_is("https")
        .assert_port_is(80)
        .await;
    assert_eq!(
        (page.text("#scheme").await.as_str(), page.text("#port").await.as_str(), page.text("#secure").await.as_str()),
        ("https", "80", "yes")
    );
}

#[laravel::test]
async fn a_full_url_is_asserted_with_wildcards_and_with_or_without_its_last_slash(app: Application) {
    let page = app
        .visit("/?sort=price#products")
        .assert_url_is("https://shop.test")
        .assert_url_is("https://shop.test/")
        .assert_url_is("https://*.test")
        .assert_url_is("*://shop.test/*")
        .assert_url_is("/")
        .await;
    assert_eq!(page.url().await, "https://shop.test/?sort=price#products");

    page.click("#cart-link")
        .assert_url_is("https://shop.test/cart")
        .assert_url_is("https://*/cart")
        .assert_url_is("*://shop.*/c*t")
        .assert_url_is("/cart")
        .await;
    assert_eq!(page.url().await, "https://shop.test/cart");
}

#[laravel::test]
async fn the_log_has_each_requests_scheme_host_and_address(app: Application) {
    let log = app.swap(AccessLog::default());

    app.visit("/diagnostics")
        .navigate("http://shop.test/diagnostics")
        .navigate("https://account.shop.test/diagnostics")
        .navigate("http://eu.account.shop.test/diagnostics")
        .await;

    let hits: Vec<_> = log
        .under("/diagnostics")
        .into_iter()
        .map(|hit| (hit.scheme, hit.host, hit.address))
        .collect();
    let local = |scheme: &str, host: &str| (scheme.to_owned(), host.to_owned(), "127.0.0.1".to_owned());
    assert_eq!(
        hits,
        [
            local("https", "shop.test"),
            local("http", "shop.test"),
            local("https", "account.shop.test"),
            local("http", "eu.account.shop.test"),
        ]
    );
}

#[laravel::test]
async fn links_that_the_application_writes_name_https_and_open(app: Application) {
    let page = app
        .visit("/diagnostics")
        .assert_attribute("#cart-url", "href", "https://shop.test/cart")
        .assert_attribute("#checkout-url", "href", "https://shop.test/checkout")
        .assert_attribute("#orders-url", "href", "https://account.shop.test/orders")
        .click("#cart-url")
        .assert_url_is("https://shop.test/cart")
        .back()
        .click("#orders-url")
        // A guest's orders are behind the login, which is on the account's host too...
        .assert_url_is("https://account.shop.test/login")
        .click("Back to the shop")
        .assert_url_is("https://shop.test")
        .await;

    page.navigate("/products/12")
        .assert_attribute("link[rel=canonical]", "href", "https://shop.test/products/12")
        .click("Catalogue")
        .assert_attribute("link[rel=canonical]", "href", "https://shop.test")
        .await;

    // The application writes a link for the scheme and host of its request, so they change with the page...
    page.navigate("http://shop.test/diagnostics")
        .assert_attribute("#checkout-url", "href", "http://shop.test/checkout")
        .assert_attribute("#orders-url", "href", "http://account.shop.test/orders")
        .navigate("https://eu.shop.test/diagnostics")
        .assert_attribute("#cart-url", "href", "https://eu.shop.test/cart")
        .assert_attribute("#orders-url", "href", "https://account.shop.test/orders")
        .await;
}

#[laravel::test]
async fn a_signed_tracking_link_opens_and_a_changed_one_doesnt(app: Application) {
    let orders = app.swap(Orders::default());
    let order = orders.place("Ada Lovelace".to_owned(), "ada@example.com".to_owned(), Vec::new(), 0);
    orders.place("Grace Hopper".to_owned(), "grace@example.com".to_owned(), Vec::new(), 0);

    let page = app
        .visit(format!("/orders/{}/receipt", order.id))
        .click("Track this order")
        .assert_url_is("https://shop.test/track/1001")
        .assert_query_string_present("signature")
        .assert_see("Order 1001 is on its way")
        .assert_see_in("#recipient", "Ada Lovelace")
        .await;

    let link = page.url().await;
    page.navigate(link.replace("/track/1001", "/track/1002"))
        .assert_title_contains("403")
        // The link is signed for `https`...
        .navigate(link.replace("https://", "http://"))
        .assert_scheme_is("http")
        .assert_title_contains("403")
        .navigate(&link)
        .assert_see("Order 1001 is on its way")
        .await;

    // A link that the test signs, outside any request, is for `APP_URL`...
    let link = laravel::url::signed_route(app::shop::track, 1002).expect("the route signs");
    assert!(link.starts_with("https://shop.test/track/1002?signature="), "{link}");
    page.navigate(&link)
        .assert_see("Order 1002 is on its way")
        .assert_see_in("#recipient", "Grace Hopper")
        .await;
}
