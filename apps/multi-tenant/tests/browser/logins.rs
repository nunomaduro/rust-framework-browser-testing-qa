//! A login belongs to one workspace, unless `SESSION_DOMAIN` shares it.

use crate::support::*;

#[laravel::test]
async fn each_workspace_checks_its_own_password(app: Application) {
    people().await;

    let page = app
        .visit(ACME)
        .assert_path_is("/login")
        .fill("email", "ada@example.com")
        .fill("password", "another-password")
        .press("Log in")
        .assert_see("That login doesn't belong to this workspace.")
        .fill("email", "ada@example.com")
        .fill("password", PASSWORD)
        .press("Log in")
        .assert_see("Signed in as Ada of Acme")
        .await;

    page.navigate(GLOBEX)
        .assert_path_is("/login")
        .fill("email", "ada@example.com")
        .fill("password", "another-password")
        .press("Log in")
        .assert_see("Signed in as Ada of Globex")
        .navigate(ACME)
        .assert_see("Signed in as Ada of Acme")
        .await;
}

#[laravel::test]
async fn logging_out_of_one_workspace_keeps_the_other(app: Application) {
    let people = people().await;

    app.visit(ACME)
        .acting_as(&people.ada)
        .click("Switch to Globex")
        .assert_see("Signed in as Ada of Globex")
        .press("Log out")
        .assert_see("Log in to Globex")
        .navigate(ACME)
        .assert_see("Signed in as Ada of Acme")
        .await;
}

/// The link is signed for its host, so another workspace refuses it.
#[laravel::test]
async fn a_link_that_enters_one_workspace_doesnt_enter_another(app: Application) {
    let people = people().await;
    let url = laravel::url::signed_route(app::enter, ("globex", people.ada_at_globex.id)).expect("the route signs");
    let forged = url.replace("globex", "acme");

    app.visit(&forged)
        .assert_title_contains("403")
        .navigate(ACME)
        .assert_path_is("/login")
        .await;
}

#[laravel::test]
async fn acting_as_a_user_of_another_workspace_is_forbidden(app: Application) {
    let people = people().await;

    app.visit(ACME).acting_as(&people.grace).assert_title_contains("403").await;
}

#[laravel::test(app = app::testing::create_with_shared_sessions)]
async fn a_shared_session_reaches_every_workspace(app: Application) {
    let people = people().await;

    app.visit(ACME)
        .acting_as(&people.ada)
        .assert_see("Signed in as Ada of Acme")
        // The same session is there, and its user isn't a member...
        .navigate(GLOBEX)
        .assert_title_contains("403")
        .navigate(ACME)
        .press("Log out")
        .navigate(GLOBEX)
        .assert_see("Log in to Globex")
        .await;
}

#[laravel::test(app = app::testing::create_with_shared_sessions)]
async fn a_shared_session_doesnt_reach_the_second_domain(app: Application) {
    let people = people().await;

    let page = app.visit("http://acme.pages.test/").acting_as(&people.ada).await;
    page.click("Go to the workspace").assert_host_is("acme.app.localhost").assert_path_is("/login").await;
}
