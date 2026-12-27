//! Password resets: the forgot form that never says whether an account exists, the single-use
//! token, its expiry, and signing in with the new password.

use crate::support::*;

const SENT: &str = "If that email has an account, we've sent it a reset link.";

#[laravel::test]
async fn a_known_email_gets_a_link(app: Application) {
    let mail = mail::fake();
    user("Ada", "ada@example.com", true).await;

    app.visit("/")
        .navigate("/forgot-password")
        .fill("email", "ada@example.com")
        .press("Email me a reset link")
        .assert_path_is("/forgot-password")
        .assert_see(SENT)
        .await;
    mail.assert_queued_times::<ResetPasswordEmail>(1)
        .assert_queued_to::<ResetPasswordEmail>("ada@example.com");
}

#[laravel::test]
async fn an_unknown_email_gets_the_same_answer_and_no_link(app: Application) {
    let mail = mail::fake();

    app.visit("/").navigate("/forgot-password").fill("email", "nobody@example.com").press("Email me a reset link").assert_see(SENT).await;
    mail.assert_nothing_sent();
}

#[laravel::test]
async fn the_email_is_matched_without_regard_to_case(app: Application) {
    let mail = mail::fake();
    user("Ada", "ada@example.com", true).await;

    app.visit("/").navigate("/forgot-password").fill("email", "ADA@Example.com").press("Email me a reset link").assert_see(SENT).await;
    mail.assert_queued_times::<ResetPasswordEmail>(1);
}

#[laravel::test]
async fn a_second_request_within_a_minute_sends_nothing_more(app: Application) {
    let mail = mail::fake();
    user("Ada", "ada@example.com", true).await;

    app.visit("/")
        .navigate("/forgot-password")
        .fill("email", "ada@example.com")
        .press("Email me a reset link")
        .navigate("/forgot-password")
        .fill("email", "ada@example.com")
        .press("Email me a reset link")
        .assert_see(SENT)
        .await;
    mail.assert_queued_times::<ResetPasswordEmail>(1);
}

#[laravel::test]
async fn a_request_after_a_minute_sends_a_new_link(app: Application) {
    let mail = mail::fake();
    user("Ada", "ada@example.com", true).await;

    let page = app.visit("/")
        .navigate("/forgot-password")
        .fill("email", "ada@example.com")
        .press("Email me a reset link")
        .await;
    app.travel(61.seconds());
    page.navigate("/forgot-password").fill("email", "ada@example.com").press("Email me a reset link").await;
    mail.assert_queued_times::<ResetPasswordEmail>(2);
}

#[laravel::test]
async fn the_forgot_form_is_throttled_after_five_tries(app: Application) {
    let _mail = mail::fake();

    let page = app.visit("/").await;
    for _ in 0..5 {
        page.navigate("/forgot-password").fill("email", "nobody@example.com").press("Email me a reset link").assert_see(SENT).await;
    }
    page.navigate("/forgot-password").fill("email", "nobody@example.com").press("Email me a reset link").assert_see_in("#status", "429").await;
}

async fn forgot_rejects(app: Application, email: &str, error: &str) {
    app.visit("/")
        .navigate("/forgot-password")
        .fill("email", email)
        .press("Email me a reset link")
        .assert_see_in("#email-error", error)
        .assert_value("email", email)
        .await;
}

cases!(forgot_rejects {
    an_empty_email: ("", "required"),
    an_email_without_an_at: ("ada.example.com", "valid email"),
    an_email_without_a_domain: ("ada@", "valid email"),
});

#[laravel::test]
async fn the_button_in_the_email_opens_the_reset_form(app: Application) {
    let mail = mail::fake();
    user("Ada", "ada@example.com", true).await;

    let page = app.visit("/")
        .navigate("/forgot-password")
        .fill("email", "ada@example.com")
        .press("Email me a reset link")
        .await;
    page.navigate(&email_page(mail.queued::<ResetPasswordEmail>().last().expect("an email should be queued").html().expect("the email has HTML")))
        .click("Reset password")
        .assert_path_begins_with("/reset-password/")
        .assert_query_string_has("email", "ada@example.com")
        .assert_value("email", "ada@example.com")
        .assert_attribute("email", "readonly", "")
        .assert_attribute("email", "autocomplete", "username")
        .await;
}

