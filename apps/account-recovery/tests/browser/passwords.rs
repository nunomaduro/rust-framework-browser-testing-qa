//! Password resets: the forgot form that never says whether an account exists, the single-use
//! token, its expiry, and signing in with the new password.

use crate::support::*;

fn forgot(page: Page, email: &str) -> Page {
    page.navigate("/forgot-password")
        .fill("email", email)
        .press("Email me a reset link")
}

const SENT: &str = "If that email has an account, we've sent it a reset link.";

#[laravel::test]
async fn a_known_email_gets_a_link(app: Application) {
    let mail = mail::fake();
    user("Ada", "ada@example.com", true).await;

    forgot(app.visit("/").await, "ada@example.com")
        .assert_path_is("/forgot-password")
        .assert_see(SENT)
        .await;
    mail.assert_queued_times::<ResetPasswordEmail>(1)
        .assert_queued_to::<ResetPasswordEmail>("ada@example.com");
}

#[laravel::test]
async fn an_unknown_email_gets_the_same_answer_and_no_link(app: Application) {
    let mail = mail::fake();

    forgot(app.visit("/").await, "nobody@example.com").assert_see(SENT).await;
    mail.assert_nothing_sent();
}

#[laravel::test]
async fn the_email_is_matched_without_regard_to_case(app: Application) {
    let mail = mail::fake();
    user("Ada", "ada@example.com", true).await;

    forgot(app.visit("/").await, "ADA@Example.com").assert_see(SENT).await;
    mail.assert_queued_times::<ResetPasswordEmail>(1);
}

#[laravel::test]
async fn a_second_request_within_a_minute_sends_nothing_more(app: Application) {
    let mail = mail::fake();
    user("Ada", "ada@example.com", true).await;

    let page = forgot(app.visit("/").await, "ada@example.com").await;
    forgot(page, "ada@example.com").assert_see(SENT).await;
    mail.assert_queued_times::<ResetPasswordEmail>(1);
}

#[laravel::test]
async fn a_request_after_a_minute_sends_a_new_link(app: Application) {
    let mail = mail::fake();
    user("Ada", "ada@example.com", true).await;

    let page = forgot(app.visit("/").await, "ada@example.com").await;
    app.travel(61.seconds());
    forgot(page, "ada@example.com").await;
    mail.assert_queued_times::<ResetPasswordEmail>(2);
}

#[laravel::test]
async fn the_forgot_form_is_throttled_after_five_tries(app: Application) {
    let _mail = mail::fake();

    let mut page = app.visit("/").await;
    for _ in 0..5 {
        page = forgot(page, "nobody@example.com").assert_see(SENT).await;
    }
    forgot(page, "nobody@example.com").assert_see_in("#status", "429").await;
}

async fn forgot_rejects(app: Application, email: &str, error: &str) {
    forgot(app.visit("/").await, email)
        .assert_see_in("#email-error", error)
        .assert_value("email", email)
        .await;
}

cases!(forgot_rejects {
    an_empty_email: ("", "required"),
    an_email_without_an_at: ("ada.example.com", "valid email"),
    an_email_without_a_domain: ("ada@", "valid email"),
});

/// Ask for a link for Ada and open it from the email.
async fn open_reset(app: &Application, mail: &MailFake) -> Page {
    let page = forgot(app.visit("/").await, "ada@example.com").await;
    open_email(page, &latest_html::<ResetPasswordEmail>(mail))
        .click("Reset password")
        .await
}

#[laravel::test]
async fn the_button_in_the_email_opens_the_reset_form(app: Application) {
    let mail = mail::fake();
    user("Ada", "ada@example.com", true).await;

    open_reset(&app, &mail)
        .await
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

    let page = open_reset(&app, &mail)
        .await
        .fill("password", "brand-new-secret")
        .fill("password_confirmation", "brand-new-secret")
        .press("Reset password")
        .assert_path_is("/login")
        .assert_see("Your password has been reset.")
        .await;
    let page = sign_in(page, "ada@example.com", "password")
        .assert_path_is("/login")
        .assert_see_in("#email-error", "do not match")
        .await;
    sign_in(page, "ada@example.com", "brand-new-secret")
        .assert_path_is("/dashboard")
        .await;
}

#[laravel::test]
async fn a_used_link_shows_that_it_expired(app: Application) {
    let mail = mail::fake();
    user("Ada", "ada@example.com", true).await;

    let page = open_reset(&app, &mail)
        .await
        .fill("password", "brand-new-secret")
        .fill("password_confirmation", "brand-new-secret")
        .press("Reset password")
        .await;
    page.navigate(&reset_link(&mail))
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

    let page = open_reset(&app, &mail).await;
    page.script("window.form = document.querySelector('form').outerHTML").await;
    let page = page
        .fill("password", "brand-new-secret")
        .fill("password_confirmation", "brand-new-secret")
        .press("Reset password")
        .back()
        .await;
    page.assert_path_begins_with("/reset-password/")
        .fill("password", "another-secret")
        .fill("password_confirmation", "another-secret")
        .press("Reset password")
        .assert_title("Link expired")
        .await;
    let page = app.visit("/login").await;
    sign_in(page, "ada@example.com", "another-secret").assert_path_is("/login").await;
}

async fn reset_at(app: Application, minutes: i64, works: bool) {
    let mail = mail::fake();
    user("Ada", "ada@example.com", true).await;

    let page = forgot(app.visit("/").await, "ada@example.com").await;
    app.travel(minutes.minutes());
    let page = page.navigate(&reset_link(&mail)).await;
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

    let page = open_reset(&app, &mail).await;
    app.travel(61.minutes());
    page.fill("password", "brand-new-secret")
        .fill("password_confirmation", "brand-new-secret")
        .press("Reset password")
        .assert_path_begins_with("/reset-password/")
        .assert_title("Link expired")
        .await;
    let page = app.visit("/login").await;
    sign_in(page, "ada@example.com", "password").assert_path_is("/dashboard").await;
}

async fn tampered(app: Application, tamper: fn(&str) -> String) {
    let mail = mail::fake();
    user("Ada", "ada@example.com", true).await;
    user("Bob", "bob@example.com", true).await;

    let page = forgot(app.visit("/").await, "ada@example.com").await;
    page.navigate(&tamper(&reset_link(&mail)))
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

    let page = forgot(app.visit("/").await, "ada@example.com").await;
    let older = reset_link(&mail);
    app.travel(61.seconds());
    let page = forgot(page, "ada@example.com").await;
    let newer = reset_link(&mail);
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

    open_reset(&app, &mail)
        .await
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

    open_reset(&app, &mail)
        .await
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

    let page = forgot(app.visit("/").await, "ada@example.com").await;
    let link = reset_link(&mail);
    drop(page);
    app.visit("/dashboard")
        .acting_as(&ada)
        .await
        .navigate(&link)
        .assert_path_is("/dashboard")
        .await;
}

#[laravel::test]
async fn the_login_page_links_to_the_forgot_form(app: Application) {
    app.visit("/login")
        .await
        .click("Forgot your password?")
        .assert_path_is("/forgot-password")
        .assert_see("Forgot your password")
        .await;
}
