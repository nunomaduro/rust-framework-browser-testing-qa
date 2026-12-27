//! Plural forms for each language's categories, at the boundaries between them. Each test also
//! checks the server's category against the browser's `Intl.PluralRules`.

use crate::support::*;

async fn seats_left(app: Application, lang: &str, seats: u64, category: &str, text: &str) {
    app.swap(Hall::default()).set_seats_left(seats);

    app.visit(&format!("/?lang={lang}"))
        .assert_attribute(":is(html)", "lang", lang)
        .assert_path_is("/")
        .assert_query_string_missing("lang")
        .assert_see_in("#seats-left", text)
        .assert_data_attribute("#seats-left", "plural", category)
        .assert_script(&format!("new Intl.PluralRules('{lang}').select({seats})"), category)
        .await;
}

cases!(seats_left {
    english_zero_is_other: ("en", 0, "other", "0 seats left"),
    english_one_is_one: ("en", 1, "one", "1 seat left"),
    english_two_is_other: ("en", 2, "other", "2 seats left"),
    english_thousands_are_grouped: ("en", 1500, "other", "1,500 seats left"),
    french_zero_is_one: ("fr", 0, "one", "0 place restante"),
    french_one_is_one: ("fr", 1, "one", "1 place restante"),
    french_two_is_other: ("fr", 2, "other", "2 places restantes"),
    french_a_million_is_many: ("fr", 1_000_000, "many", "1\u{202f}000\u{202f}000 de places restantes"),
    french_a_million_and_one_is_other: ("fr", 1_000_001, "other", "1\u{202f}000\u{202f}001 places restantes"),
    german_one_is_one: ("de", 1, "one", "1 Platz frei"),
    german_two_is_other: ("de", 2, "other", "2 Plätze frei"),
    german_zero_is_other: ("de", 0, "other", "0 Plätze frei"),
    polish_one_is_one: ("pl", 1, "one", "1 miejsce wolne"),
    polish_two_is_few: ("pl", 2, "few", "2 miejsca wolne"),
    polish_four_is_few: ("pl", 4, "few", "4 miejsca wolne"),
    polish_five_is_many: ("pl", 5, "many", "5 miejsc wolnych"),
    polish_twelve_is_many: ("pl", 12, "many", "12 miejsc wolnych"),
    polish_fourteen_is_many: ("pl", 14, "many", "14 miejsc wolnych"),
    polish_twenty_two_is_few: ("pl", 22, "few", "22 miejsca wolne"),
    polish_twenty_five_is_many: ("pl", 25, "many", "25 miejsc wolnych"),
    polish_one_hundred_twelve_is_many: ("pl", 112, "many", "112 miejsc wolnych"),
    polish_zero_is_many: ("pl", 0, "many", "0 miejsc wolnych"),
    arabic_zero_is_zero: ("ar", 0, "zero", "لا مقاعد متبقية"),
    arabic_one_is_one: ("ar", 1, "one", "مقعد واحد متبقٍ"),
    arabic_two_is_two: ("ar", 2, "two", "مقعدان متبقيان"),
    arabic_three_is_few: ("ar", 3, "few", "3 مقاعد متبقية"),
    arabic_ten_is_few: ("ar", 10, "few", "10 مقاعد متبقية"),
    arabic_eleven_is_many: ("ar", 11, "many", "11 مقعدًا متبقيًا"),
    arabic_ninety_nine_is_many: ("ar", 99, "many", "99 مقعدًا متبقيًا"),
    arabic_one_hundred_is_other: ("ar", 100, "other", "100 مقعد متبقٍ"),
    arabic_one_hundred_two_is_other: ("ar", 102, "other", "102 مقعد متبقٍ"),
    arabic_one_hundred_three_is_few: ("ar", 103, "few", "103 مقاعد متبقية"),
});
