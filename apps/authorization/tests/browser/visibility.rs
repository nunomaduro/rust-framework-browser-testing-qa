//! Which documents each user finds in the list. The policy's `view` decides, `before` lets
//! admins see everything, and a suspended account sees nothing.

use crate::support::*;

async fn lists(app: Application, who: &str, title: &str, listed: bool) {
    let world = world().await;
    let page = match world.user(who) {
        Some(user) => app.visit("/docs").acting_as(user),
        None => app.visit("/docs"),
    }.await;
    page.assert_see("Documents").await;

    if listed {
        page.assert_see_in("#docs", title).await;
    } else {
        page.assert_dont_see(title).await;
    }
}

cases!(lists {
    a_guest_sees_a_public_document: ("guest", "Handbook", true),
    a_guest_sees_another_teams_public_document: ("guest", "Globex launch", true),
    a_guest_misses_a_team_document: ("guest", "Roadmap", false),
    a_guest_misses_a_draft: ("guest", "Draft plan", false),
    a_guest_misses_a_locked_team_document: ("guest", "Pricing", false),
    a_viewer_sees_a_team_document: ("vic", "Roadmap", true),
    a_viewer_sees_a_locked_document: ("vic", "Pricing", true),
    a_viewer_misses_a_draft: ("vic", "Draft plan", false),
    a_viewer_misses_another_teams_document: ("vic", "Globex secrets", false),
    a_viewer_sees_another_teams_public_document: ("vic", "Globex launch", true),
    an_author_sees_their_draft: ("eddie", "Draft plan", true),
    an_author_misses_a_colleagues_draft: ("eddie", "Erin's notes", false),
    another_author_sees_her_own_draft: ("erin", "Erin's notes", true),
    another_author_misses_eddies_draft: ("erin", "Draft plan", false),
    an_admin_sees_every_draft: ("ada", "Erin's notes", true),
    an_admin_sees_another_teams_document: ("ada", "Globex secrets", true),
    another_team_sees_its_own_document: ("gus", "Globex secrets", true),
    another_team_sees_a_public_document: ("gus", "Handbook", true),
    another_team_misses_a_team_document: ("gus", "Roadmap", false),
    a_suspended_user_misses_even_a_public_document: ("sam", "Handbook", false),
});

async fn counts(app: Application, who: &str, rows: usize) {
    let world = world().await;

    let page = match world.user(who) {
        Some(user) => app.visit("/docs").acting_as(user),
        None => app.visit("/docs"),
    };
    page.assert_count("#docs tbody tr", rows)
        .await;
}

cases!(counts {
    a_guest_gets_two_rows: ("guest", 2),
    a_viewer_gets_four_rows: ("vic", 4),
    an_author_gets_five_rows: ("eddie", 5),
    another_author_gets_five_rows: ("erin", 5),
    an_admin_gets_every_row: ("ada", 7),
    another_team_gets_three_rows: ("gus", 3),
});

#[laravel::test]
async fn a_suspended_user_is_told_there_is_nothing_to_read(app: Application) {
    let world = world().await;

    app.visit("/docs")
        .acting_as(&world.sam)
        .assert_see_in("#empty", "There are no documents you can read.")
        .assert_not_present("#docs")
        .await;
}

#[laravel::test]
async fn a_document_shows_its_author_and_state(app: Application) {
    let world = world().await;

    app.visit("/docs")
        .acting_as(&world.eddie)
        .assert_see_in("@doc-5", "Erin")
        .assert_see_in("@doc-5", "published, team")
        .assert_see_in("@doc-5", "(locked)")
        .assert_dont_see_in("@doc-1", "(locked)")
        .await;
}
