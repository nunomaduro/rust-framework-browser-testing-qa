//! A form filled in with the keyboard alone, and an error summary that takes the focus and links
//! to each field with a problem.

use crate::support::*;

#[laravel::test]
async fn the_whole_form_by_keyboard(app: Application) {
    app.visit("/booking")
        .await
        .type_slowly("name", "Ada Lovelace\tada@example.com\t")
        .assert_focused("#contact-email")
        .press_keys("ArrowDown")
        .assert_radio_selected("contact", "phone")
        .assert_visible("phone")
        .press_keys("Tab")
        .assert_focused("phone")
        .type_slowly("phone", "555 0100\t")
        .assert_focused("terms")
        .press_keys([" ", "Tab"])
        .assert_checked("terms")
        .assert_focused("Book")
        .press_keys("Enter")
        .assert_see_in("#thanks", "Thanks, Ada Lovelace. We'll be in touch by phone.")
        .await;
}

#[laravel::test]
async fn enter_in_a_field_submits(app: Application) {
    app.visit("/booking")
        .await
        .fill("name", "Ada")
        .fill("email", "ada@example.com")
        .radio("contact", "email")
        .check("terms")
        .keys("email", "Enter")
        .assert_see_in("#thanks", "Thanks, Ada. We'll be in touch by email.")
        .await;
}

#[laravel::test]
async fn an_empty_form_gets_a_focused_summary(app: Application) {
    app.visit("/booking")
        .await
        .press("Book")
        .assert_focused("#error-summary")
        .assert_attribute("#error-summary", "role", "alert")
        .assert_see_in("#error-summary", "There's a problem")
        .assert_count("#error-summary li", 4)
        .await;
}

async fn summary_link(app: Application, text: &str, field: &str) {
    app.visit("/booking")
        .await
        .press("Book")
        .click(&format!("#error-summary a[href='#{field}']"))
        .assert_focused(&format!("#{field}"))
        .assert_see_in("#error-summary", text)
        .await;
}

cases!(summary_link {
    the_name_error_links_to_the_name: ("name field is required", "name"),
    the_email_error_links_to_the_email: ("email field is required", "email"),
    the_contact_error_links_to_the_first_radio: ("contact field is required", "contact-email"),
    the_terms_error_links_to_the_checkbox: ("terms", "terms"),
});

async fn described(app: Application, field: &str) {
    app.visit("/booking")
        .await
        .press("Book")
        .assert_aria_attribute(field, "invalid", "true")
        .assert_aria_attribute(field, "describedby", &format!("{field}-error"))
        .assert_see_anything_in(&format!("#{field}-error"))
        .await;
}

cases!(described {
    the_name_points_at_its_error: ("name"),
    the_email_points_at_its_error: ("email"),
    the_terms_point_at_their_error: ("terms"),
});

#[laravel::test]
async fn a_valid_field_has_no_error_state(app: Application) {
    app.visit("/booking")
        .await
        .fill("name", "Ada")
        .press("Book")
        .assert_attribute_missing("name", "aria-invalid")
        .assert_attribute_missing("name", "aria-describedby")
        .assert_value("name", "Ada")
        .assert_count("#error-summary li", 3)
        .await;
}

#[laravel::test]
async fn phone_contact_needs_a_number(app: Application) {
    app.visit("/booking")
        .await
        .fill("name", "Ada")
        .fill("email", "ada@example.com")
        .radio("contact", "phone")
        .check("terms")
        .press("Book")
        .assert_count("#error-summary li", 1)
        .assert_see_in("#error-summary", "phone")
        .assert_visible("phone")
        .assert_radio_selected("contact", "phone")
        .assert_checked("terms")
        .click("#error-summary a")
        .assert_focused("phone")
        .await;
}

#[laravel::test]
async fn the_phone_field_hides_for_email_contact(app: Application) {
    app.visit("/booking")
        .await
        .assert_missing("phone")
        .radio("contact", "phone")
        .assert_visible("phone")
        .radio("contact", "email")
        .assert_missing("phone")
        .await;
}

#[laravel::test]
async fn the_radios_share_a_legend(app: Application) {
    app.visit("/booking")
        .await
        .assert_see_in(":is(legend)", "How should we contact you?")
        .assert_attribute("name", "autocomplete", "name")
        .assert_attribute("email", "autocomplete", "email")
        .await;
}

#[laravel::test]
async fn fixing_every_error_books_the_room(app: Application) {
    app.visit("/booking")
        .await
        .press("Book")
        .fill("name", "Grace")
        .fill("email", "grace@example.com")
        .radio("contact", "email")
        .check("terms")
        .press("Book")
        .assert_not_present("#error-summary")
        .assert_see_in("#thanks", "Thanks, Grace.")
        .await;
}
