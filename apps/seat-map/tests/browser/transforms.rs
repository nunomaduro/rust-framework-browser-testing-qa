//! The chart turned, tilted, zoomed, moving, scrolled inside a scaled container, and inside frames.

use std::time::Instant;

use crate::support::*;

/// Compare where the last pointer event of a kind landed with where the page's own geometry puts
/// the seat.
async fn assert_landed_in_the_middle(page: &Page, kind: &str, seat: &str) {
    let click = page.script::<Pointer>(&format!("events.findLast((event) => event.type === '{kind}')")).await;
    let (x, y) = middle(page, &format!("#seat-{seat}")).await;

    assert_eq!(click.target, format!("seat-{seat}"));
    assert!((click.client_x - x).abs() < 0.01 && (click.client_y - y).abs() < 0.01, "expected a click at {x}, {y}: {click:?}");
}

/// The viewport is turned by 15 degrees, so no seat is where the chart's own coordinates put it.
#[laravel::test]
async fn seats_of_a_turned_chart_take_clicks(app: Application) {
    let page = app.visit("/?view=rotated").click("#seat-A8").assert_see_in("#total", "£60").await;
    assert_landed_in_the_middle(&page, "pointerup", "A8").await;
    // The chart starts at (24, 112) in the window.
    let unturned = (24.0 + 575.0 + 60.0, 112.0 + 112.0 + 100.0);
    assert!((page.script::<Pointer>("events.findLast((event) => event.type === 'click')").await.client_x - unturned.0).abs() > 20.0, "the turn moved the seat");

    page.click("#seat-L1").hover("#seat-D9").assert_see_in("#tooltip", "D9 · Circle · £40").right_click("#seat-D9").assert_see_in("#menu-seat", "Seat D9").await;
    assert_landed_in_the_middle(&page, "pointerdown", "D9").await;
    assert_eq!(page.script::<Vec<String>>("seatMap.chosen").await, ["A8", "L1"]);
}

/// The middle of the box around a turned chart is the middle of the chart, where the aisle between
/// the stalls and the circle runs. The corner of the box is outside of the chart.
#[laravel::test]
async fn a_position_on_a_turned_chart_counts_from_the_corner_of_the_box_around_it(app: Application) {
    let page = app.visit("/?view=rotated").await;
    let (width, height): (f64, f64) = page.script("(({ width, height }) => [width, height])(document.querySelector('#chart').getBoundingClientRect())").await;
    assert!(width > 890.0 && height > 660.0, "the box is larger than the chart: {width} by {height}");

    page.click_at("#chart", (width / 2.0) as u32, (height / 2.0) as u32)
        .assert_see_in("#info", "The aisle between the stalls and the circle. Keep it clear.")
        .await;
    assert_eq!(page.script::<Pointer>("events.findLast((event) => event.type === 'click')").await.target, "cross-aisle");
}

/// The chart leans back by 35 degrees in a 3D scene, so its rows are closer together on the screen.
#[laravel::test]
async fn seats_seen_from_the_balcony_take_clicks(app: Application) {
    let page = app.visit("/?view=balcony").click("#seat-D5").await;
    assert_landed_in_the_middle(&page, "pointerup", "D5").await;

    page.click("#seat-A1").assert_see_in("#total", "£100").await;
    assert_landed_in_the_middle(&page, "pointerup", "A1").await;
    let rows: (f64, f64) = (middle(&page, "#seat-A1").await.1, middle(&page, "#seat-B1").await.1);
    assert!(rows.1 - rows.0 < 36.0, "the rows are 40 apart in the chart: {rows:?}");

    page.drag("#seat-C2", "#basket").click("#section-stalls").assert_see_in("#focus", "Section: Stalls").await;
    assert_eq!(page.script::<Vec<String>>("seatMap.chosen").await, ["D5", "A1", "C2"]);
}

