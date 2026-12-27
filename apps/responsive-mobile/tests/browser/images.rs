//! Which image each window size shows, and which it downloads: art direction with `<picture>`,
//! `srcset` with `sizes`, and lazy images that wait until they're near.

use laravel::testing::Device;

use crate::support::*;

async fn hero(app: Application, (width, height): (u32, u32), image: &str) {
    let downloads = app.swap(Downloads::default());
    let shown: String = app
        .visit("/blank")
        .resize(width, height)
        .navigate("/")
        .assert_present("#layout-mode").await
        .script(&shown_image("#hero-image"))
        .await;

    assert_eq!(shown, image);
    let heroes: Vec<String> = downloads.all().into_iter().filter(|name| name.starts_with("hero")).collect();
    assert_eq!(heroes, [image], "the hero images downloaded");
}

cases!(hero {
    a_phone_shows_the_portrait_hero: ((375, 667), "hero-portrait.svg"),
    the_widest_phone_shows_the_portrait_hero: ((599, 800), "hero-portrait.svg"),
    the_narrowest_tablet_shows_the_plain_hero: ((600, 800), "hero.svg"),
    the_widest_tablet_shows_the_plain_hero: ((1199, 800), "hero.svg"),
    the_narrowest_wide_screen_shows_the_wide_hero: ((1200, 800), "hero-wide.svg"),
    a_large_screen_shows_the_wide_hero: ((1920, 1080), "hero-wide.svg"),
});

async fn card(app: Application, (width, height): (u32, u32), image: &str) {
    let downloads = app.swap(Downloads::default());
    let shown: String = app
        .visit("/blank")
        .resize(width, height)
        .navigate("/")
        .assert_present("#layout-mode").await
        .script(&shown_image("#card"))
        .await;

    assert_eq!(shown, image);
    let cards: Vec<String> = downloads.all().into_iter().filter(|name| name.starts_with("card")).collect();
    assert_eq!(cards, [image], "the card images downloaded");
}

cases!(card {
    a_phone_picks_the_small_card: ((375, 667), "card-400.svg"),
    a_full_width_card_at_600_picks_the_medium_card: ((600, 800), "card-800.svg"),
    a_half_width_card_at_601_picks_the_small_card: ((601, 800), "card-400.svg"),
    a_laptop_picks_the_medium_card: ((1280, 800), "card-800.svg"),
    a_very_wide_screen_picks_the_large_card: ((2400, 900), "card-1600.svg"),
});

/// A sharper screen needs more pixels for the same width, so it picks a larger image than a window of its size.
async fn card_on(app: Application, device: Device, image: &str) {
    let downloads = app.swap(Downloads::default());
    let shown: String = app.visit("/").on(device).assert_present("#layout-mode").await.script(&shown_image("#card")).await;

    assert_eq!(shown, image);
    let cards: Vec<String> = downloads.all().into_iter().filter(|name| name.starts_with("card")).collect();
    assert_eq!(cards, [image], "the card images downloaded");
}

cases!(card_on {
    a_phone_with_two_pixels_per_pixel_picks_the_medium_card: (Device::IPhoneSe, "card-800.svg"),
    a_phone_with_three_pixels_per_pixel_picks_the_large_card: (Device::IPhone15, "card-1600.svg"),
});

#[laravel::test]
async fn widening_the_window_swaps_the_hero(app: Application) {
    let page = app.visit("/blank")
        .resize(PHONE.0, PHONE.1)
        .navigate("/")
        .assert_present("#layout-mode")
        .await;
    let shown: String = page.script(&shown_image("#hero-image")).await;
    assert_eq!(shown, "hero-portrait.svg");

    let shown: String = page
        .resize(1280, 800)
        .assert_script("document.getElementById('hero-image').currentSrc.endsWith('hero-wide.svg')", true).await
        .script(&shown_image("#hero-image"))
        .await;
    assert_eq!(shown, "hero-wide.svg");
}

#[laravel::test]
async fn narrowing_the_window_swaps_the_hero(app: Application) {
    let page = app.visit("/blank")
        .resize(DESKTOP.0, DESKTOP.1)
        .navigate("/")
        .assert_present("#layout-mode")
        .await;
    let shown: String = page.script(&shown_image("#hero-image")).await;
    assert_eq!(shown, "hero-wide.svg");

    page.resize(375, 667).assert_script("document.getElementById('hero-image').currentSrc.endsWith('hero-portrait.svg')", true).await;
}

#[laravel::test]
async fn the_hero_always_has_its_alternative_text(app: Application) {
    for (width, height) in [PHONE, TABLET, DESKTOP] {
        app.visit("/blank").resize(width, height).navigate("/").assert_present("#layout-mode").assert_attribute("#hero-image", "alt", "The hut under the ridge").await;
    }
}

#[laravel::test]
async fn lazy_images_wait_until_they_are_near(app: Application) {
    let downloads = app.swap(Downloads::default());
    let page = app.visit("/blank")
        .resize(DESKTOP.0, DESKTOP.1)
        .navigate("/")
        .assert_present("#layout-mode")
        .await;
    // Wait, so that an image that would download by itself has had the time to.
    tokio::time::sleep(std::time::Duration::from_millis(500)).await;
    assert!(!downloads.all().iter().any(|name| name.starts_with("lazy")), "{:?}", downloads.all());

    page.execute("document.getElementById('lazy').scrollIntoView()")
        .assert_script("document.getElementById('lazy-3').complete && document.getElementById('lazy-3').naturalWidth", 400).await;
    // They load at once, in any order...
    let mut lazy: Vec<String> = downloads.all().into_iter().filter(|name| name.starts_with("lazy")).collect();
    lazy.sort();
    assert_eq!(lazy, ["lazy-1.svg", "lazy-2.svg", "lazy-3.svg"]);
}

#[laravel::test]
async fn lazy_images_keep_their_space_before_they_load(app: Application) {
    app.visit("/blank")
        .resize(PHONE.0, PHONE.1)
        .navigate("/")
        .assert_present("#layout-mode")
        .assert_script("document.getElementById('lazy-1').getBoundingClientRect().height > 0", true)
        .await;
}

async fn fits(app: Application, (width, height): (u32, u32), url: &str) {
    app.visit("/blank")
        .resize(width, height)
        .navigate(url)
        .assert_present("#layout-mode")
        .assert_script("document.documentElement.scrollWidth <= window.innerWidth", true)
        .await;
}

cases!(fits {
    the_home_page_fits_the_smallest_phone: ((320, 568), "/"),
    the_home_page_fits_a_phone: ((375, 667), "/"),
    the_home_page_fits_a_tablet: ((768, 1024), "/"),
    the_trails_fit_the_smallest_phone: ((320, 568), "/trails"),
    the_trails_fit_a_phone: ((375, 667), "/trails"),
    the_trails_fit_a_tablet: ((768, 1024), "/trails"),
    the_components_fit_the_smallest_phone: ((320, 568), "/components"),
    the_components_fit_a_phone: ((375, 667), "/components"),
    the_components_fit_a_tablet: ((768, 1024), "/components"),
});
