//! Pages whose shape could break the page script: thousands of shadow roots, deep nesting, a huge
//! text node, a huge attribute, a wide table, frames in frames, and a subtree that keeps changing.

use crate::support::*;

#[laravel::test]
async fn text_and_selectors_reach_into_2_000_shadow_roots(app: Application) {
    let page = opened(&app).await;
    within(4000, "open 2,000 tiles", page.navigate("/services?tiles=2000")).await;

    within(1000, "assert_count the hosts", page.assert_count(":is(service-tile)", 2000)).await;
    within(1000, "assert_count in every shadow root", page.assert_count(".mute", 2000).assert_count("button:disabled", 2)).await;
    within(1500, "assert_see slotted text", page.assert_see("inventory-eu-2000")).await;
    within(1000, "assert_see text of a shadow root", page.assert_see("Restart instance 2000")).await;
    within(1000, "assert_see_in one tile", page.assert_see_in("#tile-1999", "33 errors in the last hour")).await;
    within(1000, "assert_dont_see", page.assert_dont_see("Restart instance 2001")).await;
}

#[laravel::test]
async fn buttons_in_2_000_shadow_roots_are_pressed(app: Application) {
    let page = app.visit("/services?tiles=2000").await;

    within(1200, "press by text in the last shadow root", page.press("Restart instance 2000")).await;
    page.assert_see_in("#restarted", "Restarted inventory-eu-2000").assert_attribute("#tile-2000", "restarts", "1").await;

    within(1000, "click by selector in a shadow root", page.click("[data-tile='1999']")).await;
    page.assert_see_in("#restarted", "Restarted billing-eu-1999").assert_attribute("#tile-1999", "restarts", "1").assert_attribute_missing("#tile-1998", "restarts").await;

    // The first tile is retired, so the first "Mute" that can be pressed is the second tile's, and then the third's.
    within(2000, "press the first usable Mute of 2,000", page.press("Mute").press("Mute")).await;
    page.assert_see_in("#muted", "2 muted").assert_present("#tile-2[muted]").assert_present("#tile-3[muted]").assert_not_present("#tile-1[muted]").assert_not_present("#tile-4[muted]").await;
}

async fn spans_are_read(app: Application, depth: u32, budget: u128) {
    let page = app.visit(format!("/incidents/2/spans?depth={depth}")).await;
    let deepest = format!("[data-level='{depth}']");

    page.assert_count(".span", depth as usize).assert_script(&format!("document.querySelector(\"{deepest}\").parentElement.dataset.level"), (depth - 1).to_string()).await;
    within(budget, &format!("assert_see {depth} deep"), page.assert_see(&format!("span {depth} in"))).await;
    within(budget, &format!("assert_see_in {depth} deep"), page.assert_see_in(&deepest, &format!("span {depth} in")).assert_dont_see_in(&deepest, &format!("span {} in", depth - 1))).await;
    within(budget, &format!("assert_dont_see {depth} deep"), page.assert_dont_see("connection pool")).await;
    within(budget, &format!("press {depth} deep"), page.press("Show root cause")).await;
    page.assert_see(&format!("Root cause: the connection pool of span {depth} was exhausted.")).await;

    let text = page.text("[data-level='2']").await;
    assert!(text.starts_with("span 2 in search") && text.ends_with("Show root cause"), "the text is {} bytes", text.len());
}

cases!(spans_are_read {
    spans_nested_375_deep_are_read_and_pressed: (375, 1000),
    spans_nested_750_deep_are_read_and_pressed: (750, 1000),
    spans_nested_1_500_deep_are_read_and_pressed: (1500, 2500),
});

