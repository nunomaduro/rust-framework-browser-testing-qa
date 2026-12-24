//! Select boxes: options by value and by label, option groups, disabled options, and several
//! options at once.

use crate::support::*;

#[laravel::test]
async fn select_takes_a_value_or_a_label_in_any_option_group(app: Application) {
    march(&app);

    editor(&app, 0)
        .await
        .assert_selected("currency", "")
        .assert_script("document.getElementById('currency').validationMessage", "Please select an item in the list.")
        .select("currency", "EUR")
        .assert_selected("currency", "EUR")
        .assert_not_selected("currency", "USD")
        .assert_value("currency", "EUR")
        .select("currency", "Swiss franc")
        .assert_selected("currency", "CHF")
        .assert_not_selected("currency", "EUR")
        // The assertions compare values, so a label is never "selected".
        .assert_not_selected("currency", "Swiss franc")
        // The option's text has a line break, a no-break space, and an entity.
        .select("Currency", "Pound sterling (£)")
        .assert_selected("Currency", "GBP")
        .select("currency", "CHF")
        .select("currency", "  Pound   sterling  (£) ")
        .assert_selected("currency", "GBP")
        // Two options are labelled "Dollar", and the first one is chosen.
        .select("currency", "Dollar")
        .assert_selected("currency", "USD")
        .assert_not_selected("currency", "CAD")
        .select("currency", "CAD")
        .assert_selected("currency", "CAD")
        // The placeholder is an option like any other, by its label or its empty value.
        .select("currency", "Choose a currency")
        .assert_value("currency", "")
        .select("currency", "EUR")
        .select("currency", "")
        .assert_selected("currency", "")
        .await;
}

#[laravel::test]
async fn a_value_wins_over_another_options_label(app: Application) {
    march(&app);
    let after = named("late_fee[after]");

    // The options show 7, 14, 28, and 49 days, with the values 1, 2, 4, and 7 weeks.
    editor(&app, 0)
        .await
        .check("Charge a late fee")
        .assert_selected(&after, "2")
        .select(&after, "28")
        .assert_selected(&after, "4")
        .select(&after, "7")
        .assert_selected(&after, "7")
        .assert_script(&format!("{}.selectedOptions[0].label", element("late_fee[after]")), "49")
        .select(&after, "14")
        .assert_selected(&after, "2")
        .await;
}

#[laravel::test]
#[should_panic(expected = "the option `Real` is disabled")]
async fn a_disabled_option_cant_be_selected(app: Application) {
    march(&app);

    editor(&app, 0).await.select("currency", "Real").await;
}

#[laravel::test]
#[should_panic(expected = "the option `XBT` is disabled")]
async fn an_option_of_a_disabled_group_cant_be_selected(app: Application) {
    march(&app);

    editor(&app, 0).await.assert_enabled("currency").select("currency", "XBT").await;
}

#[laravel::test]
async fn a_list_replaces_what_a_multiple_select_has_selected(app: Application) {
    let invoices = march(&app);
    let page = editor(&app, 1).await;
    fill_basics(&page).await;
    fill_item(&page, 0, "Design", "1", "100").await;

    page.assert_selected("tags[]", "recurring")
        .assert_not_selected("tags[]", "urgent")
        .select("tags[]", ["retainer", "Research & development", "urgent"])
        .assert_selected("tags[]", "urgent")
        .assert_selected("tags[]", "retainer")
        .assert_selected("Tags", "r&d")
        .assert_not_selected("tags[]", "recurring")
        .assert_not_selected("tags", "pro bono")
        // A multiple select's value is its first selected option, in the order of the options.
        .assert_value("tags[]", "urgent")
        .await;
    assert_eq!(page.value("tags").await, "urgent");

    page.select("Tags", "Pro bono")
        .assert_selected("tags", "pro bono")
        .assert_not_selected("tags", "urgent")
        .assert_script("[...document.getElementById('tags').selectedOptions].map((option) => option.value)", ["pro bono"])
        .select("tags", Vec::<String>::new())
        .assert_script("document.getElementById('tags').selectedOptions.length", 0)
        .assert_value("tags", "")
        .select("tags", vec!["Recurring", "pro bono"])
        .press("Save draft")
        .assert_path_is("/invoices/1")
        .await;

    assert_eq!(saved(&invoices, 1).received["tags"], json!(["recurring", "pro bono"]));
}

#[laravel::test]
async fn a_list_on_a_single_select_keeps_only_its_last_option(app: Application) {
    march(&app);

    editor(&app, 0)
        .await
        .select("currency", ["EUR", "Swiss franc", "USD"])
        .assert_selected("currency", "USD")
        .assert_not_selected("currency", "EUR")
        .assert_script("document.getElementById('currency').selectedOptions.length", 1)
        .await;
}
