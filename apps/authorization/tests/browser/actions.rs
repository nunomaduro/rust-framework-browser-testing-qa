//! Doing what the buttons offer, and what they don't: a hidden button doesn't protect its
//! action, so forged requests and changes made while a form is open still meet the policy.

use crate::support::*;

#[laravel::test]
async fn an_author_publishes_a_draft(app: Application) {
    let world = world().await;

    app.visit("/docs")
        .acting_as(&world.eddie)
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

    let page = app.visit("/docs/3").acting_as(&world.eddie).click("@publish-3").await;
    page.navigate("/docs")
        .press("Sign out")
        .navigate("/login")
        .fill("email", "vic@example.com")
        .fill("password", "password")
        .press("Sign in")
        .assert_see_in("#docs", "Draft plan")
        .await;
}

#[laravel::test]
async fn an_author_deletes_her_draft(app: Application) {
    let world = world().await;

    app.visit("/docs")
        .acting_as(&world.erin)
        .click("@delete-4")
        .assert_see("Deleted “Erin's notes”.")
        .assert_dont_see_in("#docs", "Erin's notes")
        .assert_count("#docs tbody tr", 4)
        .await;
}

#[laravel::test]
async fn an_admin_locks_and_unlocks_a_document(app: Application) {
    let world = world().await;

    app.visit("/docs")
        .acting_as(&world.ada)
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
    let mut doc = world.docs[1].clone();

    let page = app.visit("/docs")
        .acting_as(&world.eddie)
        .assert_visible("@edit-2")
        .await;
    update!(doc { locked: true }).await.expect("the document should lock");
    page.refresh().assert_not_present("@edit-2").assert_see_in("@doc-2", "(locked)").await;
}

#[laravel::test]
async fn an_admin_purges_a_draft(app: Application) {
    let world = world().await;

    app.visit("/docs")
        .acting_as(&world.ada)
        .click("@purge-3")
        .assert_see("Purged “Draft plan”.")
        .assert_not_present("@doc-3")
        .await;
}

#[laravel::test]
async fn an_author_edits_their_document(app: Application) {
    let world = world().await;

    app.visit("/docs")
        .acting_as(&world.eddie)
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

    app.visit("/docs/1/edit")
        .acting_as(&world.erin)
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

    app.visit("/docs/2/edit")
        .acting_as(&world.eddie)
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

    app.visit("/docs")
        .acting_as(&world.eddie)
        .click("New document")
        .fill("title", "Hiring plan")
        .fill("body", "Two engineers.")
        .press("Save")
        .assert_path_is("/docs/8")
        .assert_see("Draft saved.")
        .assert_see_in("#meta", "By Eddie, draft, team")
        .press("Sign out")
        .navigate("/login")
        .fill("email", "gus@example.com")
        .fill("password", "password")
        .press("Sign in")
        .navigate("/docs/8")
        .assert_see_in("#status", "404")
        .await;
}

#[laravel::test]
async fn a_full_team_may_not_add_a_document(app: Application) {
    let world = world().await;
    let mut acme = Team::find(world.acme.id).await.expect("the team should load").expect("the team exists");
    update!(acme { doc_limit: 5 }).await.expect("the limit should change");

    app.visit("/docs")
        .acting_as(&world.eddie)
        .assert_see_link("New document")
        .click("New document")
        .assert_see_in("#status", "403")
        .assert_see_in("#reason", "Your team has reached its limit of 5 documents.")
        .await;
}

#[laravel::test]
async fn a_team_that_fills_up_while_the_form_is_open_is_refused(app: Application) {
    let world = world().await;

    let page = app.visit("/docs/create")
        .acting_as(&world.eddie)
        .fill("title", "One too many")
        .fill("body", "...")
        .await;
    let mut acme = Team::find(world.acme.id).await.expect("the team should load").expect("the team exists");
    update!(acme { doc_limit: 5 }).await.expect("the limit should change");
    page.press("Save")
        .assert_see_in("#reason", "Your team has reached its limit of 5 documents.")
        .await;
}

#[laravel::test]
async fn a_lock_while_the_form_is_open_refuses_the_save(app: Application) {
    let world = world().await;
    let mut doc = world.docs[1].clone();

    let page = app.visit("/docs/2/edit")
        .acting_as(&world.eddie)
        .fill("title", "Too late")
        .await;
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

    let page = app.visit("/docs/create")
        .acting_as(&world.eddie)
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
    let page = match world.user(who) {
        Some(user) => app.visit("/docs").acting_as(user),
        None => app.visit("/docs"),
    };

    page.execute(&forged_form(method, action))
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
    app.visit("/docs")
        .acting_as(&world.vic)
        .execute(&forged_form("DELETE", "/docs/2"))
        .assert_see_in("#status", "403")
        .navigate("/docs")
        .assert_see_in("#docs", "Roadmap")
        .await;
}

#[laravel::test]
async fn quick_publish_reports_success_from_json(app: Application) {
    let world = world().await;

    app.visit("/docs/3")
        .acting_as(&world.eddie)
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

    app.visit("/docs/4")
        .acting_as(&world.ada)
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

    let page = app.visit("/docs/3")
        .acting_as(&world.eddie)
        .assert_visible("#quick-publish")
        .await;
    update!(eddie { suspended: true }).await.expect("the user should be suspended");
    page.click("Quick publish")
        .assert_see_in("#quick-result", "403: This action is unauthorized.")
        .await;
}
