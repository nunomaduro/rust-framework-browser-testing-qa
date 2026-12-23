//! Prices, numbers, and dates as each language writes them. The server writes them itself, and
//! each test checks that the browser's `Intl` writes the same.

use crate::support::*;

async fn price(app: Application, lang: &str, text: &str) {
    app.visit(&format!("/?lang={lang}"))
        .assert_attribute(":is(html)", "lang", lang)
        .assert_path_is("/")
        .assert_query_string_missing("lang")
        .assert_script("document.getElementById('price').textContent", text)
        .assert_script(&format!("new Intl.NumberFormat('{lang}', {{ style: 'currency', currency: 'EUR' }}).format(1234.5)"), text)
        .await;
}

cases!(price {
    an_english_price_puts_the_euro_first: ("en", "€1,234.50"),
    a_french_price_groups_with_a_narrow_space: ("fr", "1\u{202f}234,50\u{a0}€"),
    a_german_price_groups_with_a_dot: ("de", "1.234,50\u{a0}€"),
    a_polish_price_leaves_four_digits_ungrouped: ("pl", "1234,50\u{a0}€"),
    an_arabic_price_starts_with_a_right_to_left_mark: ("ar", "\u{200f}1,234.50\u{a0}€"),
});

async fn capacity(app: Application, lang: &str, text: &str) {
    app.visit(&format!("/?lang={lang}"))
        .assert_attribute(":is(html)", "lang", lang)
        .assert_path_is("/")
        .assert_query_string_missing("lang")
        .assert_script("document.getElementById('capacity').textContent", text)
        .assert_script(&format!("new Intl.NumberFormat('{lang}').format(12345)"), text)
        .await;
}

cases!(capacity {
    english_groups_with_a_comma: ("en", "12,345"),
    french_groups_with_a_narrow_space: ("fr", "12\u{202f}345"),
    german_groups_with_a_dot: ("de", "12.345"),
    polish_groups_five_digits_with_a_space: ("pl", "12\u{a0}345"),
    arabic_groups_with_a_comma: ("ar", "12,345"),
});

/// Each concert's date as the server wrote it, and as `Intl` writes its `datetime`.
async fn dates(app: Application, lang: &str, first: &str) {
    let script = format!(
        "[...document.querySelectorAll('#concerts time')].every((time) => time.textContent === \
         new Intl.DateTimeFormat('{lang}', {{ dateStyle: 'long', timeZone: 'UTC' }}).format(new Date(time.dateTime + 'T00:00:00Z')))"
    );

    app.visit(&format!("/?lang={lang}"))
        .assert_attribute(":is(html)", "lang", lang)
        .assert_path_is("/")
        .assert_query_string_missing("lang")
        .assert_see_in("#concerts li:first-child time", first)
        .assert_script(&script, true)
        .await;
}

cases!(dates {
    english_dates_put_the_month_first: ("en", "March 5, 2027"),
    french_dates_use_lowercase_months: ("fr", "5 mars 2027"),
    german_dates_put_a_dot_after_the_day: ("de", "5. März 2027"),
    polish_dates_use_the_genitive_month: ("pl", "5 marca 2027"),
    arabic_dates_use_arabic_month_names: ("ar", "5 مارس 2027"),
});

#[laravel::test]
async fn every_month_matches_intl_in_every_language(app: Application) {
    let page = app.visit("/").await;
    for lang in ["en", "fr", "de", "pl", "ar"] {
        page.navigate(format!("/?lang={lang}")).assert_attribute(":is(html)", "lang", lang).await;
        let dates: Vec<String> = page
            .script("[...document.querySelectorAll('#concerts time')].map((time) => time.textContent)")
            .await;
        let expected: Vec<String> = page
            .script(&format!(
                "['2027-03-05', '2027-07-14', '2027-12-31'].map((day) => new Intl.DateTimeFormat('{lang}', {{ dateStyle: 'long', timeZone: 'UTC' }}).format(new Date(day + 'T00:00:00Z')))"
            ))
            .await;
        assert_eq!(dates, expected, "the dates in {lang}");
    }
}
