//! Clicks at a position, with the other mouse buttons, twice in a row, and with keys held, and what
//! the mouse leaves behind when it only moves.

use crate::support::*;

/// The minimap is a canvas, so only the position of a click says which section it means. The canvas
/// draws the chart at a quarter of its size, inside a border of 2 pixels.
#[laravel::test]
async fn the_minimap_focuses_the_section_under_the_click(app: Application) {
    let page = app.visit("/").assert_see_in("#focus", "Section: none").await;

    for (x, y, focus) in [
        (102, 32, "Section: Stalls · 22 of 24 seats free"),
        (102, 107, "Section: Circle · 8 of 9 seats free"),
        (102, 82, "Section: none"),
        (14, 56, "Section: Boxes · 7 of 8 seats free"),
        (27, 32, "Section: none"),
        (102, 117, "Section: Gallery · 9 of 10 seats free"),
    ] {
        page.click_at("#minimap", x, y).assert_see_in("#focus", focus).await;

        let click = page.script::<Pointer>("events.findLast((event) => event.type === 'click')").await;
        assert_eq!((click.target.as_str(), click.tag.as_str()), ("minimap", "canvas"));
        assert_eq!((click.offset_x, click.offset_y), (f64::from(x) - 2.0, f64::from(y) - 2.0));
    }

    page.assert_attribute("#section-gallery", "class", "section focused").assert_attribute("#section-circle", "class", "section").await;
}

/// The first and the last pixel of the canvas are in its border, outside of what it draws.
#[laravel::test]
async fn a_click_at_the_corners_of_the_minimap_lands_on_its_border(app: Application) {
    let page = app.visit("/").click_at("#minimap", 0, 0).click_at("#minimap", 203, 123).await;

    let clicks = page.script::<Vec<Pointer>>("events.filter((event) => event.type === 'click')").await;
    assert_eq!(clicks.iter().map(|click| click.target.as_str()).collect::<Vec<_>>(), ["minimap", "minimap"]);
    assert_eq!((clicks[0].client_x, clicks[0].client_y), (848.0, 72.0));
    assert_eq!((clicks[0].offset_x, clicks[0].offset_y), (-2.0, -2.0));
    assert_eq!((clicks[1].client_x, clicks[1].client_y), (1051.0, 195.0));
    assert_eq!((clicks[1].offset_x, clicks[1].offset_y), (201.0, 121.0));
}

#[laravel::test]
#[should_panic(expected = "the browser step `click_at(\"#minimap\", 204, 60)` failed: a click would miss the element, and land on `<aside#side>` instead")]
async fn a_click_past_the_edge_of_the_minimap_fails(app: Application) {
    app.visit("/").click_at("#minimap", 204, 60).await;
}

/// A position counts the pixels of the screen from the corner of the element's box, so on a chart
/// at twice its size it reaches a seat half as far into the chart.
#[laravel::test]
async fn a_position_on_a_zoomed_chart_counts_the_pixels_of_the_screen(app: Application) {
    let page = app.visit("/").click_at("#chart", 750, 304).await;
    assert_eq!(page.script::<Pointer>("events.findLast((event) => event.type === 'click')").await.target, "floor");
    assert!(page.script::<Vec<String>>("seatMap.chosen").await.is_empty());

    page.press("Zoom in").assert_data_attribute("#chart", "zoom", "2").click_at("#chart", 750, 304).assert_see_in("#total", "£55").await;

    let click = page.script::<Pointer>("events.findLast((event) => event.type === 'click')").await;
    assert_eq!(click.target, "seat-B4");
    // The chart starts at (24, 112) in the window.
    assert_eq!((click.client_x, click.client_y), (24.0 + 350.0, 112.0 + 64.0));
    assert_eq!(page.script::<Vec<String>>("seatMap.chosen").await, ["B4"]);
}

