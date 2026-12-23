//! Drawing on a canvas, whose pixels are all that shows what happened.

use crate::support::*;

#[laravel::test]
async fn a_drag_draws_a_line(app: Application) {
    app.visit("/sketch")
        .drag("#top-left", "#bottom-right")
        .assert_see_in("#strokes", "1 strokes")
        .assert_script("colorAt(250, 150)", [255, 0, 0, 255])
        .assert_script("colorAt(250, 50)", [0, 0, 0, 0])
        .fill("color", "#0000ff")
        .drag("#bottom-left", "#top-right")
        .assert_see_in("#strokes", "2 strokes")
        .assert_script("colorAt(250, 150)", [0, 0, 255, 255])
        .press("Undo")
        .assert_script("colorAt(250, 150)", [255, 0, 0, 255])
        .await;
}

#[laravel::test]
async fn a_double_click_clears_the_canvas(app: Application) {
    app.visit("/sketch")
        .drag("#top-left", "#top-right")
        .assert_script("colorAt(250, 50)", [255, 0, 0, 255])
        .double_click("#canvas")
        .assert_see_in("#strokes", "0 strokes")
        .assert_script("colorAt(250, 50)", [0, 0, 0, 0])
        .await;
}
