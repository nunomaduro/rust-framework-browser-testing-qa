//! Clicks on the chart's shapes: circles, instances of a symbol, seats in a transformed group, shapes
//! whose middle is empty or covered, links, labels, and a button in a `<foreignObject>`.

use crate::support::*;

/// The seat's number is drawn over its middle, and lets the mouse through.
#[laravel::test]
async fn a_click_lands_on_the_middle_of_a_seat_under_its_number(app: Application) {
    let page = app.visit("/").assert_see_in("#chart", "Row A").click("#seat-A1").await;

    let click = page.script::<Pointer>("events.findLast((event) => event.type === 'click')").await;
    assert_eq!((click.target.as_str(), click.tag.as_str()), ("seat-A1", "circle"));
    // The chart starts at (24, 112) in the window.
    assert_eq!((click.client_x, click.client_y), (24.0 + 225.0, 112.0 + 112.0));
    assert_eq!((click.button, click.buttons, click.detail), (0, 0, 1));
    assert!(click.keys().is_empty());
    assert_eq!(page.script::<Vec<Pointer>>("events.filter((event) => event.type === 'click')").await.len(), 1);

    page.assert_aria_attribute("#seat-A1", "pressed", "true").assert_see_in("#total", "£60").await;
    assert_eq!(page.script::<Vec<String>>("seatMap.chosen").await, ["A1"]);

    // The page shows the same log, in a panel that starts closed.
    page.assert_dont_see("click seat-A1 at 249,224")
        .click("Pointer log")
        .assert_see_in("#event-log", "click seat-A1 at 249,224 button 0 buttons 0 detail 1")
        .await;
}

#[laravel::test]
async fn seats_are_found_by_css_data_test_and_id(app: Application) {
    let page = app
        .visit("/")
        .click("@seat-B1")
        .click("seat-B2")
        .click("circle[data-seat=B3]")
        .click(".seat[data-row=B][cx='375']")
        .assert_see_in("#count", "4 seats")
        .await;

    assert_eq!(page.script::<Vec<String>>("seatMap.chosen").await, ["B1", "B2", "B3", "B4"]);
}

/// The group of the box is moved, turned a quarter, and scaled, so its second seat is under the first.
#[laravel::test]
async fn a_seat_in_a_turned_and_scaled_group_takes_a_click(app: Application) {
    let page = app
        .visit("/")
        .assert_attribute("#box-L", "transform", "translate(55 90) rotate(90) scale(0.8)")
        .click("#seat-L2")
        .assert_see_in("#total", "£75")
        .await;

    let click = page.script::<Pointer>("events.findLast((event) => event.type === 'click')").await;
    assert_eq!(click.target, "seat-L2");
    assert_eq!((click.client_x, click.client_y), (24.0 + 55.0, 112.0 + 122.0));
    assert_eq!(page.script::<Vec<String>>("seatMap.chosen").await, ["L2"]);
}

#[laravel::test]
async fn an_instance_of_a_symbol_takes_a_click(app: Application) {
    let page = app
        .visit("/")
        .assert_attribute("#seat-W2", "href", "#wheelchair-space")
        .click("#seat-W2")
        .assert_attribute("#seat-W2", "fill", "#f2b705")
        .assert_attribute("#seat-W1", "fill", "#3b8f5a")
        .await;

    let click = page.script::<Pointer>("events.findLast((event) => event.type === 'click')").await;
    assert_eq!((click.target.as_str(), click.tag.as_str()), ("seat-W2", "use"));
    assert_eq!((click.client_x, click.client_y), (24.0 + 718.0, 112.0 + 215.0));
    assert_eq!(page.script::<Vec<String>>("seatMap.chosen").await, ["W2"]);
}

