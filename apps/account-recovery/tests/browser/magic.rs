//! A temporary signed link that signs its user in once.

use crate::support::*;

const SENT: &str = "If that email has an account, we've sent it a sign-in link.";

#[laravel::test]
async fn the_link_in_the_email_signs_in(app: Application) {
    let mail = mail::fake();
    user("Ada", "ada@example.com", true).await;

    let page = app.visit("/")
        .navigate("/magic-link")
        .fill("email", "ada@example.com")
        .press("Send the link")
        .assert_see(SENT)
        .await;
    page.navigate(&email_page(mail.queued::<MagicLink>().last().expect("an email should be queued").html().expect("the email has HTML")))
        .assert_see("Hello, Ada")
        .click("Sign in")
        .assert_path_is("/dashboard")
        .assert_see("Signed in with your link, Ada.")
        .await;
}

#[laravel::test]
async fn the_email_has_the_subject_and_the_name(app: Application) {
    let mail = mail::fake();
    user("Ada", "ada@example.com", true).await;

    app.visit("/").navigate("/magic-link").fill("email", "ada@example.com").press("Send the link").await;
    mail.assert_queued_where::<MagicLink>(|email| email.subject() == "Your sign-in link" && email.mailable().name == "Ada");
}

#[laravel::test]
async fn an_unknown_email_gets_the_same_answer_and_no_link(app: Application) {
    let mail = mail::fake();

    app.visit("/").navigate("/magic-link").fill("email", "nobody@example.com").press("Send the link").assert_see(SENT).await;
    mail.assert_nothing_sent();
}

#[laravel::test]
async fn the_link_works_only_once(app: Application) {
    let mail = mail::fake();
    user("Ada", "ada@example.com", true).await;

    let page = app.visit("/")
        .navigate("/magic-link")
        .fill("email", "ada@example.com")
        .press("Send the link")
        .await;
    let link = mail.queued::<MagicLink>().last().expect("a sign-in email should be queued").mailable().url.clone();
    page.navigate(&link)
        .assert_path_is("/dashboard")
        .press("Sign out")
        .navigate(&link)
        .assert_title("Link problem")
        .assert_see_in("#reason", "This sign-in link was already used.")
        .navigate("/dashboard")
        .assert_path_is("/login")
        .await;
}

#[laravel::test]
async fn two_links_each_work_once(app: Application) {
    let mail = mail::fake();
    user("Ada", "ada@example.com", true).await;

    let page = app.visit("/")
        .navigate("/magic-link")
        .fill("email", "ada@example.com")
        .press("Send the link")
        .await;
    let first = mail.queued::<MagicLink>().last().expect("a sign-in email should be queued").mailable().url.clone();
    app.travel(2.seconds());
    page.navigate("/magic-link").fill("email", "ada@example.com").press("Send the link").await;
    let second = mail.queued::<MagicLink>().last().expect("a sign-in email should be queued").mailable().url.clone();
    assert_ne!(first, second);
    page.navigate(&first)
        .assert_see("Signed in with your link")
        .press("Sign out")
        .navigate(&second)
        .assert_see("Signed in with your link")
        .await;
}

async fn link_at(app: Application, minutes: i64, works: bool) {
    let mail = mail::fake();
    user("Ada", "ada@example.com", true).await;

    let page = app.visit("/")
        .navigate("/magic-link")
        .fill("email", "ada@example.com")
        .press("Send the link")
        .await;
    app.travel(minutes.minutes());
    page.navigate(&mail.queued::<MagicLink>().last().expect("a sign-in email should be queued").mailable().url).await;
    if works {
        page.assert_path_is("/dashboard").await;
    } else {
        page.assert_see_in("#reason", "This link has expired.").assert_see_in(":is(h1)", "Link problem").await;
    }
}

cases!(link_at {
    a_sign_in_link_works_after_14_minutes: (14, true),
    a_sign_in_link_expires_after_16_minutes: (16, false),
    a_sign_in_link_expires_after_an_hour: (60, false),
});

async fn invalid(app: Application, tamper: fn(&str) -> String) {
    let mail = mail::fake();
    user("Ada", "ada@example.com", true).await;
    user("Bob", "bob@example.com", true).await;

    let page = app.visit("/")
        .navigate("/magic-link")
        .fill("email", "ada@example.com")
        .press("Send the link")
        .await;
    page.navigate(&tamper(&mail.queued::<MagicLink>().last().expect("a sign-in email should be queued").mailable().url))
        .assert_see_in("#reason", "This link is invalid.")
        .navigate("/dashboard")
        .assert_path_is("/login")
        .await;
}

cases!(invalid {
    another_user_in_the_path_is_invalid: (|link| link.replacen("/magic/1?", "/magic/2?", 1)),
    a_changed_signature_is_invalid: (|link| with_query(link, "signature", "abc")),
    a_longer_expiry_is_invalid: (|link| with_query(link, "expires", "99999999999")),
    a_tracking_parameter_is_invalid_here: (|link| with_query(link, "utm_source", "mail")),
});

#[laravel::test]
async fn a_fourth_request_within_a_minute_is_throttled(app: Application) {
    let mail = mail::fake();
    user("Ada", "ada@example.com", true).await;

    app.visit("/")
        .navigate("/magic-link")
        .fill("email", "ada@example.com")
        .press("Send the link")
        .navigate("/magic-link")
        .fill("email", "ada@example.com")
        .press("Send the link")
        .navigate("/magic-link")
        .fill("email", "ada@example.com")
        .press("Send the link")
        .assert_see(SENT)
        .navigate("/magic-link")
        .fill("email", "ada@example.com")
        .press("Send the link")
        .assert_see_in("#status", "429")
        .await;
    mail.assert_queued_times::<MagicLink>(3);
}

#[laravel::test]
async fn the_home_page_offers_the_link(app: Application) {
    app.visit("/")
        .click("Email me a sign-in link")
        .assert_path_is("/magic-link")
        .await;
}
