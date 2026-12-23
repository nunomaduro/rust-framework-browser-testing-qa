//! The buttons each user gets for each document, and the links in the navigation. A button
//! shows only when the policy allows its action.

use crate::support::*;

async fn button(app: Application, who: &str, button: &str, shown: bool) {
    let world = world().await;
    let page = match world.user(who) {
        Some(user) => app.visit("/docs").acting_as(user),
        None => app.visit("/docs"),
    }.await;
    page.assert_see("Documents").await;

    if shown {
        page.assert_visible(button).await;
    } else {
        page.assert_not_present(button).await;
    }
}

cases!(button {
    an_author_may_edit_their_public_document: ("eddie", "@edit-1", true),
    an_author_may_edit_their_team_document: ("eddie", "@edit-2", true),
    an_author_may_edit_their_draft: ("eddie", "@edit-3", true),
    an_author_may_not_edit_a_locked_document: ("eddie", "@edit-5", false),
    an_author_may_publish_their_draft: ("eddie", "@publish-3", true),
    an_author_may_not_publish_a_published_document: ("eddie", "@publish-2", false),
    an_author_may_delete_their_draft: ("eddie", "@delete-3", true),
    an_author_may_not_delete_a_published_document: ("eddie", "@delete-2", false),
    an_author_may_not_lock: ("eddie", "@lock-2", false),
    an_author_may_not_purge: ("eddie", "@purge-3", false),
    an_editor_may_edit_a_colleagues_published_document: ("erin", "@edit-1", true),
    an_editor_may_edit_her_draft: ("erin", "@edit-4", true),
    an_editor_may_publish_her_draft: ("erin", "@publish-4", true),
    an_editor_may_delete_her_draft: ("erin", "@delete-4", true),
    an_editor_may_not_edit_her_own_locked_document: ("erin", "@edit-5", false),
    an_editor_may_not_delete_a_colleagues_document: ("erin", "@delete-1", false),
    a_viewer_may_not_edit_a_public_document: ("vic", "@edit-1", false),
    a_viewer_may_not_edit_a_team_document: ("vic", "@edit-2", false),
    a_viewer_may_not_delete: ("vic", "@delete-2", false),
    an_admin_may_edit_a_locked_document: ("ada", "@edit-5", true),
    an_admin_may_edit_another_teams_document: ("ada", "@edit-6", true),
    an_admin_may_lock_a_document: ("ada", "@lock-1", true),
    an_admin_may_unlock_a_locked_document: ("ada", "@lock-5", true),
    an_admin_may_delete_a_published_document: ("ada", "@delete-2", true),
    an_admin_may_purge_a_draft: ("ada", "@purge-3", true),
    an_admin_may_not_purge_a_published_document: ("ada", "@purge-1", false),
    an_admin_may_not_publish_another_authors_draft: ("ada", "@publish-4", false),
    another_team_may_edit_its_own_document: ("gus", "@edit-6", true),
    another_team_may_not_edit_a_public_document: ("gus", "@edit-1", false),
    a_guest_may_not_edit: ("guest", "@edit-1", false),
});

#[laravel::test]
async fn a_locked_document_offers_an_admin_to_unlock_it(app: Application) {
    let world = world().await;

    app.visit("/docs")
        .acting_as(&world.ada)
        .assert_see_in("@lock-5", "Unlock")
        .assert_see_in("@lock-1", "Lock")
        .await;
}

async fn nav(app: Application, who: &str, link: &str, shown: bool) {
    let world = world().await;
    let page = match world.user(who) {
        Some(user) => app.visit("/").acting_as(user),
        None => app.visit("/"),
    }.await;
    page.assert_see("Team wiki").await;

    if shown {
        page.assert_see_link(link).await;
    } else {
        page.assert_dont_see_link(link).await;
    }
}

cases!(nav {
    an_editor_gets_the_new_document_link: ("eddie", "New document", true),
    an_admin_gets_the_new_document_link: ("ada", "New document", true),
    a_viewer_gets_no_new_document_link: ("vic", "New document", false),
    a_guest_gets_no_new_document_link: ("guest", "New document", false),
    a_suspended_editor_gets_no_new_document_link: ("sam", "New document", false),
    an_admin_gets_the_admin_link: ("ada", "Admin", true),
    an_editor_gets_no_admin_link: ("eddie", "Admin", false),
    a_viewer_gets_no_admin_link: ("vic", "Admin", false),
    a_guest_gets_the_login_link: ("guest", "Log in", true),
    a_member_gets_no_login_link: ("vic", "Log in", false),
});

async fn show_page(app: Application, who: &str, doc: usize, button: &str, shown: bool) {
    let world = world().await;
    let page = match world.user(who) {
        Some(user) => app.visit(&format!("/docs/{doc}")).acting_as(user),
        None => app.visit(&format!("/docs/{doc}")),
    };

    if shown {
        page.assert_visible(button).await;
    } else {
        page.assert_present("@actions").assert_not_present(button).await;
    }
}

cases!(show_page {
    the_author_gets_edit_on_the_document_page: ("eddie", 3, "@edit-3", true),
    the_author_gets_publish_on_the_document_page: ("eddie", 3, "@publish-3", true),
    a_viewer_gets_no_edit_on_the_document_page: ("vic", 2, "@edit-2", false),
    a_guest_gets_no_edit_on_a_public_document: ("guest", 1, "@edit-1", false),
    an_admin_gets_lock_on_the_document_page: ("ada", 2, "@lock-2", true),
    an_admin_gets_purge_on_a_draft_page: ("ada", 4, "@purge-4", true),
});

#[laravel::test]
async fn a_guest_gets_no_quick_publish_button(app: Application) {
    world().await;

    app.visit("/docs/1")
        .assert_see_in("#title", "Handbook")
        .assert_not_present("#quick-publish")
        .await;
}
