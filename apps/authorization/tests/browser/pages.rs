//! Opening a page directly, without a button: the 403 page explains the policy's denial, a
//! document hidden with `deny_as_not_found` is a 404, and a guest goes to the login page.

use crate::support::*;

async fn forbidden(app: Application, who: &str, path: &str, reason: &str) {
    let world = world().await;

    let page = match world.user(who) {
        Some(user) => app.visit(path).acting_as(user),
        None => app.visit(path),
    };
    page.assert_path_is(path)
        .assert_title("Forbidden")
        .assert_see_in("#status", "403 Forbidden")
        .assert_see_in("#reason", reason)
        .await;
}

cases!(forbidden {
    a_viewer_may_not_write: ("vic", "/docs/create", "Viewers can't write documents."),
    a_viewer_may_not_read_a_draft: ("vic", "/docs/3", "Only its author can read a draft."),
    a_colleague_may_not_read_a_draft: ("erin", "/docs/3", "Only its author can read a draft."),
    a_viewer_may_not_edit: ("vic", "/docs/2/edit", "You may only edit your own drafts."),
    an_editor_may_not_edit_a_locked_document: ("eddie", "/docs/5/edit", "This document is locked."),
    an_author_may_not_edit_her_locked_document: ("erin", "/docs/5/edit", "This document is locked."),
    a_viewer_may_not_open_the_admin_area: ("vic", "/admin", "Only admins may open the admin area."),
    an_editor_may_not_open_the_admin_area: ("eddie", "/admin", "Only admins may open the admin area."),
    an_editor_may_not_manage_users: ("eddie", "/admin/users", "Only admins may open the admin area."),
    a_suspended_user_may_not_read_a_public_document: ("sam", "/docs/1", "This action is unauthorized."),
    a_suspended_user_may_not_write: ("sam", "/docs/create", "This action is unauthorized."),
    a_suspended_user_may_not_open_the_admin_area: ("sam", "/admin", "This action is unauthorized."),
});

async fn not_found(app: Application, who: &str, path: &str) {
    let world = world().await;

    let page = match world.user(who) {
        Some(user) => app.visit(path).acting_as(user),
        None => app.visit(path),
    };
    page.assert_path_is(path)
        .assert_title("Not found")
        .assert_see_in("#status", "404 Not Found")
        .assert_dont_see("Forbidden")
        .await;
}

cases!(not_found {
    a_guest_finds_no_team_document: ("guest", "/docs/2"),
    a_guest_finds_no_draft: ("guest", "/docs/3"),
    another_team_finds_no_team_document: ("gus", "/docs/2"),
    another_team_finds_no_draft: ("gus", "/docs/3"),
    another_team_may_not_edit_what_it_cant_see: ("gus", "/docs/2/edit"),
    a_viewer_finds_no_other_teams_document: ("vic", "/docs/6"),
    an_editor_may_not_edit_another_teams_public_document: ("eddie", "/docs/7/edit"),
    a_missing_document_is_not_found: ("ada", "/docs/99"),
    a_document_id_that_isnt_a_number_is_not_found: ("ada", "/docs/handbook"),
});

async fn allowed(app: Application, who: &str, path: &str, heading: &str) {
    let world = world().await;

    let page = match world.user(who) {
        Some(user) => app.visit(path).acting_as(user),
        None => app.visit(path),
    };
    page.assert_path_is(path)
        .assert_see(heading)
        .assert_dont_see("Forbidden")
        .await;
}

cases!(allowed {
    a_guest_reads_a_public_document: ("guest", "/docs/1", "The text of Handbook."),
    another_team_reads_a_public_document: ("gus", "/docs/1", "The text of Handbook."),
    a_viewer_reads_a_team_document: ("vic", "/docs/2", "The text of Roadmap."),
    an_author_reads_their_draft: ("eddie", "/docs/3", "The text of Draft plan."),
    an_admin_reads_any_draft: ("ada", "/docs/4", "The text of Erin's notes."),
    an_admin_reads_another_teams_document: ("ada", "/docs/6", "The text of Globex secrets."),
    an_editor_writes: ("eddie", "/docs/create", "New document"),
    an_admin_writes: ("ada", "/docs/create", "New document"),
    an_editor_edits_a_colleagues_published_document: ("erin", "/docs/2/edit", "Edit document"),
    an_admin_edits_a_locked_document: ("ada", "/docs/5/edit", "Edit document"),
    an_admin_opens_the_admin_area: ("ada", "/admin", "Admin area"),
    an_admin_manages_users: ("ada", "/admin/users", "Users"),
});

async fn guest_goes_to_login(app: Application, path: &str) {
    app.visit(path)
        .assert_path_is("/login")
        .assert_see("Log in")
        .await;
}

cases!(guest_goes_to_login {
    a_guest_who_writes_logs_in: ("/docs/create"),
    a_guest_who_edits_logs_in: ("/docs/1/edit"),
    a_guest_in_the_admin_area_logs_in: ("/admin"),
    a_guest_managing_users_logs_in: ("/admin/users"),
});

#[laravel::test]
async fn a_guest_returns_to_the_page_they_wanted_after_logging_in(app: Application) {
    world().await;

    app.visit("/docs/3/edit")
        .assert_path_is("/login")
        .fill("email", "eddie@example.com")
        .fill("password", "password")
        .press("Sign in")
        .assert_path_is("/docs/3/edit")
        .assert_value("title", "Draft plan")
        .await;
}

#[laravel::test]
async fn the_forbidden_page_keeps_the_user_signed_in(app: Application) {
    let world = world().await;

    app.visit("/admin")
        .acting_as(&world.vic)
        .assert_see_in("#status", "403")
        .assert_see_in("#whoami", "Vic (viewer)")
        .click("Back to the documents")
        .assert_path_is("/docs")
        .assert_see_in("#docs", "Roadmap")
        .await;
}

#[laravel::test]
async fn a_logged_in_user_skips_the_login_page(app: Application) {
    let world = world().await;

    app.visit("/login")
        .acting_as(&world.eddie)
        .assert_path_is("/docs")
        .await;
}
