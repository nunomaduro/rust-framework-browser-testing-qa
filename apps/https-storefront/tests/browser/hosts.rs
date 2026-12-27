//! The hosts a visit may open on, and who is signed in on each.

use std::io::{Read as _, Write as _};
use std::net::TcpListener;

use crate::support::*;

#[laravel::test]
async fn a_visit_opens_its_paths_on_the_host_it_chose(app: Application) {
    app.visit("/")
        .host("account.shop.test")
        // The account's front page is behind its login...
        .assert_url_is("https://account.shop.test/login")
        .assert_scheme_is("https")
        .assert_port_is(443)
        .navigate("/diagnostics")
        .assert_url_is("https://account.shop.test/diagnostics")
        .navigate("shop.test/cart")
        .assert_url_is("https://shop.test/cart")
        .navigate("/diagnostics")
        .assert_host_is("account.shop.test")
        .await;
}

#[laravel::test]
async fn a_url_on_one_of_the_shops_hosts_needs_no_scheme(app: Application) {
    let page = app
        .visit("shop.test/cart?from=email#offer")
        .assert_url_is("https://shop.test/cart")
        .assert_query_string_has("from", "email")
        .assert_fragment_is("offer")
        .navigate("account.shop.test/orders")
        .assert_url_is("https://account.shop.test/login")
        .navigate("shop.test")
        .assert_url_is("https://shop.test")
        .navigate(format!("{PARTNER}/"))
        .assert_url_is(&format!("https://{PARTNER}"))
        .await;

    // A first part without a dot is a path, even one that a host of the shop starts with...
    page.navigate("cart").assert_url_is("https://shop.test/cart").await;
}

#[laravel::test]
async fn deeper_subdomains_and_capitals_reach_the_shop(app: Application) {
    for (url, host) in [
        ("eu.account.shop.test/diagnostics", "eu.account.shop.test"),
        ("https://SHOP.TEST/diagnostics", "shop.test"),
        ("Eu.Shop.TEST/diagnostics", "eu.shop.test"),
    ] {
        let page = app.visit(url).assert_host_is(host).assert_scheme_is("https").await;

        assert_eq!(page.text("#host").await, host);
        assert_eq!(page.url().await, format!("https://{host}/diagnostics"));
    }
}

/// A name with a dot at its end is the same host to DNS, and another origin to the browser.
#[laravel::test]
async fn a_chosen_host_may_be_in_capitals_or_end_with_a_dot(app: Application) {
    app.visit("/login")
        .host("ACCOUNT.Shop.Test")
        .assert_url_is("https://account.shop.test/login")
        .assert_see("Sign in to your account")
        .await;

    let page = app.visit("/diagnostics").host("shop.test.").assert_host_is("shop.test.").await;
    assert_eq!(page.text("#host").await, "shop.test.");
    page.navigate("/cart").assert_url_is("https://shop.test./cart").await;
}

#[laravel::test]
#[should_panic(expected = "`shop.test:8443` isn't a valid host, such as `admin.example.com`")]
async fn a_chosen_host_may_not_have_a_port(app: Application) {
    let _ = app.visit("/").host("shop.test:8443");
}

#[laravel::test]
async fn acting_as_signs_in_on_the_host_the_visit_opens_on(app: Application) {
    app.visit("/")
        .host("account.shop.test")
        .acting_as(&Customers::default().by_email("ada@example.com").expect("Ada is a customer"))
        .assert_url_is("https://account.shop.test")
        .assert_see("Hello, Ada Lovelace")
        .navigate("shop.test/cart")
        .assert_not_present("#customer")
        .navigate("/orders")
        .assert_see("Ada Lovelace's orders")
        .await;

    app.visit("/cart")
        .acting_as(&Customers::default().by_email("grace@example.com").expect("Grace is a customer"))
        .assert_see_in("#customer", "Signed in as Grace Hopper")
        .click("Account")
        .assert_url_is("https://account.shop.test/login")
        .back()
        .assert_see_in("#customer", "Signed in as Grace Hopper")
        .await;
}

