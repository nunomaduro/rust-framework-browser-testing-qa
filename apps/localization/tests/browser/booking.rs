//! Booking in each language: validation messages with translated field names, old input, and a
//! flash with the right plural.

use crate::support::*;

async fn required(app: Application, lang: &str, name: &str, seats: &str, email: &str) {
    app.visit(&format!("/book?lang={lang}"))
        .assert_attribute(":is(html)", "lang", lang)
        .assert_path_is("/book")
        .assert_query_string_missing("lang")
        .fill("name", "")
        .fill("seats", "")
        .fill("email", "")
        .click("#submit")
        .assert_path_is("/book")
        .assert_see_in("#name-error", name)
        .assert_see_in("#seats-error", seats)
        .assert_see_in("#email-error", email)
        .await;
}

cases!(required {
    english_required_messages: ("en", "The name field is required.", "The seats field is required.", "The email field is required."),
    french_required_messages: ("fr", "Le champ nom est obligatoire.", "Le champ places est obligatoire.", "Le champ e-mail est obligatoire."),
    german_required_messages: ("de", "Das Feld Name ist erforderlich.", "Das Feld Plätze ist erforderlich.", "Das Feld E-Mail ist erforderlich."),
    polish_required_messages: ("pl", "Pole imię jest wymagane.", "Pole miejsca jest wymagane.", "Pole e-mail jest wymagane."),
    arabic_required_messages: ("ar", "حقل الاسم مطلوب.", "حقل المقاعد مطلوب.", "حقل البريد الإلكتروني مطلوب."),
});

async fn between(app: Application, lang: &str, seats: &str, message: &str) {
    app.visit(&format!("/book?lang={lang}"))
        .assert_attribute(":is(html)", "lang", lang)
        .assert_path_is("/book")
        .assert_query_string_missing("lang")
        .fill("name", "Ada")
        .fill("seats", seats)
        .fill("email", "ada@example.com")
        .click("#submit")
        .assert_see_in("#seats-error", message)
        .assert_value("seats", seats)
        .await;
}

cases!(between {
    english_zero_seats_are_rejected: ("en", "0", "The seats field must be between 1 and 10."),
    english_eleven_seats_are_rejected: ("en", "11", "The seats field must be between 1 and 10."),
    french_eleven_seats_are_rejected: ("fr", "11", "Le champ places doit être compris entre 1 et 10."),
    german_zero_seats_are_rejected: ("de", "0", "Das Feld Plätze muss zwischen 1 und 10 liegen."),
    polish_eleven_seats_are_rejected: ("pl", "11", "Pole miejsca musi mieścić się między 1 a 10."),
    arabic_eleven_seats_are_rejected: ("ar", "11", "يجب أن يكون حقل المقاعد بين 1 و 10."),
});

async fn email(app: Application, lang: &str, message: &str) {
    app.visit(&format!("/book?lang={lang}"))
        .assert_attribute(":is(html)", "lang", lang)
        .assert_path_is("/book")
        .assert_query_string_missing("lang")
        .fill("name", "Ada")
        .fill("seats", "2")
        .fill("email", "not-an-email")
        .click("#submit")
        .assert_see_in("#email-error", message)
        .assert_value("email", "not-an-email")
        .assert_value("name", "Ada")
        .assert_not_present("#name-error")
        .await;
}

cases!(email {
    an_english_email_error: ("en", "The email field must be a valid email address."),
    a_french_email_error: ("fr", "Le champ e-mail doit être une adresse e-mail valide."),
    a_german_email_error: ("de", "Das Feld E-Mail muss eine gültige E-Mail-Adresse sein."),
    a_polish_email_error: ("pl", "Pole e-mail musi być prawidłowym adresem e-mail."),
    an_arabic_email_error: ("ar", "يجب أن يكون حقل البريد الإلكتروني عنوان بريد إلكتروني صالحًا."),
});