/// CSS `zoom` makes the chart a quarter larger, and a position counts the pixels of the screen.
#[laravel::test]
async fn seats_in_large_print_take_clicks(app: Application) {
    let page = app.visit("/?view=large").click("#seat-A1").assert_see_in("#tooltip", "A1 · Stalls · £60").await;

    assert_landed_in_the_middle(&page, "pointerup", "A1").await;
    let at = page.script::<Pointer>("events.findLast((event) => event.type === 'pointerup')").await;
    assert_eq!((at.client_x, at.client_y), (24.0 + 225.0 * 1.25, 112.0 + 112.0 * 1.25));
    assert_eq!(middle(&page, "#tooltip").await.0, 24.0 + 225.0 * 1.25);

    page.click_at("#chart", 344, 190).assert_see_in("#total", "£115").await;
    assert_eq!(page.script::<Pointer>("events.findLast((event) => event.type === 'click')").await.target, "seat-B2");
    assert_eq!(page.script::<Vec<String>>("seatMap.chosen").await, ["A1", "B2"]);
}

/// The seat on the stage glides from side to side all the time, so it's never where it just was.
#[laravel::test]
async fn a_seat_that_never_stands_still_takes_a_click(app: Application) {
    let page = app.visit("/").click("#seat-S1").assert_see_in("#total", "£90").click("#seat-S1").assert_see_in("#total", "£0").click("#seat-S1").await;

    let clicks = page.script::<Vec<Pointer>>("events.filter((event) => event.type === 'click')").await;
    assert_eq!(clicks.iter().map(|click| click.target.as_str()).collect::<Vec<_>>(), ["seat-S1"; 3]);
    assert!(clicks[0].client_x != clicks[1].client_x && clicks[1].client_x != clicks[2].client_x, "the seat moved: {clicks:?}");
    assert_eq!(page.script::<Vec<String>>("seatMap.chosen").await, ["S1"]);
}

/// The chart grows for a quarter of a second after the button, and the click doesn't wait for it.
#[laravel::test]
async fn a_click_as_the_zoom_begins_still_lands_on_its_seat(app: Application) {
    let page = app.visit("/").press("Zoom in").click("#seat-C4").assert_see_in("#total", "£50").await;
    assert_eq!(page.script::<Pointer>("events.findLast((event) => event.type === 'click')").await.target, "seat-C4");
    assert_eq!(page.script::<Vec<String>>("seatMap.chosen").await, ["C4"]);

    page.assert_data_attribute("#chart", "zoom", "2").click("#seat-B4").assert_see_in("#total", "£105").await;
    let at = page.script::<Pointer>("events.findLast((event) => event.type === 'click')").await;
    assert_eq!((at.client_x, at.client_y), (24.0 + 350.0, 112.0 + 64.0));
    assert_eq!(page.script::<(f64, f64)>("seatMap.pan").await, (-400.0, -240.0));

    page.press("Zoom out").assert_data_attribute("#chart", "zoom", "1").click("#seat-B5").assert_see_in("#total", "£160").await;
    let at = page.script::<Pointer>("events.findLast((event) => event.type === 'click')").await;
    assert_eq!((at.client_x, at.client_y), (24.0 + 425.0, 112.0 + 152.0));
}

/// The viewport clips the chart with `overflow: hidden`, which a visitor can't scroll, but a script
/// can. The click scrolls it to the seat, and the page turns the scroll into a pan.
#[laravel::test]
async fn a_click_scrolls_the_clipped_viewport_to_a_seat_below_its_edge(app: Application) {
    let page = app.visit("/").press("Zoom in").assert_data_attribute("#chart", "zoom", "2").await;
    let below: bool = page.script("document.querySelector('#seat-D5').getBoundingClientRect().top > document.querySelector('#viewport').getBoundingClientRect().bottom").await;
    assert!(below, "the seat is below the viewport");

    page.click("#seat-D5").assert_see_in("#total", "£40").assert_data_attribute("#chart", "pan", "-400,-480").await;

    assert_eq!(page.script::<Pointer>("events.findLast((event) => event.type === 'click')").await.target, "seat-D5");
    assert_eq!(page.script::<f64>("document.querySelector('#viewport').scrollTop").await, 0.0);
}