/// The browser never lays out a hidden tree, so only the page script walks its levels.
async fn collapsed_spans_are_searched(app: Application, depth: u32, budget: u128) {
    let page = app.visit(format!("/incidents/2/spans?depth={depth}&collapsed=true")).await;

    within(budget, &format!("assert_dont_see_in {depth} collapsed levels"), page.assert_dont_see_in("#spans", &format!("span {} in", depth + 1))).await;
    within(budget, &format!("assert_button_enabled by text beside {depth} collapsed levels"), page.assert_button_enabled("Expand spans")).await;
    page.assert_missing("#spans").assert_dont_see(&format!("span {depth} in")).assert_count(".span", depth as usize).await;
    let text = page.text(&format!("[data-level='{}']", depth - 1)).await;
    assert!(text.starts_with(&format!("span {} in ", depth - 1)) && text.ends_with("Show root cause"), "the text is {text}");
}

cases!(collapsed_spans_are_searched {
    collapsed_spans_1_500_deep_are_searched: (1500, 1600),
    collapsed_spans_3_000_deep_are_searched: (3000, 6000),
});

#[laravel::test]
#[ignore = "framework bug: a lookup by text overflows the stack when a hidden tree is 12,000 levels deep; see README"]
async fn a_button_is_found_by_its_text_beside_collapsed_spans_12_000_deep(app: Application) {
    let page = app.visit("/incidents/2/spans?depth=12000&collapsed=true").await;

    page.assert_count(".span", 12000).assert_button_enabled("Expand spans").await;
}

#[laravel::test]
async fn a_text_node_of_5_mb_is_searched_and_read(app: Application) {
    let page = opened(&app).await;
    within(8000, "open a trace of 5 MB", page.navigate("/incidents/1/trace?kb=5120")).await;

    let (nodes, length): (u32, usize) = page.script("[document.getElementById('trace').childNodes.length, document.getElementById('trace').firstChild.length]").await;
    assert_eq!(nodes, 1);
    assert!(length >= 5 * 1024 * 1024, "the text node holds {length} characters");

    within(1500, "assert_see the end of 5 MB", page.assert_see("caused by: connection reset by peer (os error 104) below frame")).await;
    within(1000, "assert_see_in 5 MB", page.assert_see_in("#trace", "#000001 at payments::handle_request (src/handlers/payments.rs:11)")).await;
    within(1000, "assert_dont_see in 5 MB", page.assert_dont_see("os error 105")).await;

    let text = within(1000, "text of 5 MB", page.text("#trace")).await;
    assert_eq!(text.len(), length);
    assert!(text.starts_with("#000001 at payments::handle_request"));
    let frames = text.lines().count() - 1;
    assert!(text.ends_with(&format!("\ncaused by: connection reset by peer (os error 104) below frame {frames}")));
    page.assert_see_in("#frames", &format!("{frames} frames")).await;
}

#[laravel::test]
async fn an_attribute_of_1_mb_is_read_and_compared(app: Application) {
    let page = app.visit("/incidents/1/trace?link_kb=1024").await;

    let href = within(1000, "attribute of 1 MB", page.attribute("#excerpt", "href")).await.expect("the link has an `href`");
    assert!(href.len() >= 1024 * 1024, "the attribute holds {} bytes", href.len());
    assert!(href.starts_with("data:text/plain,frame-000001%0Aframe-000002%0A") && href.ends_with("%0Aend-of-excerpt"));

    within(1000, "assert_attribute_contains in 1 MB", page.assert_attribute_contains("#excerpt", "href", "%0Aend-of-excerpt").assert_attribute_doesnt_contain("#excerpt", "href", "frame-999999")).await;
    within(1000, "assert_attribute with 1 MB", page.assert_attribute("#excerpt", "href", &href)).await;
    // The step before this one marks the button, and the page's source must not show the mark.
    within(1000, "press beside 1 MB", page.press("Wrap lines").assert_aria_attribute("#wrap", "pressed", "true")).await;
    within(1000, "assert_source_has 1 MB", page.assert_source_has(&href).assert_source_missing("data-laravel-browser")).await;
}

