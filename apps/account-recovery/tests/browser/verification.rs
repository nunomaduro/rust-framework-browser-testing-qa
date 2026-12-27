//! Email verification: the link a new account gets, what breaks it, resending it, and the pages
//! that wait for it.

use crate::support::*;

#[laravel::test]
async fn registering_sends_one_link_and_shows_the_notice(app: Application) {
    let mail = mail::fake();

    app.visit("/register")
        .fill("name", "Ada")
        .fill("email", "ada@example.com")
        .fill("password", "correct-horse")
        .fill("password_confirmation", "correct-horse")
        .press("Create account")
        .assert_path_is("/verify-email")
        .assert_see("Check your inbox to verify your email.")
        .assert_see_in("#sent-to", "We sent a link to ada@example.com.")
        .await;
    mail.assert_queued_times::<VerificationEmail>(1)
        .assert_queued_to::<VerificationEmail>("ada@example.com");
}

#[laravel::test]
async fn the_button_in_the_email_verifies_the_address(app: Application) {
    let mail = mail::fake();

    let page = app.visit("/register")
        .fill("name", "Ada")
        .fill("email", "ada@example.com")
        .fill("password", "correct-horse")
        .fill("password_confirmation", "correct-horse")
        .press("Create account")
        .await;
    page.navigate(&email_page(mail.queued::<VerificationEmail>().last().expect("an email should be queued").html().expect("the email has HTML")))
        .assert_see("Verify your email address")
        .click("Verify email address")
        .assert_path_is("/dashboard")
        .assert_see("Your email is verified.")
        .assert_data_attribute("#badge", "verified", "yes")
        .await;
}

/// The small-print link wraps over four lines, so the center of its box falls between two of them.
#[laravel::test]
async fn the_link_in_the_emails_small_print_verifies_too(app: Application) {
    let mail = mail::fake();

    let page = app.visit("/register")
        .fill("name", "Ada")
        .fill("email", "ada@example.com")
        .fill("password", "correct-horse")
        .fill("password_confirmation", "correct-horse")
        .press("Create account")
        .await;
    let link = mail.queued::<VerificationEmail>().last().expect("a verification email should be queued").mailable().url.clone();
    page.navigate(&email_page(mail.queued::<VerificationEmail>().last().expect("an email should be queued").html().expect("the email has HTML")))
        .assert_see("If the button doesn't work")
        .click(&format!("a[href=\"{link}\"]:not([class])"))
        .assert_see("Your email is verified.")
        .await;
}

#[laravel::test]
async fn the_link_starts_with_the_test_servers_origin(app: Application) {
    let mail = mail::fake();

    let page = app.visit("/register")
        .fill("name", "Ada")
        .fill("email", "ada@example.com")
        .fill("password", "correct-horse")
        .fill("password_confirmation", "correct-horse")
        .press("Create account")
        .await;
    let origin: String = page.script("location.origin").await;
    let link = mail.queued::<VerificationEmail>().last().expect("a verification email should be queued").mailable().url.clone();

    assert!(link.starts_with(&origin), "{link}");
    assert!(link.contains("signature="), "{link}");
    assert!(link.contains("expires="), "{link}");
}

#[laravel::test]
async fn opening_the_link_twice_verifies_once(app: Application) {
    let mail = mail::fake();

    let page = app.visit("/register")
        .fill("name", "Ada")
        .fill("email", "ada@example.com")
        .fill("password", "correct-horse")
        .fill("password_confirmation", "correct-horse")
        .press("Create account")
        .await;
    let link = mail.queued::<VerificationEmail>().last().expect("a verification email should be queued").mailable().url.clone();
    page.navigate(&link)
        .assert_see("Your email is verified.")
        .navigate(&link)
        .assert_path_is("/dashboard")
        .assert_see("Verified")
        .await;
}

async fn link_at(app: Application, minutes: i64, verified: bool) {
    let mail = mail::fake();

    let page = app.visit("/register")
        .fill("name", "Ada")
        .fill("email", "ada@example.com")
        .fill("password", "correct-horse")
        .fill("password_confirmation", "correct-horse")
        .press("Create account")
        .await;
    let link = mail.queued::<VerificationEmail>().last().expect("a verification email should be queued").mailable().url.clone();
    app.travel(minutes.minutes());
    page.navigate(&link).await;

    if verified {
        page.assert_see("Your email is verified.").await;
    } else {
        page.assert_path_is("/verify-email")
            .assert_see("That verification link has expired. Ask for a new one below.")
            .await;
    }
}

