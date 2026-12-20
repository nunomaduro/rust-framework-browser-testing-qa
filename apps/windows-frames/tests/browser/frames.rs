//! Iframes of the same origin, another origin, inline content, and a sandbox. Steps and assertions
//! see only the top document. `within_frame` reaches inside a frame of the same origin, and a frame
//! of another origin is checked only through the messages it sends.

use crate::support::*;

#[laravel::test]
async fn assertions_dont_see_into_frames(app: Application) {
    app.visit("/frames")
        .await
        .assert_see("Text in the parent page.")
        .assert_see_in("#messages", "same (127.0.0.1): ready")
        .assert_dont_see("Widget same")
        .assert_dont_see("Text inside the inline frame.")
        .assert_not_present("#send-note")
        .await;
}

async fn ready(app: Application, line: &str) {
    app.visit("/frames")
        .await
        .assert_see_in("#messages", line)
        .await;
}

cases!(ready {
    the_same_origin_widget_says_ready: ("same (127.0.0.1): ready"),
    the_other_origin_widget_says_ready: ("other (localhost): ready"),
});

/// A frame's script runs while the frame parses, before its `load` event, so a message it posted
/// would already be in the list once the frame has loaded.
async fn silent(app: Application, name: &str) {
    app.visit("/frames")
        .await
        .assert_data_attribute(&format!("#{name}"), "loaded", "yes")
        .assert_dont_see_in("#messages", name)
        .await;
}

cases!(silent {
    a_frame_refused_by_x_frame_options_never_loads: ("locked"),
    a_sandboxed_frame_runs_no_script: ("sandboxed"),
});

#[laravel::test]
async fn ping_gets_a_pong_from_both_origins(app: Application) {
    app.visit("/frames")
        .await
        .assert_see_in("#messages", "other (localhost): ready")
        .click("Ping the widgets")
        .assert_see_in("#messages", "same (127.0.0.1): pong")
        .assert_see_in("#messages", "other (localhost): pong")
        .assert_count("#messages li", 4)
        .await;
}

#[laravel::test]
async fn two_pings_get_two_pongs_each(app: Application) {
    app.visit("/frames")
        .await
        .assert_see_in("#messages", "other (localhost): ready")
        .click("Ping the widgets")
        .click("Ping the widgets")
        .assert_count("#messages li", 6)
        .await;
}

#[laravel::test]
async fn a_same_origin_frame_reads_through_its_document(app: Application) {
    app.visit("/frames")
        .await
        .assert_see_in("#messages", "same (127.0.0.1): ready")
        .assert_script("document.getElementById('same').contentDocument.getElementById('widget-name').textContent", "Widget same")
        .await;
}

#[laravel::test]
async fn another_origins_frame_has_no_document_to_read(app: Application) {
    app.visit("/frames")
        .await
        .assert_see_in("#messages", "other (localhost): ready")
        .assert_script("document.getElementById('other').contentDocument", serde_json::Value::Null)
        .assert_script("(() => { try { return document.getElementById('other').contentWindow.document; } catch (error) { return error.name; } })()", "SecurityError")
        .await;
}

async fn note(app: Application, text: &str) {
    app.visit("/frames")
        .await
        .within_frame("#same", |frame| {
            frame.fill("note", text).click("Send the note")
        })
        .assert_see_in("#messages", &format!("same (127.0.0.1): note {text}"))
        .await;
}

cases!(note {
    a_note_from_the_same_origin_frame_reaches_the_parent: ("hello"),
    an_accented_note_reaches_the_parent: ("déjà vu"),
    markup_in_a_note_stays_text: ("<i>hi</i>"),
    an_emoji_note_reaches_the_parent: ("🎉 done"),
    a_long_note_reaches_the_parent: (&"note ".repeat(40).trim_end().to_owned()),
    a_quoted_note_reaches_the_parent: ("say \"cheese\""),
});

#[laravel::test]
async fn markup_from_a_frame_doesnt_become_elements(app: Application) {
    app.visit("/frames")
        .await
        .within_frame("#same", |frame| {
            frame.fill("note", "<i>hi</i>").click("Send the note")
        })
        .assert_see_in("#messages", "<i>hi</i>")
        .assert_not_present("#messages i")
        .await;
}

