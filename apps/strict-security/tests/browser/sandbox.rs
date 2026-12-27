//! Pages and frames in a sandbox, whose origin is no origin at all.

use crate::support::*;

/// The page has no storage, and the browser treats its requests as another site's.
#[laravel::test]
async fn a_statement_in_a_sandbox(app: Application) {
    let page = app.visit("/").fill("name", "Ada").press("Log in").assert_see("Hello Ada").await;

    page.click("Statement")
        .assert_tab_count(2)
        .assert_title("Statement")
        .assert_see("Origin: null")
        .assert_see("SecurityError")
        .fill("search", "Coffee")
        .assert_dont_see("Rent €900")
        .assert_see("Coffee €3")
        .fill("note", "For my records")
        .press("Print with a note")
        .assert_see_in("#printed", "For my records")
        .assert_no_javascript_errors()
        .switch_to_tab(0)
        .assert_see("Hello Ada")
        .await;
}

#[laravel::test]
async fn going_through_a_sandbox_and_back(app: Application) {
    let page = app.visit("/").fill("name", "Ada").press("Log in").assert_see("Hello Ada").await;

    page.fill("amount", "10")
        .press("Send")
        .click("Statement")
        .assert_title("Statement")
        .refresh()
        .assert_title("Statement")
        .back()
        .assert_title("Receipt")
        .forward()
        .assert_title("Statement")
        .click("Back to the bank")
        .assert_see("Hello Ada")
        .back()
        .assert_title("Statement")
        .back()
        .assert_title("Receipt")
        .await;
}

/// Each person's requests come from the same origin, `null`, so only the visit's cookie tells them apart.
#[laravel::test]
async fn two_people_in_sandboxes(app: Application) {
    let ada = app.visit("/").fill("name", "Ada").press("Log in").assert_see("Hello Ada").await;
    let grace = app.visit("/").fill("name", "Grace").press("Log in").assert_see("Hello Grace").await;

    ada.navigate("/statement").fill("note", "Ada's").press("Print with a note").assert_see_in("#printed", "Ada's").await;
    grace.navigate("/statement").fill("note", "Grace's").press("Print with a note").assert_see_in("#printed", "Grace's").await;
    ada.click("Back to the bank").assert_see("Hello Ada").await;
    grace.click("Back to the bank").assert_see("Hello Grace").await;
}

#[laravel::test]
async fn mail_in_a_sandboxed_frame_runs_no_script(app: Application) {
    app.visit("/").fill("name", "Ada").press("Log in").assert_see("Hello Ada").await
        .click("Messages")
        .assert_script("document.querySelector('#mail').contentDocument.body.innerText", "You won!\n\nClaim")
        .await;
}
