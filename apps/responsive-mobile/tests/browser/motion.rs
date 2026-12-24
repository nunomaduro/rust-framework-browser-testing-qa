//! A carousel that snaps, and motion that a person can turn down. The browser's own
//! `prefers-reduced-motion` can't be set from a test, so the setting is the app's own.

use crate::support::*;

#[laravel::test]
async fn the_carousel_starts_on_the_first_slide(app: Application) {
    app.visit("/blank").resize(PHONE.0, PHONE.1).navigate("/").assert_present("#layout-mode").assert_see_in("#slide-status", "1 of 6").await;
}

async fn next(app: Application, (width, height): (u32, u32), presses: usize, status: &str) {
    let page = app.visit("/blank")
        .resize(width, height)
        .navigate("/")
        .assert_present("#layout-mode")
        .await;
    for _ in 0..presses {
        page.press("Next").await;
    }

    page.assert_see_in("#slide-status", status).await;
}

cases!(next {
    next_moves_one_slide_on_a_phone: ((375, 667), 1, "2 of 6"),
    next_twice_moves_two_slides_on_a_phone: ((375, 667), 2, "3 of 6"),
    next_moves_one_slide_on_a_laptop: ((1280, 800), 1, "2 of 6"),
});

#[laravel::test]
async fn previous_goes_back_a_slide(app: Application) {
    app.visit("/blank")
        .resize(PHONE.0, PHONE.1)
        .navigate("/")
        .assert_present("#layout-mode")
        .press("Next")
        .assert_see_in("#slide-status", "2 of 6")
        .press("Next")
        .assert_see_in("#slide-status", "3 of 6")
        .press("Previous")
        .assert_see_in("#slide-status", "2 of 6")
        .await;
}

async fn slides_in_view(app: Application, (width, height): (u32, u32), visible: u64) {
    let count: u64 = app
        .visit("/blank")
        .resize(width, height)
        .navigate("/")
        .assert_present("#layout-mode").await
        .script(
            "(() => { const view = document.getElementById('slides').getBoundingClientRect(); \
             return [...document.querySelectorAll('.slide')].filter((slide) => { const box = slide.getBoundingClientRect(); \
             return box.left >= view.left - 1 && box.right <= view.right + 1; }).length; })()",
        )
        .await;

    assert_eq!(count, visible);
}

cases!(slides_in_view {
    a_phone_shows_one_slide_at_a_time: ((375, 667), 1),
    a_tablet_shows_one_slide_at_a_time: ((800, 800), 1),
    a_laptop_shows_three_slides_at_a_time: ((1280, 800), 3),
});

#[laravel::test]
async fn swiping_the_carousel_snaps_to_a_slide(app: Application) {
    app.visit("/blank")
        .resize(PHONE.0, PHONE.1)
        .navigate("/")
        .assert_present("#layout-mode")
        .execute("document.getElementById('slides').scrollTo({ left: document.querySelector('.slide').offsetWidth * 1.4, behavior: 'instant' })")
        .assert_script(
            "(() => { const slides = document.getElementById('slides'); return slides.scrollLeft % document.querySelector('.slide').getBoundingClientRect().width < 1; })()",
            true,
        )
        .await;
}

#[laravel::test]
async fn play_advances_the_slides_by_itself(app: Application) {
    app.visit("/blank")
        .resize(DESKTOP.0, DESKTOP.1)
        .navigate("/")
        .assert_present("#layout-mode")
        .press("Play")
        .assert_see_in("#play", "Pause")
        .assert_see_in("#slide-status", "2 of 6")
        .assert_see_in("#slide-status", "3 of 6")
        .press("Pause")
        .assert_see_in("#play", "Play")
        .await;
}

#[laravel::test]
async fn motion_is_on_at_first(app: Application) {
    app.visit("/blank")
        .resize(PHONE.0, PHONE.1)
        .navigate("/settings")
        .assert_present("#layout-mode")
        .assert_see_in("#motion-state", "Motion is on.")
        .assert_aria_attribute("#reduce-motion", "pressed", "false")
        .assert_attribute(":is(html)", "data-motion", "full")
        .await;
}

/// The framework can't emulate `prefers-reduced-motion`, so a test's browser always asks for full motion.
#[laravel::test]
async fn the_browser_asks_for_full_motion_and_a_light_scheme(app: Application) {
    app.visit("/settings")
        .assert_see_in("#system-motion", "The system asks for full motion.")
        .assert_see_in("#system-scheme", "The system prefers a light scheme.")
        .await;
}

