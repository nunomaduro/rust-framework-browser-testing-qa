//! Doing what the buttons offer, and what they don't: a hidden button doesn't protect its
//! action, so forged requests and changes made while a form is open still meet the policy.

use crate::support::*;

#[laravel::test]
async fn an_author_publishes_a_draft(app: Application) {
    let world = world().await;

    visit_as(&app, &world, "eddie", "/docs")
        .await
        .click("@publish-3")
        .assert_path_is("/docs")
        .assert_see("Published “Draft plan”.")
        .assert_see_in("@doc-3", "published, team")
        .assert_not_present("@publish-3")
        .assert_not_present("@delete-3")
        .await;
}

#[laravel::test]
async fn a_published_draft_shows_to_a_viewer(app: Application) {
    let world = world().await;

    visit_as(&app, &world, "eddie", "/docs/3").await.click("@publish-3").await;
    log_in(
        app.visit("/docs").await.press("Sign out").await,
        "vic@example.com",
    )
    .await
    .assert_see_in("#docs", "Draft plan")
    .await;
}

#[laravel::test]
async fn an_author_deletes_her_draft(app: Application) {
    let world = world().await;

    visit_as(&app, &world, "erin", "/docs")
        .await
        .click("@delete-4")
        .assert_see("Deleted “Erin's notes”.")
        .assert_dont_see_in("#docs", "Erin's notes")
        .assert_count("#docs tbody tr", 4)
        .await;
}

#[laravel::test]
async fn an_admin_locks_and_unlocks_a_document(app: Application) {
    let world = world().await;

    visit_as(&app, &world, "ada", "/docs")
        .await
        .click("@lock-2")
        .assert_see("Document locked.")
        .assert_see_in("@doc-2", "(locked)")
        .assert_see_in("@lock-2", "Unlock")
        .click("@lock-2")
        .assert_see("Document unlocked.")
        .assert_dont_see_in("@doc-2", "(locked)")
        .await;
}

#[laravel::test]
async fn a_lock_takes_the_edit_button_from_the_author(app: Application) {
    let world = world().await;
    let mut doc = world.doc(2);

    let page = visit_as(&app, &world, "eddie", "/docs").await.assert_visible("@edit-2").await;
    update!(doc { locked: true }).await.expect("the document should lock");
    page.refresh().assert_not_present("@edit-2").assert_see_in("@doc-2", "(locked)").await;
}

#[laravel::test]
async fn an_admin_purges_a_draft(app: Application) {
    let world = world().await;

    visit_as(&app, &world, "ada", "/docs")
        .await
        .click("@purge-3")
        .assert_see("Purged “Draft plan”.")
        .assert_not_present("@doc-3")
        .await;
}

#[laravel::test]
async fn an_author_edits_their_document(app: Application) {
    let world = world().await;

    visit_as(&app, &world, "eddie", "/docs")
        .await
        .click("@edit-2")
        .assert_path_is("/docs/2/edit")
        .assert_value("title", "Roadmap")
        .fill("title", "Roadmap 2027")
        .select("visibility", "public")
        .press("Save")
        .assert_path_is("/docs/2")
        .assert_see("Document saved.")
        .assert_see_in("#title", "Roadmap 2027")
        .assert_see_in("#meta", "published, public")
        .await;
}

#[laravel::test]
async fn an_editor_edits_a_colleagues_published_document(app: Application) {
    let world = world().await;

    visit_as(&app, &world, "erin", "/docs/1/edit")
        .await
        .fill("body", "Erin rewrote this.")
        .press("Save")
        .assert_see("Document saved.")
        .assert_see_in("#body", "Erin rewrote this.")
        .assert_see_in("#meta", "By Eddie")
        .await;
}

#[laravel::test]
async fn an_invalid_edit_keeps_the_input(app: Application) {
    let world = world().await;

    visit_as(&app, &world, "eddie", "/docs/2/edit")
        .await
        .fill("title", "R")
        .fill("body", "Kept body")
        .press("Save")
        .assert_path_is("/docs/2/edit")
        .assert_see_in("#title-error", "at least 3 characters")
        .assert_value("title", "R")
        .assert_value("body", "Kept body")
        .await;
}

#[laravel::test]
async fn an_editor_writes_a_draft_that_another_team_cant_find(app: Application) {
    let world = world().await;

    let page = visit_as(&app, &world, "eddie", "/docs")
        .await
        .click("New document")
        .fill("title", "Hiring plan")
        .fill("body", "Two engineers.")
        .press("Save")
        .assert_path_is("/docs/8")
        .assert_see("Draft saved.")
        .assert_see_in("#meta", "By Eddie, draft, team")
        .await;
    log_in(page.press("Sign out").await, "gus@example.com")
        .await
        .navigate("/docs/8")
        .assert_see_in("#status", "404")
        .await;
}

#[laravel::test]
async fn a_full_team_may_not_add_a_document(app: Application) {
    let world = world().await;
    let mut acme = Team::find(world.acme.id).await.expect("the team should load").expect("the team exists");
    update!(acme { doc_limit: 5 }).await.expect("the limit should change");

    visit_as(&app, &world, "eddie", "/docs")
        .await
        .assert_see_link("New document")
        .click("New document")
        .assert_see_in("#status", "403")
        .assert_see_in("#reason", "Your team has reached its limit of 5 documents.")
        .await;
}

