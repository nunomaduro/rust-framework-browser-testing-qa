//! `assert_no_broken_images` on the explore page and the feed: which photos it makes load, which it
//! waits for, which it names, and which it never looks at.

use std::time::Instant;

use crate::support::*;

/// The last tile is 4,000 pixels down, and the collections are in a drawer with `display: none`.
#[laravel::test]
async fn lazy_photos_far_below_and_in_a_closed_drawer_load_for_the_assertion(app: Application) {
    app.swap(Feed::default());
    let photos = app.swap(Photos::default());

    let page = app.visit("/explore").await;
    assert_eq!(photos.served("reef-1.svg"), 0);
    assert!(!loaded(&page, "#photo-1").await);
    assert!(!loaded(&page, "#collections img").await);

    page.assert_no_broken_images().await;

    assert!(loaded(&page, "#grid img").await);
    assert!(loaded(&page, "#collections img").await);
    assert_eq!(photos.served("reef-1.svg"), 1);
    assert_eq!(page.script::<f64>("scrollY").await, 0.0);
}

#[laravel::test]
async fn a_lazy_photo_that_takes_two_seconds_is_waited_for(app: Application) {
    app.swap(Feed::default());
    let photos = app.swap(Photos::default());
    photos.slow_down("reef-1.svg", 2000);

    let page = app.visit("/explore").await;
    let started = Instant::now();
    page.assert_no_broken_images().await;

    assert!(loaded(&page, "#photo-1").await);
    assert!(started.elapsed().as_millis() >= 2000, "the assertion took {:?}", started.elapsed());
    assert_eq!(photos.served("reef-1.svg"), 1);
}

/// Post 17's photo answers `404` with a page, post 12 has no photo yet, so its `src` is empty, and
/// post 1's is an SVG sent as `text/plain`. The first and the last are named by the URL the browser
/// chose from the `<picture>`, and the one without a URL by its tag and `id`.
#[laravel::test]
#[should_panic(
    expected = "expected every image to load, but `http://localhost/photos/orchard-17.svg?w=480`, `<img#photo-12>`, `http://localhost/photos/reef-1.svg?w=480` didn't"
)]
async fn broken_photos_are_named(app: Application) {
    let feed = app.swap(Feed::default());
    let photos = app.swap(Photos::default());
    photos.break_with("orchard-17.svg", Fault::Missing);
    feed.edit(12, |post| post.photo = String::new());
    photos.break_with("reef-1.svg", Fault::Mistyped);

    app.visit("/explore").assert_no_broken_images().await;
}

/// A PNG sent as `text/plain` still shows, and so does a `404` whose body is an image.
#[laravel::test]
async fn a_photo_that_the_browser_can_draw_isnt_broken_whatever_its_status_or_type(app: Application) {
    let feed = app.swap(Feed::default());
    let photos = app.swap(Photos::default());
    feed.edit(29, |post| post.photo = "print-29.png".to_owned());
    photos.break_with("print-29.png", Fault::Mistyped);
    photos.break_with("glacier-28.svg", Fault::MissingWithImage);

    let page = app.visit("/explore").assert_no_broken_images().await;

    let widths: Vec<u32> = page
        .script("['#photo-29', '#photo-28'].map((selector) => document.querySelector(selector).naturalWidth)")
        .await;
    assert_eq!(widths, [8, 480]);
}

/// Each avatar is an image in a shadow root, which swaps in a `data:` URL when its own fails.
#[laravel::test]
async fn an_avatar_that_falls_back_to_a_placeholder_isnt_broken(app: Application) {
    app.swap(Feed::default());
    let photos = app.swap(Photos::default());
    photos.break_with("avatar-ada.svg", Fault::Missing);

    let page = app.visit("/").assert_no_broken_images().await;

    let sources: Vec<String> = page
        .script("['ada', 'freya'].map((user) => document.querySelector(`feed-avatar[user=${user}]`).shadowRoot.querySelector('img').src.split(',')[0])")
        .await;
    assert_eq!(sources, ["data:image/svg+xml", "http://localhost/avatars/freya"]);
    assert_eq!(photos.served("avatar-ada.svg"), 1);
}

/// The map's tile is in an iframe, and the banner is a CSS background.
#[laravel::test]
async fn a_photo_inside_a_frame_and_a_css_background_arent_looked_at(app: Application) {
    app.swap(Feed::default());
    let photos = app.swap(Photos::default());
    photos.break_with("map-1.svg", Fault::Missing);
    photos.break_with("hero.svg", Fault::Missing);

    let page = app.visit("/explore").assert_no_broken_images().await;

    let tile: Vec<u32> = page
        .script("(() => { const tile = document.querySelector('#map').contentDocument.querySelector('#tile'); return [Number(tile.complete), tile.naturalWidth]; })()")
        .await;
    assert_eq!(tile, [1, 0]);
    assert_eq!(photos.served("hero.svg"), 1);
}

/// The stories load with a script of their own: each `<img>` has a `data-src` until the reader
/// scrolls the row to it. The assertion only looks at images that have a `src`.
#[laravel::test]
async fn a_story_that_a_script_would_load_on_scroll_isnt_looked_at(app: Application) {
    app.swap(Feed::default());
    let photos = app.swap(Photos::default());
    photos.break_with("meadow-19.svg", Fault::Missing);

    let page = app.visit("/").assert_no_broken_images().await;
    assert_eq!(photos.served("meadow-19.svg"), 0);

    page.execute("document.querySelector('[data-test=story-19]').scrollIntoView({ inline: 'center' })")
        .assert_script(
            "(() => { const image = document.querySelector('[data-test=story-19] img'); return image.hasAttribute('src') && image.complete && image.naturalWidth === 0; })()",
            true,
        )
        .await;
}

/// The featured photo is a new `<img>` each second, and each takes 300 milliseconds to load.
#[laravel::test]
async fn a_slideshow_that_swaps_its_photo_passes_once_a_slide_has_loaded(app: Application) {
    app.swap(Feed::default());
    let photos = app.swap(Photos::default());

    let page = app.visit("/explore").await;
    for name in ["dunes-30.svg", "meadow-29.svg", "glacier-28.svg"] {
        photos.slow_down(name, 300);
    }
    page.assert_script("document.querySelector('#featured .slide').complete", false)
        .assert_no_broken_images()
        .assert_script("Number(document.querySelector('#featured').dataset.shown) >= 2", true)
        .assert_no_broken_images()
        .await;
}
