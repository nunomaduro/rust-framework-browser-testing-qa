//! Elements that show something other than their text: figures with fallbacks, frames, images,
//! form controls, and content that a style sheet generates.

use crate::support::*;

#[laravel::test]
#[ignore = "framework bug: the fallback text of a canvas, video, audio, frame, object, meter, or progress bar counts as visible; see README"]
async fn fallback_text_isnt_seen_while_its_figure_shows(app: Application) {
    app.visit(DASHBOARDS)
        .assert_script(
            "document.getElementById('report-preview').contentDocument !== null",
            true,
        )
        .assert_dont_see("Rollout by day: 5%, 25%, 50%, 100%.")
        .assert_dont_see("Your browser doesn't show frames.")
        .assert_dont_see("72% of your quota")
        .assert_dont_see("40% rolled out")
        .assert_dont_see("Your browser can't play this video.")
        .assert_dont_see("Your browser can't play this recording.")
        .assert_dont_see("The weekly report can't be shown here.")
        .await;
}

#[laravel::test]
async fn a_fallback_is_seen_where_the_browser_shows_it(app: Application) {
    app.visit(DASHBOARDS)
        // Nothing can show this type of object, so the browser shows what's inside it.
        .assert_see_in("#invoice", "The invoice preview needs the Lantern viewer.")
        // A fallback that's an element of its own has no box inside a video that plays.
        .assert_present("#transcript-player p")
        .assert_dont_see("Read the transcript instead.")
        .assert_see_in("#throughput", "9k req/s")
        .assert_dont_see("Throughput at the launch")
        .assert_dont_see("A line that rises from two thousand")
        .await;
}

#[laravel::test]
async fn the_page_in_a_frame_is_seen_only_from_inside_it(app: Application) {
    app.visit(DASHBOARDS)
        .assert_dont_see("Day 4")
        .within_frame("#rollout-frame", |frame| {
            frame.assert_see_in("#days", "Day 4").assert_dont_see("Rollout chart")
        })
        .assert_see("Rollout chart")
        .await;
}

#[laravel::test]
async fn text_from_an_attribute_or_a_style_sheet_isnt_seen(app: Application) {
    app.visit(DASHBOARDS)
        .assert_script("[screenshot.naturalWidth > 0, document.getElementById('audit-log').complete && document.getElementById('audit-log').naturalWidth]", (true, 0))
        .assert_dont_see("The dashboard, with three flags")
        // The browser shows this text in place of the image that didn't load.
        .assert_dont_see("The audit log, newest first")
        .assert_attribute("#audit-log", "alt", "The audit log, newest first")
        .navigate(WRITING)
        .assert_script("getComputedStyle(document.getElementById('tip'), '::before').content", "\"Tip: \"")
        .assert_see_in("#tip", "Keep a flag's name short.")
        .assert_dont_see("Tip: Keep a flag's name short.")
        // The numbers of a list and the marks of a quotation are generated too.
        .assert_see_in("#order", "Draft")
        .assert_dont_see("1. Draft")
        .assert_see_in("#quotation", "the marks: ship it on Friday.")
        .assert_dont_see("“ship it on Friday”")
        .assert_dont_see("Service level agreement")
        .await;
}

#[laravel::test]
async fn a_field_shows_its_label_and_not_what_it_holds(app: Application) {
    app.visit(CONTACT)
        .assert_see_in("#message-form", "Topic")
        // The select is closed and shows "Report an outage".
        .assert_selected("topic", "outage")
        .assert_dont_see("Report an outage")
        .assert_dont_see("Billing question")
        .select("topic", "Something else")
        .assert_selected("topic", "other")
        .assert_dont_see("Something else")
        // A list box shows all its options.
        .assert_see_in("#message-form", "This week")
        .assert_see_in("#urgency", "Right now")
        .assert_value("reply_to", "you@company.example")
        .assert_dont_see("you@company.example")
        .assert_see_in("#message-form", "Send message")
        .assert_see_in("#search", "Search")
        .await;
}

#[laravel::test]
#[ignore = "framework bug: a text area counts as showing its first text, whatever it holds now; see README"]
async fn a_text_area_doesnt_show_text_that_was_replaced(app: Application) {
    app.visit(CONTACT)
        .fill("message", "The API answers 500")
        .assert_value("message", "The API answers 500")
        .assert_dont_see("Hello, I need help with")
        .await;
}

#[laravel::test]
async fn text_that_overflows_an_element_without_a_size_isnt_seen(app: Application) {
    app.visit(DASHBOARDS)
        .assert_script(
            "(() => { const marker = document.getElementById('marker'), text = document.createRange(); text.selectNodeContents(marker); return [marker.offsetWidth, marker.offsetHeight, text.getBoundingClientRect().width > 40, getComputedStyle(marker).overflow]; })()",
            (0, 0, true, "visible"),
        )
        .assert_present("#marker")
        .assert_missing("#marker")
        .assert_dont_see("Launch day")
        .await;
}
