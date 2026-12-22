use crate::support::*;

#[laravel::test]
async fn signing_out_returns_home_as_a_guest(app: Application) {
    let taylor = user("Taylor", "taylor@example.com").await;

    app.visit("/dashboard")
        .acting_as(&taylor)
        .press("Sign out")
        .assert_path_is("/")
        .assert_see_in("[role=status]", "You're signed out.")
        .assert_see("You're browsing as a guest.")
        .assert_not_present("@logout")
        .await;
}

async fn signed_out_user_is_sent_to_login(app: Application, path: &str) {
    let taylor = user("Taylor", "taylor@example.com").await;

    app.visit("/dashboard")
        .acting_as(&taylor)
        .click("@logout")
        .assert_path_is("/")
        .navigate(path)
        .assert_path_is("/login")
        .await;
}

cases!(signed_out_user_is_sent_to_login {
    after_signing_out_the_dashboard_needs_login: ("/dashboard"),
    after_signing_out_the_profile_needs_login: ("/settings/profile"),
    after_signing_out_the_password_page_needs_login: ("/settings/password"),
    after_signing_out_the_admin_area_needs_login: ("/admin"),
});

#[laravel::test]
async fn going_back_after_signing_out_and_reloading_needs_login(app: Application) {
    let taylor = user("Taylor", "taylor@example.com").await;

    app.visit("/dashboard")
        .acting_as(&taylor)
        .press("Sign out")
        .assert_path_is("/")
        .back()
        .refresh()
        .assert_path_is("/login")
        .await;
}

#[laravel::test]
async fn signing_out_from_any_page_works(app: Application) {
    let taylor = user("Taylor", "taylor@example.com").await;

    app.visit("/settings/password")
        .acting_as(&taylor)
        .press("Sign out")
        .assert_see("You're signed out.")
        .await;
}

#[laravel::test]
async fn a_user_can_sign_in_again_after_signing_out(app: Application) {
    user("Taylor", "taylor@example.com").await;

    app.visit("/login")
        .fill("email", "taylor@example.com")
        .fill("password", "password")
        .press("Sign in")
        .press("Sign out")
        .navigate("/login")
        .fill("email", "taylor@example.com")
        .fill("password", "password")
        .press("Sign in")
        .assert_see("Hello, Taylor")
        .await;
}

#[laravel::test]
async fn another_user_can_sign_in_after_the_first_signs_out(app: Application) {
    user("Taylor", "taylor@example.com").await;
    user("Abigail", "abigail@example.com").await;

    app.visit("/login")
        .fill("email", "taylor@example.com")
        .fill("password", "password")
        .press("Sign in")
        .assert_see("Hello, Taylor")
        .press("Sign out")
        .navigate("/login")
        .fill("email", "abigail@example.com")
        .fill("password", "password")
        .press("Sign in")
        .assert_see("Hello, Abigail")
        .assert_dont_see("Taylor")
        .await;
}
