use crate::support::*;

async fn renames(app: Application, name: &str) {
    let taylor = user("Taylor", "taylor@example.com").await;

    app.visit("/settings/profile")
        .acting_as(&taylor)
        .await
        .assert_value("name", "Taylor")
        .fill("name", name)
        .press("Save profile")
        .assert_path_is("/settings/profile")
        .assert_see_in("[role=status]", "Profile saved.")
        .assert_value("name", name)
        .click("Dashboard")
        .assert_see_in("#welcome", &format!("Hello, {name}"))
        .await;
}

cases!(renames {
    renaming_to_a_plain_name: ("Otwell"),
    renaming_to_a_two_letter_name: ("Al"),
    renaming_to_an_accented_name: ("José"),
    renaming_to_a_name_with_spaces: ("Taylor Otwell"),
    renaming_to_markup_shows_it_as_text: ("<i>Taylor</i>"),
    renaming_to_a_fifty_character_name: ("Abcdefghijklmnopqrstuvwxyzabcdefghijklmnopqrstuvwx"),
});

async fn rename_is_rejected(app: Application, name: &str, message: &str) {
    let taylor = user("Taylor", "taylor@example.com").await;

    app.visit("/settings/profile")
        .acting_as(&taylor)
        .await
        .fill("name", name)
        .press("Save profile")
        .assert_see_in("#name-error", message)
        .assert_dont_see("Profile saved.")
        .click("Dashboard")
        .assert_see("Hello, Taylor")
        .await;
}

cases!(rename_is_rejected {
    an_empty_name_is_rejected: ("", "The name field is required."),
    a_one_letter_name_is_rejected: ("T", "must be at least 2 characters"),
    a_fifty_one_character_name_is_rejected: ("Abcdefghijklmnopqrstuvwxyzabcdefghijklmnopqrstuvwxy", "must not be greater than 50 characters"),
});

#[laravel::test]
async fn a_rejected_name_keeps_what_the_user_typed(app: Application) {
    let taylor = user("Taylor", "taylor@example.com").await;

    app.visit("/settings/profile")
        .acting_as(&taylor)
        .await
        .fill("name", "T")
        .press("Save profile")
        .assert_value("name", "T")
        .await;
}

#[laravel::test]
async fn renaming_changes_the_database_row(app: Application) {
    let taylor = user("Taylor", "taylor@example.com").await;

    app.visit("/settings/profile")
        .acting_as(&taylor)
        .await
        .fill("name", "Otwell")
        .press("Save profile")
        .assert_see("Profile saved.")
        .await;

    let row = User::find(taylor.id).await.unwrap().unwrap();
    assert_eq!(row.name, "Otwell");
}

async fn change_password(page: Page, current: &str, new: &str, confirmation: &str) -> Page {
    page.fill("current_password", current)
        .fill("password", new)
        .fill("password_confirmation", confirmation)
        .press("Change password")
        .await
}

#[laravel::test]
async fn a_user_changes_their_password_and_signs_in_with_it(app: Application) {
    let taylor = user("Taylor", "taylor@example.com").await;
    let page = app.visit("/settings/password").acting_as(&taylor).await;

    change_password(page, "password", "new-password", "new-password")
        .await
        .assert_see_in("[role=status]", "Password changed.")
        .press("Sign out")
        .navigate("/login")
        .fill("email", "taylor@example.com")
        .fill("password", "password")
        .press("Sign in")
        .assert_see("These credentials do not match our records.")
        .fill("password", "new-password")
        .press("Sign in")
        .assert_see("Hello, Taylor")
        .await;
}

#[laravel::test]
async fn changing_the_password_keeps_this_browser_signed_in(app: Application) {
    let taylor = user("Taylor", "taylor@example.com").await;
    let page = app.visit("/settings/password").acting_as(&taylor).await;

    change_password(page, "password", "new-password", "new-password")
        .await
        .assert_see("Password changed.")
        .navigate("/dashboard")
        .assert_see("Hello, Taylor")
        .await;
}

async fn password_change_is_rejected(app: Application, current: &str, new: &str, confirmation: &str, field: &str, message: &str) {
    let taylor = user("Taylor", "taylor@example.com").await;
    let page = app.visit("/settings/password").acting_as(&taylor).await;

    change_password(page, current, new, confirmation)
        .await
        .assert_path_is("/settings/password")
        .assert_see_in(&format!("#{field}-error"), message)
        .assert_value("current_password", "")
        .assert_value("password", "")
        .assert_dont_see("Password changed.")
        .await;
}

cases!(password_change_is_rejected {
    a_wrong_current_password_is_rejected: ("not-it", "new-password", "new-password", "current-password", "The password is incorrect."),
    a_missing_current_password_is_rejected: ("", "new-password", "new-password", "current-password", "The current password field is required."),
    a_short_new_password_is_rejected: ("password", "short", "short", "password", "at least 8 characters"),
    a_mismatched_new_password_is_rejected: ("password", "new-password", "other-password", "password", "confirmation does not match"),
    a_missing_new_password_is_rejected: ("password", "", "", "password", "The password field is required."),
});

#[laravel::test]
async fn a_rejected_password_change_keeps_the_old_password(app: Application) {
    let taylor = user("Taylor", "taylor@example.com").await;
    let page = app.visit("/settings/password").acting_as(&taylor).await;

    change_password(page, "wrong", "new-password", "new-password")
        .await
        .assert_see("The password is incorrect.")
        .press("Sign out")
        .navigate("/login")
        .fill("email", "taylor@example.com")
        .fill("password", "password")
        .press("Sign in")
        .assert_see("Hello, Taylor")
        .await;
}
