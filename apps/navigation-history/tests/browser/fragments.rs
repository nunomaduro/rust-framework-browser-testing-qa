use crate::support::*;

/// A table of contents link sets the fragment and keeps the path.
async fn jumps(app: Application, link: &str, fragment: &str) {
    app.visit("/docs/intro")
        .await
        .click(link)
        .assert_path_is("/docs/intro")
        .assert_fragment_is(fragment)
        .assert_script("location.hash", format!("#{fragment}"))
        .await;
}

cases!(jumps {
    to_the_overview: ("Overview", "overview"),
    to_the_requirements: ("#toc a[href='#requirements']", "requirements"),
    to_the_faq: ("FAQ", "faq"),
});

#[laravel::test]
async fn a_jump_scrolls_the_section_into_view(app: Application) {
    let page = app.visit("/docs/intro").await.assert_script("window.scrollY", 0).click("FAQ").await;
    let scrolled = page.script("() => window.scrollY").await;

    assert!(scrolled.as_f64().unwrap_or_default() > 100.0, "the page should scroll, but scrollY is {scrolled}");
}

#[laravel::test]
async fn back_to_top_changes_the_fragment(app: Application) {
    app.visit("/docs/intro#faq")
        .await
        .assert_fragment_is("faq")
        .click("Back to top")
        .assert_fragment_is("heading")
        .await;
}

#[laravel::test]
async fn visiting_a_url_with_a_fragment(app: Application) {
    app.visit("/docs/install#requirements")
        .await
        .assert_path_is("/docs/install")
        .assert_fragment_is("requirements")
        .assert_fragment_begins_with("req")
        .assert_fragment_is_not("faq")
        .await;
}

#[laravel::test]
async fn a_fragment_can_be_matched_with_a_wildcard(app: Application) {
    app.visit("/docs/install#requirements").await.assert_fragment_is("require*").await;
}

#[laravel::test]
async fn a_page_without_a_fragment_has_an_empty_one(app: Application) {
    app.visit("/docs/install").await.assert_fragment_is("").assert_fragment_is_not("faq").await;
}

#[laravel::test]
async fn a_link_to_another_pages_fragment(app: Application) {
    app.visit("/")
        .await
        .click("Requirements")
        .assert_path_is("/docs/install")
        .assert_fragment_is("requirements")
        .await;
}

#[laravel::test]
async fn back_goes_through_each_fragment(app: Application) {
    app.visit("/docs/intro")
        .await
        .click("Overview")
        .click("FAQ")
        .assert_fragment_is("faq")
        .back()
        .assert_fragment_is("overview")
        .back()
        .assert_fragment_is("")
        .assert_path_is("/docs/intro")
        .forward()
        .assert_fragment_is("overview")
        .await;
}

#[laravel::test]
async fn a_fragment_survives_a_refresh(app: Application) {
    app.visit("/docs/usage")
        .await
        .click("FAQ")
        .refresh()
        .assert_fragment_is("faq")
        .assert_title("Usage - Docs")
        .await;
}

#[laravel::test]
async fn a_query_and_a_fragment_together(app: Application) {
    app.visit("/")
        .await
        .click("Hello world comments")
        .assert_path_is("/articles/hello-world")
        .assert_query_string_has("ref", "home")
        .assert_fragment_is("comments")
        .await;
}