cases!(link_at {
    a_link_works_at_once: (0, true),
    a_link_works_after_59_minutes: (59, true),
    a_link_expires_after_61_minutes: (61, false),
});

#[laravel::test]
async fn a_day_later_the_session_has_ended_as_well(app: Application) {
    let mail = mail::fake();

    let page = app.visit("/register")
        .fill("name", "Ada")
        .fill("email", "ada@example.com")
        .fill("password", "correct-horse")
        .fill("password_confirmation", "correct-horse")
        .press("Create account")
        .await;
    let link = mail.queued::<VerificationEmail>().last().expect("a verification email should be queued").mailable().url.clone();
    app.travel(1.day());
    page.navigate(&link)
        .assert_path_is("/login")
        .fill("email", "ada@example.com")
        .fill("password", "correct-horse")
        .press("Sign in")
        .assert_path_is("/verify-email")
        .assert_see("That verification link has expired. Ask for a new one below.")
        .await;
}

#[laravel::test]
async fn opening_the_link_seven_times_in_a_minute_is_throttled(app: Application) {
    let mail = mail::fake();

    let page = app.visit("/register")
        .fill("name", "Ada")
        .fill("email", "ada@example.com")
        .fill("password", "correct-horse")
        .fill("password_confirmation", "correct-horse")
        .press("Create account")
        .await;
    let link = mail.queued::<VerificationEmail>().last().expect("a verification email should be queued").mailable().url.clone();
    for _ in 0..6 {
        page.navigate(&link).assert_path_is("/dashboard").await;
    }
    page.navigate(&link).assert_see_in("#status", "429").await;
}

async fn broken(app: Application, tamper: fn(&str) -> String, message: &str) {
    let mail = mail::fake();

    let page = app.visit("/register")
        .fill("name", "Ada")
        .fill("email", "ada@example.com")
        .fill("password", "correct-horse")
        .fill("password_confirmation", "correct-horse")
        .press("Create account")
        .await;
    let link = tamper(&mail.queued::<VerificationEmail>().last().expect("a verification email should be queued").mailable().url);
    page.navigate(&link)
        .assert_path_is("/verify-email")
        .assert_see(message)
        .navigate("/dashboard")
        .assert_data_attribute("#badge", "verified", "no")
        .await;
}

cases!(broken {
    a_changed_signature_is_broken: (|link| with_query(link, "signature", "0000"), "That verification link is broken."),
    a_missing_signature_is_broken: (|link| link.split("&signature").next().unwrap_or(link).to_owned(), "That verification link is broken."),
    a_later_expiry_is_broken: (|link| with_query(link, "expires", "99999999999"), "That verification link is broken."),
    a_changed_hash_is_broken: (|link| link.replacen("/verify-email/1/", "/verify-email/1/x", 1), "That verification link is broken."),
});

#[laravel::test]
async fn another_users_link_is_refused(app: Application) {
    let mail = mail::fake();
    let bob = user("Bob", "bob@example.com", false).await;

    let page = app.visit("/register")
        .fill("name", "Ada")
        .fill("email", "ada@example.com")
        .fill("password", "correct-horse")
        .fill("password_confirmation", "correct-horse")
        .press("Create account")
        .await;
    let adas_link = mail.queued::<VerificationEmail>().last().expect("a verification email should be queued").mailable().url.clone();
    page.press("Send another link").await;
    app.visit("/verify-email")
        .acting_as(&bob)
        .navigate(&adas_link)
        .assert_see("That verification link is for another account or an old address.")
        .await;
}

#[laravel::test]
async fn a_guest_signs_in_and_returns_to_the_link(app: Application) {
    let mail = mail::fake();

    let page = app.visit("/register")
        .fill("name", "Ada")
        .fill("email", "ada@example.com")
        .fill("password", "correct-horse")
        .fill("password_confirmation", "correct-horse")
        .press("Create account")
        .await;
    let link = mail.queued::<VerificationEmail>().last().expect("a verification email should be queued").mailable().url.clone();
    page.navigate("/dashboard")
        .press("Sign out")
        .navigate(&link)
        .assert_path_is("/login")
        .fill("email", "ada@example.com")
        .fill("password", "correct-horse")
        .press("Sign in")
        .assert_path_is("/dashboard")
        .assert_see("Your email is verified.")
        .await;
}

