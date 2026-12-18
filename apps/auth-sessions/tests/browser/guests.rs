use crate::support::*;

#[laravel::test]
async fn the_home_page_greets_a_guest(app: Application) {
    app.visit("/")
        .await
        .assert_title("Home")
        .assert_see_in("#greeting", "You're browsing as a guest.")
        .assert_see_link("Log in")
        .assert_see_link("Register")
        .assert_dont_see("Dashboard")
        .assert_not_present("@logout")
        .await;
}

#[laravel::test]
async fn a_guest_follows_the_sign_in_link(app: Application) {
    app.visit("/")
        .await
        .click("Log in")
        .assert_path_is("/login")
        .assert_title("Sign in")
        .assert_focused("#email")
        .await;
}

#[laravel::test]
async fn a_guest_follows_the_create_account_link(app: Application) {
    app.visit("/")
        .await
        .click("Register")
        .assert_path_is("/register")
        .assert_see("Confirm password")
        .await;
}

async fn is_sent_to_login(app: Application, path: &str) {
    app.visit(path)
        .await
        .assert_path_is("/login")
        .assert_title("Sign in")
        .assert_see("Sign in")
        .await;
}

cases!(is_sent_to_login {
    a_guest_is_sent_from_the_dashboard_to_login: ("/dashboard"),
    a_guest_is_sent_from_the_profile_to_login: ("/settings/profile"),
    a_guest_is_sent_from_the_password_page_to_login: ("/settings/password"),
    a_guest_is_sent_from_the_admin_area_to_login: ("/admin"),
    a_guest_is_sent_from_the_dashboard_with_a_query_to_login: ("/dashboard?tab=activity"),
});

/// A guest who tried a protected page lands on it after signing in.
async fn returns_to_the_intended_page(app: Application, path: &str, heading: &str) {
    admin("Ada", "ada@example.com").await;

    app.visit(path)
        .await
        .assert_path_is("/login")
        .fill("email", "ada@example.com")
        .fill("password", "password")
        .press("Sign in")
        .assert_path_is(path)
        .assert_see(heading)
        .await;
}

cases!(returns_to_the_intended_page {
    login_returns_to_the_intended_dashboard: ("/dashboard", "Hello, Ada"),
    login_returns_to_the_intended_profile: ("/settings/profile", "Profile"),
    login_returns_to_the_intended_password_page: ("/settings/password", "Change password"),
    login_returns_to_the_intended_admin_area: ("/admin", "Only administrators see this, Ada."),
});

#[laravel::test]
async fn login_keeps_the_intended_query_string(app: Application) {
    user("Grace", "grace@example.com").await;

    app.visit("/dashboard?tab=activity")
        .await
        .fill("email", "grace@example.com")
        .fill("password", "password")
        .press("Sign in")
        .assert_path_is("/dashboard")
        .assert_query_string_has("tab", "activity")
        .await;
}

#[laravel::test]
async fn login_without_an_intended_page_lands_on_the_dashboard(app: Application) {
    user("Grace", "grace@example.com").await;

    sign_in_from(&app, "/login", "grace@example.com", "password")
        .await
        .assert_path_is("/dashboard")
        .assert_see("You're signed in.")
        .await;
}

async fn signed_in_user_skips_guest_page(app: Application, path: &str) {
    let grace = user("Grace", "grace@example.com").await;

    app.visit(path)
        .acting_as(&grace)
        .await
        .assert_path_is("/dashboard")
        .assert_see("Hello, Grace")
        .await;
}

cases!(signed_in_user_skips_guest_page {
    a_signed_in_user_skips_the_login_page: ("/login"),
    a_signed_in_user_skips_the_register_page: ("/register"),
});