#[laravel::test]
async fn a_frame_that_grows_is_resized_by_the_parent(app: Application) {
    app.visit("/frames")
        .await
        .within_frame("#same", |frame| {
            frame
                .assert_missing("#extra")
                .click("Grow")
                .assert_visible("#extra")
        })
        .assert_present("#same[data-fitted]")
        .assert_script(
            "Number(document.getElementById('same').dataset.fitted) > 300",
            true,
        )
        .assert_script(
            "document.getElementById('same').getBoundingClientRect().height > 300",
            true,
        )
        .await;
}

#[laravel::test]
async fn an_inline_frame_shares_the_parents_origin(app: Application) {
    app.visit("/frames")
        .await
        .within_frame("#inline", |frame| {
            frame
                .assert_see_in("#inline-text", "Text inside the inline frame.")
                .press("Inline button")
                .assert_see("Clicked inside")
                .assert_script("location.href", "about:srcdoc")
        })
        .assert_dont_see("Clicked inside")
        .await;
}

#[laravel::test]
async fn a_sandboxed_frame_is_an_opaque_origin(app: Application) {
    app.visit("/frames")
        .await
        .assert_attribute("#sandboxed", "sandbox", "")
        .assert_script(
            "document.getElementById('sandboxed').contentDocument",
            serde_json::Value::Null,
        )
        .await;
}

async fn frame_attribute(app: Application, frame: &str, title: &str) {
    app.visit("/frames")
        .await
        .assert_attribute(frame, "title", title)
        .assert_visible(frame)
        .await;
}

cases!(frame_attribute {
    the_same_origin_frame_has_a_title: ("#same", "Same-origin widget"),
    the_other_origin_frame_has_a_title: ("#other", "Other-origin widget"),
    the_refused_frame_has_a_title: ("#locked", "Refused widget"),
    the_inline_frame_has_a_title: ("#inline", "Inline frame"),
    the_sandboxed_frame_has_a_title: ("#sandboxed", "Sandboxed widget"),
});

async fn frame_header(app: Application, path: &str, expected: serde_json::Value) {
    app.visit("/frames")
        .await
        .assert_script(
            &format!("fetch({path:?}).then((response) => response.headers.get('x-frame-options'))"),
            expected,
        )
        .await;
}

cases!(frame_header {
    the_widget_may_be_framed_anywhere: ("/widget", serde_json::Value::Null),
    the_locked_widget_only_by_its_own_origin: ("/widget/locked", serde_json::json!("SAMEORIGIN")),
    the_frames_page_only_by_its_own_origin: ("/frames", serde_json::json!("SAMEORIGIN")),
    the_home_page_only_by_its_own_origin: ("/", serde_json::json!("SAMEORIGIN")),
});

#[laravel::test]
async fn the_widget_on_its_own_is_fully_reachable(app: Application) {
    app.visit("/widget?name=top")
        .await
        .assert_see("Widget top")
        .fill("note", "typed by the test")
        .assert_value("note", "typed by the test")
        .click("Grow")
        .assert_visible("#extra")
        .await;
}

#[laravel::test]
async fn the_other_origin_is_the_same_server(app: Application) {
    let page = app.visit("/frames").await;
    let other = page
        .attribute("#other", "src")
        .await
        .expect("the frame has a source");
    page.navigate(&other)
        .assert_host_is("localhost")
        .assert_see("Widget other")
        .await;
}

#[laravel::test]
async fn the_frames_page_links_from_home(app: Application) {
    app.visit("/")
        .await
        .click("Frames")
        .assert_path_is("/frames")
        .assert_title("Frames")
        .await;
}

async fn frame_source(app: Application, frame: &str, path: &str) {
    let page = app.visit("/frames").await;
    let src = page
        .attribute(frame, "src")
        .await
        .expect("the frame has a source");

    assert!(src.ends_with(path), "{src}");
}

