//! The cookies a shop sets over HTTPS, read back in the page and on the server, and the ones a test seeds.

use crate::support::*;

/// Save the preferences, which sets one cookie of each kind.
async fn save_preferences(app: &Application) -> Page {
    app.visit("/preferences")
        .select("currency", "USD")
        .check("newsletter")
        .press("Save preferences")
        .assert_see("Preferences saved.")
        .await
}

#[laravel::test]
async fn the_browser_keeps_and_returns_every_kind_of_cookie(app: Application) {
    let page = save_preferences(&app).await;

    assert_eq!(
        page.script::<Vec<String>>("[...document.querySelectorAll('#carried li')].map((item) => item.textContent)").await,
        [
            "__Host-device=kiln-7",
            "__Secure-newsletter=weekly",
            "currency=USD",
            "region=eu",
            "widget_theme=dark"
        ]
    );

    // Scripts read only the cookie that isn't `HttpOnly`...
    page.assert_see_in("#script-currency", "USD").await;
    let readable: Vec<String> = page
        .script("document.cookie.split('; ').map((pair) => pair.split('=')[0]).sort()")
        .await;
    assert_eq!(readable, ["XSRF-TOKEN", "currency"]);
}

#[laravel::test]
async fn only_cookies_without_secure_cross_to_http(app: Application) {
    let page = save_preferences(&app).await;

    page.navigate("http://shop.test/preferences")
        .assert_see_in("#script-currency", "USD")
        .await;
    assert_eq!(page.script::<Vec<String>>("[...document.querySelectorAll('#carried li')].map((item) => item.textContent)").await, ["currency=USD", "region=eu"]);

    page.navigate("https://shop.test/preferences").await;
    assert_eq!(page.script::<Vec<String>>("[...document.querySelectorAll('#carried li')].map((item) => item.textContent)").await.len(), 5);
}

#[laravel::test]
async fn a_cookie_with_a_domain_or_a_path_goes_only_where_it_says(app: Application) {
    let log = app.swap(AccessLog::default());
    let page = save_preferences(&app).await;

    page.navigate("account.shop.test/diagnostics")
        .assert_host_is("account.shop.test")
        .await;
    assert_eq!(page.script::<Vec<String>>("[...document.querySelectorAll('#carried li')].map((item) => item.textContent)").await, ["region=eu"]);

    page.navigate("shop.test/products/3")
        .navigate("/products/11")
        .navigate("/cart")
        .navigate("/products")
        .await;
    let has_last_viewed = |path: &str| {
        let log = log.all();
        let hit = log
            .iter()
            .rfind(|hit| hit.host == "shop.test" && hit.path == path)
            .expect("the page was requested");

        hit.cookies.iter().any(|name| name == "last_viewed")
    };
    assert!(!has_last_viewed("/products/3"), "the first product page sets the cookie");
    assert!(has_last_viewed("/products/11"));
    assert!(!has_last_viewed("/cart"));
    // The path itself gets the cookie too, though no page is there...
    assert!(has_last_viewed("/products"));
}

#[laravel::test]
async fn the_secure_session_cookie_stays_off_http(app: Application) {
    let page = app.visit("/diagnostics").navigate("/diagnostics").await;
    assert_eq!(page.text("#visits").await, "2");

    // Each page over HTTP starts a session, whose secure cookie the browser then refuses...
    for _ in 0..2 {
        page.navigate("http://shop.test/diagnostics").await;
        assert_eq!((page.text("#visits").await.as_str(), page.text("#has-session").await.as_str()), ("1", "not sent"));
    }

    // Without a session the form's token can't match, so plain HTTP can browse the shop but not buy from it...
    page.navigate("http://shop.test/products/1")
        .assert_see_in("#price", "€12.00")
        .press("Add to cart")
        .assert_title_contains("403")
        .navigate("https://shop.test/cart")
        .assert_see("Your cart is empty.")
        .navigate("/diagnostics")
        .await;
    assert_eq!(page.text("#visits").await, "3");
}

#[laravel::test]
async fn a_seeded_cookie_reaches_the_server_and_the_pages_script(app: Application) {
    let page = app
        .visit("/preferences")
        .cookie("currency", "GBP")
        .cookie("note", "EUR €; a=b, \"c\" 50% + more")
        // Browsers take these names only from a secure page, without a domain...
        .cookie("__Host-device", "kiln-9")
        .cookie("__Secure-newsletter", "weekly")
        .assert_see_in("#shown-currency", "GBP")
        .assert_see_in("#script-currency", "GBP")
        .await;
    let seeded = [
        "__Host-device=kiln-9".to_owned(),
        "__Secure-newsletter=weekly".to_owned(),
        "currency=GBP".to_owned(),
        "note=EUR €; a=b, \"c\" 50% + more".to_owned(),
    ];
    assert_eq!(page.script::<Vec<String>>("[...document.querySelectorAll('#carried li')].map((item) => item.textContent)").await, seeded);

    // The application then sets `currency` itself, and reads its own value from then on...
    page.select("currency", "USD")
        .press("Save preferences")
        .assert_see_in("#shown-currency", "USD")
        .await;
    let carried = page.script::<Vec<String>>("[...document.querySelectorAll('#carried li')].map((item) => item.textContent)").await;
    assert!(carried.contains(&"currency=USD".to_owned()), "{carried:?}");
    assert!(carried.contains(&"note=EUR €; a=b, \"c\" 50% + more".to_owned()), "{carried:?}");
    assert!(carried.contains(&"__Host-device=kiln-7".to_owned()), "{carried:?}");
}