#[laravel::test]
async fn a_cell_in_the_last_of_300_columns_is_clicked(app: Application) {
    let page = app.visit("/incidents/3/metrics?columns=300").await;

    page.assert_count("#metrics thead th", 301).assert_count("#metrics td", 3600).assert_see_in("#metrics thead", "13:59").await;
    within(1000, "click 300 columns to the right", page.click("[data-service='scheduler'] [data-minute='299']")).await;
    page.assert_see_in("#pinned", "Pinned scheduler at minute 299: 24 errors").await;
    let scrolled: f64 = page.script("scrollX").await;
    assert!(scrolled > 10_000.0, "the page scrolled to {scrolled}");

    within(1000, "click back at the left", page.click("[data-service='checkout'] [data-minute='0']")).await;
    page.assert_see_in("#pinned", "Pinned checkout at minute 0: 0 errors").assert_count("#metrics td[aria-selected]", 1).await;
}

#[laravel::test]
async fn steps_reach_a_button_five_frames_deep(app: Application) {
    let page = app.visit("/incidents/7/chain?depth=5").await;

    let steps = page.assert_see("INC-0007: Card payments declined").assert_dont_see("No known cause.").within_frame("#cause", |frame| {
        frame.assert_see("INC-0008").within_frame("#cause", |frame| {
            frame.assert_see("INC-0009").within_frame("#cause", |frame| {
                frame.assert_see("INC-0010").within_frame("#cause", |frame| {
                    frame.assert_see("INC-0011").assert_dont_see("INC-0010").within_frame("#cause", |frame| {
                        frame
                            .assert_see("INC-0012")
                            .assert_see("No known cause.")
                            .assert_missing("#cause")
                            .press("Mark as root cause")
                            .assert_see_in("#state", "Marked as the root cause.")
                    })
                })
            })
        })
    });
    within(1000, "five frames deep", steps).await;

    page.assert_see_in("#root-cause", "Root cause: INC-0012").assert_dont_see("Marked as the root cause.").await;
}

/// The tail redraws its status, button and all, for each of the 50 entries that arrive in a second.
async fn the_tail_is_read(app: Application, rows: u32, budget: u128) {
    let page = app.visit(logs(rows)).await;
    let tenth = rows + 10;

    within(budget, &format!("follow the tail of {rows} rows"), page.press("Follow tail").assert_see_in("#tail-status", "Following")).await;
    // At 20,000 rows, one scan of the whole page takes a busy machine a third of the 5-second wait, so
    // the largest table reads only the row.
    if rows < 20000 {
        within(budget, &format!("assert_see a row the tail adds to {rows}"), page.assert_see(&format!("Inspect {tenth}"))).await;
    }
    within(budget, &format!("assert_see_in a row the tail adds to {rows}"), page.assert_see_in(&row(tenth), &entry(tenth).message).assert_visible(&row(tenth))).await;
    let status = page.assert_count("#tail-status button", 1).assert_visible("#pause").assert_button_enabled("Pause tail").assert_see_in("#tail-status span", "new").assert_dont_see_in("#tail-status", "Paused");
    within(budget, &format!("assertions on the redrawn status beside {rows} rows"), status).await;

    // One script reads everything, since the next entry is 20 milliseconds away.
    let (status, tailed, total): (String, u32, u32) = page.script("[document.querySelector('#tail-status span').textContent, document.querySelectorAll('tr[data-tailed]').length, document.getElementById('log').tBodies[0].rows.length]").await;
    assert_eq!(status, format!("Following · {tailed} new"));
    assert_eq!(total, rows + tailed);
    assert!(tailed >= 10, "the tail added {tailed} rows");
}

cases!(the_tail_is_read {
    a_tail_that_redraws_50_times_a_second_is_read_after_1_000_rows: (1000, 1500),
    a_tail_that_redraws_50_times_a_second_is_read_after_5_000_rows: (5000, 4000),
    a_tail_that_redraws_50_times_a_second_is_read_after_20_000_rows: (20000, 16000),
});

