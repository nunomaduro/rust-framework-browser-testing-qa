//! Two workspaces in one test.

use crate::support::*;

#[laravel::test]
async fn two_people_work_in_their_own_workspaces(app: Application) {
    let people = people().await;
    let ada = app.visit(ACME).acting_as(&people.ada).await;
    let grace = app.visit(GLOBEX).acting_as(&people.grace).await;

    ada.assert_see("Signed in as Ada of Acme").press("Dark theme").assert_see_in("#theme", "dark").await;
    grace.refresh().assert_see("Signed in as Grace").assert_see_in("#theme", "light").await;
    ada.press("Log out").assert_see("Log in to Acme").await;
    grace.refresh().assert_see("Signed in as Grace").await;
}

/// Neither browser opened Globex itself, so only the visit's cookie tells their requests apart there.
#[laravel::test]
async fn two_people_follow_links_to_the_same_workspace(app: Application) {
    let people = people().await;
    let ada = app.visit(ACME).acting_as(&people.ada).await;
    let guest = app.visit("/").await;

    guest.click("Globex").assert_see("Log in to Globex").await;
    ada.click("Switch to Globex").assert_see("Signed in as Ada of Globex").await;
    guest.refresh().assert_see("Log in to Globex").await;
}

/// The first page starts no session for the user, who is signed in only once they reach a workspace.
#[laravel::test]
async fn a_user_who_starts_on_a_page_without_a_session_is_signed_in_on_the_next_host(app: Application) {
    let people = people().await;
    let _guest = app.visit("/").await;
    let ada = app.visit("/robots.txt").acting_as(&people.ada).await;

    ada.navigate(ACME).assert_see("Signed in as Ada of Acme").await;
}