#[laravel::test(app = app::testing::create_with_shared_sessions)]
async fn a_session_domain_carries_acting_as_to_the_other_host(app: Application) {
    app.visit("/")
        .host("account.shop.test")
        .acting_as(&Customers::default().by_email("ada@example.com").expect("Ada is a customer"))
        .assert_see("Hello, Ada Lovelace")
        .navigate("shop.test/cart")
        .assert_see_in("#customer", "Signed in as Ada Lovelace")
        .click("Account")
        .assert_url_is("https://account.shop.test")
        .press("Sign out")
        .assert_url_is("https://account.shop.test/login")
        .navigate("shop.test/cart")
        .assert_not_present("#customer")
        .await;
}

#[laravel::test(app = app::testing::create_with_shared_sessions)]
async fn a_customer_signs_in_on_the_account_host_and_buys_on_the_shops(app: Application) {
    app.swap(Orders::default());

    app.visit("account.shop.test/orders")
        .assert_url_is("https://account.shop.test/login")
        .fill("email", "ada@example.com")
        .fill("password", "wrong")
        .press("Sign in")
        .assert_see("That email and password don't match.")
        .fill("password", "password")
        .press("Sign in")
        // The login returns to the page that asked for it...
        .assert_url_is("https://account.shop.test/orders")
        .assert_see("No orders yet.")
        .navigate("shop.test/products/31")
        .press("Add to cart")
        .navigate("/checkout")
        .assert_url_is("https://shop.test/checkout")
        .assert_value("name", "Ada Lovelace")
        .assert_value("email", "ada@example.com")
        .press("Place order")
        .assert_see("Receipt for order 1001")
        .navigate("account.shop.test/orders")
        .assert_see_in("#orders", "Order 1001 €7.00")
        .click("Order 1001")
        .assert_url_is("https://shop.test/orders/1001/receipt")
        .await;
}

#[laravel::test]
async fn two_shoppers_fill_their_own_carts_at_once(app: Application) {
    let (ada, grace) = tokio::join!(
        app.visit("/products/1").acting_as(&Customers::default().by_email("ada@example.com").expect("Ada is a customer")).press("Add to cart").navigate("/cart"),
        app.visit("/products/7")
            .acting_as(&Customers::default().by_email("grace@example.com").expect("Grace is a customer"))
            .press("Add to cart")
            .press("Add to cart")
            .navigate("/cart"),
    );

    ada.assert_see_in("#customer", "Ada Lovelace")
        .assert_see_in("#lines", "1 × Red Mug")
        .assert_see_in("#total", "€12.00")
        .await;
    grace
        .assert_see_in("#customer", "Grace Hopper")
        .assert_see_in("#lines", "2 × Blue Teapot")
        .assert_see_in("#total", "€69.00")
        .await;

    // Each still has a session of their own afterwards...
    ada.navigate("/products/7")
        .press("Add to cart")
        .navigate("/cart")
        .assert_see_in("#total", "€46.50")
        .await;
    grace
        .refresh()
        .assert_see_in("#total", "€69.00")
        .assert_dont_see_in("#lines", "Red Mug")
        .await;
}

/// Answer every connection on a free port of this computer with one page, as a CDN or Vite would.
fn serve_a_status_page() -> u16 {
    let listener = TcpListener::bind("127.0.0.1:0").expect("a port should be free");
    let port = listener.local_addr().expect("the listener has an address").port();

    std::thread::spawn(move || {
        for mut stream in listener.incoming().flatten() {
            let mut request = [0; 2048];
            let read = stream.read(&mut request).unwrap_or(0);
            let host = String::from_utf8_lossy(&request[..read])
                .lines()
                .find(|line| line.to_lowercase().starts_with("host:"))
                .unwrap_or_default()
                .to_owned();
            let body = format!("<title>Status</title><p id=\"asked\">{host}</p>");
            let _ = write!(
                stream,
                "HTTP/1.1 200 OK\r\ncontent-type: text/html\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{body}",
                body.len()
            );
        }
    });

    port
}

/// The test answers only for the shop's hosts and ports. Another server is the real one, and a name
/// under `localhost` is this computer, whether or not the system's resolver knows it.
#[laravel::test]
async fn a_server_that_isnt_the_shop_is_the_real_one(app: Application) {
    let port = serve_a_status_page();

    app.visit("/cart")
        .navigate(format!("http://status.shop.localhost:{port}/"))
        .assert_title("Status")
        .assert_see_in("#asked", &format!("Host: status.shop.localhost:{port}"))
        .assert_port_is(port)
        .back()
        .assert_url_is("https://shop.test/cart")
        .await;
}