#[laravel::test]
async fn resending_sends_a_second_link(app: Application) {
    let mail = mail::fake();

    app.visit("/register")
        .fill("name", "Ada")
        .fill("email", "ada@example.com")
        .fill("password", "correct-horse")
        .fill("password_confirmation", "correct-horse")
        .press("Create account")
        .press("Send another link")
        .assert_path_is("/verify-email")
        .assert_see("We've sent you a new verification link.")
        .await;
    mail.assert_queued_times::<VerificationEmail>(2);
}

#[laravel::test]
async fn the_first_link_still_works_after_a_resend(app: Application) {
    let mail = mail::fake();

    let page = app.visit("/register")
        .fill("name", "Ada")
        .fill("email", "ada@example.com")
        .fill("password", "correct-horse")
        .fill("password_confirmation", "correct-horse")
        .press("Create account")
        .await;
    let first = mail.queued::<VerificationEmail>().last().expect("a verification email should be queued").mailable().url.clone();
    page.press("Send another link")
        .navigate(&first)
        .assert_see("Your email is verified.")
        .await;
}

#[laravel::test]
async fn a_third_resend_within_a_minute_is_throttled(app: Application) {
    let _mail = mail::fake();

    app.visit("/register")
        .fill("name", "Ada")
        .fill("email", "ada@example.com")
        .fill("password", "correct-horse")
        .fill("password_confirmation", "correct-horse")
        .press("Create account")
        .press("Send another link")
        .press("Send another link")
        .assert_see("We've sent you a new verification link.")
        .press("Send another link")
        .assert_title("Slow down")
        .assert_see_in("#status", "429")
        .await;
}

#[laravel::test]
async fn the_throttle_lets_go_after_a_minute(app: Application) {
    let mail = mail::fake();

    let page = app.visit("/register")
        .fill("name", "Ada")
        .fill("email", "ada@example.com")
        .fill("password", "correct-horse")
        .fill("password_confirmation", "correct-horse")
        .press("Create account")
        .press("Send another link")
        .press("Send another link")
        .press("Send another link")
        .assert_see_in("#status", "429")
        .await;
    app.travel(61.seconds());
    page.navigate("/verify-email")
        .press("Send another link")
        .assert_see("We've sent you a new verification link.")
        .await;
    mail.assert_queued_times::<VerificationEmail>(4);
}

#[laravel::test]
async fn a_verified_user_skips_the_notice(app: Application) {
    let ada = user("Ada", "ada@example.com", true).await;

    app.visit("/verify-email")
        .acting_as(&ada)
        .assert_path_is("/dashboard")
        .assert_see("Verified")
        .await;
}

#[laravel::test]
async fn a_verified_user_who_resends_gets_no_email(app: Application) {
    let mail = mail::fake();
    let ada = user("Ada", "ada@example.com", false).await;

    let page = app.visit("/verify-email").acting_as(&ada).await;
    let mut verified = ada.clone();
    update!(verified { email_verified_at: Some(laravel::now().timestamp()) })
        .await
        .expect("Ada should be verified");
    page.press("Send another link").assert_path_is("/dashboard").await;
    mail.assert_nothing_sent();
}

async fn gated(app: Application, path: &str, heading: &str) {
    let mail = mail::fake();

    let page = app.visit("/register")
        .fill("name", "Ada")
        .fill("email", "ada@example.com")
        .fill("password", "correct-horse")
        .fill("password_confirmation", "correct-horse")
        .press("Create account")
        .await;
    page.navigate(path)
        .assert_path_is("/verify-email")
        .navigate(&mail.queued::<VerificationEmail>().last().expect("a verification email should be queued").mailable().url)
        .assert_path_is(path)
        .assert_see(heading)
        .await;
}

cases!(gated {
    billing_waits_for_a_verified_email: ("/billing", "You're on the free plan."),
    api_keys_wait_for_a_verified_email: ("/api-keys", "You have no API keys yet."),
});

async fn open_to_verified(app: Application, path: &str, heading: &str) {
    let ada = user("Ada", "ada@example.com", true).await;

    app.visit(path).acting_as(&ada).assert_path_is(path).assert_see(heading).await;
}