async fn booked(app: Application, lang: &str, seats: &str, flash: &str) {
    let hall = app.swap(Hall::default());
    app.visit(&format!("/book?lang={lang}"))
        .assert_attribute(":is(html)", "lang", lang)
        .assert_path_is("/book")
        .assert_query_string_missing("lang")
        .fill("name", "Ada")
        .fill("seats", seats)
        .fill("email", "ada@example.com")
        .click("#submit")
        .assert_path_is("/")
        .assert_see_in("#status", flash)
        .await;

    assert_eq!(hall.seats_left(), 12 - seats.parse::<u64>().unwrap());
}

cases!(booked {
    english_one_seat: ("en", "1", "Booked 1 seat for Ada."),
    english_three_seats: ("en", "3", "Booked 3 seats for Ada."),
    french_one_seat: ("fr", "1", "1 place réservée pour Ada."),
    french_three_seats: ("fr", "3", "3 places réservées pour Ada."),
    german_one_seat: ("de", "1", "1 Platz für Ada gebucht."),
    german_three_seats: ("de", "3", "3 Plätze für Ada gebucht."),
    polish_one_seat: ("pl", "1", "Zarezerwowano 1 miejsce dla Ada."),
    polish_two_seats: ("pl", "2", "Zarezerwowano 2 miejsca dla Ada."),
    polish_five_seats: ("pl", "5", "Zarezerwowano 5 miejsc dla Ada."),
    arabic_one_seat: ("ar", "1", "تم حجز مقعد واحد لـ Ada."),
    arabic_two_seats: ("ar", "2", "تم حجز مقعدين لـ Ada."),
    arabic_three_seats: ("ar", "3", "تم حجز 3 مقاعد لـ Ada."),
    arabic_ten_seats: ("ar", "10", "تم حجز 10 مقاعد لـ Ada."),
});

#[laravel::test]
async fn booking_lowers_the_seats_left(app: Application) {
    app.visit("/?lang=pl")
        .assert_attribute(":is(html)", "lang", "pl")
        .assert_path_is("/")
        .assert_query_string_missing("lang")
        .assert_see_in("#seats-left", "12 miejsc wolnych")
        .click("#nav-book")
        .fill("name", "Ada")
        .fill("seats", "9")
        .fill("email", "ada@example.com")
        .click("#submit")
        .assert_see_in("#seats-left", "3 miejsca wolne")
        .await;
}

async fn greets(app: Application, lang: &str, greeting: &str) {
    app.visit(&format!("/book?lang={lang}"))
        .assert_attribute(":is(html)", "lang", lang)
        .assert_path_is("/book")
        .assert_query_string_missing("lang")
        .fill("name", "Ada")
        .fill("seats", "1")
        .fill("email", "ada@example.com")
        .click("#submit")
        .assert_see_in("#greeting", greeting)
        .await;
}

cases!(greets {
    an_english_greeting: ("en", "Welcome back, Ada!"),
    a_french_greeting_keeps_its_space: ("fr", "Bon retour, Ada !"),
    a_german_greeting: ("de", "Willkommen zurück, Ada!"),
    an_arabic_greeting: ("ar", "مرحبًا بعودتك، Ada!"),
});

#[laravel::test]
async fn the_greeting_follows_a_later_switch(app: Application) {
    app.visit("/book?lang=en")
        .assert_attribute(":is(html)", "lang", "en")
        .assert_path_is("/book")
        .assert_query_string_missing("lang")
        .fill("name", "Ada")
        .fill("seats", "1")
        .fill("email", "ada@example.com")
        .click("#submit")
        .assert_see_in("#greeting", "Welcome back, Ada!")
        .select("locale", "de")
        .click("#switch")
        .assert_see_in("#greeting", "Willkommen zurück, Ada!")
        .await;
}

#[laravel::test]
async fn errors_stay_in_the_language_they_were_made_in(app: Application) {
    app.visit("/book?lang=fr")
        .assert_attribute(":is(html)", "lang", "fr")
        .assert_path_is("/book")
        .assert_query_string_missing("lang")
        .fill("name", "")
        .fill("seats", "2")
        .fill("email", "ada@example.com")
        .click("#submit")
        .assert_see_in("#name-error", "Le champ nom est obligatoire.")
        .navigate("/book?lang=de")
        .assert_path_is("/book")
        .assert_not_present("#name-error")
        .assert_title("Platz buchen")
        .await;
}