/// Pause the tail with its button, which the page replaces every 20 milliseconds.
async fn the_tail_is_paused(app: Application, rows: u32) {
    let load = app.swap(Load::default());
    let page = app.visit(logs(rows)).press("Follow tail").assert_present(&row(rows + 5)).await;

    let (_, took) = timed(page.press("Pause tail").assert_see_in("#tail-status", "Paused")).await;
    eprintln!("TIMING press a button that's redrawn 50 times a second beside {rows} rows: {took} ms");

    let (status, tailed, total): (String, u32, u32) = page.script("[document.querySelector('#tail-status span').textContent, document.querySelectorAll('tr[data-tailed]').length, document.getElementById('log').tBodies[0].rows.length]").await;
    assert_eq!(status, format!("Paused · {tailed} new"));
    assert_eq!(total, rows + tailed);
    page.assert_button_enabled("Follow tail").assert_visible("#resume").assert_missing("#pause").await;
    assert_eq!(load.tails.total(), 1);
}

#[laravel::test]
async fn a_button_redrawn_50_times_a_second_is_pressed_beside_20_rows(app: Application) {
    the_tail_is_paused(app, 20).await;
}

#[laravel::test]
#[ignore = "framework bug: a click on an element that the page re-renders fails once the page is big; see README"]
async fn a_button_redrawn_50_times_a_second_is_pressed_beside_20_000_rows(app: Application) {
    the_tail_is_paused(app, 20000).await;
}

/// A timer replaces the button every `every` milliseconds, as a framework that re-renders a component does.
async fn a_replaced_button_is_clicked(app: Application, rows: u32, every: u32) {
    let page = app.visit(logs(rows)).await;
    page.execute(&format!(
        "const tools = document.createElement('p'); document.querySelector('h1').after(tools); window.refreshes = 0; setInterval(() => {{ tools.innerHTML = '<button type=\"button\" id=\"refresh\" onclick=\"window.refreshes++\">Refresh</button>'; }}, {every})"
    ))
    .await;

    let (_, took) = timed(page.click("#refresh")).await;
    eprintln!("TIMING click a button replaced every {every} ms beside {rows} rows: {took} ms");

    page.assert_script("window.refreshes", 1).await;
}

#[laravel::test]
async fn a_button_replaced_every_50_ms_is_clicked_beside_1_000_rows(app: Application) {
    a_replaced_button_is_clicked(app, 1000, 50).await;
}

#[laravel::test]
#[ignore = "framework bug: a click on an element that the page re-renders fails once the page is big; see README"]
async fn a_button_replaced_every_50_ms_is_clicked_beside_20_000_rows(app: Application) {
    a_replaced_button_is_clicked(app, 20000, 50).await;
}

#[laravel::test]
async fn text_that_overflows_a_box_without_width_is_not_seen(app: Application) {
    let page = app.visit("/incidents/2/spans?depth=100").await;

    // In a column of 100 pixels, the indentation leaves the deepest spans no width, and their names overflow.
    page.assert_see("span 100 in").execute("document.getElementById('spans').style.width = '100px'").await;
    let (width, text_width, on_top): (f64, f64, bool) = page
        .script(
            "(() => {
                const name = document.querySelector(\"[data-level='100'] > .name\");
                name.scrollIntoView({ block: 'center' });
                const range = document.createRange();
                range.selectNodeContents(name);
                const text = range.getBoundingClientRect();
                return [name.getBoundingClientRect().width, text.width, document.elementFromPoint(text.x + text.width / 2, text.y + text.height / 2) === name];
            })()",
        )
        .await;
    assert_eq!(width, 0.0);
    assert!(text_width > 50.0 && on_top, "the text is {text_width} pixels wide, and on top: {on_top}");

    page.assert_dont_see("span 100 in").assert_missing("[data-level='100'] > .name").assert_see("span 40 in").await;
}
