use crate::support::*;

#[laravel::test]
async fn a_user_signs_in(app: Application) {
    user("Taylor", "taylor@example.com").await;

    sign_in_from(&app, "/login", "taylor@example.com", "password")
        .await
        .assert_path_is("/dashboard")
        .assert_see_in("#welcome", "Hello, Taylor")
        .assert_see_in("#email", "taylor@example.com")
        .assert_see_in("[role=status]", "You're signed in.")
        .assert_see_link("Dashboard")
        .assert_present("@logout")
        .await;
}

#[laravel::test]
async fn the_email_matches_without_regard_to_case(app: Application) {
    user("Taylor", "taylor@example.com").await;

    sign_in_from(&app, "/login", "TAYLOR@Example.COM", "password")
        .await
        .assert_path_is("/dashboard")
        .await;
}

#[laravel::test]
async fn the_home_page_greets_a_signed_in_user(app: Application) {
    user("Taylor", "taylor@example.com").await;

    sign_in_from(&app, "/login", "taylor@example.com", "password")
        .await
        .click("Home")
        .assert_see_in("#greeting", "Signed in as Taylor")
        .assert_dont_see("browsing as a guest")
        .await;
}

#[laravel::test]
async fn pressing_enter_in_the_password_field_signs_in(app: Application) {
    user("Taylor", "taylor@example.com").await;

    app.visit("/login")
        .await
        .fill("email", "taylor@example.com")
        .fill("password", "password")
        .keys("#password", "Enter")
        .assert_path_is("/dashboard")
        .await;
}

#[laravel::test]
async fn typing_the_credentials_key_by_key_signs_in(app: Application) {
    user("Taylor", "taylor@example.com").await;

    app.visit("/login")
        .await
        .type_slowly("email", "taylor@example.com\t")
        .assert_focused("#password")
        .type_slowly("password", "password\n")
        .assert_path_is("/dashboard")
        .await;
}

#[laravel::test]
async fn remember_me_signs_in(app: Application) {
    user("Taylor", "taylor@example.com").await;

    app.visit("/login")
        .await
        .fill("email", "taylor@example.com")
        .fill("password", "password")
        .check("remember")
        .assert_checked("remember")
        .press("Sign in")
        .assert_path_is("/dashboard")
        .refresh()
        .assert_see("Hello, Taylor")
        .await;
}

/// A failed login goes back to the form with the error and the typed email, but not the password.
async fn is_rejected(app: Application, email: &str, password: &str, field: &str, message: &str) {
    user("Taylor", "taylor@example.com").await;

    sign_in_from(&app, "/login", email, password)
        .await
        .assert_path_is("/login")
        .assert_see_in(&format!("#{field}-error"), message)
        .assert_value("email", email)
        .assert_value("password", "")
        .assert_dont_see("You're signed in.")
        .await;
}

cases!(is_rejected {
    a_wrong_password_is_rejected: ("taylor@example.com", "wrong-password", "email", "These credentials do not match our records."),
    an_unknown_email_is_rejected: ("nobody@example.com", "password", "email", "These credentials do not match our records."),
    an_empty_email_is_rejected: ("", "password", "email", "The email field is required."),
    an_email_without_an_at_sign_is_rejected: ("taylor.example.com", "password", "email", "must be a valid email address"),
    an_email_without_a_domain_is_rejected: ("taylor@", "password", "email", "must be a valid email address"),
    an_empty_password_is_rejected: ("taylor@example.com", "", "password", "The password field is required."),
    a_password_with_the_wrong_case_is_rejected: ("taylor@example.com", "PASSWORD", "email", "These credentials do not match our records."),
    a_password_with_a_trailing_space_is_rejected: ("taylor@example.com", "password ", "email", "These credentials do not match our records."),
});

#[laravel::test]
async fn both_empty_fields_show_both_errors(app: Application) {
    app.visit("/login")
        .await
        .press("Sign in")
        .assert_see_in("#email-error", "The email field is required.")
        .assert_see_in("#password-error", "The password field is required.")
        .await;
}

#[laravel::test]
async fn a_corrected_login_succeeds_after_a_failure(app: Application) {
    user("Taylor", "taylor@example.com").await;

    sign_in_from(&app, "/login", "taylor@example.com", "nope")
        .await
        .assert_see("These credentials do not match our records.")
        .fill("password", "password")
        .press("Sign in")
        .assert_path_is("/dashboard")
        .await;
}

#[laravel::test]
async fn the_sixth_attempt_in_a_minute_is_throttled(app: Application) {
    user("Taylor", "taylor@example.com").await;
    let mut page = app.visit("/login").await;

    for _ in 0..5 {
        page = page
            .fill("email", "taylor@example.com")
            .fill("password", "wrong")
            .press("Sign in")
            .assert_see("These credentials do not match our records.")
            .await;
    }

    page.fill("email", "taylor@example.com")
        .fill("password", "password")
        .press("Sign in")
        .assert_path_is("/login")
        .assert_see_in("#email-error", "Too many login attempts")
        .await;
}

