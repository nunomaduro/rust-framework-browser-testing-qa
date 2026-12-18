use crate::support::*;

#[laravel::test]
async fn enabled_and_disabled_fields(app: Application) {
    app.visit("/fields")
        .await
        .assert_enabled("enabled")
        .assert_disabled("disabled")
        .assert_enabled("readonly")
        .assert_attribute("#readonly", "readonly", "")
        .assert_attribute_missing("#enabled", "readonly")
        .await;
}

#[laravel::test]
async fn a_disabled_fieldset_disables_its_fields_but_not_its_legend(app: Application) {
    app.visit("/fields")
        .await
        .assert_disabled("#in-fieldset")
        .assert_enabled("#in-legend")
        .assert_button_disabled("Locked button")
        .await;
}

#[laravel::test]
async fn aria_disabled_counts_as_disabled(app: Application) {
    app.visit("/fields")
        .await
        .assert_button_disabled("Aria disabled")
        .assert_aria_attribute("#aria-button", "disabled", "true")
        .await;
}

#[laravel::test]
async fn unlocking_the_fieldset_enables_its_fields(app: Application) {
    app.visit("/fields")
        .await
        .press("Unlock section")
        .assert_enabled("#in-fieldset")
        .assert_button_enabled("Locked button")
        .fill("#in-fieldset", "unlocked")
        .assert_value("#in-fieldset", "unlocked")
        .await;
}

#[laravel::test]
async fn a_button_toggles_a_field(app: Application) {
    app.visit("/fields")
        .await
        .assert_enabled("toggle-target")
        .press("Disable field")
        .assert_disabled("toggle-target")
        .assert_see("Enable field")
        .press("Enable field")
        .assert_enabled("toggle-target")
        .fill("toggle-target", "typed")
        .assert_value("toggle-target", "typed")
        .await;
}

#[laravel::test]
async fn checkbox_states(app: Application) {
    app.visit("/fields")
        .await
        .assert_indeterminate("partial")
        .assert_not_checked("partial")
        .assert_checked("checked_box")
        .check("partial")
        .assert_checked("partial")
        .uncheck("checked_box")
        .assert_not_checked("checked_box")
        .await;
}

#[laravel::test]
async fn the_preselected_option(app: Application) {
    app.visit("/fields")
        .await
        .assert_selected("size", "m")
        .assert_not_selected("size", "s")
        .select("size", "Large")
        .assert_selected("size", "l")
        .await;
}

#[laravel::test]
async fn hidden_and_invisible_inputs_are_present_but_not_visible(app: Application) {
    app.visit("/fields")
        .await
        .assert_present("#hidden-input")
        .assert_missing("#hidden-input")
        .assert_present("#invisible")
        .assert_missing("#invisible")
        .assert_value("secret", "shh")
        .assert_value("invisible", "ghost")
        .await;
}

#[laravel::test]
async fn a_textarea_takes_lines(app: Application) {
    app.visit("/fields")
        .await
        .assert_value("notes", "Line one")
        .type_slowly("notes", "\nLine two")
        .assert_value("notes", "Line one\nLine two")
        .await;
}

#[laravel::test]
async fn append_and_clear_a_textarea(app: Application) {
    app.visit("/fields")
        .await
        .append("notes", ", line one and a half")
        .assert_value("notes", "Line one, line one and a half")
        .clear("notes")
        .assert_value("notes", "")
        .await;
}

#[laravel::test]
async fn submitting_leaves_out_disabled_fields(app: Application) {
    app.visit("/fields")
        .await
        .fill("enabled", "yes")
        .press("Send fields")
        .assert_path_is("/fields")
        .assert_see_in("#sent", "enabled=yes")
        .assert_see_in("#sent", "readonly=fixed")
        .assert_see_in("#sent", "in_legend=legend")
        .assert_see_in("#sent", "size=m")
        .assert_dont_see_in("#sent", "disabled=off")
        .assert_dont_see_in("#sent", "in_fieldset")
        .assert_dont_see_in("#sent", "partial")
        .await;
}

#[laravel::test]
async fn submitting_after_unlocking_sends_the_fieldset(app: Application) {
    app.visit("/fields")
        .await
        .press("Unlock section")
        .press("Send fields")
        .assert_see_in("#sent", "in_fieldset=locked")
        .await;
}

#[laravel::test]
async fn focus_follows_clicks(app: Application) {
    app.visit("/fields")
        .await
        .click("#enabled")
        .assert_focused("#enabled")
        .click("#notes")
        .assert_focused("#notes")
        .assert_not_focused("#enabled")
        .await;
}

#[laravel::test]
async fn reading_values_with_getters(app: Application) {
    let page = app.visit("/fields").await;

    assert_eq!(page.value("enabled").await, "on");
    assert_eq!(page.value("size").await, "m");
    assert_eq!(page.attribute("#readonly", "readonly").await.as_deref(), Some(""));
    assert_eq!(page.attribute("#enabled", "readonly").await, None);
    assert_eq!(page.text("#toggle").await, "Disable field");
}

#[laravel::test]
#[ignore = "framework bug: `fill` leaves date, time, color, and range inputs unchanged; see README"]
async fn fill_sets_time_color_and_range_inputs(app: Application) {
    app.visit("/fields")
        .await
        .fill("when", "13:45")
        .fill("shade", "#ff0000")
        .fill("volume", "7")
        .assert_value("when", "13:45")
        .assert_value("shade", "#ff0000")
        .assert_value("volume", "7")
        .await;
}
