use crate::support::*;

#[laravel::test]
async fn card_is_chosen_first_and_shows_its_fields(app: Application) {
    app.visit("/checkout/account")
        .fill("name", "Taylor")
        .fill("email", "taylor@example.com")
        .press("Continue")
        .assert_path_is("/checkout/shipping")
        .fill("address", "1 Main Street")
        .fill("postcode", "1000-001")
        .select("country", "pt")
        .radio("method", "standard")
        .press("Continue")
        .assert_path_is("/checkout/payment")
        .assert_radio_selected("pay_with", "card")
        .assert_visible("#card")
        .assert_missing("#company")
        .await;
}

#[laravel::test]
async fn choosing_invoice_swaps_the_fields(app: Application) {
    app.visit("/checkout/account")
        .fill("name", "Taylor")
        .fill("email", "taylor@example.com")
        .press("Continue")
        .assert_path_is("/checkout/shipping")
        .fill("address", "1 Main Street")
        .fill("postcode", "1000-001")
        .select("country", "pt")
        .radio("method", "standard")
        .press("Continue")
        .assert_path_is("/checkout/payment")
        .radio("pay_with", "invoice")
        .assert_visible("#company")
        .assert_missing("#card")
        .assert_missing("#expiry")
        .radio("pay_with", "card")
        .assert_visible("#card")
        .await;
}

#[laravel::test]
async fn paying_by_invoice_reaches_the_review(app: Application) {
    app.visit("/checkout/account")
        .fill("name", "Taylor")
        .fill("email", "taylor@example.com")
        .press("Continue")
        .assert_path_is("/checkout/shipping")
        .fill("address", "1 Main Street")
        .fill("postcode", "1000-001")
        .select("country", "pt")
        .radio("method", "standard")
        .press("Continue")
        .assert_path_is("/checkout/payment")
        .radio("pay_with", "invoice")
        .fill("company", "Laravel LLC")
        .press("Review order")
        .assert_path_is("/checkout/review")
        .assert_see_in("#paying", "Invoice to Laravel LLC")
        .await;
}

async fn rejects_card(app: Application, card: &str, expiry: &str, field: &str, message: &str) {
    app.visit("/checkout/account")
        .fill("name", "Taylor")
        .fill("email", "taylor@example.com")
        .press("Continue")
        .assert_path_is("/checkout/shipping")
        .fill("address", "1 Main Street")
        .fill("postcode", "1000-001")
        .select("country", "pt")
        .radio("method", "standard")
        .press("Continue")
        .assert_path_is("/checkout/payment")
        .fill("card", card)
        .fill("expiry", expiry)
        .press("Review order")
        .assert_path_is("/checkout/payment")
        .assert_see_in(&format!("#{field}-error"), message)
        .assert_value("expiry", expiry)
        .await;
}

cases!(rejects_card {
    a_missing_card: ("", "12/30", "card", "Enter the card number and its expiry date."),
    a_missing_expiry: ("4242424242424242", "", "card", "Enter the card number and its expiry date."),
    a_fifteen_digit_card: ("424242424242424", "12/30", "card", "format is invalid"),
    a_card_with_spaces: ("4242 4242 4242 4242", "12/30", "card", "format is invalid"),
    a_thirteenth_month: ("4242424242424242", "13/30", "expiry", "format is invalid"),
    a_month_zero: ("4242424242424242", "00/30", "expiry", "format is invalid"),
    a_card_with_letters: ("4242abcd42424242", "12/30", "card", "format is invalid"),
    a_seventeen_digit_card: ("42424242424242424", "12/30", "card", "format is invalid"),
    a_one_digit_month: ("4242424242424242", "1/30", "expiry", "format is invalid"),
    a_four_digit_year: ("4242424242424242", "12/2030", "expiry", "format is invalid"),
    an_expiry_without_a_slash: ("4242424242424242", "1230", "expiry", "format is invalid"),
});

#[laravel::test]
async fn an_invoice_without_a_company_is_rejected(app: Application) {
    app.visit("/checkout/account")
        .fill("name", "Taylor")
        .fill("email", "taylor@example.com")
        .press("Continue")
        .assert_path_is("/checkout/shipping")
        .fill("address", "1 Main Street")
        .fill("postcode", "1000-001")
        .select("country", "pt")
        .radio("method", "standard")
        .press("Continue")
        .assert_path_is("/checkout/payment")
        .radio("pay_with", "invoice")
        .press("Review order")
        .assert_see_in("#company-error", "Invoices need a company name.")
        .assert_radio_selected("pay_with", "invoice")
        .assert_visible("#company")
        .await;
}

