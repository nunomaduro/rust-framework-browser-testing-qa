use crate::support::*;

#[laravel::test]
async fn the_board_starts_with_every_card_to_do(app: Application) {
    app.visit("/board")
        .await
        .assert_count("#todo .card", 3)
        .assert_count("#doing .card", 0)
        .assert_count("#done .card", 0)
        .assert_see("0 moves")
        .await;
}

/// Dragging a card onto a column moves it there.
async fn drags(app: Application, card: &str, column: &str) {
    app.visit("/board")
        .await
        .drag(&format!("#card-{}", card.to_lowercase()), &format!("#{column}"))
        .assert_see_in(&format!("#{column}"), card)
        .assert_dont_see_in("#todo", card)
        .assert_see("1 moves")
        .assert_see_in("#last-move", &format!("{card} moved to {column}"))
        .await;
}

cases!(drags {
    dragging_design_to_doing: ("Design", "doing"),
    dragging_build_to_doing: ("Build", "doing"),
    dragging_test_to_done: ("Test", "done"),
});

#[laravel::test]
async fn dragging_by_text_and_test_id(app: Application) {
    app.visit("/board")
        .await
        .drag("Design", "@column-done")
        .assert_see_in("#done", "Design")
        .await;
}

#[laravel::test]
async fn a_card_moves_across_the_whole_board(app: Application) {
    app.visit("/board")
        .await
        .drag("#card-build", "#doing")
        .assert_see_in("#doing", "Build")
        .drag("#card-build", "#done")
        .assert_see_in("#done", "Build")
        .assert_dont_see_in("#doing", "Build")
        .assert_see("2 moves")
        .await;
}

#[laravel::test]
async fn every_card_moves_to_done(app: Application) {
    app.visit("/board")
        .await
        .drag("#card-design", "#done")
        .drag("#card-build", "#done")
        .drag("#card-test", "#done")
        .assert_count("#done .card", 3)
        .assert_count("#todo .card", 0)
        .assert_see("3 moves")
        .await;
}

#[laravel::test]
async fn dropping_on_its_own_column_is_not_a_move(app: Application) {
    app.visit("/board")
        .await
        .drag("#card-design", "#todo")
        .assert_see("0 moves")
        .assert_count("#todo .card", 3)
        .await;
}
