//! Two clicks pick a range of nights, which can't reach over a night that's taken.

use crate::support::*;

#[laravel::test]
async fn a_range_across_two_months_reaches_the_form(app: Application) {
    app.travel_to(date(2027, 2, 9).at(12, 0, 0, 0).in_tz("UTC").expect("the date exists"));

    app.visit("/")
        .assert_see("February 2027")
        .assert_see("March 2027")
        .assert_disabled("[action='/book'] button")
        .click("[data-date='2027-02-26']")
        .assert_see_in("#nights", "Pick your departure.")
        .hover("[data-date='2027-03-02']")
        .assert_count(".within", 3)
        .click("[data-date='2027-03-02']")
        .assert_see_in("#nights", "4 nights")
        .press("Continue")
        .assert_path_is("/book")
        .assert_value("Arrival", "2027-02-26")
        .assert_value("Departure", "2027-03-02")
        .await;
}

#[laravel::test]
async fn today_is_open_and_yesterday_is_closed(app: Application) {
    app.travel_to(date(2027, 2, 9).at(12, 0, 0, 0).in_tz("UTC").expect("the date exists"));

    let page = app.visit("/").await;
    page.assert_disabled("[data-date='2027-02-08']").assert_enabled("[data-date='2027-02-09']").await;

    app.travel(laravel::time::Span::new().days(1));
    page.refresh().assert_disabled("[data-date='2027-02-09']").assert_enabled("[data-date='2027-02-10']").await;
}

/// The night of a departure is free, so another stay may begin on it.
#[laravel::test]
async fn a_range_stops_at_a_taken_night(app: Application) {
    app.travel_to(date(2027, 2, 9).at(12, 0, 0, 0).in_tz("UTC").expect("the date exists"));
    app.swap(Bookings::default()).all().push(taken(1, 15, 17));

    app.visit("/")
        .assert_disabled("[data-date='2027-02-16']")
        .assert_enabled("[data-date='2027-02-17']")
        .click("[data-date='2027-02-13']")
        .click("[data-date='2027-02-18']")
        .assert_see_in("#nights", "Pick your departure.")
        .assert_aria_attribute("[data-date='2027-02-13']", "pressed", "false")
        .assert_aria_attribute("[data-date='2027-02-18']", "pressed", "true")
        .click("[data-date='2027-02-20']")
        .assert_see_in("#nights", "2 nights")
        .await;
}

#[laravel::test]
async fn an_earlier_day_starts_the_range_again(app: Application) {
    app.travel_to(date(2027, 2, 9).at(12, 0, 0, 0).in_tz("UTC").expect("the date exists"));

    app.visit("/")
        .click("[data-date='2027-02-20']")
        .click("[data-date='2027-02-12']")
        .assert_aria_attribute("[data-date='2027-02-20']", "pressed", "false")
        .click("[data-date='2027-02-13']")
        .assert_see_in("#nights", "1 night")
        .click("[data-date='2027-02-25']")
        .assert_see_in("#nights", "Pick your departure.")
        .assert_count("[aria-pressed=true]", 1)
        .await;
}
