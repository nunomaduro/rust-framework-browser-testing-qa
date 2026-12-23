//! Each host reaches its own routes, and links and redirects lead from one host to another.

use crate::support::*;

#[laravel::test]
async fn a_fixed_subdomain_wins_over_a_workspace(app: Application) {
    app.visit("http://status.app.localhost/")
        .assert_see("Every workspace is up.")
        .assert_host_is("status.app.localhost")
        .await;
}

#[laravel::test]
async fn an_unknown_workspace_is_missing(app: Application) {
    people().await;

    app.visit("http://nobody.app.localhost/login").assert_title_contains("404").await;
}

#[laravel::test]
async fn the_finder_redirects_to_the_workspace(app: Application) {
    people().await;

    app.visit("/")
        .assert_host_is("app.localhost")
        .fill("workspace", "globex")
        .press("Open")
        .assert_host_is("globex.app.localhost")
        .assert_path_is("/login")
        .assert_see("Log in to Globex")
        .await;
}

#[laravel::test]
async fn the_finder_stays_on_the_main_site_for_an_unknown_workspace(app: Application) {
    people().await;

    app.visit("/")
        .fill("workspace", "initech")
        .press("Open")
        .assert_host_is("app.localhost")
        .assert_visible(".error")
        .assert_value("workspace", "initech")
        .await;
}

#[laravel::test]
async fn a_generated_url_opens_its_workspace(app: Application) {
    people().await;
    let url = laravel::url::route(app::public_page, "acme").expect("the page has a route");

    app.visit(url)
        .assert_host_is("acme.pages.test")
        .assert_route(app::public_page, "acme")
        .assert_see("About Acme")
        .await;
}

#[laravel::test]
async fn a_second_domain_links_and_redirects_to_the_workspace(app: Application) {
    people().await;

    let page = app.visit("http://acme.pages.test/").click("Go to the workspace").await;
    page.assert_host_is("acme.app.localhost").assert_see("Log in to Acme").await;
    page.navigate("http://globex.pages.test/")
        .click("Log in")
        .assert_host_is("globex.app.localhost")
        .assert_see("Log in to Globex")
        .await;
}

/// The history then has a run of entries from each of three hosts.
#[laravel::test]
async fn back_and_forward_cross_hosts(app: Application) {
    people().await;

    app.visit("/")
        .navigate("http://acme.pages.test/")
        .navigate("http://status.app.localhost/")
        .back()
        .assert_host_is("acme.pages.test")
        .assert_see("About Acme")
        .back()
        .assert_host_is("app.localhost")
        .assert_see("Workspaces")
        .back()
        .assert_host_is("app.localhost")
        .forward()
        .forward()
        .assert_host_is("status.app.localhost")
        .forward()
        .assert_host_is("status.app.localhost")
        .await;
}

#[laravel::test]
async fn a_new_tab_opens_another_host(app: Application) {
    people().await;

    app.visit("/")
        .click("Acme in a new tab")
        .assert_tab_count(2)
        .assert_host_is("acme.app.localhost")
        .switch_to_tab(0)
        .assert_host_is("app.localhost")
        .await;
}

/// The frames are of another origin, though of the same site.
#[laravel::test]
async fn the_main_site_frames_a_badge_of_each_workspace(app: Application) {
    people().await;

    app.visit("/")
        .assert_see_in("#badges", "Acme from acme.app.localhost")
        .assert_see_in("#badges", "Globex from globex.app.localhost")
        .assert_count("#badges li", 2)
        .await;
}

#[laravel::test]
#[should_panic(expected = "shows a page of another origin")]
async fn a_badge_is_out_of_a_tests_reach(app: Application) {
    people().await;

    app.visit("/").within_frame("li:first-child iframe", |badge| badge.assert_see("Acme")).await;
}
