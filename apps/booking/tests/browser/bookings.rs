//! A list of forms that share the names `id` and `action`, where each button acts on its own booking.

use crate::support::*;

#[laravel::test]
async fn cancelling_one_booking_keeps_the_others(app: Application) {
    app.travel_to(date(2027, 2, 9).at(12, 0, 0, 0).in_tz("UTC").expect("the date exists"));
    let bookings = app.swap(Bookings::default());
    bookings.all().extend([taken(1, 10, 12), taken(2, 12, 14), taken(3, 14, 16)]);

    app.visit("/bookings")
        .assert_count(":is(form)", 3)
        .press("[data-test=booking-2] button")
        .assert_see_in("@booking-2", "Cancelled")
        .assert_see_in("@booking-1", "Confirmed")
        .assert_see_in("@booking-3", "Confirmed")
        .press("Restore")
        .assert_see_in("@booking-2", "Requested")
        .await;
}

#[laravel::test]
async fn a_cancelled_stay_frees_its_nights(app: Application) {
    app.travel_to(date(2027, 2, 9).at(12, 0, 0, 0).in_tz("UTC").expect("the date exists"));
    app.swap(Bookings::default()).all().push(taken(1, 15, 17));

    app.visit("/")
        .assert_disabled("[data-date='2027-02-15']")
        .click("Bookings")
        .press("Cancel")
        .assert_see_in("@booking-1", "Cancelled")
        .click("Calendar")
        .assert_enabled("[data-date='2027-02-15']")
        .back()
        .assert_path_is("/bookings")
        .await;
}
