//! Signing in and out, and what the dashboard says about the account.

use crate::support::*;

async fn sign_in_fails(app: Application, email: &str, password: &str, error: &str) {
    user("Ada", "ada@example.com", true).await;

    app.visit("/")
        .navigate("/login")
        .fill("email", email)
        .fill("password", password)
        .press("Sign in")
        .assert_path_is("/login")
        .assert_see_in("#email-error", error)
        .assert_value("email", email)
        .await;
}

cases!(sign_in_fails {
    a_wrong_password_fails: ("ada@example.com", "wrong-password", "do not match"),
    an_unknown_email_fails: ("bob@example.com", "password", "do not match"),
    an_empty_email_fails: ("", "password", "required"),
    an_invalid_email_fails: ("ada", "password", "valid email"),
});

#[laravel::test]
async fn an_unverified_user_may_sign_in(app: Application) {
    user("Ada", "ada@example.com", false).await;

    app.visit("/")
        .navigate("/login")
        .fill("email", "ada@example.com")
        .fill("password", "password")
        .press("Sign in")
        .assert_path_is("/dashboard")
        .assert_see_in("#badge", "Unverified.")
        .assert_data_attribute("#badge", "verified", "no")
        .click("Verify your email")
        .assert_path_is("/verify-email")
        .assert_see_in("#sent-to", "ada@example.com")
        .await;
}

#[laravel::test]
async fn a_verified_user_has_no_verify_link(app: Application) {
    let ada = user("Ada", "ada@example.com", true).await;

    app.visit("/dashboard")
        .acting_as(&ada)
        .assert_see_in("#badge", "Verified")
        .assert_dont_see_link("Verify your email")
        .await;
}

#[laravel::test]
async fn signing_out_returns_home(app: Application) {
    let ada = user("Ada", "ada@example.com", true).await;

    app.visit("/dashboard")
        .acting_as(&ada)
        .press("Sign out")
        .assert_path_is("/")
        .assert_see("You're signed out.")
        .assert_see_link("Create an account")
        .await;
}

async fn home_links(app: Application, link: &str, path: &str) {
    app.visit("/").click(link).assert_path_is(path).await;
}

cases!(home_links {
    home_links_to_registration: ("Create an account", "/register"),
    home_links_to_sign_in: ("Sign in with a password", "/login"),
    home_links_to_a_sign_in_link: ("Email me a sign-in link", "/magic-link"),
});

#[laravel::test]
async fn home_names_a_signed_in_user(app: Application) {
    let ada = user("Ada", "ada@example.com", true).await;

    app.visit("/")
        .acting_as(&ada)
        .assert_see_in("#who", "Signed in as ada@example.com.")
        .assert_dont_see_link("Create an account")
        .await;
}

async fn guest_only(app: Application, path: &str) {
    let ada = user("Ada", "ada@example.com", true).await;

    app.visit(path).acting_as(&ada).assert_path_is("/dashboard").await;
}

cases!(guest_only {
    a_signed_in_user_skips_registration: ("/register"),
    a_signed_in_user_skips_the_login_form: ("/login"),
    a_signed_in_user_skips_the_forgot_form: ("/forgot-password"),
    a_signed_in_user_skips_the_sign_in_link_form: ("/magic-link"),
});

#[laravel::test]
async fn registering_signs_the_new_user_in(app: Application) {
    let _mail = mail::fake();

    app.visit("/register")
        .fill("name", "Ada")
        .fill("email", "ADA@Example.com")
        .fill("password", "correct-horse")
        .fill("password_confirmation", "correct-horse")
        .press("Create account")
        .navigate("/dashboard")
        .assert_see_in("#who", "Ada, ada@example.com")
        .assert_see_in("#newsletter", "subscribed")
        .await;
}