#[laravel::test]
async fn a_reset_password_signs_in_and_the_old_one_doesnt(app: Application) {
    let mail = mail::fake();
    user("Ada", "ada@example.com", true).await;

    let page = app.visit("/")
        .navigate("/forgot-password")
        .fill("email", "ada@example.com")
        .press("Email me a reset link")
        .await;
    page.navigate(&email_page(mail.queued::<ResetPasswordEmail>().last().expect("an email should be queued").html().expect("the email has HTML")))
        .click("Reset password")
        .fill("password", "brand-new-secret")
        .fill("password_confirmation", "brand-new-secret")
        .press("Reset password")
        .assert_path_is("/login")
        .assert_see("Your password has been reset.")
        .navigate("/login")
        .fill("email", "ada@example.com")
        .fill("password", "password")
        .press("Sign in")
        .assert_path_is("/login")
        .assert_see_in("#email-error", "do not match")
        .navigate("/login")
        .fill("email", "ada@example.com")
        .fill("password", "brand-new-secret")
        .press("Sign in")
        .assert_path_is("/dashboard")
        .await;
}

#[laravel::test]
async fn a_used_link_shows_that_it_expired(app: Application) {
    let mail = mail::fake();
    user("Ada", "ada@example.com", true).await;

    let page = app.visit("/")
        .navigate("/forgot-password")
        .fill("email", "ada@example.com")
        .press("Email me a reset link")
        .await;
    page.navigate(&email_page(mail.queued::<ResetPasswordEmail>().last().expect("an email should be queued").html().expect("the email has HTML")))
        .click("Reset password")
        .fill("password", "brand-new-secret")
        .fill("password_confirmation", "brand-new-secret")
        .press("Reset password")
        .navigate(&mail.queued::<ResetPasswordEmail>().last().expect("a reset email should be queued").mailable().url)
        .assert_title("Link expired")
        .assert_see("This reset link has expired or was already used")
        .click("Ask for a new link")
        .assert_path_is("/forgot-password")
        .await;
}

#[laravel::test]
async fn a_used_token_submitted_again_shows_that_it_expired(app: Application) {
    let mail = mail::fake();
    user("Ada", "ada@example.com", true).await;

    let page = app.visit("/")
        .navigate("/forgot-password")
        .fill("email", "ada@example.com")
        .press("Email me a reset link")
        .await;
    page.navigate(&email_page(mail.queued::<ResetPasswordEmail>().last().expect("an email should be queued").html().expect("the email has HTML")))
        .click("Reset password")
        .execute("window.form = document.querySelector('form').outerHTML")
        .fill("password", "brand-new-secret")
        .fill("password_confirmation", "brand-new-secret")
        .press("Reset password")
        .back()
        .assert_path_begins_with("/reset-password/")
        .fill("password", "another-secret")
        .fill("password_confirmation", "another-secret")
        .press("Reset password")
        .assert_title("Link expired")
        .await;
    app.visit("/login")
        .navigate("/login")
        .fill("email", "ada@example.com")
        .fill("password", "another-secret")
        .press("Sign in")
        .assert_path_is("/login")
        .await;
}

async fn reset_at(app: Application, minutes: i64, works: bool) {
    let mail = mail::fake();
    user("Ada", "ada@example.com", true).await;

    let page = app.visit("/")
        .navigate("/forgot-password")
        .fill("email", "ada@example.com")
        .press("Email me a reset link")
        .await;
    app.travel(minutes.minutes());
    page.navigate(&mail.queued::<ResetPasswordEmail>().last().expect("a reset email should be queued").mailable().url).await;
    if works {
        page.assert_title("Choose a new password").await;
    } else {
        page.assert_title("Link expired").await;
    }
}

cases!(reset_at {
    a_reset_link_works_at_once: (0, true),
    a_reset_link_works_after_59_minutes: (59, true),
    a_reset_link_expires_after_61_minutes: (61, false),
});

#[laravel::test]
async fn a_link_that_expires_while_the_form_is_open_shows_that_it_expired(app: Application) {
    let mail = mail::fake();
    user("Ada", "ada@example.com", true).await;

    let page = app.visit("/")
        .navigate("/forgot-password")
        .fill("email", "ada@example.com")
        .press("Email me a reset link")
        .await;
    page.navigate(&email_page(mail.queued::<ResetPasswordEmail>().last().expect("an email should be queued").html().expect("the email has HTML")))
        .click("Reset password")
        .await;
    app.travel(61.minutes());
    page.fill("password", "brand-new-secret")
        .fill("password_confirmation", "brand-new-secret")
        .press("Reset password")
        .assert_path_begins_with("/reset-password/")
        .assert_title("Link expired")
        .await;
    app.visit("/login")
        .navigate("/login")
        .fill("email", "ada@example.com")
        .fill("password", "password")
        .press("Sign in")
        .assert_path_is("/dashboard")
        .await;
}

