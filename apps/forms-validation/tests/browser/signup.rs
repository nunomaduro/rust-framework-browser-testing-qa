use crate::support::*;

#[laravel::test]
async fn the_form_starts_with_its_defaults(app: Application) {
    app.visit("/signup")
        .assert_title("Sign up")
        .assert_value("name", "")
        .assert_value("color", "#336699")
        .assert_selected("plan", "")
        .assert_radio_selected("contact", "email")
        .assert_not_checked("terms")
        .assert_button_disabled("Create my account")
        .assert_missing("#phone")
        .assert_see_in("#bio-count", "0/200")
        .assert_not_present("#summary")
        .await;
}

#[laravel::test]
async fn the_home_page_redirects_to_the_form(app: Application) {
    app.visit("/").assert_path_is("/signup").await;
}

#[laravel::test]
async fn checking_the_terms_enables_the_button(app: Application) {
    app.visit("/signup")
        .assert_button_disabled("Create my account")
        .check("terms")
        .assert_checked("terms")
        .assert_button_enabled("Create my account")
        .uncheck("terms")
        .assert_not_checked("terms")
        .assert_button_disabled("Create my account")
        .await;
}

#[laravel::test]
async fn clicking_the_terms_label_checks_the_box(app: Application) {
    app.visit("/signup")
        .click("I accept the terms")
        .assert_checked("terms")
        .assert_button_enabled("Create my account")
        .await;
}

#[laravel::test]
async fn choosing_phone_shows_the_phone_field(app: Application) {
    app.visit("/signup")
        .assert_missing("#phone")
        .radio("contact", "phone")
        .assert_radio_selected("contact", "phone")
        .assert_visible("#phone")
        .radio("contact", "email")
        .assert_missing("#phone")
        .await;
}

#[laravel::test]
async fn the_bio_counter_follows_typing(app: Application) {
    app.visit("/signup")
        .type_in_slowly("bio", "Hi!")
        .assert_see_in("#bio-length", "3")
        .append("bio", " There")
        .assert_see_in("#bio-length", "9")
        .assert_value("bio", "Hi! There")
        .clear("bio")
        .assert_see_in("#bio-length", "0")
        .await;
}

#[laravel::test]
async fn filling_the_bio_updates_the_counter(app: Application) {
    app.visit("/signup")
        .fill("bio", "Twelve chars")
        .assert_see_in("#bio-length", "12")
        .await;
}

