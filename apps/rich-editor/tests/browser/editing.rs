//! Typing and formatting in a `contenteditable` element.

use crate::support::*;

#[laravel::test]
async fn writing_an_article(app: Application) {
    let article = article(&app, "");

    app.visit("/edit")
        .assert_value("#editor", "")
        .fill("#editor", "First")
        .keys("#editor", "Enter")
        .append("#editor", "Second")
        .assert_value("#editor", "First\n\nSecond")
        .assert_see_in("#words", "2 words")
        .assert_see_in("#state", "Unsaved changes")
        .press("Save")
        .assert_see_in("#state", "Saved")
        .click("Read")
        .assert_count("#article p", 2)
        .await;

    assert_eq!(article.body(), "First\nSecond");
}

/// A caret at the end of bold text writes bold text, as a person would see it.
#[laravel::test]
async fn appending_continues_the_formatting(app: Application) {
    let article = article(&app, "Some **bold**");

    app.visit("/edit").append("#editor", " words").press("Save").assert_see_in("#state", "Saved").await;

    assert_eq!(article.body(), "Some **bold words**");
}

#[laravel::test]
async fn the_toolbar_keeps_the_selection(app: Application) {
    let article = article(&app, "Make this bold");

    app.visit("/edit")
        .keys("#editor", "ControlOrMeta+a")
        .press("Bold")
        .assert_attribute("[data-command=bold]", "aria-pressed", "true")
        .press("Italic")
        .assert_focused("#editor")
        .press("Save")
        .assert_see_in("#state", "Saved")
        .await;

    let body = article.body();
    assert!(["_**Make this bold**_", "**_Make this bold_**"].contains(&body.as_str()), "{body}");
}

#[laravel::test]
async fn shortcuts_format_save_and_undo(app: Application) {
    let article = article(&app, "");

    app.visit("/edit")
        .fill("#editor", "Plain ")
        .keys("#editor", "ControlOrMeta+b")
        .assert_attribute("[data-command=bold]", "aria-pressed", "true")
        .type_in_slowly("#editor", "bold")
        .keys("#editor", ["ControlOrMeta+b", "!"])
        .assert_attribute("[data-command=bold]", "aria-pressed", "false")
        .keys("#editor", "ControlOrMeta+s")
        .assert_see_in("#state", "Saved")
        .await;
    assert_eq!(article.body(), "Plain **bold**!");
}

#[laravel::test]
async fn undo_restores_what_a_fill_replaced(app: Application) {
    article(&app, "Keep **me**");

    app.visit("/edit")
        .fill("#editor", "Oops")
        .assert_value("#editor", "Oops")
        .keys("#editor", "ControlOrMeta+z")
        .assert_value("#editor", "Keep me")
        .assert_see_in("#editor b", "me")
        .assert_see_in("#state", "Saved")
        .await;
}

/// A double click selects the word, which the next key replaces.
#[laravel::test]
async fn a_double_click_selects_a_word_to_format(app: Application) {
    let article = article(&app, "A **word**");

    app.visit("/edit")
        .double_click("#editor b")
        .assert_script("getSelection().toString().trim()", "word")
        .keys("#editor", "ControlOrMeta+i")
        .press("Save")
        .assert_see_in("#state", "Saved")
        .await;

    assert_eq!(article.body(), "A **_word_**");
}

#[laravel::test]
async fn emoji_accents_and_markup_stay_text(app: Application) {
    let article = article(&app, "");

    app.visit("/edit")
        .fill("#editor", "Olá 👩‍🚀 <b>not bold</b> & more")
        .assert_value("#editor", "Olá 👩‍🚀 <b>not bold</b> & more")
        .press("Save")
        .assert_see_in("#state", "Saved")
        .await;

    assert_eq!(article.body(), "Olá 👩‍🚀 <b>not bold</b> & more");
}

#[laravel::test]
async fn an_editor_that_is_the_body_of_a_frame(app: Application) {
    app.visit("/framed")
        .within_frame("#classic", |frame| {
            frame
                .assert_value("#body", "Framed")
                .append("#body", " text")
                .assert_value("#body", "Framed text")
                .fill("#body", "Replaced")
                .assert_value("#body", "Replaced")
        })
        .await;
}

#[laravel::test]
async fn an_editor_in_design_mode(app: Application) {
    app.visit("/framed")
        .within_frame("#design", |frame| {
            frame.append("#body", " text").assert_value("#body", "Designed text").fill("#body", "Replaced").assert_see("Replaced")
        })
        .await;
}