cases!(open_to_verified {
    a_verified_user_reaches_billing: ("/billing", "You're on the free plan."),
    a_verified_user_reaches_api_keys: ("/api-keys", "You have no API keys yet."),
});

async fn guest_is_sent_to_login(app: Application, path: &str) {
    app.visit(path).assert_path_is("/login").await;
}

cases!(guest_is_sent_to_login {
    a_guest_at_billing_signs_in: ("/billing"),
    a_guest_at_the_notice_signs_in: ("/verify-email"),
    a_guest_at_the_dashboard_signs_in: ("/dashboard"),
});

#[laravel::test]
async fn the_nav_link_to_billing_waits_too(app: Application) {
    let ada = user("Ada", "ada@example.com", false).await;

    app.visit("/dashboard")
        .acting_as(&ada)
        .click("Billing")
        .assert_path_is("/verify-email")
        .await;
}

#[laravel::test]
async fn changing_the_email_needs_a_new_verification(app: Application) {
    let mail = mail::fake();
    let ada = user("Ada", "ada@example.com", true).await;

    app.visit("/settings/email")
        .acting_as(&ada)
        .assert_value("email", "ada@example.com")
        .fill("email", "Ada@New.Example.com")
        .press("Change email")
        .assert_path_is("/verify-email")
        .assert_see("We've sent a link to your new address.")
        .assert_see_in("#sent-to", "ada@new.example.com")
        .navigate("/billing")
        .assert_path_is("/verify-email")
        .await;
    mail.assert_queued_to::<VerificationEmail>("ada@new.example.com");
}

#[laravel::test]
async fn the_new_address_verifies_with_its_own_link(app: Application) {
    let mail = mail::fake();
    let ada = user("Ada", "ada@example.com", true).await;

    let page = app.visit("/settings/email")
        .acting_as(&ada)
        .fill("email", "ada@new.example.com")
        .press("Change email")
        .await;
    page.navigate(&mail.queued::<VerificationEmail>().last().expect("a verification email should be queued").mailable().url)
        .assert_see("Your email is verified.")
        .assert_see_in("#who", "ada@new.example.com")
        .await;
}

#[laravel::test]
async fn a_link_to_the_old_address_stops_working(app: Application) {
    let mail = mail::fake();

    let page = app.visit("/register")
        .fill("name", "Ada")
        .fill("email", "ada@example.com")
        .fill("password", "correct-horse")
        .fill("password_confirmation", "correct-horse")
        .press("Create account")
        .await;
    let old = mail.queued::<VerificationEmail>().last().expect("a verification email should be queued").mailable().url.clone();
    page.navigate("/settings/email")
        .fill("email", "ada@new.example.com")
        .press("Change email")
        .navigate(&old)
        .assert_see("That verification link is for another account or an old address.")
        .await;
}

#[laravel::test]
async fn an_address_someone_else_has_is_refused(app: Application) {
    let ada = user("Ada", "ada@example.com", true).await;
    user("Bob", "bob@example.com", true).await;

    app.visit("/settings/email")
        .acting_as(&ada)
        .fill("email", "bob@example.com")
        .press("Change email")
        .assert_path_is("/settings/email")
        .assert_see_in("#email-error", "already been taken")
        .assert_value("email", "bob@example.com")
        .await;
}

async fn registration_rejects(app: Application, field: &str, value: &str, error: &str) {
    user("Taken", "taken@example.com", true).await;
    let mail = mail::fake();

    app.visit("/register")
        .fill("name", "Ada")
        .fill("email", "ada@example.com")
        .fill("password", "correct-horse")
        .fill("password_confirmation", "correct-horse")
        .fill(field, value)
        .press("Create account")
        .assert_path_is("/register")
        .assert_see_in(&format!("#{}-error", field.trim_end_matches("_confirmation")), error)
        .await;
    mail.assert_nothing_sent();
}

cases!(registration_rejects {
    a_missing_name: ("name", "", "required"),
    a_taken_email: ("email", "taken@example.com", "already been taken"),
    a_taken_email_in_capitals: ("email", "TAKEN@example.com", "already been taken"),
    an_invalid_email: ("email", "ada", "valid email"),
    a_short_password: ("password", "short", "at least"),
    a_mismatched_confirmation: ("password_confirmation", "different-horse", "confirmation"),
});
