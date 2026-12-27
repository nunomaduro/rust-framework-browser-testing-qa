//! The whole flow under the policy, which none of the test's own steps may break.

use crate::support::*;

/// Each kind of step and assertion, on pages that allow no `eval`, no inline script, and no markup from strings.
#[laravel::test]
async fn a_transfer_from_login_to_receipt(app: Application) {
    let violations = app.swap(Violations::default());
    let page = app.visit("/").fill("name", "Ada").press("Log in").assert_see("Hello Ada").await;

    page.select("to", "Savings")
        .assert_selected("to", "Savings")
        .fill("amount", "2")
        .type_in_slowly("amount", "5")
        .assert_value("amount", "25")
        .assert_see_in("#preview strong", "€25")
        .hover("#preview")
        .assert_dont_see("For the bank only")
        .assert_script("window.crossOriginIsolated", true)
        .execute("const button = document.querySelector('form button'); button.dataset.seen = 'yes'")
        .assert_data_attribute("[data-seen]", "seen", "yes")
        .keys("amount", "Enter")
        .assert_path_is("/receipt")
        .assert_see_in("#summary", "Ada sent €25 to Savings")
        .press("Copy")
        .assert_see("Copied")
        .assert_script("eval === undefined", false)
        .resize(400, 700)
        .refresh()
        .back()
        .assert_title("Transfer")
        .forward()
        .assert_title("Receipt")
        .assert_no_javascript_errors()
        .assert_no_console_logs()
        .await;

    assert_eq!(*violations.all(), Vec::<String>::new());
}

#[laravel::test]
async fn two_people_transfer_at_once(app: Application) {
    let ada = app.visit("/").fill("name", "Ada").press("Log in").assert_see("Hello Ada").await;
    let grace = app.visit("/").fill("name", "Grace").press("Log in").assert_see("Hello Grace").await;

    ada.fill("amount", "10").press("Send").assert_see("Ada sent €10 to Rent").await;
    grace.fill("amount", "20").press("Send").assert_see("Grace sent €20 to Rent").await;
}
