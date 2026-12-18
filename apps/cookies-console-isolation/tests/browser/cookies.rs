use crate::support::*;

#[laravel::test]
async fn a_first_visit_has_the_defaults(app: Application) {
    app.visit("/")
        .await
        .assert_see_in("#greeting", "Hello!")
        .assert_see_in("#server-theme", "light")
        .assert_see_in("#script-theme", "nothing")
        .assert_see_in("#visits", "1")
        .assert_see_in("#server-tab", "none")
        .assert_attribute(":is(body)", "class", "theme-light")
        .assert_visible("#consent")
        .await;
}

#[laravel::test]
async fn scripts_can_read_the_csrf_cookie(app: Application) {
    app.visit("/").await.assert_see_in("#script-cookies", "XSRF-TOKEN").await;
}

#[laravel::test]
async fn http_only_cookies_are_hidden_from_scripts(app: Application) {
    app.visit("/")
        .await
        .refresh()
        .assert_see_in("#visits", "2")
        .assert_dont_see_in("#script-cookies", "visits")
        .assert_dont_see_in("#script-cookies", "laravel_session")
        .await;
}

/// The theme cookie is plain and readable by scripts, so both sides see the saved theme.
async fn saves_theme(app: Application, theme: &str) {
    app.visit("/")
        .await
        .select("theme", theme)
        .press("Save theme")
        .assert_path_is("/")
        .assert_see_in("#server-theme", theme)
        .assert_see_in("#script-theme", theme)
        .assert_attribute(":is(body)", "class", &format!("theme-{theme}"))
        .assert_selected("theme", theme)
        .await;
}

cases!(saves_theme {
    saves_the_light_theme: ("light"),
    saves_the_dark_theme: ("dark"),
    saves_the_contrast_theme: ("contrast"),
});

#[laravel::test]
async fn a_saved_theme_survives_a_refresh_and_a_new_visit(app: Application) {
    app.visit("/").await.select("theme", "dark").press("Save theme").refresh().assert_see_in("#server-theme", "dark").await;

    app.visit("/").await.assert_see_in("#server-theme", "dark").await;
}

/// A theme set before the visit reaches the server and the page's scripts.
async fn preset_theme(app: Application, cookie: &str, server: &str, script: &str) {
    app.visit("/")
        .cookie("theme", cookie)
        .await
        .assert_see_in("#server-theme", server)
        .assert_see_in("#script-theme", script)
        .await;
}

cases!(preset_theme {
    a_preset_dark_theme: ("dark", "dark", "dark"),
    a_preset_contrast_theme: ("contrast", "contrast", "contrast"),
    an_unknown_preset_theme_falls_back: ("neon", "light", "neon"),
    an_empty_preset_theme_falls_back: ("", "light", "nothing"),
});

/// The language cookie is encrypted; saving it changes the greeting.
async fn saves_language(app: Application, language: &str, greeting: &str) {
    app.visit("/")
        .await
        .select("lang", language)
        .press("Save language")
        .assert_see_in("#greeting", greeting)
        .assert_see_in("#language", language)
        .assert_dont_see_in("#script-cookies", "lang")
        .await;
}

cases!(saves_language {
    saves_english: ("en", "Hello!"),
    saves_portuguese: ("pt", "Olá!"),
    saves_french: ("fr", "Bonjour!"),
});

/// `cookie` sends a plain value that the app reads through its cookie encryption.
async fn preset_language(app: Application, language: &str, greeting: &str) {
    app.visit("/").cookie("lang", language).await.assert_see_in("#greeting", greeting).await;
}

cases!(preset_language {
    a_preset_english: ("en", "Hello!"),
    a_preset_portuguese: ("pt", "Olá!"),
    a_preset_french: ("fr", "Bonjour!"),
    an_unknown_preset_language: ("xx", "Hello!"),
});

#[laravel::test]
async fn several_preset_cookies_at_once(app: Application) {
    app.visit("/")
        .cookie("theme", "contrast")
        .cookie("lang", "fr")
        .cookie("consent", "accepted")
        .await
        .assert_see_in("#greeting", "Bonjour!")
        .assert_see_in("#server-theme", "contrast")
        .assert_not_present("#consent")
        .await;
}

#[laravel::test]
async fn a_preset_cookie_can_be_replaced_by_the_app(app: Application) {
    app.visit("/")
        .cookie("lang", "pt")
        .await
        .assert_see_in("#greeting", "Olá!")
        .select("lang", "fr")
        .press("Save language")
        .assert_see_in("#greeting", "Bonjour!")
        .refresh()
        .assert_see_in("#greeting", "Bonjour!")
        .await;
}

/// The encrypted visit counter counts each load of the home page.
async fn counts(app: Application, refreshes: usize) {
    let mut page = app.visit("/").await;
    for _ in 0..refreshes {
        page = page.refresh();
    }
    page.assert_see_in("#visits", &(refreshes + 1).to_string()).await;
}

cases!(counts {
    one_visit: (0),
    two_visits: (1),
    three_visits: (2),
    five_visits: (4),
});

#[laravel::test]
async fn a_preset_visit_count_carries_on(app: Application) {
    app.visit("/").cookie("visits", "41").await.assert_see_in("#visits", "42").refresh().assert_see_in("#visits", "43").await;
}