/// The pillar covers the edge of C6 and the middle of C5, of which only a sliver shows.
#[laravel::test]
async fn a_seat_behind_the_pillar_is_clicked_on_what_shows_of_it(app: Application) {
    let page = app.visit("/").click("#seat-C6").click_at("#seat-C5", 3, 14).assert_see_in("#total", "£75").await;

    let clicks = page.script::<Vec<Pointer>>("events.filter((event) => event.type === 'click')").await;
    assert_eq!(clicks.iter().map(|click| click.target.as_str()).collect::<Vec<_>>(), ["seat-C6", "seat-C5"]);
    assert_eq!((clicks[1].client_x, clicks[1].client_y), (24.0 + 414.0, 112.0 + 192.0));
    assert_eq!(page.script::<Vec<String>>("seatMap.chosen").await, ["C6", "C5"]);

    page.click("#pillar").assert_see_in("#info", "The seat behind it is half price.").await;
    assert_eq!(page.script::<Vec<String>>("seatMap.chosen").await, ["C6", "C5"]);
}

/// The middle of the circle's box is in the hole of its horseshoe, where the mixing desk stands.
#[laravel::test]
#[should_panic(expected = "the browser step `click(\"#section-circle\")` failed: a click would miss the element, and land on `<circle#mixing-desk>` instead")]
async fn a_click_on_a_ring_names_what_is_in_its_middle(app: Application) {
    app.visit("/").click("#section-circle").await;
}

/// A position reaches a shape whose middle isn't on it: the band of the ring, and both arms of an L.
#[laravel::test]
async fn a_position_reaches_the_band_of_a_ring_and_the_arms_of_an_l_shape(app: Application) {
    let page = app.visit("/").await;

    for (section, x, y, focus, focused) in [
        ("#section-circle", 20, 10, "Section: Circle · 8 of 9 seats free", 1),
        ("#section-box-left", 15, 150, "Section: Boxes · 7 of 8 seats free", 2),
        ("#section-box-right", 75, 145, "Section: Boxes · 7 of 8 seats free", 2),
        ("#section-box-right", 5, 145, "Section: Boxes · 7 of 8 seats free", 2),
    ] {
        page.click_at("#minimap", 102, 82).assert_see_in("#focus", "Section: none").await;
        page.click_at(section, x, y).assert_see_in("#focus", focus).assert_count(".focused", focused).await;

        let click = page.script::<Pointer>("events.findLast((event) => event.type === 'click')").await;
        assert_eq!(format!("#{}", click.target), section);
        page.assert_attribute_contains(section, "class", "focused").await;
    }
}

/// The middle of the stalls is between two seats, and the middle of a diagonal line is on the line.
#[laravel::test]
async fn a_click_reaches_a_section_between_its_seats_and_a_thin_diagonal_line(app: Application) {
    let page = app
        .visit("/")
        .click("#section-stalls")
        .assert_see_in("#focus", "Section: Stalls · 22 of 24 seats free")
        .click("#aisle")
        .assert_see_in("#info", "The aisle to the fire exit. Keep it clear.")
        .await;

    let clicks = page.script::<Vec<Pointer>>("events.filter((event) => event.type === 'click')").await;
    assert_eq!(clicks[0].target, "section-stalls");
    assert_eq!((clicks[0].client_x, clicks[0].client_y), (24.0 + 400.0, 112.0 + 150.0));
    assert_eq!((clicks[1].target.as_str(), clicks[1].tag.as_str()), ("aisle", "line"));
    assert_eq!((clicks[1].client_x, clicks[1].client_y), (24.0 + 115.0, 112.0 + 365.0));
    assert!(page.script::<Vec<String>>("seatMap.chosen").await.is_empty());
}

/// The aisle is 6 pixels thick, all of it stroke, so the box of its line has no height.
#[laravel::test]
async fn a_horizontal_line_is_visible_and_takes_a_click(app: Application) {
    app.visit("/")
        .assert_visible("#aisle")
        .assert_visible("#cross-aisle")
        .click("#cross-aisle")
        .assert_see_in("#info", "The aisle between the stalls and the circle. Keep it clear.")
        .await;
}

