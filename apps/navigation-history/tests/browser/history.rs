use crate::support::*;

#[laravel::test]
async fn back_and_forward_between_pages(app: Application) {
    app.visit("/")
        .await
        .click("Introduction")
        .click("#pager a[rel=next]")
        .click("#pager a[rel=next]")
        .assert_path_is("/docs/usage")
        .back()
        .assert_path_is("/docs/install")
        .back()
        .assert_path_is("/docs/intro")
        .back()
        .assert_path_is("/")
        .forward()
        .forward()
        .assert_path_is("/docs/install")
        .assert_title("Installation - Docs")
        .await;
}

#[laravel::test]
async fn back_on_the_first_page_stays_there(app: Application) {
    app.visit("/docs/intro").await.back().assert_path_is("/docs/intro").assert_title("Introduction - Docs").await;
}

#[laravel::test]
async fn forward_on_the_last_page_stays_there(app: Application) {
    app.visit("/").await.click("Usage").forward().assert_path_is("/docs/usage").await;
}

#[laravel::test]
async fn navigate_adds_to_the_history(app: Application) {
    app.visit("/docs/intro")
        .await
        .navigate("/search")
        .navigate("/notes")
        .back()
        .assert_path_is("/search")
        .back()
        .assert_path_is("/docs/intro")
        .await;
}

#[laravel::test]
async fn a_new_link_drops_the_forward_history(app: Application) {
    app.visit("/")
        .await
        .click("Usage")
        .back()
        .click("Installation")
        .forward()
        .assert_path_is("/docs/install")
        .back()
        .assert_path_is("/")
        .await;
}

#[laravel::test]
async fn refresh_keeps_the_page(app: Application) {
    app.visit("/search?q=berry")
        .await
        .refresh()
        .assert_path_is("/search")
        .assert_query_string_has("q", "berry")
        .assert_see_in("#summary", "3 found")
        .await;
}

#[laravel::test]
async fn back_from_a_missing_page(app: Application) {
    app.visit("/docs/intro")
        .await
        .navigate("/docs/missing")
        .assert_title_contains("404")
        .back()
        .assert_path_is("/docs/intro")
        .await;
}

/// Leaving for another origin, such as a payment page, and coming back.
#[laravel::test]
#[ignore = "framework bug: back and forward do nothing next to an entry on another origin; see README"]
async fn back_from_another_origin(app: Application) {
    app.visit("/docs/intro")
        .await
        .navigate("data:text/html,<title>Away</title><h1 id=away>Elsewhere</h1>")
        .assert_title("Away")
        .assert_see_in("#away", "Elsewhere")
        .back()
        .assert_path_is("/docs/intro")
        .forward()
        .assert_title("Away")
        .await;
}

#[laravel::test]
async fn many_steps_back_and_forth(app: Application) {
    let mut page = app.visit("/docs/intro").await;
    for _ in 0..3 {
        page = page
            .click("#pager a[rel=next]")
            .assert_path_is("/docs/install")
            .back()
            .assert_path_is("/docs/intro")
            .forward()
            .assert_path_is("/docs/install")
            .back()
            .await;
    }
    page.assert_path_is("/docs/intro").await;
}
