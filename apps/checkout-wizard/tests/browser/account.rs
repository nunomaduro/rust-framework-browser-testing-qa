use crate::support::*;

#[laravel::test]
async fn the_home_page_starts_the_checkout(app: Application) {
    app.visit("/")
        .assert_path_is("/checkout/account")
        .assert_title("Step 1: Account")
        .assert_attribute("@step-account", "aria-current", "step")
        .assert_count("#progress li.done", 0)
        .assert_see_link("Account")
        .assert_not_present("[data-test=step-shipping] a")
        .await;
}

#[laravel::test]
async fn finishing_the_account_marks_it_done(app: Application) {
    app.visit("/checkout/account")
        .fill("name", "Taylor")
        .fill("email", "taylor@example.com")
        .press("Continue")
        .assert_path_is("/checkout/shipping")
        .assert_title("Step 2: Shipping")
        .assert_present("li.done[data-test=step-account]")
        .assert_attribute("@step-shipping", "aria-current", "step")
        .assert_see_link("Shipping")
        .assert_not_present("[data-test=step-payment] a")
        .await;
}

async fn rejects(app: Application, name: &str, email: &str, field: &str, message: &str) {
    app.visit("/checkout/account")
        .fill("name", name)
        .fill("email", email)
        .press("Continue")
        .assert_path_is("/checkout/account")
        .assert_see_in(&format!("#{field}-error"), message)
        .assert_value("name", name.trim())
        .assert_value("email", email)
        .assert_count("#progress li.done", 0)
        .await;
}

cases!(rejects {
    an_empty_name: ("", "a@example.com", "name", "The name field is required."),
    a_one_letter_name: ("T", "a@example.com", "name", "at least 2 characters"),
    a_long_name: (&"n".repeat(51), "a@example.com", "name", "greater than 50 characters"),
    an_empty_email: ("Taylor", "", "email", "The email field is required."),
    an_invalid_email: ("Taylor", "taylor", "email", "valid email"),
    an_email_without_a_domain: ("Taylor", "taylor@", "email", "valid email"),
});

/// A step not reached yet shows its title as text, not as a link, so the link assertion passes.
#[laravel::test]
async fn an_unreached_step_is_not_a_link(app: Application) {
    app.visit("/checkout/account").assert_dont_see_link("Shipping").await;
}

/// Answers at the edges of the rules are accepted and kept.
async fn accepts(app: Application, name: &str, email: &str) {
    app.visit("/checkout/account")
        .fill("name", name)
        .fill("email", email)
        .press("Continue")
        .assert_path_is("/checkout/shipping")
        .click("Account")
        .assert_value("name", name)
        .assert_value("email", email)
        .await;
}

cases!(accepts {
    a_two_letter_name: ("Al", "al@example.com"),
    a_fifty_letter_name: (&"n".repeat(50), "n@example.com"),
    an_accented_name: ("Zoë Brontë", "zoe@example.com"),
    a_name_with_an_apostrophe: ("Conan O'Brien", "conan@example.com"),
    an_email_with_a_plus: ("Taylor", "taylor+shop@example.com"),
    an_email_with_a_subdomain: ("Taylor", "taylor@mail.example.co.uk"),
});

#[laravel::test]
async fn an_uppercase_email_is_stored_lowercased(app: Application) {
    app.visit("/checkout/account")
        .fill("name", "Taylor")
        .fill("email", "TAYLOR@EXAMPLE.COM")
        .press("Continue")
        .click("Account")
        .assert_value("email", "taylor@example.com")
        .await;
}

#[laravel::test]
async fn going_back_to_the_account_keeps_the_answers(app: Application) {
    app.visit("/checkout/account")
        .fill("name", "Taylor")
        .fill("email", "taylor@example.com")
        .press("Continue")
        .assert_path_is("/checkout/shipping")
        .click("Back")
        .assert_path_is("/checkout/account")
        .assert_value("name", "Taylor")
        .assert_value("email", "taylor@example.com")
        .await;
}

#[laravel::test]
async fn the_browser_back_button_returns_to_the_account(app: Application) {
    app.visit("/checkout/account")
        .fill("name", "Taylor")
        .fill("email", "taylor@example.com")
        .press("Continue")
        .assert_path_is("/checkout/shipping")
        .back()
        .assert_path_is("/checkout/account")
        .assert_value("name", "Taylor")
        .forward()
        .assert_path_is("/checkout/shipping")
        .await;
}

#[laravel::test]
async fn start_over_forgets_every_answer(app: Application) {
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
        .press("Start over")
        .assert_path_is("/checkout/account")
        .assert_see_in("[role=status]", "Started over.")
        .assert_value("name", "")
        .assert_count("#progress li.done", 0)
        .navigate("/checkout/payment")
        .assert_path_is("/checkout/account")
        .await;
}
