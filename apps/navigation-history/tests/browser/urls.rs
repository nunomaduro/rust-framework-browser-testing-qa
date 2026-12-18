use crate::support::*;

#[laravel::test]
async fn the_url_matches_with_a_wildcard_port(app: Application) {
    app.visit("/docs/intro").await.assert_url_is("http://127.0.0.1:*/docs/intro").await;
}

#[laravel::test]
async fn a_url_given_as_a_path_checks_the_path(app: Application) {
    app.visit("/docs/intro").await.assert_url_is("/docs/intro").await;
}

#[laravel::test]
async fn the_url_leaves_out_the_query_and_fragment(app: Application) {
    app.visit("/articles/a?ref=x#comments").await.assert_url_is("http://127.0.0.1:*/articles/a").await;
}

#[laravel::test]
async fn the_scheme_host_and_port(app: Application) {
    app.visit("/")
        .await
        .assert_scheme_is("http")
        .assert_scheme_is_not("https")
        .assert_host_is("127.0.0.1")
        .assert_host_is("127.*")
        .assert_host_is_not("navigation.test")
        .assert_port_is("*")
        .assert_port_is_not("80")
        .await;
}

/// The path assertions each check one part of `/docs/install`.
async fn path(app: Application, check: &str, expected: &str) {
    let page = app.visit("/docs/install").await;
    match check {
        "is" => page.assert_path_is(expected).await,
        "is_not" => page.assert_path_is_not(expected).await,
        "begins" => page.assert_path_begins_with(expected).await,
        "ends" => page.assert_path_ends_with(expected).await,
        _ => page.assert_path_contains(expected).await,
    };
}

cases!(path {
    the_whole_path: ("is", "/docs/install"),
    a_wildcard_path: ("is", "/docs/*"),
    not_another_path: ("is_not", "/docs/intro"),
    not_a_prefix_of_the_path: ("is_not", "/docs"),
    begins_with_the_section: ("begins", "/docs/"),
    ends_with_the_slug: ("ends", "install"),
    contains_part_of_it: ("contains", "cs/ins"),
});

#[laravel::test]
async fn navigating_to_the_app_url_reaches_the_test_server(app: Application) {
    app.visit("/")
        .await
        .navigate("http://navigation.test/docs/usage#faq")
        .assert_path_is("/docs/usage")
        .assert_fragment_is("faq")
        .assert_host_is("127.0.0.1")
        .await;
}

#[laravel::test]
async fn visiting_the_app_url_reaches_the_test_server(app: Application) {
    app.visit("http://navigation.test/docs/install").await.assert_path_is("/docs/install").assert_title("Installation - Docs").await;
}

#[laravel::test]
async fn the_url_getter_has_the_whole_url(app: Application) {
    let page = app.visit("/search?q=fig#results").await;
    let url = page.url().await;

    assert!(url.starts_with("http://127.0.0.1:"), "unexpected URL {url}");
    assert!(url.ends_with("/search?q=fig#results"), "unexpected URL {url}");
}

#[laravel::test]
async fn an_encoded_path_stays_encoded(app: Application) {
    app.visit("/articles/caf%C3%A9")
        .await
        .assert_path_is("/articles/caf%C3%A9")
        .assert_see_in("#slug", "café")
        .await;
}

#[laravel::test]
async fn the_route_of_a_section(app: Application) {
    app.visit("/legacy/usage").await.assert_route(app::docs, "usage").await;
}

#[laravel::test]
async fn the_route_of_an_article(app: Application) {
    app.visit("/articles/hello-world?ref=home").await.assert_route(app::article, "hello-world").await;
}

#[laravel::test]
async fn query_string_assertions(app: Application) {
    app.visit("/search?q=fig&sort=name&empty=")
        .await
        .assert_query_string_present("q")
        .assert_query_string_has("q", "fig")
        .assert_query_string_has("empty", "")
        .assert_query_string_present("empty")
        .assert_query_string_missing("page")
        .await;
}
