use crate::support::*;

#[laravel::test]
async fn the_home_page_lists_the_sections(app: Application) {
    app.visit("/")
        .await
        .assert_title("Home")
        .assert_count("#contents a", 3)
        .assert_see_link("Introduction")
        .assert_see_link("Installation")
        .assert_see_link("Usage")
        .await;
}

/// Each contents link opens its section.
async fn opens(app: Application, link: &str, path: &str, title: &str) {
    app.visit("/")
        .await
        .click(link)
        .assert_path_is(path)
        .assert_title(title)
        .assert_see_in("#heading", link)
        .await;
}

cases!(opens {
    the_introduction: ("Introduction", "/docs/intro", "Introduction - Docs"),
    the_installation: ("Installation", "/docs/install", "Installation - Docs"),
    the_usage: ("Usage", "/docs/usage", "Usage - Docs"),
});

/// The pager walks the sections in order. Its labels have a colon, which reads as CSS, so the
/// tests find the links by `rel` and check their text.
async fn pages(app: Application, from: &str, rel: &str, label: &str, to: &str) {
    let link = format!("#pager a[rel={rel}]");
    app.visit(from).await.assert_see_in(&link, label).click(&link).assert_path_is(to).await;
}

cases!(pages {
    next_from_the_introduction: ("/docs/intro", "next", "Next: Installation", "/docs/install"),
    next_from_the_installation: ("/docs/install", "next", "Next: Usage", "/docs/usage"),
    previous_from_the_usage: ("/docs/usage", "prev", "Previous: Installation", "/docs/install"),
    previous_from_the_installation: ("/docs/install", "prev", "Previous: Introduction", "/docs/intro"),
});

#[laravel::test]
async fn the_first_section_has_no_previous_link(app: Application) {
    app.visit("/docs/intro")
        .await
        .assert_not_present("#pager a[rel=prev]")
        .assert_present("#pager a[rel=next]")
        .await;
}

#[laravel::test]
async fn the_last_section_has_no_next_link(app: Application) {
    app.visit("/docs/usage")
        .await
        .assert_not_present("#pager a[rel=next]")
        .assert_present("#pager a[rel=prev]")
        .await;
}

#[laravel::test]
async fn reading_every_section_by_the_pager(app: Application) {
    app.visit("/docs/intro")
        .await
        .click("#pager a[rel=next]")
        .assert_path_is("/docs/install")
        .click("#pager a[rel=next]")
        .assert_path_is("/docs/usage")
        .click("#pager a[rel=prev]")
        .click("#pager a[rel=prev]")
        .assert_path_is("/docs/intro")
        .await;
}

#[laravel::test]
async fn the_breadcrumb_returns_home(app: Application) {
    app.visit("/docs/usage")
        .await
        .click("#breadcrumbs a")
        .assert_path_is("/")
        .assert_title("Home")
        .await;
}

/// Every link in the site's navigation reaches its page.
async fn navigates(app: Application, link: &str, path: &str) {
    app.visit("/docs/intro")
        .await
        .click(&format!("#site a[href='{path}']"))
        .assert_path_is(path)
        .assert_see_link(link)
        .await;
}

cases!(navigates {
    the_nav_reaches_home: ("Home", "/"),
    the_nav_reaches_the_docs: ("Docs", "/docs/intro"),
    the_nav_reaches_search: ("Search", "/search"),
    the_nav_reaches_notes: ("Notes", "/notes"),
    the_nav_reaches_the_gallery: ("Gallery", "/gallery"),
    the_nav_reaches_the_inbox: ("Inbox", "/inbox"),
});

#[laravel::test]
async fn an_unknown_section_is_not_found(app: Application) {
    app.visit("/docs/nope").await.assert_title_contains("404").await;
}
