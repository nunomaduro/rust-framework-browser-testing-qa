//! Pages that take their time: a first byte after 3 seconds, a body that arrives in pieces over 2
//! seconds, and a response that the server never finishes.

use crate::support::*;

const THREE_SECONDS: Duration = Duration::from_millis(2900);

#[laravel::test]
async fn a_visit_waits_for_a_first_byte_after_three_seconds(app: Application) {
    let (page, took) = timed(app.visit("/reports/uptime?wait=3000")).await;

    assert!(took >= THREE_SECONDS, "the visit took {took:?}");
    quickly(
        "reading the page",
        page.assert_see_in("#took", "Built in 3000 ms.")
            .assert_title("Uptime report"),
    )
    .await;
}

#[laravel::test]
async fn a_click_waits_for_a_first_byte_after_three_seconds(app: Application) {
    let page = app.visit("/").await;

    let (_, took) = timed(page.click("Uptime report")).await;

    // The click itself waited, so a read that doesn't retry finds the new page...
    assert!(took >= THREE_SECONDS, "the click took {took:?}");
    assert_eq!(page.url().await, "http://localhost/reports/uptime?wait=3000");
    assert_eq!(page.text("#took").await, "Built in 3000 ms.");
}

#[laravel::test]
async fn a_click_waits_for_a_body_that_arrives_in_pieces(app: Application) {
    let page = app.visit("/").await;

    let (_, took) = timed(page.click("Live report")).await;

    // Every piece is there, and so is the listener that the script at the end adds...
    assert!(took >= Duration::from_millis(1900), "the click took {took:?}");
    assert_eq!(page.script::<String>("document.readyState").await, "complete");
    page.assert_count("#regions li", 4)
        .press("Show details")
        .assert_see_in("#shown", "Details are shown.")
        .await;
}

#[laravel::test]
async fn assertions_read_a_streamed_page_while_it_arrives(app: Application) {
    let page = app.visit("/").await;

    // The page's script opens the report after a `fetch`, so no step waits for the whole of it...
    page.press("Build the live report")
        .assert_title("Live report")
        .assert_dont_see("All regions answered.")
        .await;

    let (state, regions): (String, usize) = page
        .script("[document.readyState, document.querySelectorAll('#regions li').length]")
        .await;
    assert_eq!(state, "loading");
    assert!(regions < 4, "{regions} regions had arrived");
    page.assert_see("sa-east: 120 ms")
        .assert_see("All regions answered.")
        .assert_count("#regions li", 4)
        .await;
}

#[laravel::test]
async fn a_press_on_a_page_that_a_script_opened_comes_before_the_scripts_at_its_end(app: Application) {
    let page = app.visit("/").await;

    let (_, took) = timed(page.press("Build the live report").press("Show details")).await;

    // The press found the button in the first piece and clicked it, then waited for the rest of the page...
    assert!(took >= Duration::from_millis(1900), "the two presses took {took:?}");
    assert_eq!(page.script::<String>("document.readyState").await, "complete");
    // ...whose script came after the click, so nothing heard it...
    assert_eq!(page.text("#shown").await, "Details are hidden.");
    page.press("Show details")
        .assert_see_in("#shown", "Details are shown.")
        .await;
}

#[laravel::test]
async fn a_click_to_a_page_that_never_finishes_gives_up_after_five_seconds(app: Application) {
    let page = app.visit("/").await;

    let (_, took) = timed(page.click("Report by region")).await;

    assert!(
        took >= Duration::from_millis(4900) && took < Duration::from_secs(8),
        "the click took {took:?}"
    );
    // The steps go on with what has arrived...
    quickly(
        "reading the page",
        page.assert_title("Live report")
            .assert_see("us-east: 41 ms")
            .assert_dont_see("eu-west"),
    )
    .await;
    assert_eq!(page.script::<String>("document.readyState").await, "loading");
    // ...and leaving the page is quick, as is the page before it...
    quickly(
        "going back",
        page.back()
            .assert_path_is("/")
            .click("#refresh")
            .assert_see_in("#refreshes", "1"),
    )
    .await;
}

#[laravel::test]
#[should_panic(expected = "the browser step `visit(\"/reports/stuck\")` failed: the page didn't load within 15s")]
async fn a_visit_to_a_page_that_never_finishes_fails_after_fifteen_seconds(app: Application) {
    app.visit("/reports/stuck").await;
}