async fn tampered(app: Application, tamper: fn(&str) -> String) {
    let mail = mail::fake();
    user("Ada", "ada@example.com", true).await;
    user("Bob", "bob@example.com", true).await;

    let page = app.visit("/")
        .navigate("/forgot-password")
        .fill("email", "ada@example.com")
        .press("Email me a reset link")
        .await;
    page.navigate(&tamper(&mail.queued::<ResetPasswordEmail>().last().expect("a reset email should be queued").mailable().url))
        .assert_title("Link expired")
        .await;
}

cases!(tampered {
    a_changed_token_is_refused: (|link| link.replacen("/reset-password/", "/reset-password/x", 1)),
    anothers_email_is_refused: (|link| with_query(link, "email", "bob%40example.com")),
    a_missing_email_is_refused: (|link| link.split('?').next().unwrap_or(link).to_owned()),
});

#[laravel::test]
async fn a_newer_link_replaces_the_older_one(app: Application) {
    let mail = mail::fake();
    user("Ada", "ada@example.com", true).await;

    let page = app.visit("/")
        .navigate("/forgot-password")
        .fill("email", "ada@example.com")
        .press("Email me a reset link")
        .await;
    let older = mail.queued::<ResetPasswordEmail>().last().expect("a reset email should be queued").mailable().url.clone();
    app.travel(61.seconds());
    page.navigate("/forgot-password").fill("email", "ada@example.com").press("Email me a reset link").await;
    let newer = mail.queued::<ResetPasswordEmail>().last().expect("a reset email should be queued").mailable().url.clone();
    assert_ne!(older, newer);
    page.navigate(&older)
        .assert_title("Link expired")
        .navigate(&newer)
        .assert_title("Choose a new password")
        .await;
}

async fn reset_rejects(app: Application, password: &str, confirmation: &str, error: &str) {
    let mail = mail::fake();
    user("Ada", "ada@example.com", true).await;

    let page = app.visit("/")
        .navigate("/forgot-password")
        .fill("email", "ada@example.com")
        .press("Email me a reset link")
        .await;
    page.navigate(&email_page(mail.queued::<ResetPasswordEmail>().last().expect("an email should be queued").html().expect("the email has HTML")))
        .click("Reset password")
        .fill("password", password)
        .fill("password_confirmation", confirmation)
        .press("Reset password")
        .assert_path_begins_with("/reset-password/")
        .assert_see_in("#password-error", error)
        .assert_value("email", "ada@example.com")
        .await;
}

cases!(reset_rejects {
    an_empty_password: ("", "", "required"),
    a_short_password: ("short", "short", "at least"),
    a_mismatched_confirmation: ("brand-new-secret", "brand-new-secreT", "confirmation"),
});

#[laravel::test]
async fn a_rejected_reset_keeps_the_token(app: Application) {
    let mail = mail::fake();
    user("Ada", "ada@example.com", true).await;

    let page = app.visit("/")
        .navigate("/forgot-password")
        .fill("email", "ada@example.com")
        .press("Email me a reset link")
        .await;
    page.navigate(&email_page(mail.queued::<ResetPasswordEmail>().last().expect("an email should be queued").html().expect("the email has HTML")))
        .click("Reset password")
        .fill("password", "short")
        .fill("password_confirmation", "short")
        .press("Reset password")
        .fill("password", "brand-new-secret")
        .fill("password_confirmation", "brand-new-secret")
        .press("Reset password")
        .assert_see("Your password has been reset.")
        .await;
}

#[laravel::test]
async fn a_signed_in_user_skips_the_reset_form(app: Application) {
    let mail = mail::fake();
    let ada = user("Ada", "ada@example.com", true).await;

    let page = app.visit("/")
        .navigate("/forgot-password")
        .fill("email", "ada@example.com")
        .press("Email me a reset link")
        .await;
    let link = mail.queued::<ResetPasswordEmail>().last().expect("a reset email should be queued").mailable().url.clone();
    drop(page);
    app.visit("/dashboard")
        .acting_as(&ada)
        .navigate(&link)
        .assert_path_is("/dashboard")
        .await;
}

#[laravel::test]
async fn the_login_page_links_to_the_forgot_form(app: Application) {
    app.visit("/login")
        .click("Forgot your password?")
        .assert_path_is("/forgot-password")
        .assert_see("Forgot your password")
        .await;
}
