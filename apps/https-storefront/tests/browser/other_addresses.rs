//! The shop at other `APP_URL`s: another port, a `.dev` host, an internationalised name, and IP addresses.

use crate::support::*;

#[laravel::test(app = on_port_8443)]
async fn a_shop_on_port_8443_also_answers_on_443_and_80(app: Application) {
    let page = app
        .visit("/diagnostics")
        .assert_url_is("https://shop.test:8443/diagnostics")
        .assert_port_is(8443)
        .assert_port_is_not(443)
        .assert_attribute("#orders-url", "href", "https://account.shop.test:8443/orders")
        .await;
    assert_eq!(page.text("#port").await, "8443");

    page.navigate("https://shop.test/diagnostics")
        .assert_port_is(443)
        .assert_url_is("https://shop.test/diagnostics")
        .await;
    // Cookies don't tell ports apart, so the session came along...
    assert_eq!(
        (page.text("#port").await.as_str(), page.text("#visits").await.as_str()),
        ("443", "2")
    );

    page.navigate("http://shop.test/diagnostics")
        .assert_port_is(80)
        .assert_scheme_is("http")
        .await;
    assert_eq!(
        (page.text("#port").await.as_str(), page.text("#visits").await.as_str()),
        ("80", "1")
    );
}

#[laravel::test(app = on_port_8443)]
async fn urls_without_a_port_and_the_checkouts_redirect_get_port_8443(app: Application) {
    app.visit("shop.test/products/1")
        .assert_url_is("https://shop.test:8443/products/1")
        .press("Add to cart")
        .navigate("account.shop.test/login")
        .assert_url_is("https://account.shop.test:8443/login")
        .navigate("shop.test:8443/cart")
        .assert_url_is("https://shop.test:8443/cart")
        // A port that isn't a scheme's own keeps the shop's scheme...
        .navigate("shop.test:80/cart")
        .assert_url_is("https://shop.test:80/cart")
        .navigate("http://shop.test/checkout")
        .assert_url_is("https://shop.test:8443/checkout")
        .assert_see_in("#summary", "1 piece, €12.00")
        .await;
}

#[laravel::test(app = on_port_8443)]
async fn a_url_without_a_scheme_keeps_the_port_443_it_names(app: Application) {
    app.visit("shop.test:443/diagnostics")
        .assert_port_is(443)
        .assert_url_is("https://shop.test/diagnostics")
        .await;
}

#[laravel::test(app = on_a_dev_host)]
async fn chrome_opens_a_dev_host_over_https_whatever_app_url_says(app: Application) {
    let log = app.swap(AccessLog::default());

    let page = app
        .visit("/diagnostics")
        .cookie("currency", "GBP")
        .acting_as(&Customers::default().by_email("ada@example.com").expect("Ada is a customer"))
        .assert_url_is("https://shop.dev/diagnostics")
        .assert_port_is(443)
        .assert_see_in("#lock", "Secure connection")
        // The application writes links for the request it got, not for `APP_URL`...
        .assert_attribute("#checkout-url", "href", "https://shop.dev/checkout")
        .assert_attribute("#orders-url", "href", "https://account.shop.dev/orders")
        .await;
    assert_eq!(page.script::<Vec<String>>("[...document.querySelectorAll('#carried li')].map((item) => item.textContent)").await, ["currency=GBP"]);
    assert_eq!(page.text("#who").await, "Ada Lovelace");

    page.navigate("http://shop.dev/products/2")
        .assert_scheme_is("https")
        .press("Add to cart")
        .assert_see("Added Blue Mug to your cart.")
        .navigate("http://shop.dev/checkout")
        .assert_url_is("https://shop.dev/checkout")
        .assert_value("name", "Ada Lovelace")
        .click("Account")
        // `APP_URL`'s session cookie isn't secure and has no domain, so the account's host has a guest...
        .assert_url_is("https://account.shop.dev/login")
        .await;

    assert!(
        log.all().iter().all(|hit| hit.scheme == "https"),
        "no request reaches a `.dev` host over HTTP"
    );
}

/// Outside a request, the application signs for `APP_URL`, which is `http://shop.dev`. Chrome opens the
/// link over HTTPS, where the signature no longer fits. A link that a page of the visit wrote does fit.
#[laravel::test(app = on_a_dev_host)]
async fn a_link_signed_for_app_url_is_refused_once_chrome_upgrades_it(app: Application) {
    let orders = app.swap(Orders::default());
    orders.place("Ada Lovelace".to_owned(), "ada@example.com".to_owned(), Vec::new(), 0);
    let link = laravel::url::signed_route(app::shop::track, 1001).expect("the route signs");
    assert!(link.starts_with("http://shop.dev/track/1001?signature="), "{link}");

    app.visit(&link)
        .assert_scheme_is("https")
        .assert_title_contains("403")
        .navigate("/orders/1001/receipt")
        .click("Track this order")
        .assert_url_is("https://shop.dev/track/1001")
        .assert_see("Order 1001 is on its way")
        .await;
}