/// As the application's own cookies are when `APP_URL` is `https`, a seeded cookie is secure.
#[laravel::test]
async fn a_seeded_cookie_stays_on_https(app: Application) {
    let page = app
        .visit("/diagnostics")
        .cookie("currency", "GBP")
        .navigate("http://shop.test/diagnostics")
        .await;
    assert_eq!(page.script::<Vec<String>>("[...document.querySelectorAll('#carried li')].map((item) => item.textContent)").await, [""; 0]);
    assert_eq!(page.script::<String>("document.cookie").await, "");

    page.navigate("https://shop.test/diagnostics").await;
    assert_eq!(page.script::<Vec<String>>("[...document.querySelectorAll('#carried li')].map((item) => item.textContent)").await, ["currency=GBP"]);
}

#[laravel::test]
async fn a_seeded_cookie_stays_on_the_host_it_was_seeded_on(app: Application) {
    let page = app
        .visit("/diagnostics")
        .cookie("currency", "GBP")
        .navigate("account.shop.test/diagnostics")
        .await;
    assert_eq!(page.script::<Vec<String>>("[...document.querySelectorAll('#carried li')].map((item) => item.textContent)").await, [""; 0]);

    let page = app.visit("/diagnostics").host("account.shop.test").cookie("currency", "USD").await;
    assert_eq!(page.script::<Vec<String>>("[...document.querySelectorAll('#carried li')].map((item) => item.textContent)").await, ["currency=USD"]);
    page.navigate("shop.test/diagnostics").await;
    assert_eq!(page.script::<Vec<String>>("[...document.querySelectorAll('#carried li')].map((item) => item.textContent)").await, [""; 0]);
}

#[laravel::test(app = app::testing::create_with_shared_sessions)]
async fn a_session_domain_shares_a_seeded_cookie_between_the_hosts(app: Application) {
    let page = app
        .visit("/diagnostics")
        .host("account.shop.test")
        .cookie("currency", "USD")
        .navigate("shop.test/diagnostics")
        .assert_host_is("shop.test")
        .await;
    assert_eq!(page.script::<Vec<String>>("[...document.querySelectorAll('#carried li')].map((item) => item.textContent)").await, ["currency=USD"]);

    page.navigate("eu.shop.test/preferences")
        .assert_see_in("#script-currency", "USD")
        .await;
}

/// A test can't step into a frame of another origin, so the server's log says what the frame's request brought.
#[laravel::test]
async fn another_sites_frame_gets_only_the_cookie_for_every_site(app: Application) {
    let log = app.swap(AccessLog::default());
    let page = save_preferences(&app).await;

    page.navigate(format!("https://{PARTNER}/"))
        .assert_title("Trusted Reviews: Clay & Kiln")
        .assert_attribute("#rating", "src", "https://shop.test/widget")
        .wait_for_network_idle()
        .await;

    let framed = log.under("/widget").pop().expect("the frame asked for the widget");
    assert_eq!((framed.scheme.as_str(), framed.host.as_str()), ("https", "shop.test"));
    assert_eq!(framed.cookies, ["widget_theme"]);
    assert!(
        !framed.has_session,
        "the session's cookie is `Lax`, so another site's frame doesn't send it"
    );
}

#[laravel::test]
async fn another_sites_link_brings_every_cookie_but_the_strict_one(app: Application) {
    let page = save_preferences(&app).await;

    page.navigate(format!("https://{PARTNER}/"))
        .click("Visit the shop")
        .assert_url_is("https://shop.test/preferences")
        .await;
    assert_eq!(
        page.script::<Vec<String>>("[...document.querySelectorAll('#carried li')].map((item) => item.textContent)").await,
        ["__Host-device=kiln-7", "currency=USD", "region=eu", "widget_theme=dark"]
    );

    // From the shop's own page, the strict cookie comes along again...
    page.click("Catalogue").navigate("/preferences").await;
    assert!(page.script::<Vec<String>>("[...document.querySelectorAll('#carried li')].map((item) => item.textContent)").await.contains(&"__Secure-newsletter=weekly".to_owned()));
}

#[laravel::test]
async fn another_sites_form_brings_only_the_cookie_for_every_site(app: Application) {
    let log = app.swap(AccessLog::default());
    let page = save_preferences(&app).await;

    page.navigate(format!("https://{PARTNER}/"))
        .fill("review", "The teapot pours well")
        .press("Send review")
        .assert_url_is("https://shop.test/api/reviews")
        .assert_see("4.8 out of 5")
        .await;

    let review = log.under("/api/reviews").pop().expect("the review was posted");
    assert_eq!(review.cookies, ["widget_theme"]);
    assert!(
        !review.has_session,
        "the session's cookie is `Lax`, so another site's form doesn't send it"
    );
}
