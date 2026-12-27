//! A form with fields named `id`, `name`, `action`, `submit`, and `children`, which hide the form's
//! own `id`, `name`, `action`, `submit()`, and `children`.

use crate::support::*;

#[laravel::test]
async fn the_fields_hide_the_forms_own_properties(app: Application) {
    app.travel_to(date(2027, 2, 9).at(12, 0, 0, 0).in_tz("UTC").expect("the date exists"));

    app.visit("/book")
        .assert_script(
            "['id', 'name', 'action', 'submit', 'children'].filter((name) => booking[name] instanceof HTMLInputElement || booking[name] instanceof RadioNodeList)",
            ["id", "name", "action", "submit", "children"],
        )
        .await;
}

#[laravel::test]
async fn a_family_books_at_once(app: Application) {
    app.travel_to(date(2027, 2, 9).at(12, 0, 0, 0).in_tz("UTC").expect("the date exists"));
    let bookings = app.swap(Bookings::default());

    app.visit("/book")
        .assert_see("Children")
        .fill("Name", "Ada")
        .fill("Arrival", "2027-02-10")
        .fill("Departure", "2027-02-12")
        .fill("Adults", "2")
        .fill("Children", "3")
        .assert_see_in("#guests", "5 guests")
        .radio("action", "instant")
        .assert_radio_selected("action", "instant")
        .press("Book the room")
        .assert_path_is("/bookings")
        .assert_see("Booking 1 saved.")
        .assert_see_in("@booking-1", "2 adults, 3 children")
        .await;

    let all = bookings.all();
    assert_eq!((all[0].name.as_str(), all[0].children, all[0].status), ("Ada", 3, "Confirmed"));
}

#[laravel::test]
async fn the_submit_step_ignores_the_field_named_submit(app: Application) {
    app.travel_to(date(2027, 2, 9).at(12, 0, 0, 0).in_tz("UTC").expect("the date exists"));

    app.visit("/book?arrival=2027-02-10&departure=2027-02-11")
        .fill("name", "Ada")
        .submit()
        .assert_path_is("/bookings")
        .assert_see_in("@booking-1", "Requested")
        .await;
}

#[laravel::test]
async fn enter_in_a_field_submits_the_form(app: Application) {
    app.travel_to(date(2027, 2, 9).at(12, 0, 0, 0).in_tz("UTC").expect("the date exists"));

    app.visit("/book?arrival=2027-02-10&departure=2027-02-11")
        .fill("name", "Ada")
        .keys("children", "Enter")
        .assert_path_is("/bookings")
        .await;
}

#[laravel::test]
async fn assertions_read_the_form_itself(app: Application) {
    app.travel_to(date(2027, 2, 9).at(12, 0, 0, 0).in_tz("UTC").expect("the date exists"));

    let page = app
        .visit("/book")
        .assert_visible(".booking")
        .assert_see_in(".booking", "Adults")
        .assert_dont_see_in(".booking", "Pets")
        .assert_attribute(".booking", "action", "/book")
        .assert_attribute_missing(".booking", "id")
        .assert_aria_attribute(".booking", "label", "Booking")
        .assert_source_in_has(".booking", "name=\"children\"")
        .assert_not_focused(".booking")
        .assert_enabled(".booking")
        .assert_title("Book")
        .await;

    assert_eq!(page.attribute(".booking", "method").await.as_deref(), Some("post"));
    assert!(page.text(".booking").await.contains("Children"));
}

#[laravel::test]
async fn errors_keep_what_the_user_typed(app: Application) {
    app.travel_to(date(2027, 2, 9).at(12, 0, 0, 0).in_tz("UTC").expect("the date exists"));
    app.swap(Bookings::default()).all().push(taken(1, 15, 17));

    app.visit("/book")
        .fill("name", "Ada")
        .fill("arrival", "2027-02-14")
        .fill("departure", "2027-02-14")
        .fill("children", "9")
        .press("Book the room")
        .assert_see_anything_in("#departure-error")
        .assert_see_anything_in("#children-error")
        .assert_value("children", "9")
        .fill("departure", "2027-02-16")
        .fill("children", "0")
        .press("Book the room")
        .assert_see("Those nights are taken.")
        .assert_value("name", "Ada")
        .assert_value("arrival", "2027-02-14")
        .await;
}
