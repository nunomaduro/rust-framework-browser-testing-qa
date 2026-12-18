use crate::support::*;

/// The server takes `ms` to render; the visit waits for it.
async fn renders(app: Application, ms: u64) {
    app.visit(&format!("/slow?ms={ms}"))
        .await
        .assert_title("Slow page")
        .assert_see_in("#slow", &format!("Rendered after {ms} ms"))
        .await;
}

cases!(renders {
    a_page_without_a_delay: (0),
    a_page_after_100_ms: (100),
    a_page_after_250_ms: (250),
    a_page_after_500_ms: (500),
    a_page_after_750_ms: (750),
    a_page_after_1_second: (1000),
    a_page_after_1500_ms: (1500),
    a_page_after_2_seconds: (2000),
    a_page_after_2500_ms: (2500),
    a_page_after_3_seconds: (3000),
    a_page_after_3500_ms: (3500),
    a_page_after_4_seconds: (4000),
});

#[laravel::test]
async fn a_delay_over_the_limit_is_capped(app: Application) {
    app.visit("/slow?ms=60000").await.assert_see_in("#slow", "Rendered after 4000 ms").await;
}

/// Clicking a link to a slow page waits for it.
async fn clicks(app: Application, ms: u64) {
    app.visit("/")
        .await
        .click(&format!("a[href='/slow?ms={ms}']"))
        .assert_path_is("/slow")
        .assert_query_string_has("ms", &ms.to_string())
        .assert_see_in("#slow", &format!("Rendered after {ms} ms"))
        .await;
}

cases!(clicks {
    clicking_a_slow_link: (1500),
    clicking_a_very_slow_link: (3500),
});

#[laravel::test]
async fn navigating_to_a_slow_page(app: Application) {
    app.visit("/").await.navigate("/slow?ms=2000").assert_see("Rendered after 2000 ms").await;
}

#[laravel::test]
async fn back_to_a_slow_page(app: Application) {
    app.visit("/slow?ms=1500")
        .await
        .navigate("/")
        .back()
        .assert_path_is("/slow")
        .assert_see("Rendered after 1500 ms")
        .await;
}

#[laravel::test]
async fn refreshing_a_slow_page(app: Application) {
    app.visit("/slow?ms=1200").await.refresh().assert_see_in("#slow", "Rendered after 1200 ms").await;
}

/// A form that saves slowly and then redirects lands on the saved page.
async fn saves(app: Application, title: &str) {
    app.visit("/")
        .await
        .fill("title", title)
        .press("Save slowly")
        .assert_path_is("/saved")
        .assert_see_in("[role=status]", &format!("Saved {title}."))
        .assert_see_in("#saved", &format!("Saved: {title}"))
        .await;
}

cases!(saves {
    saving_a_short_title: ("Hi"),
    saving_a_long_title: ("A title of thirty characters!!"),
    saving_an_accented_title: ("Olá mundo"),
    saving_a_title_with_symbols: ("50% & more"),
});

#[laravel::test]
async fn a_slow_save_that_fails_validation_returns_to_the_form(app: Application) {
    app.visit("/").await.press("Save slowly").assert_path_is("/").assert_dont_see("Saved").await;
}

#[laravel::test]
async fn the_saved_page_survives_a_refresh(app: Application) {
    app.visit("/")
        .await
        .fill("title", "Kept")
        .press("Save slowly")
        .refresh()
        .assert_see_in("#saved", "Saved: Kept")
        .assert_not_present("[role=status]")
        .await;
}