#[laravel::test(app = on_an_international_host)]
async fn an_internationalised_host_opens_under_its_ascii_name(app: Application) {
    let page = app
        .visit("/diagnostics")
        .assert_host_is("xn--bcher-kva.test")
        .assert_url_is("https://xn--bcher-kva.test/diagnostics")
        .assert_attribute("#orders-url", "href", "https://account.xn--bcher-kva.test/orders")
        .await;
    assert_eq!(page.text("#host").await, "xn--bcher-kva.test");
    assert_eq!(page.url().await, "https://xn--bcher-kva.test/diagnostics");

    page.navigate("bücher.test/cart")
        .assert_url_is("https://xn--bcher-kva.test/cart")
        .click("Account")
        .assert_url_is("https://account.xn--bcher-kva.test/login")
        .navigate("https://BÜCHER.test/diagnostics")
        .assert_host_is("xn--bcher-kva.test")
        .await;
    assert_eq!(page.text("#visits").await, "2");
}

#[laravel::test(app = on_an_international_host)]
async fn a_chosen_internationalised_host_takes_a_cookie_and_a_login(app: Application) {
    let page = app
        .visit("/diagnostics")
        .host("konto.bücher.test")
        .cookie("currency", "CHF")
        .acting_as(&Customers::default().by_email("grace@example.com").expect("Grace is a customer"))
        .assert_host_is("konto.xn--bcher-kva.test")
        .await;

    assert_eq!(page.script::<Vec<String>>("[...document.querySelectorAll('#carried li')].map((item) => item.textContent)").await, ["currency=CHF"]);
    assert_eq!(page.text("#who").await, "Grace Hopper");
}

/// The host assertions read the URL as the browser keeps it, so they don't know the name as people write it.
#[laravel::test(app = on_an_international_host)]
#[should_panic(expected = "expected the host to be `bücher.test`, but it's `xn--bcher-kva.test`")]
async fn a_host_assertion_wants_the_ascii_name(app: Application) {
    app.visit("/").assert_host_is("bücher.test").await;
}

#[laravel::test(app = on_an_ip_address)]
async fn a_shop_on_an_ip_address_and_port_keeps_its_session_over_http(app: Application) {
    let page = app
        .visit("/diagnostics")
        .cookie("currency", "GBP")
        .assert_url_is("http://203.0.113.10:8080/diagnostics")
        .assert_host_is("203.0.113.10")
        .assert_port_is(8080)
        .assert_scheme_is("http")
        // An address that isn't the computer's own is no secure context over HTTP...
        .assert_see_in("#lock", "Connection not secure")
        .navigate("203.0.113.10/diagnostics")
        .assert_url_is("http://203.0.113.10:8080/diagnostics")
        .await;
    assert_eq!(
        (page.text("#host").await.as_str(), page.text("#port").await.as_str(), page.text("#visits").await.as_str()),
        ("203.0.113.10", "8080", "2")
    );
    assert_eq!(page.script::<Vec<String>>("[...document.querySelectorAll('#carried li')].map((item) => item.textContent)").await, ["currency=GBP"]);

    // `APP_URL` is `http`, so the session's cookie isn't secure and the cart works...
    page.navigate("/products/1")
        .press("Add to cart")
        .assert_see("Added Red Mug to your cart.")
        .navigate("http://203.0.113.10/cart")
        .assert_port_is(80)
        .assert_see_in("#total", "€12.00")
        .navigate("https://203.0.113.10/cart")
        .assert_port_is(443)
        .assert_see_in("#total", "€12.00")
        .await;
}

#[laravel::test(app = on_an_ipv6_address)]
async fn a_shop_on_an_ipv6_address_opens_with_its_brackets(app: Application) {
    let page = app
        .visit("/diagnostics")
        .cookie("currency", "GBP")
        .assert_url_is("http://[::1]:8000/diagnostics")
        .assert_host_is("[::1]")
        .assert_port_is(8000)
        // The computer's own address is a secure context, even over HTTP...
        .assert_see_in("#lock", "Secure connection")
        .assert_see_in("#offline", "Ready offline for [::1]:8000")
        .navigate("[::1]/diagnostics")
        .assert_url_is("http://[::1]:8000/diagnostics")
        .navigate("[::1]:8000/diagnostics")
        .assert_url_is("http://[::1]:8000/diagnostics")
        .await;
    assert_eq!(
        (page.text("#host").await.as_str(), page.text("#port").await.as_str(), page.text("#visits").await.as_str()),
        ("[::1]", "8000", "3")
    );
    assert_eq!(page.script::<Vec<String>>("[...document.querySelectorAll('#carried li')].map((item) => item.textContent)").await, ["currency=GBP"]);
    assert_eq!(page.url().await, "http://[::1]:8000/diagnostics");

    // An IP address has no subdomains, so there the account area is under `/account`...
    app.visit("/account")
        .acting_as(&Customers::default().by_email("ada@example.com").expect("Ada is a customer"))
        .assert_url_is("http://[::1]:8000/account")
        .assert_see("Hello, Ada Lovelace")
        .press("Sign out")
        .assert_url_is("http://[::1]:8000/account/login")
        .await;
}