#[laravel::test]
async fn a_preset_visit_count_that_isnt_a_number_starts_over(app: Application) {
    app.visit("/").cookie("visits", "many").await.assert_see_in("#visits", "1").await;
}

#[laravel::test]
async fn accepting_cookies_hides_the_banner_for_good(app: Application) {
    app.visit("/")
        .await
        .press("Accept cookies")
        .assert_not_present("#consent")
        .refresh()
        .assert_not_present("#consent")
        .navigate("/admin")
        .navigate("/")
        .assert_not_present("#consent")
        .await;
}

#[laravel::test]
async fn a_consent_cookie_forged_by_a_script_is_rejected(app: Application) {
    let page = app.visit("/").await;
    page.script("() => { document.cookie = 'consent=accepted; path=/'; }").await;

    page.assert_script("document.cookie.includes('consent=accepted')", true)
        .refresh()
        .assert_visible("#consent")
        .await;
}

/// Tabs remember themselves in a cookie that a script writes and the server reads.
async fn remembers_tab(app: Application, button: &str, tab: &str) {
    app.visit("/")
        .await
        .assert_see_in("#server-tab", "none")
        .press(button)
        .assert_see_in("#script-cookies", "tab")
        .assert_script("document.cookie.includes('tab=')", true)
        .refresh()
        .assert_see_in("#server-tab", tab)
        .await;
}

cases!(remembers_tab {
    remembers_the_news_tab: ("News tab", "news"),
    remembers_the_sport_tab: ("Sport tab", "sport"),
});

#[laravel::test]
async fn the_last_tab_clicked_wins(app: Application) {
    app.visit("/")
        .await
        .press("News tab")
        .press("Sport tab")
        .press("News tab")
        .refresh()
        .assert_see_in("#server-tab", "news")
        .await;
}

#[laravel::test]
async fn a_preset_tab_reaches_the_server(app: Application) {
    app.visit("/").cookie("tab", "sport").await.assert_see_in("#server-tab", "sport").await;
}

#[laravel::test]
async fn forgetting_deletes_every_preference(app: Application) {
    app.visit("/")
        .await
        .select("theme", "dark")
        .press("Save theme")
        .select("lang", "pt")
        .press("Save language")
        .press("Accept cookies")
        .press("News tab")
        .refresh()
        .assert_see_in("#visits", "5")
        .press("Forget me")
        .assert_see_in("[role=status]", "Your preferences were forgotten.")
        .assert_see_in("#greeting", "Hello!")
        .assert_see_in("#server-theme", "light")
        .assert_see_in("#script-theme", "nothing")
        .assert_see_in("#server-tab", "none")
        .assert_see_in("#visits", "1")
        .assert_visible("#consent")
        .await;
}

#[laravel::test]
async fn forgetting_also_deletes_preset_cookies(app: Application) {
    app.visit("/")
        .cookie("theme", "dark")
        .cookie("lang", "fr")
        .await
        .press("Forget me")
        .assert_see_in("#greeting", "Hello!")
        .assert_see_in("#server-theme", "light")
        .await;
}

#[laravel::test]
async fn a_path_cookie_only_reaches_its_path(app: Application) {
    app.visit("/admin")
        .await
        .assert_see_in("#pinned", "no")
        .press("Pin the admin")
        .assert_path_is("/admin")
        .assert_see_in("#pinned", "yes")
        .click("Back to preferences")
        .assert_see_in("#pinned", "no")
        .assert_dont_see_in("#script-cookies", "pinned")
        .click("Admin")
        .assert_see_in("#pinned", "yes")
        .await;
}

#[laravel::test]
async fn forgetting_keeps_a_cookie_on_another_path(app: Application) {
    app.visit("/admin")
        .await
        .press("Pin the admin")
        .click("Back to preferences")
        .press("Forget me")
        .click("Admin")
        .assert_see_in("#pinned", "yes")
        .await;
}

#[laravel::test]
async fn an_invalid_theme_is_rejected(app: Application) {
    let page = app.visit("/").await;
    page.script("() => { document.querySelector('#theme option').value = 'neon'; }").await;

    page.select("theme", "neon").press("Save theme").assert_see_in("#server-theme", "light").assert_see_in("#script-theme", "nothing").await;
}

/// Values with characters a cookie header can't hold as they are reach the app unchanged, both
/// for a plain cookie and an encrypted one.
async fn odd_value(app: Application, name: &str, value: &str, shown_in: &str) {
    app.visit("/").cookie(name, value).await.assert_see_in(shown_in, value).await;
}

cases!(odd_value {
    a_plain_value_with_a_space: ("tab", "top stories", "#server-tab"),
    a_plain_value_with_a_semicolon: ("tab", "a;b", "#server-tab"),
    a_plain_value_with_a_comma: ("tab", "a,b", "#server-tab"),
    a_plain_value_with_unicode: ("tab", "notícias", "#server-tab"),
    an_encrypted_value_with_a_space: ("lang", "pt br", "#language"),
    an_encrypted_value_with_a_semicolon: ("lang", "pt;br", "#language"),
    an_encrypted_value_with_unicode: ("lang", "português", "#language"),
});
