use crate::support::*;

#[laravel::test]
async fn the_old_docs_move_permanently(app: Application) {
    app.visit("/old-docs").await.assert_path_is("/docs/intro").assert_title("Introduction - Docs").await;
}

#[laravel::test]
async fn clicking_a_link_that_redirects(app: Application) {
    app.visit("/").await.click("Old documentation").assert_path_is("/docs/intro").await;
}

/// A legacy URL redirects to the section with the same name.
async fn legacy(app: Application, section: &str, title: &str) {
    app.visit(&format!("/legacy/{section}"))
        .await
        .assert_path_is(&format!("/docs/{section}"))
        .assert_see_in("#heading", title)
        .await;
}

cases!(legacy {
    the_legacy_introduction: ("intro", "Introduction"),
    the_legacy_installation: ("install", "Installation"),
    the_legacy_usage: ("usage", "Usage"),
});

#[laravel::test]
async fn a_legacy_url_for_an_unknown_section_ends_on_a_404(app: Application) {
    app.visit("/legacy/nope").await.assert_path_is("/docs/nope").assert_title_contains("404").await;
}

/// A chain of redirects is followed, one hop at a time, to its end.
async fn chain(app: Application, hops: u32) {
    app.visit(&format!("/chain/{hops}"))
        .await
        .assert_path_is("/chain/0")
        .assert_title("End of the chain")
        .assert_see("You made it")
        .await;
}

cases!(chain {
    no_hops: (0),
    one_hop: (1),
    two_hops: (2),
    three_hops: (3),
    four_hops: (4),
    five_hops: (5),
});

#[laravel::test]
async fn a_chain_too_long_is_not_found(app: Application) {
    app.visit("/chain/6").await.assert_path_is("/chain/6").assert_title_contains("404").await;
}

#[laravel::test]
async fn redirects_leave_nothing_in_the_history(app: Application) {
    app.visit("/")
        .await
        .click("Three hops")
        .assert_path_is("/chain/0")
        .back()
        .assert_path_is("/")
        .assert_title("Home")
        .await;
}

/// `/go` follows a path on this site.
async fn follows(app: Application, url: &str, path: &str) {
    app.visit(url).await.assert_path_is(path).assert_dont_see("it was blocked").await;
}

cases!(follows {
    go_to_a_section: ("/go?to=/docs/usage", "/docs/usage"),
    go_to_the_home_page: ("/go?to=/", "/"),
    go_to_an_article: ("/go?to=/articles/news", "/articles/news"),
});

#[laravel::test]
async fn go_keeps_the_target_query_string(app: Application) {
    app.visit("/go?to=/search%3Fq%3Dfig")
        .await
        .assert_path_is("/search")
        .assert_query_string_has("q", "fig")
        .assert_query_string_missing("to")
        .assert_see_in("#summary", "1 found")
        .await;
}

#[laravel::test]
async fn go_keeps_the_target_fragment(app: Application) {
    app.visit("/").await.click("Go to the usage FAQ").assert_path_is("/docs/usage").assert_fragment_is("faq").await;
}

/// `/go` refuses anything that could leave the site.
async fn blocks(app: Application, url: &str) {
    app.visit(url)
        .await
        .assert_path_is("/")
        .assert_host_is("127.0.0.1")
        .assert_see_in("[role=status]", "That link leaves the site, so it was blocked.")
        .await;
}

cases!(blocks {
    another_host: ("/go?to=https://evil.example/phish"),
    a_protocol_relative_url: ("/go?to=//evil.example"),
    a_backslash_url: ("/go?to=/%5Cevil.example"),
    a_javascript_url: ("/go?to=javascript:alert(1)"),
    a_relative_path: ("/go?to=docs/usage"),
    no_target: ("/go"),
});

#[laravel::test]
async fn clicking_a_suspicious_link_stays_on_the_site(app: Application) {
    app.visit("/")
        .await
        .click("Suspicious link")
        .assert_path_is("/")
        .assert_host_is_not("evil.example")
        .assert_see("it was blocked")
        .refresh()
        .assert_dont_see("it was blocked")
        .await;
}
