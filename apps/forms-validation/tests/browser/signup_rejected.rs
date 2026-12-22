use crate::support::*;

/// A field set to an invalid value fails with `message`, and the form keeps the other input.
async fn rejects(app: Application, field: &str, value: &str, message: &str) {
    app.visit("/signup")
        .fill("name", "Taylor")
        .fill("email", "taylor@example.com")
        .fill("age", "30")
        .select("plan", "pro")
        .check(r#"input[name="interests[]"][value=rust]"#)
        .check("terms")
        .fill(field, value)
        .press("Create my account")
        .assert_path_is("/signup")
        .assert_title("Sign up")
        .assert_see_in(&format!("#{field}-error"), message)
        .assert_see_in("#summary", "1 fields need fixing")
        .assert_value("email", if field == "email" { value } else { "taylor@example.com" })
        .assert_selected("plan", "pro")
        .assert_checked(r#"input[name="interests[]"][value=rust]"#)
        .await;
}

cases!(rejects {
    an_empty_name: ("name", "", "The name field is required."),
    a_one_letter_name: ("name", "T", "at least 2 characters"),
    a_forty_one_letter_name: ("name", &"n".repeat(41), "greater than 40 characters"),
    an_empty_email: ("email", "", "The email field is required."),
    an_email_without_a_domain: ("email", "taylor@", "valid email"),
    an_email_without_an_at: ("email", "taylor.example.com", "valid email"),
    an_empty_age: ("age", "", "The age field is required."),
    an_age_of_twelve: ("age", "12", "between 13 and 120"),
    an_age_of_a_hundred_and_twenty_one: ("age", "121", "between 13 and 120"),
    a_website_without_a_scheme: ("website", "laravel.com", "valid URL"),
    an_ftp_website: ("website", "ftp://example.com", "valid URL"),
    a_color_name: ("color", "blue", "hexadecimal"),
    a_color_without_a_hash: ("color", "1e90ff", "hexadecimal"),
    an_empty_color: ("color", "", "The color field is required."),
    a_bio_over_two_hundred: ("bio", &"b".repeat(201), "greater than 200 characters"),
    a_coupon_too_short: ("coupon", "AB12", "format is invalid"),
    a_coupon_with_letters_where_digits_go: ("coupon", "ABCDE", "format is invalid"),
});

#[laravel::test]
async fn a_birthday_in_the_future_is_rejected(app: Application) {
    app.visit("/signup")
        .fill("name", "Taylor")
        .fill("email", "taylor@example.com")
        .fill("age", "30")
        .select("plan", "pro")
        .check(r#"input[name="interests[]"][value=rust]"#)
        .check("terms")
        .fill("birthday", "2999-01-01")
        .press("Create my account")
        .assert_see_in("#birthday-error", "before today")
        .assert_value("birthday", "2999-01-01")
        .await;
}

#[laravel::test]
async fn no_plan_is_rejected(app: Application) {
    app.visit("/signup")
        .fill("name", "Taylor")
        .fill("email", "taylor@example.com")
        .fill("age", "30")
        .select("plan", "pro")
        .check(r#"input[name="interests[]"][value=rust]"#)
        .check("terms")
        .select("plan", "")
        .press("Create my account")
        .assert_see_in("#plan-error", "The plan field is required.")
        .await;
}

#[laravel::test]
async fn a_plan_the_rules_dont_allow_is_rejected(app: Application) {
    app.visit("/signup")
        .fill("name", "Taylor")
        .fill("email", "taylor@example.com")
        .fill("age", "30")
        .select("plan", "pro")
        .check(r#"input[name="interests[]"][value=rust]"#)
        .check("terms")
        .select("plan", "Enterprise")
        .press("Create my account")
        .assert_present("#plan-error")
        .assert_selected("plan", "enterprise")
        .await;
}

#[laravel::test]
async fn three_roles_are_too_many(app: Application) {
    app.visit("/signup")
        .fill("name", "Taylor")
        .fill("email", "taylor@example.com")
        .fill("age", "30")
        .select("plan", "pro")
        .check(r#"input[name="interests[]"][value=rust]"#)
        .check("terms")
        .select("roles", ["admin", "editor", "viewer"])
        .press("Create my account")
        .assert_present("#roles-error")
        .await;
}

#[laravel::test]
async fn a_role_the_rules_dont_allow_is_rejected(app: Application) {
    app.visit("/signup")
        .fill("name", "Taylor")
        .fill("email", "taylor@example.com")
        .fill("age", "30")
        .select("plan", "pro")
        .check(r#"input[name="interests[]"][value=rust]"#)
        .check("terms")
        .select("roles", ["owner"])
        .press("Create my account")
        .assert_present("#roles-error")
        .await;
}

#[laravel::test]
async fn rejected_roles_stay_selected(app: Application) {
    app.visit("/signup")
        .fill("name", "Taylor")
        .fill("email", "taylor@example.com")
        .fill("age", "30")
        .select("plan", "pro")
        .check(r#"input[name="interests[]"][value=rust]"#)
        .check("terms")
        .select("roles", ["admin", "owner"])
        .fill("name", "")
        .press("Create my account")
        .assert_present("#name-error")
        .assert_script("[...document.getElementById('roles').selectedOptions].map((o) => o.value)", json!(["admin", "owner"]))
        .await;
}

#[laravel::test]
async fn no_interest_is_rejected(app: Application) {
    app.visit("/signup")
        .fill("name", "Taylor")
        .fill("email", "taylor@example.com")
        .fill("age", "30")
        .select("plan", "pro")
        .check(r#"input[name="interests[]"][value=rust]"#)
        .check("terms")
        .uncheck(r#"input[name="interests[]"][value=rust]"#)
        .press("Create my account")
        .assert_present("#interests-error")
        .await;
}

#[laravel::test]
async fn an_interest_the_rules_dont_allow_is_rejected(app: Application) {
    app.visit("/signup")
        .fill("name", "Taylor")
        .fill("email", "taylor@example.com")
        .fill("age", "30")
        .select("plan", "pro")
        .check(r#"input[name="interests[]"][value=rust]"#)
        .check("terms")
        .check(r#"input[name="interests[]"][value=cobol]"#)
        .press("Create my account")
        .assert_present("#interests-error")
        .assert_checked(r#"input[name="interests[]"][value=cobol]"#)
        .assert_checked(r#"input[name="interests[]"][value=rust]"#)
        .await;
}

#[laravel::test]
async fn contact_by_phone_without_a_number_is_rejected(app: Application) {
    app.visit("/signup")
        .fill("name", "Taylor")
        .fill("email", "taylor@example.com")
        .fill("age", "30")
        .select("plan", "pro")
        .check(r#"input[name="interests[]"][value=rust]"#)
        .check("terms")
        .radio("contact", "phone")
        .press("Create my account")
        .assert_see_in("#phone-error", "A phone number is needed to contact you by phone.")
        .assert_radio_selected("contact", "phone")
        .assert_visible("#phone")
        .await;
}

async fn rejects_phone(app: Application, phone: &str) {
    app.visit("/signup")
        .fill("name", "Taylor")
        .fill("email", "taylor@example.com")
        .fill("age", "30")
        .select("plan", "pro")
        .check(r#"input[name="interests[]"][value=rust]"#)
        .check("terms")
        .radio("contact", "phone")
        .fill("phone", phone)
        .press("Create my account")
        .assert_see_in("#phone-error", "format is invalid")
        .assert_value("phone", phone)
        .await;
}

cases!(rejects_phone {
    a_six_digit_phone: ("123456"),
    a_thirteen_digit_phone: ("1234567890123"),
    a_phone_with_dashes: ("555-123-4567"),
    a_phone_with_letters: ("555CALLNOW"),
});

#[laravel::test]
async fn a_pigeon_is_not_a_contact_method(app: Application) {
    app.visit("/signup")
        .fill("name", "Taylor")
        .fill("email", "taylor@example.com")
        .fill("age", "30")
        .select("plan", "pro")
        .check(r#"input[name="interests[]"][value=rust]"#)
        .check("terms")
        .radio("contact", "pigeon")
        .press("Create my account")
        .assert_present("#contact-error")
        .assert_radio_selected("contact", "pigeon")
        .await;
}

#[laravel::test]
async fn terms_not_accepted_are_rejected(app: Application) {
    app.visit("/signup")
        .fill("name", "Taylor")
        .fill("email", "taylor@example.com")
        .fill("age", "30")
        .select("plan", "pro")
        .check(r#"input[name="interests[]"][value=rust]"#)
        .check("terms")
        .uncheck("terms")
        // The button stays disabled without the terms, so a script stands in for a person who removes that.
        .execute("document.getElementById('submit').disabled = false")
        .press("Create my account")
        .assert_see_in("#terms-error", "must be accepted")
        .assert_not_checked("terms")
        .await;
}

#[laravel::test]
async fn an_empty_form_lists_every_required_field(app: Application) {
    app.visit("/signup")
        .fill("color", "")
        .radio("contact", "pigeon")
        .execute("document.getElementById('submit').disabled = false")
        .press("Create my account")
        .assert_visible("#summary")
        .assert_present("#name-error")
        .assert_present("#email-error")
        .assert_present("#age-error")
        .assert_present("#color-error")
        .assert_present("#plan-error")
        .assert_present("#interests-error")
        .assert_present("#contact-error")
        .assert_present("#terms-error")
        .assert_see_in("#summary", "8 fields need fixing")
        .assert_count("#summary li", 8)
        .await;
}

#[laravel::test]
async fn the_summary_names_each_field(app: Application) {
    app.visit("/signup")
        .fill("name", "Taylor")
        .fill("email", "taylor@example.com")
        .fill("age", "30")
        .select("plan", "pro")
        .check(r#"input[name="interests[]"][value=rust]"#)
        .check("terms")
        .fill("name", "")
        .fill("age", "5")
        .press("Create my account")
        .assert_count("#summary li", 2)
        .assert_present(r#"#summary li[data-field="name"]"#)
        .assert_present(r#"#summary li[data-field="age"]"#)
        .assert_see_in(r#"#summary li[data-field="age"]"#, "between 13 and 120")
        .await;
}

#[laravel::test]
async fn old_input_keeps_every_kind_of_field(app: Application) {
    app.visit("/signup")
        .fill("name", "Taylor")
        .fill("email", "taylor@example.com")
        .fill("age", "30")
        .select("plan", "pro")
        .check(r#"input[name="interests[]"][value=rust]"#)
        .check("terms")
        .fill("name", "")
        .fill("website", "https://laravel.com")
        .fill("color", "#abcdef")
        .select("roles", ["editor"])
        .check(r#"input[name="interests[]"][value=go]"#)
        .radio("contact", "phone")
        .fill("phone", "5551234567")
        .fill("bio", "Kept bio")
        .fill("coupon", "abc12")
        .press("Create my account")
        .assert_present("#name-error")
        .assert_value("website", "https://laravel.com")
        .assert_value("color", "#abcdef")
        .assert_selected("roles", "editor")
        .assert_checked(r#"input[name="interests[]"][value=go]"#)
        .assert_not_checked(r#"input[name="interests[]"][value=php]"#)
        .assert_radio_selected("contact", "phone")
        .assert_visible("#phone")
        .assert_value("phone", "5551234567")
        .assert_value("bio", "Kept bio")
        .assert_see_in("#bio-length", "8")
        .assert_value("coupon", "abc12")
        .await;
}

#[laravel::test]
async fn old_input_never_checks_the_terms_again(app: Application) {
    app.visit("/signup")
        .fill("name", "Taylor")
        .fill("email", "taylor@example.com")
        .fill("age", "30")
        .select("plan", "pro")
        .check(r#"input[name="interests[]"][value=rust]"#)
        .check("terms")
        .fill("name", "")
        .press("Create my account")
        .assert_not_checked("terms")
        .assert_button_disabled("Create my account")
        .await;
}

#[laravel::test]
async fn fixing_the_errors_signs_up(app: Application) {
    app.visit("/signup")
        .fill("name", "Taylor")
        .fill("email", "taylor@example.com")
        .fill("age", "30")
        .select("plan", "pro")
        .check(r#"input[name="interests[]"][value=rust]"#)
        .check("terms")
        .fill("name", "")
        .fill("age", "9")
        .press("Create my account")
        .assert_count("#summary li", 2)
        .fill("name", "Fixed")
        .fill("age", "40")
        .check("terms")
        .press("Create my account")
        .assert_see("Welcome, Fixed")
        .assert_see_in("#received #age", "40")
        .await;
}

#[laravel::test]
async fn errors_are_gone_after_a_reload(app: Application) {
    app.visit("/signup")
        .fill("name", "Taylor")
        .fill("email", "taylor@example.com")
        .fill("age", "30")
        .select("plan", "pro")
        .check(r#"input[name="interests[]"][value=rust]"#)
        .check("terms")
        .fill("name", "")
        .press("Create my account")
        .assert_present("#name-error")
        .refresh()
        .assert_not_present("#name-error")
        .assert_not_present("#summary")
        .assert_value("name", "")
        .await;
}

#[laravel::test]
async fn a_name_with_markup_in_old_input_is_escaped(app: Application) {
    app.visit("/signup")
        .fill("name", "Taylor")
        .fill("email", "taylor@example.com")
        .fill("age", "30")
        .select("plan", "pro")
        .check(r#"input[name="interests[]"][value=rust]"#)
        .check("terms")
        .fill("name", "<img src=x onerror=\"window.hacked=1\">")
        .fill("age", "1")
        .press("Create my account")
        .assert_value("name", "<img src=x onerror=\"window.hacked=1\">")
        .assert_script("window.hacked === undefined", true)
        .assert_no_javascript_errors()
        .await;
}