#[laravel::test]
async fn a_team_that_fills_up_while_the_form_is_open_is_refused(app: Application) {
    let world = world().await;

    let page = visit_as(&app, &world, "eddie", "/docs/create").await.fill("title", "One too many").fill("body", "...").await;
    let mut acme = Team::find(world.acme.id).await.expect("the team should load").expect("the team exists");
    update!(acme { doc_limit: 5 }).await.expect("the limit should change");
    page.press("Save")
        .assert_see_in("#reason", "Your team has reached its limit of 5 documents.")
        .await;
}

#[laravel::test]
async fn a_lock_while_the_form_is_open_refuses_the_save(app: Application) {
    let world = world().await;
    let mut doc = world.doc(2);

    let page = visit_as(&app, &world, "eddie", "/docs/2/edit").await.fill("title", "Too late").await;
    update!(doc { locked: true }).await.expect("the document should lock");
    page.press("Save")
        .assert_see_in("#status", "403")
        .assert_see_in("#reason", "This document is locked.")
        .navigate("/docs/2")
        .assert_see_in("#title", "Roadmap")
        .await;
}

#[laravel::test]
async fn a_demotion_while_the_form_is_open_refuses_the_draft(app: Application) {
    let world = world().await;
    let mut eddie = world.eddie.clone();

    let page = visit_as(&app, &world, "eddie", "/docs/create")
        .await
        .fill("title", "Sneaky")
        .fill("body", "...")
        .await;
    update!(eddie { role: "viewer" }).await.expect("the role should change");
    page.press("Save")
        .assert_see_in("#reason", "Viewers can't write documents.")
        .assert_see_in("#whoami", "Eddie (viewer)")
        .assert_dont_see_link("New document")
        .await;
}

async fn forged(app: Application, who: &str, method: &str, action: &str, status: &str, reason: &str) {
    let world = world().await;
    let page = visit_as(&app, &world, who, "/docs").await;

    forge(page, method, action)
        .await
        .assert_path_is(action)
        .assert_see_in("#status", status)
        .assert_see_in("#reason", reason)
        .await;
}

cases!(forged {
    a_viewer_who_forges_a_delete_is_refused: ("vic", "DELETE", "/docs/2", "403", "This action is unauthorized."),
    an_editor_who_forges_a_lock_is_refused: ("eddie", "POST", "/docs/2/lock", "403", "This action is unauthorized."),
    an_editor_who_forges_a_purge_is_refused: ("eddie", "DELETE", "/docs/3/purge", "403", "Only admins may purge documents."),
    a_colleague_who_forges_a_publish_is_refused: ("erin", "POST", "/docs/3/publish", "403", "This action is unauthorized."),
    an_admin_who_forges_a_purge_of_a_published_document_conflicts: ("ada", "DELETE", "/docs/1/purge", "409", "Conflict"),
    an_admin_who_forges_a_publish_of_anothers_draft_is_refused: ("ada", "POST", "/docs/4/publish", "403", "This action is unauthorized."),
    a_suspended_user_who_forges_a_delete_is_refused: ("sam", "DELETE", "/docs/3", "403", "This action is unauthorized."),
    another_team_that_forges_a_delete_finds_nothing: ("gus", "PUT", "/docs/3", "404", "isn't yours to see"),
});

#[laravel::test]
async fn a_forged_delete_leaves_the_document(app: Application) {
    let world = world().await;
    let page = visit_as(&app, &world, "vic", "/docs").await;

    forge(page, "DELETE", "/docs/2")
        .await
        .assert_see_in("#status", "403")
        .navigate("/docs")
        .assert_see_in("#docs", "Roadmap")
        .await;
}

#[laravel::test]
async fn quick_publish_reports_success_from_json(app: Application) {
    let world = world().await;

    visit_as(&app, &world, "eddie", "/docs/3")
        .await
        .click("Quick publish")
        .assert_see_in("#quick-result", "200: Published “Draft plan”.")
        .refresh()
        .assert_see_in("#meta", "published")
        .assert_not_present("#quick-publish")
        .await;
}

#[laravel::test]
async fn quick_publish_reports_a_refusal_from_json(app: Application) {
    let world = world().await;

    visit_as(&app, &world, "ada", "/docs/4")
        .await
        .click("Quick publish")
        .assert_see_in("#quick-result", "403: This action is unauthorized.")
        .assert_data_attribute("#quick-result", "status", "403")
        .refresh()
        .assert_see_in("#meta", "draft")
        .await;
}

#[laravel::test]
async fn quick_publish_after_a_suspension_is_refused(app: Application) {
    let world = world().await;
    let mut eddie = world.eddie.clone();

    let page = visit_as(&app, &world, "eddie", "/docs/3").await.assert_visible("#quick-publish").await;
    update!(eddie { suspended: true }).await.expect("the user should be suspended");
    page.click("Quick publish")
        .assert_see_in("#quick-result", "403: This action is unauthorized.")
        .await;
}