#[laravel::test]
async fn crypto_is_not_accepted(app: Application) {
    app.visit("/checkout/account")
        .fill("name", "Taylor")
        .fill("email", "taylor@example.com")
        .press("Continue")
        .assert_path_is("/checkout/shipping")
        .fill("address", "1 Main Street")
        .fill("postcode", "1000-001")
        .select("country", "pt")
        .radio("method", "standard")
        .press("Continue")
        .assert_path_is("/checkout/payment")
        .radio("pay_with", "crypto")
        .press("Review order")
        .assert_see_in("#pay_with-error", "The selected pay with is invalid.")
        .assert_radio_selected("pay_with", "crypto")
        .await;
}

#[laravel::test]
async fn a_long_company_is_rejected(app: Application) {
    app.visit("/checkout/account")
        .fill("name", "Taylor")
        .fill("email", "taylor@example.com")
        .press("Continue")
        .assert_path_is("/checkout/shipping")
        .fill("address", "1 Main Street")
        .fill("postcode", "1000-001")
        .select("country", "pt")
        .radio("method", "standard")
        .press("Continue")
        .assert_path_is("/checkout/payment")
        .radio("pay_with", "invoice")
        .fill("company", &"c".repeat(31))
        .press("Review order")
        .assert_see_in("#company-error", "greater than 30 characters")
        .await;
}

/// Valid cards reach the review, which shows only their last four digits.
async fn accepts_card(app: Application, card: &str, expiry: &str, shown: &str) {
    app.visit("/checkout/account")
        .fill("name", "Taylor")
        .fill("email", "taylor@example.com")
        .press("Continue")
        .assert_path_is("/checkout/shipping")
        .fill("address", "1 Main Street")
        .fill("postcode", "1000-001")
        .select("country", "pt")
        .radio("method", "standard")
        .press("Continue")
        .assert_path_is("/checkout/payment")
        .fill("card", card)
        .fill("expiry", expiry)
        .press("Review order")
        .assert_path_is("/checkout/review")
        .assert_see_in("#paying", shown)
        .assert_dont_see(card)
        .await;
}

cases!(accepts_card {
    a_visa_card: ("4242424242424242", "12/30", "Card ending 4242"),
    a_mastercard: ("5555555555554444", "01/29", "Card ending 4444"),
    a_card_expiring_in_january: ("4000056655665556", "01/27", "Card ending 5556"),
    a_card_expiring_in_99: ("4000000000000077", "09/99", "Card ending 0077"),
});

#[laravel::test]
async fn a_thirty_character_company_is_accepted(app: Application) {
    app.visit("/checkout/account")
        .fill("name", "Taylor")
        .fill("email", "taylor@example.com")
        .press("Continue")
        .assert_path_is("/checkout/shipping")
        .fill("address", "1 Main Street")
        .fill("postcode", "1000-001")
        .select("country", "pt")
        .radio("method", "standard")
        .press("Continue")
        .assert_path_is("/checkout/payment")
        .radio("pay_with", "invoice")
        .fill("company", &"c".repeat(30))
        .press("Review order")
        .assert_path_is("/checkout/review")
        .assert_see_in("#paying", &format!("Invoice to {}", "c".repeat(30)))
        .await;
}

#[laravel::test]
async fn payment_answers_survive_going_back(app: Application) {
    app.visit("/checkout/account")
        .fill("name", "Taylor")
        .fill("email", "taylor@example.com")
        .press("Continue")
        .assert_path_is("/checkout/shipping")
        .fill("address", "1 Main Street")
        .fill("postcode", "1000-001")
        .select("country", "pt")
        .radio("method", "standard")
        .press("Continue")
        .assert_path_is("/checkout/payment")
        .radio("pay_with", "card")
        .fill("card", "4242424242424242")
        .fill("expiry", "12/30")
        .press("Review order")
        .assert_path_is("/checkout/review")
        .click("Edit payment")
        .assert_radio_selected("pay_with", "card")
        .assert_value("card", "4242424242424242")
        .assert_value("expiry", "12/30")
        .await;
}
