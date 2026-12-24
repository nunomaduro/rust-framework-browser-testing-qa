//! The release podcast: an `<audio>` element that reads a two-minute WAV file through range requests.

use crate::support::*;

const EPISODE: &str = "/podcast/episode-12.wav";

/// Where a `Range` header such as `bytes=4849664-5292043` starts.
fn range_start(range: &str) -> Option<u64> {
    range.strip_prefix("bytes=")?.split('-').next()?.parse().ok()
}

#[laravel::test]
async fn the_player_learns_the_length_from_a_ranged_request(app: Application) {
    let portal = portal(&app);
    let page = app.visit("/podcast").await;

    page.assert_script("document.getElementById('player').duration", 120)
        .assert_script("document.getElementById('player').error", ())
        .assert_see_in("#state", "Stopped")
        .assert_no_smoke()
        .await;

    let first = &portal.seen(EPISODE)[0];
    assert_eq!(
        (first.status, first.header("range"), first.header("sec-fetch-dest")),
        (206, Some("bytes=0-"), Some("audio"))
    );
    assert_eq!(first.header("referer"), Some("http://localhost/podcast"));
}

#[laravel::test]
async fn a_seek_asks_for_the_bytes_at_that_position(app: Application) {
    let portal = portal(&app);
    let page = app
        .visit("/podcast")
        .assert_script("document.getElementById('player').duration", 120)
        .await;

    page.press("Skip to the outro")
        .assert_see_in("#position", "110.0")
        .assert_script("document.getElementById('player').seeking", false)
        .await;

    // 110 seconds of one byte for each of 44,100 samples a second, after the 44-byte header...
    let seen = portal.seen(EPISODE);
    let seek = seen.iter().find(|seen| {
        seen.header("range")
            .and_then(range_start)
            .is_some_and(|start| start > 4_000_000)
    });
    let seek = seek.unwrap_or_else(|| {
        panic!(
            "no request starts near the outro: {:?}",
            seen.iter().map(|seen| seen.header("range")).collect::<Vec<_>>()
        )
    });
    assert_eq!(seek.status, 206);
    assert!(
        seek.header("range")
            .and_then(range_start)
            .is_some_and(|start| start <= 44 + 110 * 44_100)
    );
    // The browser has part of the file, and asks for more of the same version only...
    assert!(seek.header("if-range").is_some());
}

#[laravel::test]
async fn the_episode_plays_pauses_and_lets_the_page_go(app: Application) {
    let page = app.visit("/podcast").await;

    page.press("Play")
        .assert_see_in("#state", "Playing")
        .assert_script("document.getElementById('player').currentTime > 0.3", true)
        .await;
    page.press("Pause")
        .assert_see_in("#state", "Paused")
        .assert_script("document.getElementById('player').paused", true)
        .await;

    // A page with a half-read audio file still leaves at once...
    quickly(
        "leaving the page",
        page.press("Play")
            .assert_see_in("#state", "Playing")
            .click("Changelog")
            .assert_path_is("/changelog"),
    )
    .await;
}

#[laravel::test]
async fn an_audio_file_opened_directly_is_a_page_with_a_player(app: Application) {
    let page = app.visit(EPISODE).await;

    page.assert_count(":is(video)", 1)
        .assert_attribute("video > source", "type", "audio/wav")
        .assert_script("document.querySelector('video').duration", 120)
        .assert_see_nothing_in(":is(body)")
        .await;
    assert_eq!(page.script::<String>("document.contentType").await, "audio/wav");
}
