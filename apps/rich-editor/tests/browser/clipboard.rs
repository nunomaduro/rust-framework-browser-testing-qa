//! Copy buttons, and paste with and without formatting.

use crate::support::*;

#[laravel::test]
async fn a_copied_article_pastes_as_text(app: Application) {
    let article = app.swap(Article::new("Copy **this**"));

    app.visit("/")
        .press("Copy text")
        .assert_see("Copied!")
        .assert_script("navigator.clipboard.readText()", "Copy this")
        .click("Edit")
        .clear("#editor")
        .keys("#editor", "ControlOrMeta+v")
        .assert_value("#editor", "Copy this")
        .press("Save")
        .assert_see_in("#state", "Saved")
        .await;

    assert_eq!(article.body(), "Copy this");
}

#[laravel::test]
async fn a_copy_with_formatting_keeps_it(app: Application) {
    let article = app.swap(Article::new("Copy **this**\nand _that_"));

    app.visit("/")
        .press("Copy with formatting")
        .assert_see("Copied!")
        .click("Edit")
        .clear("#editor")
        .keys("#editor", "ControlOrMeta+v")
        .assert_see("Pasted with formatting")
        .press("Save")
        .assert_see_in("#state", "Saved")
        .await;

    assert_eq!(article.body(), "Copy **this**\nand _that_");
}

#[laravel::test]
async fn cut_and_paste_moves_the_text(app: Application) {
    app.swap(Article::new("Move **me**"));

    app.visit("/edit")
        .keys("#editor", ["ControlOrMeta+a", "ControlOrMeta+x"])
        .assert_value("#editor", "")
        .keys("#editor", ["ControlOrMeta+v", "ControlOrMeta+v"])
        .assert_value("#editor", "Move meMove me")
        .await;
}

/// Markup from another page can't bring a script or a style along.
#[laravel::test]
async fn pasted_markup_loses_what_the_editor_doesnt_know(app: Application) {
    let article = app.swap(Article::new(""));
    let copy = r#"navigator.clipboard.write([new ClipboardItem({ 'text/html': new Blob(
        ['<h1 style="color: red">Big <b>news</b></h1><img src=x onerror="window.hacked = true">'], { type: 'text/html' }) })])"#;

    app.visit("/edit")
        .execute(copy)
        .keys("#editor", "ControlOrMeta+v")
        .assert_see("Pasted with formatting")
        .assert_not_present("#editor img, #editor h1")
        .assert_script("window.hacked === undefined", true)
        .press("Save")
        .assert_see_in("#state", "Saved")
        .await;

    assert_eq!(article.body(), "Big **news**");
}