#[laravel::test]
async fn a_visit_in_dark_mode_prefers_a_dark_scheme(app: Application) {
    app.visit("/settings").in_dark_mode().assert_see_in("#system-scheme", "The system prefers a dark scheme.").await;
}

#[laravel::test]
async fn reducing_motion_is_remembered(app: Application) {
    app.visit("/blank")
        .resize(PHONE.0, PHONE.1)
        .navigate("/settings")
        .assert_present("#layout-mode")
        .press("Reduce motion")
        .assert_see_in("#motion-state", "Motion is reduced.")
        .assert_aria_attribute("#reduce-motion", "pressed", "true")
        .refresh()
        .assert_see_in("#motion-state", "Motion is reduced.")
        .assert_attribute(":is(html)", "data-motion", "reduce")
        .await;
}

#[laravel::test]
async fn pressing_again_turns_motion_back_on(app: Application) {
    app.visit("/blank")
        .resize(PHONE.0, PHONE.1)
        .navigate("/settings")
        .assert_present("#layout-mode")
        .press("Reduce motion")
        .assert_see_in("#motion-state", "Motion is reduced.")
        .press("Reduce motion")
        .assert_see_in("#motion-state", "Motion is on.")
        .assert_aria_attribute("#reduce-motion", "pressed", "false")
        .await;
}

#[laravel::test]
async fn reduced_motion_turns_off_autoplay(app: Application) {
    app.visit("/blank")
        .resize(PHONE.0, PHONE.1)
        .navigate("/settings")
        .assert_present("#layout-mode")
        .press("Reduce motion")
        .assert_see_in("#motion-state", "Motion is reduced.")
        .navigate("/")
        .assert_button_disabled("#play")
        .assert_visible("#autoplay-note")
        .assert_see_in("#autoplay-note", "Autoplay is off because motion is reduced.")
        .await;
}

#[laravel::test]
async fn with_motion_on_autoplay_is_offered(app: Application) {
    app.visit("/blank").resize(PHONE.0, PHONE.1).navigate("/").assert_present("#layout-mode").assert_button_enabled("#play").assert_missing("#autoplay-note").await;
}

async fn transitions(app: Application, reduce: bool, duration: &str) {
    let page = app.visit("/blank").await;
    if reduce {
        page.resize(PHONE.0, PHONE.1)
            .navigate("/settings")
            .assert_present("#layout-mode")
            .press("Reduce motion")
            .assert_see_in("#motion-state", "Motion is reduced.")
            .navigate("/")
            .await;
    } else {
        page.resize(PHONE.0, PHONE.1).navigate("/").assert_present("#layout-mode").await;
    }

    page.assert_script("getComputedStyle(document.getElementById('filters')).transitionDuration", duration).await;
}

cases!(transitions {
    the_sheet_slides_with_motion_on: (false, "0.3s, 0.3s"),
    the_sheet_appears_at_once_with_motion_reduced: (true, "0s"),
});

async fn scrolling(app: Application, reduce: bool, behavior: &str) {
    let page = app.visit("/blank").await;
    if reduce {
        page.resize(PHONE.0, PHONE.1)
            .navigate("/settings")
            .assert_present("#layout-mode")
            .press("Reduce motion")
            .assert_see_in("#motion-state", "Motion is reduced.")
            .navigate("/")
            .await;
    } else {
        page.resize(PHONE.0, PHONE.1).navigate("/").assert_present("#layout-mode").await;
    }

    page.assert_script("getComputedStyle(document.getElementById('slides')).scrollBehavior", behavior).await;
}

cases!(scrolling {
    the_carousel_scrolls_smoothly_with_motion_on: (false, "smooth"),
    the_carousel_jumps_with_motion_reduced: (true, "auto"),
});

#[laravel::test]
async fn with_motion_reduced_next_jumps_at_once(app: Application) {
    app.visit("/blank")
        .resize(PHONE.0, PHONE.1)
        .navigate("/settings")
        .assert_present("#layout-mode")
        .press("Reduce motion")
        .assert_see_in("#motion-state", "Motion is reduced.")
        .navigate("/")
        .press("Next")
        .assert_script("document.getElementById('slides').scrollLeft === document.querySelector('.slide').getBoundingClientRect().width", true)
        .assert_see_in("#slide-status", "2 of 6")
        .await;
}
