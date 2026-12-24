//! Drags: the browser's own drag and drop from the offers into the basket, and drags with pointer
//! events that pan the chart or carry a seat out of it.

use crate::support::*;

/// The browser ends a drag of its own with `dragend`, and never sends the `mouseup`.
#[laravel::test]
async fn an_offer_dropped_on_the_basket_carries_its_seat(app: Application) {
    let page = app
        .visit("/")
        .drag("#offer-B5", "#basket")
        .assert_see_in("#basket-list", "B5 · £55")
        .assert_attribute("#seat-B5", "class", "seat chosen")
        .await;

    assert_eq!(kinds(&page, &["mousedown", "mouseup", "dragstart", "drop", "dragend", "click"]).await, ["mousedown", "dragstart", "drop", "dragend"]);
    assert_eq!(last(&page, "dragstart").await.target, "offer-B5");
    let drop = last(&page, "drop").await;
    assert_eq!(drop.data.as_deref(), Some("B5"));
    assert_eq!(drop.at(), pixel(&page, "#basket").await);
    assert_eq!(chosen(&page).await, ["B5"]);
}

/// The basket accepts a drop in `dragover`, as most pages do. With two seats in the basket, the last
/// of the drag's moves is the first one over the empty part of the list, which is where the drop is.
#[laravel::test]
#[ignore = "framework bug: `drag` lets go before the browser sends `dragover` to the element under the drop; see README"]
async fn an_offer_dropped_on_a_basket_with_two_seats_carries_its_seat(app: Application) {
    let page = app
        .visit("/")
        .click("#seat-A1")
        .click("#seat-A2")
        .drag("#offer-D5", "#basket")
        .assert_see_in("#basket-list", "D5 · £40")
        .await;

    assert_eq!(chosen(&page).await, ["A1", "A2", "D5"]);
}

/// The last offer and the last seat of the basket are both below the fold of their lists.
#[laravel::test]
async fn an_offer_from_the_end_of_its_list_lands_before_the_last_seat_of_the_basket(app: Application) {
    let page = app
        .visit("/")
        .click("#seat-A1")
        .with_key_down("Shift", |page| page.click("#seat-A5"))
        .assert_see_in("#count", "5 seats")
        .await;
    let hidden: bool = page
        .script("['#offer-W1', '#basket-A5'].every((item) => document.querySelector(item).getBoundingClientRect().top >= document.querySelector(item).parentElement.getBoundingClientRect().bottom)")
        .await;
    assert!(hidden, "both ends of the drag start out of view");

    page.drag("#offer-W1", "#basket-A5").assert_see_in("#total", "£350").await;

    assert_eq!(chosen(&page).await, ["A1", "A2", "A3", "A4", "W1", "A5"]);
    let drop = last(&page, "drop").await;
    assert_eq!((drop.target.as_str(), drop.data.as_deref()), ("basket-A5", Some("W1")));
    let scrolled: Vec<f64> = page.script("['#offers', '#basket-list'].map((list) => document.querySelector(list).scrollTop)").await;
    assert!(scrolled.iter().all(|top| *top > 0.0), "both lists scrolled: {scrolled:?}");
}

/// The bin is on the page only while a seat of the basket is dragged. `drag` wants its target before
/// it starts, so the test drops on the slot that the bin fills.
#[laravel::test]
async fn a_seat_dropped_on_the_bin_that_a_drag_brings_leaves_the_basket(app: Application) {
    let page = app
        .visit("/")
        .click("#seat-A1")
        .click("#seat-D5")
        .assert_missing("#bin")
        .drag("#basket-A1", "#bin-slot")
        .assert_see_in("#total", "£40")
        .assert_missing("#bin")
        .await;

    assert_eq!(last(&page, "drop").await.target, "bin");
    assert_eq!(chosen(&page).await, ["D5"]);
    page.assert_aria_attribute("#seat-A1", "pressed", "false").assert_not_present("#basket-A1").await;
}

/// An offer that's taken isn't draggable, so the mouse goes down and up and nothing is dragged.
#[laravel::test]
async fn a_taken_offer_stays_in_its_list(app: Application) {
    let page = app.visit("/").assert_aria_attribute("#offer-B7", "disabled", "true").drag("#offer-B7", "#basket").await;

    assert_eq!(kinds(&page, &["mousedown", "mouseup", "dragstart", "drop", "dragend"]).await, ["mousedown", "mouseup"]);
    assert_eq!(last(&page, "mouseup").await.at(), pixel(&page, "#basket").await);
    assert!(chosen(&page).await.is_empty());
}

/// The chart follows the mouse with pointer events, as far as from the aisle to the mixing desk.
#[laravel::test]
async fn dragging_the_floor_pans_the_chart_as_far_as_the_mouse_moves(app: Application) {
    let page = app.visit("/").await;
    let seat = middle(&page, "#seat-A1").await;

    page.drag("#aisle", "#mixing-desk").assert_data_attribute("#chart", "pan", "285,-20").await;

    assert_eq!(pan(&page).await, (285.0, -20.0));
    let (down, up) = (last(&page, "pointerdown").await, last(&page, "pointerup").await);
    assert_eq!(down.target, "aisle");
    assert_eq!(down.at(), in_window(115.0, 365.0));
    assert_eq!(up.at(), in_window(400.0, 345.0));
    assert_eq!((down.buttons, up.buttons), (1, 0));
    assert_eq!(middle(&page, "#seat-A1").await, (seat.0 + 285.0, seat.1 - 20.0));
    // The click that ends the drag isn't a click on the aisle.
    page.assert_see_in("#info", "Click a seat to choose it.").await;

    // A second drag starts where the first one left the chart.
    page.drag("#mixing-desk", "#pillar").assert_data_attribute("#chart", "pan", "330,-173").await;
    assert_eq!(middle(&page, "#seat-A1").await, (seat.0 + 330.0, seat.1 - 173.0));
    assert!(chosen(&page).await.is_empty());
}

/// A seat is an SVG circle, which the browser can't drag by itself, so the page moves a copy of it.
#[laravel::test]
async fn a_seat_dragged_out_of_the_chart_lands_in_the_basket(app: Application) {
    let page = app
        .visit("/")
        .drag("#seat-D5", "#basket")
        .assert_see_in("#basket-list", "D5 · £40")
        .assert_not_present("#ghost")
        .drag("#seat-L1", "#basket-list")
        .assert_see_in("#total", "£115")
        .drag("#seat-A1", "#minimap")
        .await;

    assert_eq!(chosen(&page).await, ["D5", "L1"]);
    assert_eq!(pan(&page).await, (0.0, 0.0));
    assert!(events(&page, "click").await.iter().all(|click| !click.target.starts_with("seat-")));
    assert!(events(&page, "dragstart").await.is_empty());
    assert_eq!(events(&page, "mouseup").await.len(), 3);
}
