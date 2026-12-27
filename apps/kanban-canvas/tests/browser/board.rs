//! Cards that move with pointer events, which capture the pointer and move the page around it.

use crate::support::*;

#[laravel::test]
async fn a_card_moves_to_another_column(app: Application) {
    let board = app.swap(Board::default());

    app.visit("/")
        .drag("Fix login", "@Next")
        .assert_see_in("#state", "Saved")
        .assert_see_in("@Next", "Fix login")
        .assert_not_present(".dragging")
        .await;

    assert_eq!(board.column("Ideas"), ["Write docs", "Add search"]);
    assert_eq!(board.column("Next"), ["Ship it", "Fix login"]);
}

/// The other cards make room while the card moves, so the one it's dropped on isn't where it was.
#[laravel::test]
async fn a_card_moves_within_its_column(app: Application) {
    let board = app.swap(Board::default());

    app.visit("/").drag("Write docs", "Add search").assert_see_in("#state", "Saved").await;
    assert_eq!(board.column("Ideas"), ["Fix login", "Add search", "Write docs"]);

    app.visit("/").drag("Write docs", "Fix login").assert_see_in("#state", "Saved").await;
    assert_eq!(board.column("Ideas"), ["Fix login", "Write docs", "Add search"]);
}

/// The third column is in view, near the edge where the board scrolls while a card is held.
#[laravel::test]
async fn a_drop_near_the_edge_lands_before_the_board_scrolls(app: Application) {
    let board = app.swap(Board::default());

    app.visit("/").drag("Fix login", "@Doing").assert_see_in("#state", "Saved").assert_see_in("@Doing", "Fix login").await;

    assert_eq!(board.column("Doing"), ["Fix login"]);
}

/// `drag` never stops on its way, so a script holds the card at the edge until the last column comes.
#[laravel::test]
async fn the_board_scrolls_while_a_card_is_held_at_its_edge(app: Application) {
    let board = app.swap(Board::default());

    app.visit("/")
        .execute(HOLD_AT_THE_EDGE)
        .assert_script("(({ scrollLeft, scrollWidth, clientWidth }) => scrollLeft >= scrollWidth - clientWidth - 1)(document.querySelector('#board'))", true)
        .assert_see_in("@Done", "Fix login")
        .execute("send('pointerup')")
        .assert_see_in("#state", "Saved")
        .assert_not_present(".dragging")
        .await;

    assert_eq!(board.column("Done"), ["Fix login"]);
}

const HOLD_AT_THE_EDGE: &str = "() => {
    const card = document.querySelector('#card-2');
    const board = document.querySelector('#board').getBoundingClientRect();
    const start = card.getBoundingClientRect();
    let at = { clientX: start.x + 10, clientY: start.y + 10 };
    // The mouse is always the pointer 1, which the card can capture...
    window.send = (type) => card.dispatchEvent(new PointerEvent(type, { ...at, pointerId: 1, button: 0, bubbles: true }));
    send('pointerdown');
    at = { clientX: board.right - 20, clientY: start.y + 10 };
    send('pointermove');
}";

#[laravel::test]
async fn a_card_moves_to_a_column_out_of_view_and_back(app: Application) {
    let board = app.swap(Board::default());
    let page = app.visit("/").drag("Fix login", "@Done").assert_see_in("#state", "Saved").await;
    assert_eq!(board.column("Done"), ["Fix login"]);

    page.refresh().drag("Fix login", "@Ideas").assert_see_in("#state", "Saved").await;
    assert_eq!(board.column("Done"), Vec::<String>::new());
    assert_eq!(board.column("Ideas").len(), 3);
}

#[laravel::test]
async fn a_double_click_edits_a_card_and_a_click_selects_it(app: Application) {
    let board = app.swap(Board::default());

    app.visit("/")
        .click("Write docs")
        .assert_attribute_contains("#card-1", "class", "selected")
        .assert_not_present("[name=title]")
        .double_click("Write docs")
        .assert_focused("title")
        .fill("title", "Write the docs")
        .keys("title", "Enter")
        .assert_see_in("#state", "Saved")
        .double_click("Fix login")
        .fill("title", "Never mind")
        .keys("title", "Escape")
        .assert_see("Fix login")
        .assert_dont_see("Never mind")
        .await;

    assert_eq!(board.column("Ideas"), ["Write the docs", "Fix login", "Add search"]);
}
