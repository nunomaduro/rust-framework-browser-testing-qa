//! Booking from the chart to the order, and what the next visitor finds.

use crate::support::*;

#[laravel::test]
async fn seats_are_reserved_and_taken_for_the_next_visitor(app: Application) {
    let reservations = app.swap(Reservations::default());

    app.visit("/")
        .assert_button_disabled("Reserve seats")
        .drag("#offer-D5", "#basket")
        .click("#seat-A1")
        .click_at("#seat-C5", 3, 14)
        .assert_see_in("#count", "3 seats")
        .assert_see_in("#total", "Total: £125")
        .assert_value("seats", "D5,A1,C5")
        .fill("Name", "Ada Lovelace")
        .fill("email", "ada@example.com")
        .press("Reserve seats")
        .assert_path_is("/orders/2")
        .assert_see("Thank you, Ada Lovelace")
        .assert_see_in("#reserved", "D5, A1, C5")
        .assert_see_in("#paid", "£125")
        .await;

    let order = reservations.orders().last().cloned().expect("the order is saved");
    assert_eq!((order.seats, order.total), (vec!["D5".to_owned(), "A1".to_owned(), "C5".to_owned()], 125));

    let next = app
        .visit("/")
        .assert_attribute("#seat-A1", "fill", "#9aa0a6")
        .assert_aria_attribute("#seat-D5", "disabled", "true")
        .assert_count("svg circle.taken", 7)
        .assert_aria_attribute("#offer-D5", "disabled", "true")
        .assert_attribute_missing("#offer-D5", "draggable")
        .hover("#seat-A1")
        .assert_see_in("#tooltip", "A1 · Stalls · £60 · taken")
        .press("Best available")
        .press("Best available")
        .assert_see_in("#total", "£110")
        .await;
    assert_eq!(next.script::<Vec<String>>("seatMap.chosen").await, ["B4", "B5"]);
}

/// Two visitors have the chart open, and both want the first seat of the first row.
#[laravel::test]
async fn a_seat_that_someone_took_meanwhile_is_refused(app: Application) {
    let reservations = app.swap(Reservations::default());
    let slow = app.visit("/").click("#seat-A1").click("#seat-A2").fill("Name", "Grace").fill("Email", "grace@example.com").await;

    app.visit("/")
        .click("#seat-A1")
        .fill("Name", "Ada")
        .fill("Email", "ada@example.com")
        .press("Reserve seats")
        .assert_see_in("#reserved", "A1")
        .await;

    slow.press("Reserve seats")
        .assert_path_is("/")
        .assert_see_in("[role=alert]", "Seat A1 was just taken.")
        .assert_aria_attribute("#seat-A1", "disabled", "true")
        .assert_value("Name", "Grace")
        .assert_see_in("#basket-list", "A2 · £60")
        .assert_dont_see_in("#basket-list", "A1")
        .assert_see_in("#total", "£60")
        .press("Reserve seats")
        .assert_path_is("/orders/3")
        .assert_see_in("#reserved", "A2")
        .await;

    let orders = reservations.orders().clone();
    assert_eq!(orders.iter().map(|order| order.seats.join(",")).collect::<Vec<_>>(), ["B7,B8,D1,L3,G10", "A1", "A2"]);
}

#[laravel::test]
async fn the_basket_empties_one_seat_at_a_time_or_at_once(app: Application) {
    let page = app
        .visit("/?seats=B7,A1,W1,nope,D2")
        .assert_see_in("#count", "3 seats")
        .assert_see_in("#total", "£150")
        .assert_button_enabled("Reserve seats")
        .click("[aria-label='Remove W1']")
        .assert_see_in("#total", "£100")
        .assert_aria_attribute("#seat-W1", "pressed", "false")
        .await;
    assert_eq!(page.script::<Vec<String>>("seatMap.chosen").await, ["A1", "D2"]);

    page.click("#clear").assert_see_in("#count", "No seats").assert_see_in("#total", "£0").assert_button_disabled("Reserve seats").assert_value("seats", "").await;
}
