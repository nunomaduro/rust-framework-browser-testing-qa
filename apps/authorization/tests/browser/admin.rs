//! The admin area: counts, and changing a member's role or suspending them, which changes what
//! the member may do.

use crate::support::*;

#[laravel::test]
async fn the_dashboard_counts_users_documents_drafts_and_locks(app: Application) {
    let world = world().await;

    visit_as(&app, &world, "ada", "/admin")
        .await
        .assert_see_in("#users-count", "6")
        .assert_see_in("#docs-count", "7")
        .assert_see_in("#drafts-count", "2")
        .assert_see_in("#locked-count", "1")
        .await;
}

#[laravel::test]
async fn the_users_page_shows_each_role(app: Application) {
    let world = world().await;

    visit_as(&app, &world, "ada", "/admin/users")
        .await
        .assert_see_in("@user-1", "Ada (you)")
        .assert_selected("[data-test=user-1] select", "admin")
        .assert_selected("[data-test=user-2] select", "editor")
        .assert_selected("[data-test=user-4] select", "viewer")
        .assert_checked("[data-test=user-5] input[name=suspended]")
        .assert_not_checked("[data-test=user-2] input[name=suspended]")
        .await;
}

#[laravel::test]
async fn an_admin_promotes_a_viewer(app: Application) {
    let world = world().await;

    visit_as(&app, &world, "ada", "/admin/users")
        .await
        .select("[data-test=user-4] select", "editor")
        .press("Save Vic")
        .assert_see("Saved Vic.")
        .assert_selected("[data-test=user-4] select", "editor")
        .await;

    let vic = User::find(world.vic.id).await.expect("Vic should load").expect("Vic exists");
    assert_eq!(vic.role, "editor");
}

#[laravel::test]
async fn an_admin_may_not_change_their_own_account(app: Application) {
    let world = world().await;

    visit_as(&app, &world, "ada", "/admin/users")
        .await
        .select("[data-test=user-1] select", "viewer")
        .press("Save Ada")
        .assert_see_in("#role-error", "You can't change your own account.")
        .assert_selected("[data-test=user-1] select", "admin")
        .assert_see_link("Admin")
        .await;
}

#[laravel::test]
async fn an_admin_suspends_an_editor(app: Application) {
    let world = world().await;

    visit_as(&app, &world, "ada", "/admin/users")
        .await
        .check("[data-test=user-2] input[name=suspended]")
        .press("Save Eddie")
        .assert_see("Saved Eddie.")
        .assert_checked("[data-test=user-2] input[name=suspended]")
        .await;

    let eddie = User::find(world.eddie.id).await.expect("Eddie should load").expect("Eddie exists");
    assert!(eddie.suspended);
}

#[laravel::test]
async fn an_admin_lifts_a_suspension(app: Application) {
    let world = world().await;

    visit_as(&app, &world, "ada", "/admin/users")
        .await
        .uncheck("[data-test=user-5] input[name=suspended]")
        .press("Save Sam")
        .assert_see("Saved Sam.")
        .assert_not_checked("[data-test=user-5] input[name=suspended]")
        .await;
}

#[laravel::test]
async fn a_role_that_isnt_offered_is_rejected(app: Application) {
    let world = world().await;

    let page = visit_as(&app, &world, "ada", "/admin/users").await;
    page.script("document.querySelector('[data-test=user-4] select').add(new Option('owner', 'owner', true, true))")
        .await;
    page.press("Save Vic")
        .assert_see_in("#role-error", "role")
        .assert_selected("[data-test=user-4] select", "viewer")
        .await;
}

#[laravel::test]
async fn the_admin_link_leads_to_user_management(app: Application) {
    let world = world().await;

    visit_as(&app, &world, "ada", "/")
        .await
        .click("Admin")
        .assert_path_is("/admin")
        .click("Manage users")
        .assert_path_is("/admin/users")
        .assert_count("#users tbody tr", 6)
        .await;
}

#[laravel::test]
async fn a_demoted_admin_loses_the_admin_area_on_the_next_page(app: Application) {
    let world = world().await;
    let mut ada = world.ada.clone();

    let page = visit_as(&app, &world, "ada", "/admin").await.assert_see("Admin area").await;
    update!(ada { role: "editor" }).await.expect("the role should change");
    page.click("Manage users")
        .assert_see_in("#status", "403")
        .assert_see_in("#reason", "Only admins may open the admin area.")
        .assert_dont_see_link("Admin")
        .await;
}

#[laravel::test]
async fn a_suspended_admin_is_refused_the_admin_area(app: Application) {
    let world = world().await;
    let mut ada = world.ada.clone();
    update!(ada { suspended: true }).await.expect("Ada should be suspended");

    visit_as(&app, &world, "ada", "/admin")
        .await
        .assert_see_in("#reason", "This action is unauthorized.")
        .await;
}
