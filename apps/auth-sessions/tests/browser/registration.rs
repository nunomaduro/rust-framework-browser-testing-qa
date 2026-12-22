use crate::support::*;

/// A new account signs in at once and greets the user by name.
async fn registers(app: Application, name: &str, email: &str) {
    app.visit("/register")
        .fill("name", name)
        .fill("email", email)
        .fill("password", "correct-horse")
        .fill("password_confirmation", "correct-horse")
        .press("Create account")
        .assert_path_is("/dashboard")
        .assert_see_in("[role=status]", &format!("Welcome aboard, {name}!"))
        .assert_see_in("#welcome", &format!("Hello, {name}"))
        .assert_see_in("#email", &email.to_lowercase())
        .await;
}

cases!(registers {
    registering_with_a_plain_name: ("Taylor", "taylor@example.com"),
    registering_with_an_uppercase_email_stores_it_lowercased: ("Taylor", "TAYLOR@EXAMPLE.COM"),
    registering_with_a_plus_address: ("Taylor", "taylor+news@example.com"),
    registering_with_a_subdomain_email: ("Taylor", "taylor@mail.example.co.uk"),
    registering_with_an_accented_name: ("Zoë", "zoe@example.com"),
    registering_with_a_hyphenated_name: ("Mary-Jane", "mj@example.com"),
    registering_with_a_one_letter_name: ("Q", "q@example.com"),
    registering_with_a_fifty_character_name: ("Abcdefghijklmnopqrstuvwxyzabcdefghijklmnopqrstuvwx", "long@example.com"),
    registering_with_a_cjk_name: ("李小龙", "lee@example.com"),
    registering_with_an_emoji_name: ("Party 🎉", "party@example.com"),
});

#[laravel::test]
async fn a_registered_user_can_sign_out_and_back_in(app: Application) {
    app.visit("/register")
        .fill("name", "Taylor")
        .fill("email", "taylor@example.com")
        .fill("password", "correct-horse")
        .fill("password_confirmation", "correct-horse")
        .press("Create account")
        .press("Sign out")
        .assert_see("You're signed out.")
        .click("Log in")
        .fill("email", "taylor@example.com")
        .fill("password", "correct-horse")
        .press("Sign in")
        .assert_see("Hello, Taylor")
        .await;
}

#[laravel::test]
async fn the_new_users_row_is_in_the_database(app: Application) {
    app.visit("/register")
        .fill("name", "Taylor")
        .fill("email", "taylor@example.com")
        .fill("password", "correct-horse")
        .fill("password_confirmation", "correct-horse")
        .press("Create account")
        .assert_path_is("/dashboard")
        .await;

    let users = User::query().filter(User::email.eq("taylor@example.com")).get().await.unwrap();
    assert_eq!(users.len(), 1);
    assert_eq!(users[0].name, "Taylor");
    assert!(!users[0].is_admin);
}

/// A rejected registration shows the field's error, keeps the other input, and creates no user.
async fn is_rejected(app: Application, name: &str, email: &str, password: &str, confirmation: &str, field: &str, message: &str) {
    user("Existing", "taken@example.com").await;

    app.visit("/register")
        .fill("name", name)
        .fill("email", email)
        .fill("password", password)
        .fill("password_confirmation", confirmation)
        .press("Create account")
        .assert_path_is("/register")
        .assert_see_in(&format!("#{field}-error"), message)
        .assert_value("name", name.trim())
        .assert_value("email", email)
        .assert_value("password", "")
        .assert_value("password_confirmation", "")
        .await;

    assert_eq!(User::query().count().await.unwrap(), 1);
}

cases!(is_rejected {
    a_missing_name_is_rejected: ("", "a@example.com", "correct-horse", "correct-horse", "name", "The name field is required."),
    a_blank_name_is_rejected: ("   ", "a@example.com", "correct-horse", "correct-horse", "name", "The name field is required."),
    a_name_over_fifty_characters_is_rejected: ("Abcdefghijklmnopqrstuvwxyzabcdefghijklmnopqrstuvwxy", "a@example.com", "correct-horse", "correct-horse", "name", "must not be greater than 50 characters"),
    a_missing_email_is_rejected: ("Taylor", "", "correct-horse", "correct-horse", "email", "The email field is required."),
    an_invalid_email_is_rejected: ("Taylor", "not-an-email", "correct-horse", "correct-horse", "email", "must be a valid email address"),
    an_email_with_two_at_signs_is_rejected: ("Taylor", "a@@example.com", "correct-horse", "correct-horse", "email", "must be a valid email address"),
    an_email_with_a_space_is_rejected: ("Taylor", "tay lor@example.com", "correct-horse", "correct-horse", "email", "must be a valid email address"),
    a_taken_email_is_rejected: ("Taylor", "taken@example.com", "correct-horse", "correct-horse", "email", "The email has already been taken."),
    a_taken_email_in_another_case_is_rejected: ("Taylor", "Taken@Example.com", "correct-horse", "correct-horse", "email", "The email has already been taken."),
    a_missing_password_is_rejected: ("Taylor", "a@example.com", "", "", "password", "The password field is required."),
    a_seven_character_password_is_rejected: ("Taylor", "a@example.com", "1234567", "1234567", "password", "at least 8 characters"),
    a_mismatched_confirmation_is_rejected: ("Taylor", "a@example.com", "correct-horse", "correct-donkey", "password", "confirmation does not match"),
    a_missing_confirmation_is_rejected: ("Taylor", "a@example.com", "correct-horse", "", "password", "confirmation does not match"),
});

#[laravel::test]
async fn every_invalid_field_shows_its_error_at_once(app: Application) {
    app.visit("/register")
        .press("Create account")
        .assert_see_in("#name-error", "The name field is required.")
        .assert_see_in("#email-error", "The email field is required.")
        .assert_see_in("#password-error", "The password field is required.")
        .assert_count(".error", 3)
        .await;
}

#[laravel::test]
async fn fixing_the_errors_registers(app: Application) {
    app.visit("/register")
        .fill("name", "")
        .fill("email", "bad")
        .fill("password", "short")
        .fill("password_confirmation", "short")
        .press("Create account")
        .assert_count(".error", 3)
        .fill("name", "Taylor")
        .fill("email", "taylor@example.com")
        .fill("password", "correct-horse")
        .fill("password_confirmation", "correct-horse")
        .press("Create account")
        .assert_path_is("/dashboard")
        .await;
}

#[laravel::test]
async fn errors_disappear_on_the_next_visit(app: Application) {
    app.visit("/register")
        .fill("name", "")
        .fill("email", "")
        .fill("password", "")
        .fill("password_confirmation", "")
        .press("Create account")
        .assert_present("#name-error")
        .refresh()
        .assert_not_present("#name-error")
        .assert_not_present(".error")
        .await;
}