/// The window is smaller than the chart, so the page scrolls both ways to bring the spot into view.
#[laravel::test]
async fn a_position_on_a_chart_larger_than_the_window_is_scrolled_to(app: Application) {
    let page = app.visit("/").resize(500, 400).click_at("#chart", 575, 192).assert_see_in("#total", "£50").await;

    let click = page.script::<Pointer>("events.findLast((event) => event.type === 'click')").await;
    assert_eq!(click.target, "seat-C8");
    assert!(click.client_x < 500.0 && click.client_y < 400.0, "the click is in the window: {click:?}");
    let scrolled: (f64, f64) = page.script("[scrollX, scrollY]").await;
    assert!(scrolled.0 > 0.0, "the page scrolled sideways: {scrolled:?}");

    page.click_at("#chart", 400, 420).assert_see_in("#total", "£90").await;
    assert_eq!(page.script::<Vec<String>>("seatMap.chosen").await, ["C8", "D5"]);
}

/// A plain `click` scrolls a seat out from under the toolbar, as the next test shows.
#[laravel::test]
async fn a_position_under_the_toolbar_is_scrolled_out_from_under_it(app: Application) {
    let page = app.visit("/").execute("scrollTo(0, 200)").click_at("#chart", 225, 112).assert_see_in("#total", "£60").await;

    assert_eq!(page.script::<Vec<String>>("seatMap.chosen").await, ["A1"]);
}

/// With the page scrolled, row A is under the fixed toolbar and row B under the sticky legend.
#[laravel::test]
async fn a_seat_under_the_toolbar_or_the_legend_is_scrolled_out_from_under_it(app: Application) {
    let page = app.visit("/").execute("scrollTo(0, 200)").await;
    let covering: Vec<String> = page
        .script("['#seat-A2', '#seat-B3'].map((seat) => { const box = document.querySelector(seat).getBoundingClientRect(); return document.elementFromPoint(box.x + 14, box.y + 14).closest('#toolbar, #legend').id; })")
        .await;
    assert_eq!(covering, ["toolbar", "legend"]);

    page.click("#seat-A2").assert_see_in("#total", "£60").await;
    let click = page.script::<Pointer>("events.findLast((event) => event.type === 'click')").await;
    assert_eq!(click.target, "seat-A2");
    assert!(click.client_y > 96.0, "the seat is below the legend: {click:?}");

    page.execute("scrollTo(0, 200)").hover("#seat-B3").assert_see_in("#tooltip", "B3 · Stalls · £55").await;

    page.execute("scrollTo(0, 200)").drag("#seat-A4", "#basket").assert_see_in("#total", "£120").await;
    assert_eq!(page.script::<Vec<String>>("seatMap.chosen").await, ["A2", "A4"]);

    page.execute("scrollTo(0, 200)").right_click("#seat-B4").assert_see_in("#seat-menu", "Seat B4 · £55").await;
    let menu = page.script::<Pointer>("events.findLast((event) => event.type === 'contextmenu')").await;
    assert_eq!(menu.target, "seat-B4");
    assert!(menu.client_y > 96.0, "the seat is below the legend: {menu:?}");
}

