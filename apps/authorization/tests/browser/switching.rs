//! One test acting as several users, through the login form and through `acting_as`.

use crate::support::*;

#[laravel::test]
async fn a_promotion_shows_on_the_members_next_login(app: Application) {
    let world = world().await;

    app.visit("/admin/users")
        .acting_as(&world.ada)
        .select("[data-test=user-4] select", "editor")
        .press("Save Vic")
        .press("Sign out")
        .navigate("/login")
        .fill("email", "vic@example.com")
        .fill("password", "password")
        .press("Sign in")
        .assert_see_in("#whoami", "Vic (editor)")
        .assert_see_link("New document")
        .click("New document")
        .assert_see("New document")
        .assert_dont_see("Forbidden")
        .await;
}

#[laravel::test]
async fn a_suspension_shows_on_the_members_next_login(app: Application) {
    let world = world().await;

    app.visit("/admin/users")
        .acting_as(&world.ada)
        .check("[data-test=user-2] input[name=suspended]")
        .press("Save Eddie")
        .press("Sign out")
        .navigate("/login")
        .fill("email", "eddie@example.com")
        .fill("password", "password")
        .press("Sign in")
        .assert_see("There are no documents you can read.")
        .navigate("/")
        .assert_see_in("#suspended", "Your account is suspended.")
        .await;
}

#[laravel::test]
async fn three_users_log_in_one_after_another(app: Application) {
    world().await;

    let page = app.visit("/").await;
    for (email, who, rows) in [
        ("vic@example.com", "Vic (viewer)", 4),
        ("eddie@example.com", "Eddie (editor)", 5),
        ("ada@example.com", "Ada (admin)", 7),
    ] {
        page.navigate("/login")
            .fill("email", email)
            .fill("password", "password")
            .press("Sign in")
            .assert_see_in("#whoami", who)
            .assert_count("#docs tbody tr", rows)
            .press("Sign out")
            .assert_see("You're signed out.")
            .await;
    }
    page.assert_count("#docs tbody tr", 2).await;
}

#[laravel::test]
async fn signing_out_after_acting_as_makes_a_guest(app: Application) {
    let world = world().await;

    app.visit("/docs")
        .acting_as(&world.eddie)
        .assert_count("#docs tbody tr", 5)
        .press("Sign out")
        .assert_count("#docs tbody tr", 2)
        .navigate("/docs/3")
        .assert_see_in("#status", "404")
        .await;
}

#[laravel::test]
async fn acting_as_then_logging_in_as_someone_else(app: Application) {
    let world = world().await;

    app.visit("/")
        .acting_as(&world.ada)
        .press("Sign out")
        .navigate("/login")
        .fill("email", "gus@example.com")
        .fill("password", "password")
        .press("Sign in")
        .assert_see_in("#whoami", "Gus (editor)")
        .assert_count("#docs tbody tr", 3)
        .await;
}

/// A second visit with `acting_as` in the same test should start as the second user, as the first
/// visit started as the first.
#[laravel::test]
async fn a_second_visit_acts_as_a_second_user(app: Application) {
    let world = world().await;

    app.visit("/").acting_as(&world.ada).assert_see_in("#whoami", "Ada (admin)").await;
    app.visit("/").acting_as(&world.vic).assert_see_in("#whoami", "Vic (viewer)").await;
}

/// `acting_as` on a later visit, after the browser already has a guest session.
#[laravel::test]
async fn acting_as_after_a_guest_visit(app: Application) {
    let world = world().await;

    app.visit("/").assert_see("Welcome, guest.").await;
    app.visit("/").acting_as(&world.eddie).assert_see_in("#whoami", "Eddie (editor)").await;
}