/// The button is HTML inside the chart's `<foreignObject>`.
#[laravel::test]
async fn a_button_inside_the_chart_is_pressed_by_its_label(app: Application) {
    let page = app
        .visit("/")
        .assert_button_enabled("Best available")
        .press("Best available")
        .assert_see_in("#basket-list", "B4 · £55")
        .press("Best available")
        .assert_see_in("#total", "£110")
        .await;

    let click = page.script::<Pointer>("events.findLast((event) => event.type === 'click')").await;
    assert_eq!((click.target.as_str(), click.tag.as_str()), ("best", "button"));
    assert_eq!(page.script::<Vec<String>>("seatMap.chosen").await, ["B4", "B5"]);
}

#[laravel::test]
async fn a_label_of_the_chart_is_clicked_by_its_text(app: Application) {
    let page = app
        .visit("/")
        .assert_see("Row D")
        .assert_see_in("#chart", "Mixing desk")
        .click("Row B")
        .assert_see_in("#info", "Row B: 6 of 8 seats free.")
        .click("Row A")
        .assert_see_in("#info", "Row A: 8 of 8 seats free.")
        .await;

    let click = page.script::<Pointer>("events.findLast((event) => event.type === 'click')").await;
    assert_eq!((click.target.as_str(), click.tag.as_str()), ("row-A", "text"));
}

/// A `<title>` is a tooltip and a `<desc>` is for screen readers, so neither is on the page to see.
#[laravel::test]
async fn titles_and_descriptions_are_text_that_nobody_sees(app: Application) {
    let page = app
        .visit("/")
        .assert_dont_see("Seating chart")
        .assert_dont_see("seen from above")
        .assert_dont_see("Seat A1, Stalls")
        .assert_dont_see("Closed for this performance")
        .assert_see("Orchestra pit")
        .assert_source_in_has("#chart", "<desc>The stalls, the circle")
        .await;

    assert_eq!(page.text("#seat-A1").await, "Seat A1, Stalls, £60");
    assert_eq!(page.text("#chart-title").await, "Seating chart");
    assert_eq!(page.text("#row-A").await, "Row A");
}

#[laravel::test]
async fn section_links_are_links_and_labels_arent(app: Application) {
    app.visit("/")
        .assert_see_link("Stalls")
        .assert_see_link("Gallery")
        .assert_see_link("@stalls-link")
        .assert_see_link("#link-boxes")
        .assert_dont_see_link("Orchestra pit")
        .assert_dont_see_link("Row A")
        .assert_dont_see_link("Mixing desk")
        .press("Stalls")
        .assert_path_is("/sections/stalls")
        .assert_see_in("#free", "22 of 24 seats free")
        .back()
        .click("Boxes")
        .assert_path_is("/sections/boxes")
        .assert_see_in("#free", "7 of 8 seats free")
        .await;
}

#[laravel::test]
async fn a_shape_that_isnt_a_link_isnt_seen_as_one(app: Application) {
    app.visit("/").assert_see_link("#link-stalls").assert_dont_see_link("#section-stalls").await;
}

#[laravel::test]
async fn a_link_with_a_title_is_seen_by_its_text(app: Application) {
    app.visit("/")
        .assert_see_link("Circle")
        .press("Circle")
        .assert_path_is("/sections/circle")
        .assert_dont_see_link("Circle")
        .await;
}

/// The button's icon is an inline SVG with a `<title>`, as icon sets ship them.
#[laravel::test]
async fn a_button_with_a_titled_icon_is_pressed_by_its_label(app: Application) {
    let page = app.visit("/").click("#seat-A1").assert_see("Clear basket").press("Clear basket").assert_see_in("#count", "No seats").await;

    assert!(page.script::<Vec<String>>("seatMap.chosen").await.is_empty());
}