#[laravel::test]
async fn start_over_resets_every_field(app: Application) {
    app.visit("/signup")
        .fill("name", "Taylor")
        .fill("email", "taylor@example.com")
        .fill("age", "30")
        .select("plan", "pro")
        .check(r#"input[name="interests[]"][value=rust]"#)
        .check("terms")
        .fill("bio", "Something")
        .press("Start over")
        .assert_value("name", "")
        .assert_value("bio", "")
        .assert_selected("plan", "")
        .assert_not_checked("terms")
        .assert_button_disabled("Create my account")
        .assert_see_in("#bio-length", "0")
        .await;
}

#[laravel::test]
async fn a_valid_signup_shows_what_the_server_received(app: Application) {
    app.visit("/signup")
        .fill("name", "Taylor")
        .fill("email", "taylor@example.com")
        .fill("age", "30")
        .select("plan", "pro")
        .check(r#"input[name="interests[]"][value=rust]"#)
        .check("terms")
        .press("Create my account")
        .assert_path_is("/signup")
        .assert_title("Welcome")
        .assert_see("Welcome, Taylor")
        .assert_see_in("#email", "taylor@example.com")
        .assert_see_in("#age", "30")
        .assert_see_in("#website", "none")
        .assert_see_in("#birthday", "none")
        .assert_see_in("#color", "#336699")
        .assert_see_in("#plan", "pro")
        .assert_see_in("#roles", "none")
        .assert_see_in("#interests", "rust")
        .assert_see_in("#contact", "email")
        .assert_see_in("#phone", "none")
        .assert_see_in("#bio", "none")
        .assert_see_in("#coupon", "none")
        .await;
}

/// One field set to a valid value reaches the server as `shown`.
async fn accepts(app: Application, field: &str, value: &str, shown: &str) {
    app.visit("/signup")
        .fill("name", "Taylor")
        .fill("email", "taylor@example.com")
        .fill("age", "30")
        .select("plan", "pro")
        .check(r#"input[name="interests[]"][value=rust]"#)
        .check("terms")
        .fill(field, value)
        .press("Create my account")
        .assert_title("Welcome")
        .assert_see_in(&format!("#received #{field}"), shown)
        .await;
}

cases!(accepts {
    a_two_letter_name: ("name", "Al", "Al"),
    a_forty_letter_name: ("name", &"n".repeat(40), &"n".repeat(40)),
    an_accented_name: ("name", "Zoë Saldaña", "Zoë Saldaña"),
    a_name_with_markup_is_shown_as_text: ("name", "<b>Bold</b>", "<b>Bold</b>"),
    an_uppercase_email_is_lowercased: ("email", "TAYLOR@EXAMPLE.COM", "taylor@example.com"),
    an_email_with_a_plus: ("email", "taylor+tests@example.com", "taylor+tests@example.com"),
    the_youngest_age: ("age", "13", "13"),
    the_oldest_age: ("age", "120", "120"),
    an_https_website: ("website", "https://laravel.com", "https://laravel.com"),
    an_http_website_with_a_path: ("website", "http://example.com/a/b?c=d", "http://example.com/a/b?c=d"),
    a_lowercase_hex_color: ("color", "#1e90ff", "#1e90ff"),
    an_uppercase_hex_color: ("color", "#ABCDEF", "#ABCDEF"),
    a_short_hex_color: ("color", "#fff", "#fff"),
    a_bio: ("bio", "Builds things.", "Builds things."),
    a_two_hundred_character_bio: ("bio", &"b".repeat(200), &"b".repeat(200)),
    a_multiline_bio: ("bio", "Line one\nLine two", "Line one"),
    a_coupon: ("coupon", "ABC12", "ABC12"),
    a_lowercase_coupon_is_uppercased: ("coupon", "xyz99", "XYZ99"),
    a_name_with_surrounding_spaces_is_trimmed: ("name", "  Taylor  ", "Taylor"),
});

#[laravel::test]
async fn a_birthday_in_the_past_is_accepted(app: Application) {
    app.visit("/signup")
        .fill("name", "Taylor")
        .fill("email", "taylor@example.com")
        .fill("age", "30")
        .select("plan", "pro")
        .check(r#"input[name="interests[]"][value=rust]"#)
        .check("terms")
        .fill("birthday", "1990-05-17")
        .assert_value("birthday", "1990-05-17")
        .press("Create my account")
        .assert_see_in("#received #birthday", "1990-05-17")
        .await;
}

/// Each plan the select box offers, chosen by value or by label.
async fn chooses_plan(app: Application, option: &str, value: &str) {
    app.visit("/signup")
        .fill("name", "Taylor")
        .fill("email", "taylor@example.com")
        .fill("age", "30")
        .select("plan", "pro")
        .check(r#"input[name="interests[]"][value=rust]"#)
        .check("terms")
        .select("plan", option)
        .assert_selected("plan", value)
        .press("Create my account")
        .assert_see_in("#received #plan", value)
        .await;
}

cases!(chooses_plan {
    the_free_plan: ("free", "free"),
    the_pro_plan_by_label: ("Pro", "pro"),
    the_team_plan: ("team", "team"),
    the_team_plan_by_label: ("Team", "team"),
});

/// A multiple select sends every option chosen.
async fn chooses_roles(app: Application, roles: &[&str], shown: &str) {
    app.visit("/signup")
        .fill("name", "Taylor")
        .fill("email", "taylor@example.com")
        .fill("age", "30")
        .select("plan", "pro")
        .check(r#"input[name="interests[]"][value=rust]"#)
        .check("terms")
        .select("roles", roles)
        .press("Create my account")
        .assert_title("Welcome")
        .assert_see_in("#received #roles", shown)
        .await;
}

cases!(chooses_roles {
    one_role: (&["editor"], "editor"),
    two_roles: (&["admin", "viewer"], "admin, viewer"),
    two_roles_by_label: (&["Admin", "Editor"], "admin, editor"),
});

/// Checking several boxes sends them all, in the page's order.
async fn checks_interests(app: Application, interests: &[&str], shown: &str) {
    let page = app.visit("/signup");
    page.fill("name", "Taylor")
        .fill("email", "taylor@example.com")
        .fill("age", "30")
        .select("plan", "pro")
        .check(r#"input[name="interests[]"][value=rust]"#)
        .check("terms")
        .uncheck(r#"input[name="interests[]"][value=rust]"#)
        .await;
    for interest in interests {
        page.check(&format!(r#"input[name="interests[]"][value={interest}]"#)).await;
    }

    page.press("Create my account").assert_see_in("#received #interests", shown).await;
}

cases!(checks_interests {
    only_php: (&["php"], "php"),
    go_and_js: (&["go", "js"], "go, js"),
    every_allowed_interest: (&["js", "go", "php", "rust"], "rust, php, go, js"),
});

#[laravel::test]
async fn contact_by_phone_with_a_number_is_accepted(app: Application) {
    app.visit("/signup")
        .fill("name", "Taylor")
        .fill("email", "taylor@example.com")
        .fill("age", "30")
        .select("plan", "pro")
        .check(r#"input[name="interests[]"][value=rust]"#)
        .check("terms")
        .radio("contact", "phone")
        .fill("phone", "5551234567")
        .press("Create my account")
        .assert_see_in("#received #contact", "phone")
        .assert_see_in("#received #phone", "5551234567")
        .await;
}

#[laravel::test]
async fn pressing_enter_in_a_text_field_submits(app: Application) {
    app.visit("/signup")
        .fill("name", "Taylor")
        .fill("email", "taylor@example.com")
        .fill("age", "30")
        .select("plan", "pro")
        .check(r#"input[name="interests[]"][value=rust]"#)
        .check("terms")
        .keys("#name", "Enter")
        .assert_title("Welcome")
        .await;
}

#[laravel::test]
async fn tab_moves_from_name_to_email(app: Application) {
    app.visit("/signup")
        .type_in_slowly("name", "Ty\t")
        .assert_focused("#email")
        .assert_not_focused("#name")
        .assert_value("name", "Ty")
        .await;
}

#[laravel::test]
async fn type_in_replaces_the_value(app: Application) {
    app.visit("/signup")
        .fill("name", "First")
        .type_in("name", "Second")
        .assert_value("name", "Second")
        .assert_value_is_not("name", "First")
        .await;
}

#[laravel::test]
async fn submit_presses_the_first_submit_button(app: Application) {
    app.visit("/signup")
        .fill("name", "Taylor")
        .fill("email", "taylor@example.com")
        .fill("age", "30")
        .select("plan", "pro")
        .check(r#"input[name="interests[]"][value=rust]"#)
        .check("terms")
        .submit()
        .assert_title("Welcome")
        .await;
}