#[laravel::test]
async fn a_right_click_opens_the_menu_of_a_seat_without_choosing_it(app: Application) {
    let page = app.visit("/").assert_missing("#seat-menu").right_click("#seat-A3").assert_see_in("#menu-seat", "Seat A3 · £60").await;

    let menu = page.script::<Pointer>("events.findLast((event) => event.type === 'contextmenu')").await;
    assert_eq!(menu.target, "seat-A3");
    assert_eq!((menu.client_x, menu.client_y), (24.0 + 325.0, 112.0 + 112.0));
    assert_eq!((menu.button, menu.buttons), (2, 2));
    let pressed = page.script::<Pointer>("events.findLast((event) => event.type === 'mousedown')").await;
    assert_eq!((pressed.button, pressed.buttons, pressed.detail), (2, 2, 1));
    // The browser follows a right click with an `auxclick`, and never with a `click`.
    assert_eq!(page.script::<Vec<String>>("events.map((event) => event.type).filter((type) => ['click', 'dblclick', 'auxclick', 'contextmenu'].includes(type))").await, ["contextmenu", "auxclick"]);
    assert!(page.script::<Vec<String>>("seatMap.chosen").await.is_empty());
    let corner: (f64, f64) = page.script("(({ x, y }) => [x, y])(document.querySelector('#seat-menu').getBoundingClientRect())").await;
    assert_eq!(corner, (menu.client_x, menu.client_y));

    page.press("Add to basket").assert_missing("#seat-menu").assert_see_in("#basket-list", "A3 · £60").await;
    assert_eq!(page.script::<Vec<String>>("seatMap.chosen").await, ["A3"]);

    page.right_click("#seat-A3")
        .assert_see_in("#seat-menu", "Remove from basket")
        .click("View from this seat")
        .assert_path_is("/sections/stalls")
        .assert_query_string_has("seat", "A3")
        .assert_see_in("#from", "The view from seat A3")
        .await;
}

#[laravel::test]
async fn a_click_outside_the_menu_closes_it(app: Application) {
    let page = app
        .visit("/")
        .right_click("#seat-D5")
        .assert_visible("#seat-menu")
        .click("#seat-D9")
        .assert_missing("#seat-menu")
        .right_click("#seat-W1")
        .assert_see_in("#menu-seat", "Seat W1 · £50")
        .keys("#seat-W1", "Escape")
        .assert_missing("#seat-menu")
        .await;

    assert_eq!(page.script::<Vec<String>>("seatMap.chosen").await, ["D9"]);
}

#[laravel::test]
async fn a_middle_click_opens_a_section_link_in_a_new_tab(app: Application) {
    let page = app.visit("/").middle_click("#seat-A1").assert_tab_count(1).await;
    let pressed = page.script::<Pointer>("events.findLast((event) => event.type === 'mousedown')").await;
    assert_eq!((pressed.target.as_str(), pressed.button, pressed.buttons), ("seat-A1", 1, 4));
    assert_eq!(page.script::<Vec<String>>("events.map((event) => event.type).filter((type) => ['click', 'dblclick', 'auxclick', 'contextmenu'].includes(type))").await, ["auxclick"]);
    assert!(page.script::<Vec<String>>("seatMap.chosen").await.is_empty());

    page.middle_click("Gallery")
        .assert_tab_count(2)
        .assert_path_is("/sections/gallery")
        .assert_see_in("#free", "9 of 10 seats free")
        .switch_to_tab(0)
        .assert_path_is("/")
        .await;

    let click = page.script::<Pointer>("events.findLast((event) => event.type === 'auxclick')").await;
    assert_eq!((click.target.as_str(), click.tag.as_str(), click.button), ("link-gallery", "text", 1));
    assert!(page.script::<Vec<Pointer>>("events.filter((event) => event.type === 'click')").await.is_empty());
}

/// The point under the mouse stays where it is while the chart grows around it.
#[laravel::test]
async fn a_double_click_zooms_in_after_two_clicks(app: Application) {
    let page = app.visit("/").double_click("#section-gallery").assert_data_attribute("#chart", "zoom", "2").await;

    assert_eq!(page.script::<Vec<String>>("events.map((event) => event.type).filter((type) => ['mousedown', 'click', 'dblclick'].includes(type))").await, ["mousedown", "click", "mousedown", "click", "dblclick"]);
    let details = |events: Vec<Pointer>| events.iter().map(|event| event.detail).collect::<Vec<_>>();
    assert_eq!(details(page.script::<Vec<Pointer>>("events.filter((event) => event.type === 'mousedown')").await), [1, 2]);
    assert_eq!(details(page.script::<Vec<Pointer>>("events.filter((event) => event.type === 'click')").await), [1, 2]);
    let double = page.script::<Pointer>("events.findLast((event) => event.type === 'dblclick')").await;
    assert_eq!((double.target.as_str(), double.detail, double.button), ("section-gallery", 2, 0));
    assert_eq!((double.client_x, double.client_y), (24.0 + 400.0, 112.0 + 461.0));

    assert_eq!(page.script::<(f64, f64)>("seatMap.pan").await, (-400.0, -461.0));
    assert_eq!(middle(&page, "#section-gallery").await, (24.0 + 400.0, 112.0 + 461.0));
    page.assert_see_in("#focus", "Section: Gallery").await;
}

