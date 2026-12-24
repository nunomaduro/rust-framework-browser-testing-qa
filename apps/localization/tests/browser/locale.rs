//! Choosing a language: the switcher, `?lang=`, the session, a cookie, and what the browser sends,
//! and the strings each language has or borrows from English.

use crate::support::*;

#[laravel::test]
async fn english_is_the_default(app: Application) {
    app.visit("/")
        .assert_attribute(":is(html)", "lang", "en")
        .assert_attribute(":is(html)", "dir", "ltr")
        .assert_title("Concerts")
        .assert_see_in("#nav-book", "Book a seat")
        .await;
}

#[laravel::test]
async fn the_test_browser_asks_for_english(app: Application) {
    app.visit("/").assert_see_in("#accept-language", "en-US").await;
}

/// Without a choice or a cookie, the browser's language decides.
#[laravel::test]
async fn the_browsers_language_decides_until_you_choose(app: Application) {
    app.visit("/")
        .locale("pl-PL")
        .assert_attribute(":is(html)", "lang", "pl")
        .assert_see_in("#nav-book", "Zarezerwuj miejsce")
        .select("locale", "fr")
        .click("#switch")
        .assert_attribute(":is(html)", "lang", "fr")
        .await;
}

async fn switches(app: Application, lang: &str, title: &str, book: &str, dir: &str) {
    app.visit("/")
        .select("locale", lang)
        .click("#switch")
        .assert_path_is("/")
        .assert_attribute(":is(html)", "lang", lang)
        .assert_attribute(":is(html)", "dir", dir)
        .assert_title(title)
        .assert_see_in("#nav-book", book)
        .assert_selected("locale", lang)
        .await;
}

cases!(switches {
    switching_to_french: ("fr", "Concerts", "Réserver une place", "ltr"),
    switching_to_german: ("de", "Konzerte", "Platz buchen", "ltr"),
    switching_to_polish: ("pl", "Koncerty", "Zarezerwuj miejsce", "ltr"),
    switching_to_arabic: ("ar", "حفلات", "احجز مقعدًا", "rtl"),
});

#[laravel::test]
async fn the_choice_follows_you_to_other_pages(app: Application) {
    app.visit("/")
        .select("locale", "de")
        .click("#switch")
        .click("#nav-book")
        .assert_path_is("/book")
        .assert_title("Platz buchen")
        .assert_see_in("label[for=name]", "Ihr Name")
        .refresh()
        .assert_title("Platz buchen")
        .await;
}

#[laravel::test]
async fn switching_returns_to_the_page_you_were_on(app: Application) {
    app.visit("/book")
        .select("locale", "fr")
        .click("#switch")
        .assert_path_is("/book")
        .assert_title("Réserver une place")
        .await;
}

#[laravel::test]
async fn switching_back_to_english(app: Application) {
    app.visit("/?lang=ar")
        .assert_attribute(":is(html)", "lang", "ar")
        .assert_path_is("/")
        .assert_query_string_missing("lang")
        .select("locale", "en")
        .click("#switch")
        .assert_attribute(":is(html)", "dir", "ltr")
        .assert_title("Concerts")
        .assert_see_in("#nav-book", "Book a seat")
        .await;
}

async fn query(app: Application, lang: &str, title: &str) {
    app.visit(&format!("/book?lang={lang}"))
        .assert_title(title)
        .assert_path_is("/book")
        .assert_query_string_missing("lang")
        .navigate("/")
        .assert_attribute(":is(html)", "lang", lang)
        .await;
}

cases!(query {
    a_french_link_sets_french_for_later_pages: ("fr", "Réserver une place"),
    a_polish_link_sets_polish_for_later_pages: ("pl", "Zarezerwuj miejsce"),
});

#[laravel::test]
async fn an_unknown_language_in_a_link_is_ignored(app: Application) {
    app.visit("/?lang=de")
        .assert_attribute(":is(html)", "lang", "de")
        .assert_path_is("/")
        .assert_query_string_missing("lang")
        .navigate("/?lang=xx")
        .assert_attribute(":is(html)", "lang", "de")
        .assert_query_string_missing("lang")
        .await;
}

/// The select only lists the five languages, so the test sends another one with a script.
#[laravel::test]
async fn switching_to_an_unknown_language_is_refused_in_the_current_one(app: Application) {
    app.visit("/?lang=fr")
        .assert_attribute(":is(html)", "lang", "fr")
        .assert_path_is("/")
        .assert_query_string_missing("lang")
        .assert_script("(() => { const option = new Option('Klingon', 'tlh'); document.getElementById('locale').add(option); option.selected = true; return true; })()", true)
        .click("#switch")
        .assert_see_in("#locale-error", "La langue choisie n'est pas disponible.")
        .assert_attribute(":is(html)", "lang", "fr")
        .await;
}

async fn cookie(app: Application, lang: &str, title: &str) {
    app.visit("/").cookie("locale", lang).assert_attribute(":is(html)", "lang", lang).assert_title(title).await;
}

cases!(cookie {
    a_german_cookie_picks_german: ("de", "Konzerte"),
    an_arabic_cookie_picks_arabic: ("ar", "حفلات"),
});

#[laravel::test]
async fn a_choice_beats_the_cookie(app: Application) {
    app.visit("/")
        .cookie("locale", "de")
        .select("locale", "pl")
        .click("#switch")
        .assert_attribute(":is(html)", "lang", "pl")
        .refresh()
        .assert_attribute(":is(html)", "lang", "pl")
        .await;
}

#[laravel::test]
async fn an_unknown_cookie_falls_back_to_english(app: Application) {
    app.visit("/").cookie("locale", "xx").assert_attribute(":is(html)", "lang", "en").await;
}

async fn footer(app: Application, lang: &str, text: &str) {
    app.visit(&format!("/?lang={lang}")).assert_attribute(":is(html)", "lang", lang).assert_path_is("/").assert_query_string_missing("lang").assert_see_in("#footer", text).await;
}

cases!(footer {
    the_english_footer: ("en", "Prices include tax."),
    the_french_footer: ("fr", "Les prix incluent la TVA."),
    the_german_footer: ("de", "Preise inkl. MwSt."),
    the_arabic_footer: ("ar", "الأسعار شاملة الضريبة."),
    a_missing_polish_footer_falls_back_to_english: ("pl", "Prices include tax."),
});

#[laravel::test]
async fn the_switcher_names_each_language_in_itself(app: Application) {
    let names: String = app.visit("/?lang=de")
        .assert_attribute(":is(html)", "lang", "de")
        .assert_path_is("/")
        .assert_query_string_missing("lang").await
        .script("[...document.querySelectorAll('#locale option')].map((option) => option.textContent).join(', ')")
        .await;

    assert_eq!(names, "English, Français, Deutsch, Polski, العربية");
}
