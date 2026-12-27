//! A signed unsubscribe link that needs no login and survives tracking parameters.

use crate::support::*;

#[laravel::test]
async fn the_link_in_the_newsletter_unsubscribes(app: Application) {
    let mail = mail::fake();

    let ada = user("Ada", "ada@example.com", true).await;
    let page = app.visit("/dashboard")
        .acting_as(&ada)
        .press("Send me the newsletter")
        .assert_see("The newsletter is on its way.")
        .await;
    page.navigate(&email_page(mail.queued::<Newsletter>().last().expect("an email should be queued").html().expect("the email has HTML")))
        .assert_see("This month's news, Ada")
        .click("Unsubscribe")
        .assert_title("Unsubscribed")
        .assert_see_in("#bye", "You're unsubscribed, Ada.")
        .navigate("/dashboard")
        .assert_see_in("#newsletter", "unsubscribed")
        .await;
}

#[laravel::test]
async fn a_guest_unsubscribes_without_signing_in(app: Application) {
    let mail = mail::fake();

    let ada = user("Ada", "ada@example.com", true).await;
    let page = app.visit("/dashboard")
        .acting_as(&ada)
        .press("Send me the newsletter")
        .assert_see("The newsletter is on its way.")
        .await;
    let link = mail.queued::<Newsletter>().last().expect("a newsletter should be queued").mailable().unsubscribe.clone();
    page.press("Sign out")
        .navigate(&link)
        .assert_see_in("#bye", "You're unsubscribed, Ada.")
        .navigate("/dashboard")
        .assert_path_is("/login")
        .await;
}

async fn tolerated(app: Application, tamper: fn(&str) -> String) {
    let mail = mail::fake();

    let ada = user("Ada", "ada@example.com", true).await;
    let page = app.visit("/dashboard")
        .acting_as(&ada)
        .press("Send me the newsletter")
        .assert_see("The newsletter is on its way.")
        .await;
    let link = mail.queued::<Newsletter>().last().expect("a newsletter should be queued").mailable().unsubscribe.clone();
    page.navigate(&tamper(&link))
        .assert_see_in("#bye", "You're unsubscribed, Ada.")
        .await;
}

cases!(tolerated {
    a_utm_source_is_ignored: (|link| with_query(link, "utm_source", "newsletter")),
    a_utm_campaign_is_ignored: (|link| with_query(link, "utm_campaign", "december")),
    both_tracking_parameters_are_ignored: (|link| with_query(&with_query(link, "utm_source", "a"), "utm_campaign", "b")),
    a_link_with_a_fragment_works: (|link| format!("{link}#top")),
});

async fn refused(app: Application, tamper: fn(&str) -> String) {
    let mail = mail::fake();

    let ada = user("Ada", "ada@example.com", true).await;
    let page = app.visit("/dashboard")
        .acting_as(&ada)
        .press("Send me the newsletter")
        .assert_see("The newsletter is on its way.")
        .await;
    let link = mail.queued::<Newsletter>().last().expect("a newsletter should be queued").mailable().unsubscribe.clone();
    page.navigate(&tamper(&link))
        .assert_title("Link problem")
        .assert_see_in("#reason", "This link is invalid.")
        .navigate("/dashboard")
        .assert_see_in("#newsletter", "subscribed")
        .assert_dont_see_in("#newsletter", "unsubscribed")
        .await;
}

cases!(refused {
    another_parameter_breaks_the_link: (|link| with_query(link, "ref", "mail")),
    another_user_breaks_the_link: (|link| link.replacen("/unsubscribe/1?", "/unsubscribe/2?", 1)),
    a_missing_signature_breaks_the_link: (|link| link.split('?').next().unwrap_or(link).to_owned()),
    a_changed_signature_breaks_the_link: (|link| with_query(link, "signature", "nope")),
});

#[laravel::test]
async fn the_link_never_expires(app: Application) {
    let mail = mail::fake();

    let ada = user("Ada", "ada@example.com", true).await;
    let page = app.visit("/dashboard")
        .acting_as(&ada)
        .press("Send me the newsletter")
        .assert_see("The newsletter is on its way.")
        .await;
    let link = mail.queued::<Newsletter>().last().expect("a newsletter should be queued").mailable().unsubscribe.clone();
    app.travel(400.days());
    page.navigate(&link[link.find("/unsubscribe").expect("the link has a path")..]).assert_see_in("#bye", "You're unsubscribed").await;
}

#[laravel::test]
async fn the_link_has_no_expiry(app: Application) {
    let mail = mail::fake();

    let ada = user("Ada", "ada@example.com", true).await;
    app.visit("/dashboard")
        .acting_as(&ada)
        .press("Send me the newsletter")
        .assert_see("The newsletter is on its way.")
        .await;
    let link = mail.queued::<Newsletter>().last().expect("a newsletter should be queued").mailable().unsubscribe.clone();
    assert!(!link.contains("expires="), "{link}");
}