/// The gallery's benches are drawn when the transition of the zoom ends, and go when it zooms out.
#[laravel::test]
async fn a_bench_that_comes_when_the_zoom_ends_is_clicked(app: Application) {
    let page = app
        .visit("/")
        .assert_not_present("#seat-G4")
        .assert_count("svg circle.taken", 4)
        .double_click("#section-gallery")
        .click("#seat-G4")
        .assert_see_in("#total", "£15")
        .assert_count(".bench", 10)
        .assert_count("svg circle.taken", 5)
        .await;

    let click = page.script::<Pointer>("events.findLast((event) => event.type === 'click')").await;
    assert_eq!(click.target, "seat-G4");
    assert_eq!((click.client_x, click.client_y), (24.0 + 270.0, 112.0 + 461.0));

    page.with_key_down("Shift", |page| page.double_click("#section-gallery"))
        .assert_data_attribute("#chart", "zoom", "1")
        .assert_not_present("#seat-G4")
        .assert_see_in("#basket-list", "G4 · £15")
        .await;
    assert!(page.script::<Pointer>("events.findLast((event) => event.type === 'dblclick')").await.shift_key);
    assert_eq!(page.script::<(f64, f64)>("seatMap.pan").await, (0.0, 0.0));
}

#[laravel::test]
async fn two_clicks_in_a_row_arent_a_double_click(app: Application) {
    let page = app.visit("/").click("#section-gallery").click("#section-gallery").click("#seat-A4").click("#seat-A4").await;

    assert_eq!(page.script::<Vec<Pointer>>("events.filter((event) => event.type === 'click')").await.iter().map(|click| click.detail).collect::<Vec<_>>(), [1, 1, 1, 1]);
    assert!(page.script::<Vec<Pointer>>("events.filter((event) => event.type === 'dblclick')").await.is_empty());
    assert_eq!(page.script::<f64>("seatMap.scale").await, 1.0);
    assert!(page.script::<Vec<String>>("seatMap.chosen").await.is_empty());
}

#[laravel::test]
async fn shift_chooses_every_free_seat_up_to_the_click(app: Application) {
    let page = app
        .visit("/")
        .click("#seat-B3")
        .with_key_down("Shift", |page| page.click("#seat-B6"))
        .assert_see_in("#count", "4 seats")
        .click("#seat-C1")
        .assert_see_in("#total", "£270")
        .await;

    let clicks = page.script::<Vec<Pointer>>("events.filter((event) => event.type === 'click')").await;
    assert_eq!(clicks.iter().map(|click| click.keys()).collect::<Vec<_>>(), [vec![], vec!["Shift"], vec![]]);
    assert_eq!(page.script::<Vec<String>>("seatMap.chosen").await, ["B3", "B4", "B5", "B6", "C1"]);
}