cases!(frame_source {
    the_same_frame_loads_the_widget: ("#same", "/widget?name=same"),
    the_other_frame_loads_the_widget: ("#other", "/widget?name=other"),
    the_locked_frame_loads_the_locked_widget: ("#locked", "/widget/locked?name=locked"),
    the_sandboxed_frame_loads_the_widget: ("#sandboxed", "/widget?name=sandboxed"),
});

#[laravel::test]
async fn the_other_frame_points_at_localhost(app: Application) {
    app.visit("/frames")
        .await
        .assert_attribute_contains("#other", "src", "http://localhost:")
        .assert_attribute_contains("#locked", "src", "http://localhost:")
        .await;
}

#[laravel::test]
async fn a_frames_input_holds_what_the_test_types(app: Application) {
    app.visit("/frames")
        .await
        .within_frame("#same", |frame| {
            frame
                .type_slowly("note", "typed")
                .assert_value("note", "typed")
        })
        .assert_script(
            "document.getElementById('same').contentDocument.getElementById('note').value",
            "typed",
        )
        .assert_dont_see_in("#messages", "note typed")
        .await;
}

#[laravel::test]
async fn steps_inside_a_frame_see_its_page_only(app: Application) {
    app.visit("/frames")
        .await
        .within_frame("#same", |frame| {
            frame
                .assert_see("Widget same")
                .assert_dont_see("Text in the parent page.")
                .assert_path_is("/widget")
                .assert_query_string_has("name", "same")
                .assert_title("Widget")
        })
        .assert_title("Frames")
        .assert_path_is("/frames")
        .await;
}

#[laravel::test]
async fn the_test_goes_from_one_frame_to_another(app: Application) {
    app.visit("/frames")
        .await
        .within_frame("#same", |frame| {
            frame.fill("note", "first").click("Send the note")
        })
        .within_frame("#inline", |frame| {
            frame.press("Inline button").assert_see("Clicked inside")
        })
        .within_frame("#same", |frame| frame.assert_value("note", "first"))
        .assert_see_in("#messages", "same (127.0.0.1): note first")
        .await;
}

#[laravel::test]
#[should_panic(expected = "the frame `#other` shows a page of another origin")]
async fn another_origins_frame_is_out_of_reach(app: Application) {
    app.visit("/frames")
        .await
        .within_frame("#other", |frame| frame.assert_see("Widget other"))
        .await;
}

#[laravel::test]
#[should_panic(expected = "the frame `#sandboxed` shows a page of another origin, or is sandboxed")]
async fn a_sandboxed_frame_is_out_of_reach(app: Application) {
    app.visit("/frames")
        .await
        .within_frame("#sandboxed", |frame| frame.assert_see("Widget sandboxed"))
        .await;
}

#[laravel::test]
async fn a_frame_knows_its_parent(app: Application) {
    app.visit("/frames")
        .await
        .assert_see_in("#messages", "same (127.0.0.1): ready")
        .assert_script(
            "document.getElementById('same').contentWindow.parent === window",
            true,
        )
        .assert_script(
            "document.getElementById('same').contentWindow.location.pathname",
            "/widget",
        )
        .assert_script("window.frames.length", 5)
        .await;
}

#[laravel::test]
async fn notes_arrive_in_the_order_sent(app: Application) {
    app.visit("/frames")
        .await
        .assert_see_in("#messages", "other (localhost): ready")
        .within_frame("#same", |frame| {
            frame
                .fill("note", "one")
                .click("Send the note")
                .fill("note", "two")
                .click("Send the note")
                .fill("note", "three")
                .click("Send the note")
        })
        .assert_see_in("#messages li:nth-child(5)", "note three")
        .assert_see_in("#messages li:nth-child(3)", "note one")
        .await;
}

#[laravel::test]
async fn the_parent_page_works_beside_its_frames(app: Application) {
    app.visit("/frames")
        .await
        .assert_see_in("#parent-text", "Text in the parent page.")
        .assert_button_enabled("Ping the widgets")
        .assert_title("Frames")
        .assert_no_javascript_errors()
        .await;
}

#[laravel::test]
async fn the_locked_widget_shows_on_its_own_origin(app: Application) {
    app.visit("/widget/locked?name=alone")
        .await
        .assert_see("Widget alone")
        .await;
}
