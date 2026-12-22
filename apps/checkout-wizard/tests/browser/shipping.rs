use crate::support::*;

#[laravel::test]
async fn shipping_starts_with_standard_delivery(app: Application) {
    app.visit("/checkout/account")
        .fill("name", "Taylor")
        .fill("email", "taylor@example.com")
        .press("Continue")
        .assert_path_is("/checkout/shipping")
        .assert_radio_selected("method", "standard")
        .assert_selected("country", "")
        .assert_not_checked("gift")
        .await;
}

async fn rejects(app: Application, address: &str, postcode: &str, country: &str, field: &str, message: &str) {
    app.visit("/checkout/account")
        .fill("name", "Taylor")
        .fill("email", "taylor@example.com")
        .press("Continue")
        .assert_path_is("/checkout/shipping")
        .fill("address", address)
        .fill("postcode", postcode)
        .select("country", country)
        .press("Continue")
        .assert_path_is("/checkout/shipping")
        .assert_see_in(&format!("#{field}-error"), message)
        .assert_value("postcode", postcode)
        .assert_selected("country", country)
        .await;
}

cases!(rejects {
    an_empty_address: ("", "1000-001", "pt", "address", "The address field is required."),
    a_short_address: ("1 Rd", "1000-001", "pt", "address", "at least 5 characters"),
    an_empty_postcode: ("1 Main Street", "", "pt", "postcode", "The postcode field is required."),
    a_postcode_with_symbols: ("1 Main Street", "10#00", "pt", "postcode", "format is invalid"),
    a_two_character_postcode: ("1 Main Street", "10", "pt", "postcode", "format is invalid"),
    no_country: ("1 Main Street", "1000-001", "", "country", "The country field is required."),
    a_long_address: (&"a".repeat(101), "1000-001", "pt", "address", "greater than 100 characters"),
    an_eleven_character_postcode: ("1 Main Street", "12345678901", "pt", "postcode", "format is invalid"),
    a_postcode_with_a_dot: ("1 Main Street", "1000.001", "pt", "postcode", "format is invalid"),
    a_country_we_dont_ship_to: ("1 Main Street", "1000-001", "mars", "country", "The selected country is invalid."),
});

/// Postcodes are uppercased before they are checked and kept.
async fn accepts_postcode(app: Application, typed: &str, stored: &str) {
    app.visit("/checkout/account")
        .fill("name", "Taylor")
        .fill("email", "taylor@example.com")
        .press("Continue")
        .assert_path_is("/checkout/shipping")
        .fill("address", "1 Main Street")
        .fill("postcode", typed)
        .select("country", "uk")
        .press("Continue")
        .assert_path_is("/checkout/payment")
        .click("Shipping")
        .assert_value("postcode", stored)
        .await;
}

cases!(accepts_postcode {
    a_portuguese_postcode: ("1000-001", "1000-001"),
    a_lowercase_uk_postcode: ("sw1a 1aa", "SW1A 1AA"),
    a_us_zip_code: ("90210", "90210"),
    a_three_character_postcode: ("abc", "ABC"),
    a_ten_character_postcode: ("12345 6789", "12345 6789"),
});

#[laravel::test]
async fn shipping_answers_survive_going_back(app: Application) {
    app.visit("/checkout/account")
        .fill("name", "Taylor")
        .fill("email", "taylor@example.com")
        .press("Continue")
        .assert_path_is("/checkout/shipping")
        .fill("address", "1 Main Street")
        .fill("postcode", "1000-001")
        .select("country", "jp")
        .radio("method", "express")
        .check("gift")
        .press("Continue")
        .assert_path_is("/checkout/payment")
        .click("Back")
        .assert_path_is("/checkout/shipping")
        .assert_value("address", "1 Main Street")
        .assert_selected("country", "jp")
        .assert_radio_selected("method", "express")
        .assert_checked("gift")
        .await;
}

#[laravel::test]
async fn a_rejected_step_keeps_the_delivery_and_gift(app: Application) {
    app.visit("/checkout/account")
        .fill("name", "Taylor")
        .fill("email", "taylor@example.com")
        .press("Continue")
        .assert_path_is("/checkout/shipping")
        .radio("method", "pickup")
        .check("gift")
        .press("Continue")
        .assert_present("#address-error")
        .assert_radio_selected("method", "pickup")
        .assert_checked("gift")
        .await;
}
