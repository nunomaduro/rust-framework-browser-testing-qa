//! The page's HTML as the browser gives it back, and the text of an element as a script reads it.

use crate::support::*;

#[laravel::test]
async fn the_source_is_the_browsers_copy_of_the_page(app: Application) {
    let page = app
        .visit(INSTALL)
        .assert_source_has("<!DOCTYPE html><html lang=\"en\"><head>")
        .assert_source_missing("<!doctype html>")
        // Attributes without a value get an empty one.
        .assert_source_has("<details id=\"trouble-key\" open=\"\">")
        .assert_source_missing("<details id=\"trouble-key\" open>")
        .assert_source_in_has("@copy-config", "<span class=\"done\" hidden=\"\">Copied!</span>")
        .assert_source_in_has(
            "#version",
            "<option value=\"2.1\" data-href=\"/docs/2.1/install\" selected=\"\">v2.1</option>",
        )
        // Whitespace between tags stays as the server sent it.
        .assert_source_in_has("#os", "<pre>winget install Lantern.CLI</pre></div>\n")
        .assert_source_in_missing("#steps", "<li>Install the CLI</li><li>")
        .await;

    let content = page.content().await;
    assert!(
        content.starts_with("<!DOCTYPE html><html lang=\"en\"><head>\n    <meta charset=\"utf-8\">"),
        "{:?}",
        &content[..80]
    );
    assert!(
        content.ends_with("</body></html>"),
        "{:?}",
        &content[content.len() - 80..]
    );

    // The frame's page was sent without a body for its table or an end tag for its line.
    app.visit("/embed/rollout")
        .assert_source_has("<table id=\"days\"><tbody><tr><th>Day</th>")
        .assert_source_has("stroke=\"#0a5bd3\"></polyline></svg>")
        .assert_source_missing("/>")
        .navigate(CONTACT)
        .assert_source_in_has("#eu", "Lantern Labs GmbH<br>Torstraße 49<br>10119 Berlin")
        .await;
}

#[laravel::test]
#[ignore = "framework bug: the source leaves out the comments before and after the html element; see README"]
async fn the_source_keeps_the_comments_around_the_html_element(app: Application) {
    app.visit(UPGRADING)
        .assert_script(
            "[...document.childNodes].filter((node) => node.nodeType === Node.COMMENT_NODE).length",
            2,
        )
        .assert_source_has("<!-- No notes yet. -->")
        .assert_source_has("<!-- Lantern Docs, built from docs@4f9a2c1 -->")
        .assert_source_has("<!-- served by docs-web-2 -->")
        .await;
}

#[laravel::test]
async fn the_source_follows_what_scripts_and_steps_change(app: Application) {
    app.visit(INSTALL)
        .assert_source_in_missing(":is(footer)", "<p id=\"thanks\"")
        .press("Yes")
        .assert_source_in_has(
            ":is(footer)",
            "<p id=\"thanks\" role=\"status\">Thanks for telling us!</p>",
        )
        .assert_source_missing("<p id=\"helpful\">")
        // The template that the message came from is still there.
        .assert_source_in_has("#thanks-template", "Thanks for telling us!")
        .click("#tab-windows")
        .assert_source_has("<div role=\"tabpanel\" id=\"os-windows\" class=\"active\">")
        // What a field holds isn't in its markup.
        .fill("q", "kill switch")
        .assert_value("q", "kill switch")
        .assert_source_in_has(
            "#search",
            "<input id=\"q\" name=\"q\" type=\"search\" value=\"\" placeholder=\"Search\" list=\"suggestions\">",
        )
        .assert_source_in_missing("#search", "value=\"kill switch\"")
        .await;
}

#[laravel::test]
async fn a_shadow_root_is_seen_and_isnt_in_the_source(app: Application) {
    let page = app
        .visit(INSTALL)
        .assert_see_in("#meta", "Applies to v2.1 Stable release")
        .assert_source_in_has("#meta", "<release-badge channel=\"stable\"></release-badge>")
        .assert_source_in_missing("#meta", "Stable release")
        .assert_source_missing("<span part=\"label\">Stable release</span>")
        .await;

    assert_eq!(page.text("#meta").await, "Applies to v2.1  Print this page");
}

#[laravel::test]
async fn the_source_hides_the_mark_that_a_step_leaves(app: Application) {
    let page = app
        .visit(INSTALL)
        .press("Copy")
        .assert_see_in("@copy-config", "Copied!")
        .assert_source_missing("data-laravel-browser")
        .assert_source_in_missing("#config", "data-laravel-browser")
        .assert_source_in_has("#config", "<button type=\"button\" class=\"copy\" data-test=\"copy-config\"><span class=\"idle\" hidden=\"\">Copy</span>")
        .fill("q", "rollout")
        .assert_source_in_missing("#search", "data-laravel-browser")
        .await;

    assert!(!page.content().await.contains("data-laravel-browser"));
}

#[laravel::test]
#[ignore = "framework bug: a step leaves its data-laravel-browser mark on the element, for the page's scripts and selectors to find; see README"]
async fn a_step_leaves_no_mark_on_its_element(app: Application) {
    app.visit(INSTALL)
        .press("Copy")
        .assert_see_in("@copy-config", "Copied!")
        .assert_script(
            "document.querySelector('.copy').outerHTML.includes('data-laravel-browser')",
            false,
        )
        .assert_attribute_missing("@copy-config", "data-laravel-browser")
        .assert_not_present("[data-laravel-browser]")
        .await;
}

#[laravel::test]
async fn the_text_of_an_element_includes_what_it_hides_and_its_scripts(app: Application) {
    let page = app.visit(UPGRADING).await;

    assert_eq!(page.text("#warnings").await, "The upgrade failed. Restore your export.");
    assert_eq!(page.text("#summary-data").await, "{\"flags\": 12, \"segments\": 3}");
    assert_eq!(page.text("#notes").await, "  ");
    assert_eq!(page.text("#done").await, "ExportUpgradeRoll back");
    assert_eq!(page.text(".step").await, "Export");
    assert_eq!(page.text("#tip-only").await, "");

    let page = app.visit(DASHBOARDS).assert_dont_see("chart.fillStyle").await;
    let article = page.text("#body").await;
    assert!(article.contains("chart.fillStyle = '#0a5bd3';"), "{article:?}");
    assert!(article.contains("Your browser doesn't show frames."), "{article:?}");
    assert!(!article.contains("Day 4"), "{article:?}");
}
