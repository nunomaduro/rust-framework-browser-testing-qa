//! What the assertions say about shapes that are hidden in one way or another, about the attributes
//! of SVG elements, and about a seat that has the focus.

use crate::support::*;

#[laravel::test]
async fn shapes_that_arent_drawn_are_missing_and_present(app: Application) {
    let page = app.visit("/").assert_visible("#seat-A1").await;

    // `display: none`, `visibility: hidden`, a radius of zero, and a shape that's only a definition.
    for hidden in ["#camera-platform", "#sold-out", "#ping", "#spare-seat"] {
        page.assert_missing(hidden).assert_present(hidden).await;
    }
    page.assert_dont_see("Sold out")
        .assert_missing("#seat-G1")
        .assert_not_present("#seat-G1")
        .assert_missing("#wheelchair-space")
        .assert_visible("#seat-W1")
        .await;

    page.execute("document.querySelector('#camera-platform').removeAttribute('display')")
        .execute("document.querySelector('#sold-out').setAttribute('visibility', 'visible')")
        .execute("document.querySelector('#ping').setAttribute('r', '4')")
        .assert_visible("#camera-platform")
        .assert_visible("#sold-out")
        .assert_see("Sold out")
        .assert_visible("#ping")
        .assert_missing("#spare-seat")
        .await;
}

/// The halo is transparent until the mouse is over a seat, and the standing room is outside of the
/// chart's `viewBox`, where nothing is drawn. Each has a box, and nobody sees either.
#[laravel::test]
async fn a_transparent_shape_and_a_shape_outside_of_the_view_box_count_as_missing(app: Application) {
    let page = app.visit("/").assert_attribute("#halo", "opacity", "0").assert_missing("#halo").assert_missing("#standing").await;

    let outside: bool = page.script("document.querySelector('#standing').getBoundingClientRect().left >= document.querySelector('#chart').getBoundingClientRect().right").await;
    assert!(outside, "the standing room is past the edge of the chart");
}

/// An SVG attribute keeps its capitals, and `class` is an attribute like any other.
#[laravel::test]
async fn the_attributes_of_shapes_are_read_as_written(app: Application) {
    let page = app
        .visit("/")
        .assert_attribute("#seat-A1", "fill", "#3b8f5a")
        .assert_attribute("#seat-A1", "class", "seat")
        .assert_attribute("#seat-C5", "class", "seat restricted")
        .assert_attribute("#chart", "viewBox", "0 0 800 480")
        .assert_attribute_missing("#chart", "viewbox")
        .assert_attribute_contains("#box-R", "transform", "translate(745 90)")
        .assert_attribute_doesnt_contain("#box-R", "transform", "translate(55 90)")
        .assert_attribute_missing("#seat-A1", "transform")
        .assert_aria_attribute("#seat-B7", "disabled", "true")
        .assert_aria_attribute("#seat-W1", "label", "Wheelchair space W1")
        .assert_data_attribute("#seat-C5", "price", "25")
        .assert_data_attribute("#seat-D5", "section", "circle")
        .click("#seat-A1")
        .assert_attribute("#seat-A1", "fill", "#f2b705")
        .assert_attribute("#seat-A1", "class", "seat chosen")
        .assert_attribute_contains("#seat-A1", "class", "chosen")
        .assert_attribute_doesnt_contain("#seat-A2", "class", "chosen")
        .assert_aria_attribute("#seat-A1", "pressed", "true")
        .assert_data_attribute("#chart", "chosen", "A1")
        .await;

    assert_eq!(page.attribute("#seat-W1", "href").await.as_deref(), Some("#wheelchair-space"));
    assert_eq!(page.attribute("#section-stalls", "d").await.as_deref(), Some("M190 70 H610 V230 H190 Z"));
    assert_eq!(page.attribute("#seat-D5", "cy").await.as_deref(), Some("420"));
    assert_eq!(page.attribute("#seat-A1", "aria-disabled").await, None);
    assert_eq!(page.text("#link-circle").await.trim(), "See the view from the circleCircle");
    assert_eq!(page.text("#seat-C5").await, "Seat C5, Stalls, £25");
}

/// A taken seat has the role of a button and `aria-disabled`, so it's a disabled button.
#[laravel::test]
async fn taken_seats_are_counted_and_disabled(app: Application) {
    app.swap(Reservations::default()).orders().push(Order {
        id: 2,
        name: "Ada".to_owned(),
        email: "ada@example.com".to_owned(),
        seats: vec!["A1".to_owned(), "W2".to_owned()],
        total: 110,
    });

    app.visit("/")
        .assert_count("svg circle.taken", 5)
        .assert_count("svg .taken", 6)
        .assert_count(".seat", 42)
        .assert_count("svg circle.seat:not(.taken)", 35)
        .assert_count("#chart use", 2)
        .assert_count("#chart a text", 4)
        .assert_disabled("#seat-A1")
        .assert_button_disabled("#seat-W2")
        .assert_enabled("#seat-A2")
        .assert_button_enabled("#seat-W1")
        .assert_attribute("#seat-W2", "fill", "#9aa0a6")
        .await;
}

#[laravel::test]
async fn a_seat_takes_the_focus_and_keys(app: Application) {
    let page = app
        .visit("/")
        .assert_not_focused("#seat-A3")
        .click("#seat-A3")
        .assert_focused("#seat-A3")
        .keys("#seat-A3", "ArrowRight")
        .assert_focused("#seat-A4")
        .assert_not_focused("#seat-A3")
        .keys("#seat-A4", ["ArrowRight", "Enter"])
        .assert_focused("#seat-A5")
        .assert_see_in("#count", "2 seats")
        .await;
    assert_eq!(page.script::<Vec<String>>("seatMap.chosen").await, ["A3", "A5"]);

    // A key goes to the seat that has the focus, and an instance of a symbol can have it too.
    page.keys(":focus", ["ArrowLeft", "ArrowLeft", " "])
        .assert_focused("#seat-A3")
        .keys("#seat-W1", "Enter")
        .assert_focused("#seat-W1")
        .assert_focused(".seat")
        .assert_see_in("#total", "£110")
        .await;
    assert_eq!(page.script::<Vec<String>>("seatMap.chosen").await, ["A5", "W1"]);
    assert_eq!(page.script::<String>("getComputedStyle(document.activeElement).strokeWidth").await, "4px");
}
