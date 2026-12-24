//! Pages that keep the browser busy, and requests that keep the proxy busy.

use crate::support::*;

#[laravel::test]
async fn steps_wait_for_a_main_thread_that_is_blocked_for_3_seconds(app: Application) {
    let page = app.visit("/diagnostics?block=3000").await;

    // The script returns before the page starts to compute, so the steps after it find the page busy.
    let started = Instant::now();
    page.execute("document.getElementById('recompute').click()")
        .fill("note", "typed while the page was busy")
        .assert_value("note", "typed while the page was busy")
        .assert_see_in("#percentiles", "Percentiles recomputed in 3,000 ms")
        .await;
    let took = started.elapsed().as_millis();

    eprintln!("TIMING steps behind a block of 3 seconds: {took} ms");
    assert!((3000..=12000).contains(&took), "the steps took {took} ms");
}

#[laravel::test]
async fn a_press_that_blocks_the_page_for_3_seconds_waits_for_it(app: Application) {
    let page = app.visit("/diagnostics?block=3000").await;

    let (_, took) = timed(page.press("Recompute percentiles").assert_see_in("#percentiles", "Percentiles recomputed in 3,000 ms")).await;

    eprintln!("TIMING a press that blocks for 3 seconds: {took} ms");
    assert!((3000..=12000).contains(&took), "the press took {took} ms");
}

#[laravel::test]
async fn steps_run_among_10_000_timers(app: Application) {
    let page = app.visit("/diagnostics?timers=10000").await;

    let steps = page
        .press("Replay schedule")
        .fill("note", "typed among timers")
        .assert_value("note", "typed among timers")
        .assert_see_in("#fired", "10,000 timers fired");
    within(4500, "10,000 timers", steps).await;
}

#[laravel::test]
#[should_panic(
    expected = "the browser step `assert_see_in(\"#fired\", \"1 timers fired\")` failed: expected to see `1 timers fired` in `#fired`, but it isn't there or isn't visible\n\nPage: http://localhost/diagnostics?messages=10000 (Diagnostics)\nConsole messages:\n  - [log] debug: heartbeat 1 from web-00002 ok\n  - [log] debug: heartbeat 2 from web-00003 ok\n"
)]
async fn a_failure_after_10_000_console_messages_starts_with_the_step(app: Application) {
    let page = app.visit("/diagnostics?messages=10000").await;

    page.press("Dump debug log").assert_see_in("#dumped", "10,000 lines written to the console").assert_see_in("#fired", "1 timers fired").await;
}

#[laravel::test]
async fn the_network_is_idle_after_2_000_requests_1_000_at_once(app: Application) {
    // Chrome itself fails a request once about 1,350 others wait, so the page sends 1,000 at a time.
    let page = app.visit("/diagnostics?pings=2000").await;

    within(21000, "2,000 requests and network idle", page.press("Ping fleet").wait_for_network_idle()).await;

    page.assert_see_in("#pinged", "2,000 of 2,000 hosts answered").assert_data_attribute("#pinged", "slowest", "40").assert_no_javascript_errors().await;
}

#[laravel::test]
async fn a_response_of_30_mb_streams_through_the_proxy(app: Application) {
    let page = app.visit("/diagnostics?archive=30").await;
    let size = 30 * 1024 * 1024;
    let hash = (0..size).fold(0x811c_9dc5_u32, |hash, offset| (hash ^ u32::from(archive_byte(offset))).wrapping_mul(0x0100_0193));

    within(3000, "30 MB through the proxy", page.press("Fetch archive").assert_see_in("#archive", &format!("Archive of 31,457,280 bytes fetched, checksum {hash:08x}"))).await;

    let pieces: u32 = page.script("Number(document.getElementById('archive').dataset.pieces)").await;
    assert!(pieces > 1, "the archive came in {pieces} pieces");
}

#[laravel::test]
async fn fifty_slow_requests_are_held_open_at_once(app: Application) {
    let load = app.swap(Load::default());
    let page = app.visit("/diagnostics?holds=50&hold_ms=1000").await;

    within(5000, "50 requests of 1 second each", page.press("Hold connections").assert_see_in("#held", "50 held requests answered, 50 open at once")).await;

    assert_eq!((load.held.total(), load.held.peak(), load.held.open()), (50, 50, 0));
}

#[laravel::test]
async fn requests_to_one_host_are_held_six_at_a_time(app: Application) {
    let load = app.swap(Load::default());
    let page = app.visit("/diagnostics?holds=24&hold_ms=200&one_host").await;

    page.press("Hold connections").assert_see_in("#held", "24 held requests answered, 6 open at once").await;

    assert_eq!((load.held.total(), load.held.peak()), (24, 6));
}
