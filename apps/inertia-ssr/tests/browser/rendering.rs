//! Where a page renders: on the server, or in the browser when the server can't.

use crate::support::*;

#[laravel::test(app = app)]
async fn the_server_renders_the_first_page(app: Application) {
    app.get("/").await.assert_ok().assert_see("Lentil soup");

    app.visit("/")
        .assert_script("window.rendered", "on the server")
        .assert_script("window.served.includes('Lentil soup')", true)
        .assert_title("All recipes - Recipes")
        .assert_attribute("meta[name=description]", "content", "3 recipes")
        .assert_no_javascript_errors()
        .assert_no_console_logs()
        .await;
}

#[laravel::test(app = app)]
async fn the_browser_renders_everything_while_the_server_is_down(app: Application) {
    app.resolve::<Ssr>().await.stop();

    app.visit("/")
        .assert_script("window.rendered", "in the browser")
        .assert_script("window.served", "")
        .assert_see("Lentil soup")
        .assert_title("All recipes - Recipes")
        .press("Like")
        .assert_see("1 likes")
        .click("Clock")
        .assert_see("Rendered in the browser")
        .assert_no_javascript_errors()
        .await;
}

#[laravel::test(app = app)]
async fn a_server_that_goes_down_later_changes_nothing_for_the_user(app: Application) {
    let page = app.visit("/").assert_script("window.rendered", "on the server").await;

    app.resolve::<Ssr>().await.stop();

    page.refresh()
        .assert_script("window.rendered", "in the browser")
        .assert_see("Lentil soup")
        .press("Like")
        .assert_see("1 likes")
        .await;
}

/// The page fails on the server, because it reads the window. The browser renders it instead.
#[laravel::test(app = app)]
async fn a_page_that_only_the_browser_can_render(app: Application) {
    app.visit("/kitchen")
        .assert_script("window.rendered", "in the browser")
        .assert_see("Your kitchen is 1280 pixels wide.")
        .click("Recipes")
        .assert_see("Lentil soup")
        .refresh()
        .assert_script("window.rendered", "on the server")
        .await;
}