/// The embedded chart is half as large again, inside a pane that scrolls both ways.
#[laravel::test]
async fn seats_of_a_scaled_chart_in_a_scrolled_pane_take_clicks(app: Application) {
    let page = app.visit("/embed").click("#seat-C8").assert_see_in("#summary", "1 seat · £50").await;
    let click = page.script::<Pointer>("events.findLast((event) => event.type === 'click')").await;
    assert_eq!(click.target, "seat-C8");
    assert!(click.client_x < 420.0 && click.client_y < 300.0, "the click is in the pane: {click:?}");
    let scrolled: (f64, f64) = page.script("[pane.scrollLeft, pane.scrollTop]").await;
    assert!(scrolled.0 > 400.0, "the pane scrolled to the seat: {scrolled:?}");

    // 337 by 168 pixels on the screen are 225 by 112 in the chart, where the first seat is.
    page.click_at("#chart", 337, 168).assert_see_in("#summary", "2 seats · £110").await;
    assert_eq!(page.script::<Pointer>("events.findLast((event) => event.type === 'click')").await.target, "seat-A1");
    assert_eq!(page.script::<f64>("pane.scrollLeft").await < scrolled.0, true);

    page.hover("#seat-D5").assert_attribute("#halo", "cy", "420").press("Continue to checkout").assert_path_is("/").assert_query_string_has("seats", "C8,A1").assert_see_in("#total", "£110").await;
    assert_eq!(page.script::<Vec<String>>("seatMap.chosen").await, ["C8", "A1"]);
}

/// Steps don't reach inside a frame, so these tests click a position on the frame itself, as a hand
/// would, and read the frame's page with scripts. The frame has a border of 1 pixel.
async fn a_seat_in_a_frame_takes_a_click(app: Application, frame: &str, x: u32, y: u32) {
    app.visit("/partners")
        .assert_script(&format!("document.querySelector('{frame}').contentDocument.querySelector('#seat-A2') !== null"), true)
        .click_at(frame, x, y)
        .assert_script(&format!("document.querySelector('{frame}').contentWindow.events.at(-1)?.target"), "seat-A2")
        .assert_script(&format!("document.querySelector('{frame}').contentDocument.querySelector('#summary').textContent"), "1 seat · £60")
        .assert_see("Sell our seats on your site")
        .await;
}

#[laravel::test]
async fn a_seat_of_a_chart_in_a_frame_takes_a_click(app: Application) {
    a_seat_in_a_frame_takes_a_click(app, "#widget", 413, 169).await;
}

#[laravel::test]
async fn a_seat_of_a_chart_in_a_frame_at_half_size_takes_a_click(app: Application) {
    a_seat_in_a_frame_takes_a_click(app, "#preview", 206, 84).await;
}

#[laravel::test]
async fn a_seat_of_a_chart_in_a_frame_with_css_zoom_takes_a_click(app: Application) {
    a_seat_in_a_frame_takes_a_click(app, "#small", 206, 84).await;
}

/// The link opens the booking page in the window around the frame, which ends the frame's page.
#[laravel::test]
async fn a_link_in_a_frame_that_opens_the_page_around_it_is_quick(app: Application) {
    let page = app
        .visit("/partners")
        .assert_script("document.querySelector('#widget').contentDocument.querySelector('#seat-A2') !== null", true)
        .click_at("#widget", 413, 169)
        .assert_script("document.querySelector('#widget').contentDocument.querySelector('#summary').textContent", "1 seat · £60")
        .await;
    let (x, y): (f64, f64) = page
        .script("(({ x, y, width, height }) => [x + width / 2, y + height / 2])(document.querySelector('#widget').contentDocument.querySelector('#continue').getBoundingClientRect())")
        .await;
    let started = Instant::now();
    page.click_at("#widget", x as u32 + 1, y as u32 + 1).await;

    assert!(started.elapsed().as_secs_f64() < 3.0, "the click took {:?}", started.elapsed());
    page.assert_path_is("/").assert_query_string_has("seats", "A2").assert_see_in("#total", "£60").await;
}
