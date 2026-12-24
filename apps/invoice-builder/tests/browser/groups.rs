//! Checkboxes and radio buttons found by their group's name and a value, or by a label.

use crate::support::*;

#[laravel::test]
async fn a_pair_finds_a_checkbox_by_a_value_with_spaces_quotes_or_brackets(app: Application) {
    let invoices = march(&app);
    let page = editor(&app, 1).await;
    fill_basics(&page).await;
    fill_item(&page, 0, "Design", "1", "100").await;

    page.assert_checked(("taxes[]", "vat"))
        .assert_not_checked(("taxes[]", "city tax"))
        .check(("taxes[]", "city tax"))
        .check(("taxes[]", "eco \"green\" levy"))
        .check(("taxes[]", "withholding[11.5]"))
        .uncheck(("taxes[]", "vat"))
        .assert_not_checked(("taxes[]", "vat"))
        .assert_checked(("taxes[]", "city tax"))
        .assert_checked(("taxes[]", "eco \"green\" levy"))
        .assert_checked((named("taxes[]"), "withholding[11.5]"))
        // Without a value, the name stands for the first checkbox of the group.
        .assert_not_checked("taxes[]")
        // Checking a checked box, or unchecking an unchecked one, leaves it alone.
        .check(("taxes[]", "city tax"))
        .uncheck(("taxes[]", "vat"))
        .assert_see_in("#tax", "-8.50")
        .assert_value("total", "91.50")
        .press("Save draft")
        .assert_path_is("/invoices/1")
        .await;

    assert_eq!(saved(&invoices, 1).received["taxes"], json!(["city tax", "eco \"green\" levy", "withholding[11.5]"]));
}

#[laravel::test]
async fn a_pair_finds_a_radio_button_by_a_value_with_spaces_quotes_or_brackets(app: Application) {
    let invoices = march(&app);
    let page = editor(&app, 1).await;
    fill_item(&page, 0, "Design", "1", "100").await;

    page.assert_radio_not_selected("[name=terms]")
        .radio("terms", "due on receipt")
        .assert_radio_selected("terms", "due on receipt")
        .radio("terms", "2/10 \"net 30\"")
        .assert_radio_selected("terms", "2/10 \"net 30\"")
        .assert_radio_not_selected(("terms", "due on receipt"))
        .await;
    fill_basics(&page).await;

    page.assert_radio_selected("terms", "net30")
        .radio("terms", "custom[45]")
        .assert_radio_selected("terms", "custom[45]")
        .assert_radio_not_selected(("terms", "net30"))
        .assert_script("document.forms.invoice.elements.terms.value", "custom[45]")
        .press("Save draft")
        .assert_path_is("/invoices/1")
        .await;

    assert_eq!(saved(&invoices, 1).received["terms"], "custom[45]");
}

#[laravel::test]
#[should_panic(expected = "radio button")]
#[ignore = "framework bug: `assert_radio_not_selected` passes on an element that isn't a radio button, such as the group's `<fieldset id>`; see README"]
async fn a_selected_radio_button_fails_assert_radio_not_selected_by_the_groups_name(app: Application) {
    march(&app);

    // The radio buttons are named `terms`, and so is the id of the `<fieldset>` around them.
    editor(&app, 0)
        .await
        .radio("terms", "net30")
        .assert_radio_selected("terms", "net30")
        .assert_radio_not_selected("terms")
        .await;
}

#[laravel::test]
async fn a_label_stands_for_its_radio_button(app: Application) {
    march(&app);

    editor(&app, 0)
        .await
        .check("Net 15")
        .assert_radio_selected("terms", "net15")
        .assert_checked("Net 15")
        .assert_radio_not_selected("Net 30")
        .assert_not_checked("Net 30")
        // The buttons of "Paid by" are hidden behind their labels, which take the click.
        .assert_radio_selected(&named("payment[method]"), "bank")
        .radio(&named("payment[method]"), "card")
        .assert_radio_selected("method-card", "card")
        .assert_radio_not_selected("Bank transfer")
        .check("Cash")
        .assert_radio_selected(&named("payment[method]"), "cash")
        .assert_radio_not_selected(("method-card", "card"))
        .await;
}

#[laravel::test]
#[should_panic(expected = "isn't visible and enabled")]
#[ignore = "framework bug: `check` and `uncheck` by the label of a disabled checkbox pass and change nothing; see README"]
async fn checking_a_disabled_checkbox_by_its_label_fails(app: Application) {
    march(&app);

    // Only a client with a VAT number can have the reverse charge.
    editor(&app, 0).await.assert_disabled("Reverse charge").check("Reverse charge").await;
}

#[laravel::test]
#[ignore = "framework bug: `check` by a label clicks the middle of the label, which can be a link inside it; see README"]
async fn checking_by_a_label_with_a_link_in_it_checks_the_box(app: Application) {
    march(&app);

    editor(&app, 0)
        .await
        .check("Client agreed to the terms of payment")
        .assert_path_is("/invoices/new")
        .assert_checked("agreed")
        .await;
}

#[laravel::test]
#[ignore = "framework bug: a value narrows only the last part of a selector list; see README"]
async fn a_value_narrows_every_part_of_a_selector_list(app: Application) {
    march(&app);

    // The VAT is checked and the city tax isn't.
    editor(&app, 0)
        .await
        .assert_not_checked(("#taxes input, #late-fee input", "city tax"))
        .check(("#taxes input, #late-fee input", "city tax"))
        .assert_checked(("taxes[]", "city tax"))
        .await;
}

#[laravel::test]
async fn a_fieldset_disables_its_fields_but_not_the_checkbox_in_its_legend(app: Application) {
    march(&app);

    editor(&app, 0)
        .await
        .assert_enabled("Charge a late fee")
        .assert_disabled(&named("late_fee[percent]"))
        .assert_disabled("Charged after days")
        .check("Charge a late fee")
        .assert_checked(&named("late_fee[enabled]"))
        .assert_enabled(&named("late_fee[percent]"))
        .assert_enabled("Charged after days")
        .fill(&named("late_fee[percent]"), "2.5")
        .uncheck("Charge a late fee")
        .assert_disabled(&named("late_fee[percent]"))
        .assert_value(&named("late_fee[percent]"), "2.5")
        // A checkbox that a script enables is checked by its label like any other.
        .assert_disabled("Reverse charge")
        .assert_disabled("#reverse")
        .fill("vat", "PT999999999")
        .assert_enabled("Reverse charge")
        .check("Reverse charge")
        .assert_checked(("taxes[]", "reverse"))
        .clear("vat")
        .assert_disabled("reverse")
        .assert_not_checked("reverse")
        .await;
}