/// The keys go up when their steps end, so the last click has none.
#[laravel::test]
async fn held_keys_mark_clicks_of_every_kind(app: Application) {
    let page = app
        .visit("/")
        .with_key_down("Alt", |page| page.click_at("#minimap", 102, 32))
        .with_key_down("Control", |page| {
            page.with_key_down("Shift", |page| page.right_click("#seat-A1")).middle_click("#seat-D5")
        })
        .with_key_down("Meta", |page| page.double_click("#seat-A6"))
        .click("#seat-A7")
        .await;

    assert_eq!(page.script::<Vec<Pointer>>("events.filter((event) => event.type === 'click')").await.first().map(Pointer::keys), Some(vec!["Alt"]));
    assert_eq!(page.script::<Pointer>("events.findLast((event) => event.type === 'contextmenu')").await.keys(), ["Shift", "Control"]);
    let middle = page.script::<Pointer>("events.findLast((event) => event.type === 'auxclick')").await;
    assert_eq!((middle.target.as_str(), middle.button, middle.keys()), ("seat-D5", 1, vec!["Control"]));
    assert_eq!(page.script::<Pointer>("events.findLast((event) => event.type === 'dblclick')").await.keys(), ["Meta"]);
    let click = page.script::<Pointer>("events.findLast((event) => event.type === 'click')").await;
    assert_eq!((click.target.as_str(), click.keys()), ("seat-A7", vec![]));
    assert_eq!(page.script::<Vec<String>>("seatMap.chosen").await, ["A7"]);
}

/// A transparent layer darkens the edges of the chart, and lets the mouse through to the seats.
#[laravel::test]
async fn hovering_a_seat_shows_its_tooltip_through_the_layer_over_the_chart(app: Application) {
    let page = app
        .visit("/")
        .assert_missing("#tooltip")
        .assert_visible("#vignette")
        .hover("#seat-A5")
        .assert_see_in("#tooltip", "A5 · Stalls · £60")
        .assert_attribute("#halo", "opacity", "1")
        .assert_attribute("#halo", "cx", "425")
        .assert_attribute("#halo", "cy", "112")
        .await;

    assert_eq!(middle(&page, "#vignette").await, (24.0 + 400.0, 112.0 + 240.0));
    let styles: (String, String, bool) = page
        .script("[getComputedStyle(document.querySelector('#vignette')).pointerEvents, getComputedStyle(document.querySelector('#seat-A5')).strokeWidth, document.querySelector('#seat-A5').matches(':hover')]")
        .await;
    assert_eq!(styles, ("none".to_owned(), "3px".to_owned(), true));
    assert_eq!(middle(&page, "#tooltip").await.0, 24.0 + 425.0);
    assert!(page.script::<Vec<Pointer>>("events.filter((event) => event.type === 'mousedown')").await.is_empty());
    assert!(page.script::<Vec<String>>("seatMap.chosen").await.is_empty());
}

#[laravel::test]
async fn the_tooltip_follows_the_mouse_from_seat_to_seat(app: Application) {
    let page = app
        .visit("/")
        .hover("#seat-A5")
        .assert_see_in("#tooltip", "A5 · Stalls · £60")
        .hover("#seat-D5")
        .assert_see_in("#tooltip", "D5 · Circle · £40")
        .assert_dont_see_in("#tooltip", "A5")
        .assert_attribute("#halo", "cy", "420")
        .await;
    let widths: Vec<String> = page.script("['#seat-A5', '#seat-D5'].map((seat) => getComputedStyle(document.querySelector(seat)).strokeWidth)").await;
    assert_eq!(widths, ["1px", "3px"]);

    // A taken seat is disabled, which a hover doesn't mind.
    page.hover("#seat-B7")
        .assert_see_in("#tooltip", "B7 · Stalls · £55 · taken")
        .hover("#seat-W1")
        .assert_see_in("#tooltip", "W1 · Boxes · £50")
        .hover("#mixing-desk")
        .assert_missing("#tooltip")
        .assert_attribute("#halo", "opacity", "0")
        .await;

    // A click moves the mouse too, and chooses only the seat that it clicks.
    page.hover("#seat-A5").assert_see_in("#tooltip", "A5").click("#seat-C2").assert_see_in("#tooltip", "C2 · Stalls · £50").await;
    assert!(!page.script::<bool>("document.querySelector('#seat-A5').matches(':hover')").await);
    assert_eq!(page.script::<Vec<String>>("seatMap.chosen").await, ["C2"]);
}