#[laravel::test]
async fn throttling_counts_each_email_on_its_own(app: Application) {
    user("Taylor", "taylor@example.com").await;
    user("Abigail", "abigail@example.com").await;
    let mut page = app.visit("/login").await;

    for _ in 0..5 {
        page = page
            .fill("email", "taylor@example.com")
            .fill("password", "wrong")
            .press("Sign in")
            .assert_see("These credentials do not match our records.")
            .await;
    }

    page.fill("email", "abigail@example.com")
        .fill("password", "password")
        .press("Sign in")
        .assert_path_is("/dashboard")
        .assert_see("Hello, Abigail")
        .await;
}

/// Chrome sends `Sec-Fetch-Site: same-origin` from the app's own pages, which passes without the token.
#[laravel::test]
async fn a_same_origin_form_passes_on_its_fetch_metadata(app: Application) {
    user("Taylor", "taylor@example.com").await;

    let page = app
        .visit("/login")
        .await
        .fill("email", "taylor@example.com")
        .fill("password", "password")
        .await;
    page.script("document.querySelector('input[name=_token]').value = 'forged'").await;

    page.press("Sign in").assert_see("Hello, Taylor").await;
}

/// The same form, served from `localhost`, posts to `127.0.0.1`: a cross-site request with a forged token.
#[laravel::test]
async fn a_cross_site_form_with_a_forged_token_is_refused(app: Application) {
    user("Taylor", "taylor@example.com").await;

    let page = app.visit("/login").await;
    let origin = page.script("location.origin").await.as_str().unwrap().to_owned();
    let page = page
        .navigate(&format!("{}/login", origin.replace("127.0.0.1", "localhost")))
        .assert_host_is("localhost")
        .fill("email", "taylor@example.com")
        .fill("password", "password")
        .await;
    page.script(&format!(
        "() => {{ const form = document.querySelector('form[action=\"/login\"]'); form.action = '{origin}/login'; form._token.value = 'forged'; }}"
    ))
    .await;

    page.press("Sign in")
        .assert_host_is("127.0.0.1")
        .assert_dont_see("Hello, Taylor")
        .assert_title_contains("403")
        .navigate("/dashboard")
        .assert_path_is("/login")
        .await;
}

/// `acting_as` signs in any user, whatever their name.
async fn acting_as_shows_the_name(app: Application, name: &str) {
    let someone = user(name, "someone@example.com").await;

    app.visit("/dashboard")
        .acting_as(&someone)
        .await
        .assert_see_in("#welcome", &format!("Hello, {name}"))
        .assert_title("Dashboard")
        .await;
}

cases!(acting_as_shows_the_name {
    acting_as_a_user_with_a_plain_name: ("Taylor"),
    acting_as_a_user_with_an_accented_name: ("Zoë Brontë"),
    acting_as_a_user_with_an_apostrophe: ("Seán O'Brien"),
    acting_as_a_user_with_markup_in_the_name: ("<b>Bold</b>"),
    acting_as_a_user_with_an_emoji: ("Rocket 🚀"),
    acting_as_a_user_with_a_cjk_name: ("山田太郎"),
    acting_as_a_user_with_an_ampersand: ("Tom & Jerry"),
    acting_as_a_user_with_a_long_name: ("Wolfeschlegelsteinhausenbergerdorff"),
});

#[laravel::test]
async fn a_name_with_markup_is_escaped(app: Application) {
    let someone = user("<script>window.hacked = true</script>", "x@example.com").await;

    app.visit("/dashboard")
        .acting_as(&someone)
        .await
        .assert_see("<script>window.hacked = true</script>")
        .assert_script("window.hacked === undefined", true)
        .assert_no_javascript_errors()
        .await;
}

#[laravel::test]
async fn acting_as_one_user_does_not_sign_in_another(app: Application) {
    let taylor = user("Taylor", "taylor@example.com").await;
    user("Abigail", "abigail@example.com").await;

    app.visit("/dashboard")
        .acting_as(&taylor)
        .await
        .assert_see("Hello, Taylor")
        .assert_dont_see("Abigail")
        .await;
}

#[laravel::test]
async fn acting_as_survives_navigation_between_pages(app: Application) {
    let taylor = user("Taylor", "taylor@example.com").await;

    app.visit("/")
        .acting_as(&taylor)
        .await
        .assert_see("Signed in as Taylor")
        .click("Dashboard")
        .assert_see("Hello, Taylor")
        .click("Profile")
        .assert_value("name", "Taylor")
        .click("Password")
        .assert_see("Change password")
        .back()
        .assert_path_is("/settings/profile")
        .await;
}
