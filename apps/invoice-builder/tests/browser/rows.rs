//! Rows that the user adds, removes, and reorders, and the buttons that depend on them.

use crate::support::*;

#[laravel::test]
async fn send_is_disabled_until_the_invoice_has_an_item(app: Application) {
    march(&app);

    // The button holds its label in a `<span>`, and has the id `send` and the test name `send`.
    editor(&app, 0)
        .await
        .assert_count("#rows tr", 0)
        .assert_button_disabled("Send")
        .assert_button_disabled("send")
        .assert_button_disabled("@send")
        .assert_button_disabled("#invoice button[formaction$='/send']")
        .assert_disabled("send")
        .assert_button_enabled("Save draft")
        .assert_button_enabled("Print preview")
        // A new row has the focus, so it's filled at once.
        .press("Add item")
        .assert_focused(&item(0, "description"))
        .fill(&item(0, "description"), "Design")
        .fill(&item(0, "price"), "100")
        .assert_count("#rows tr", 1)
        .assert_value("total", "123.00")
        .assert_button_enabled("Send")
        .assert_button_enabled("send")
        .assert_button_enabled("@send")
        .assert_enabled("send")
        .press("Remove")
        .assert_count("#rows tr", 0)
        .assert_button_disabled("Send")
        .assert_value("total", "0.00")
        .await;
}

#[laravel::test]
async fn removing_the_middle_row_renumbers_the_rows_after_it(app: Application) {
    let invoices = march(&app);
    let page = editor(&app, 3).await;
    fill_basics(&page).await;
    for (index, (description, price)) in [("Alpha", "10"), ("Beta", "20"), ("Gamma", "40")].into_iter().enumerate() {
        fill_item(&page, index, description, "1", price).await;
    }

    page.assert_see_in("#subtotal", "70.00")
        .press("#rows tr:nth-child(2) [data-remove]")
        .assert_count("#rows tr", 2)
        .assert_value(&item(0, "description"), "Alpha")
        .assert_value(&item(1, "description"), "Gamma")
        .assert_value(&item(1, "price"), "40")
        .assert_not_present(&item(2, "description"))
        .assert_see_in("#subtotal", "50.00")
        // Every row has a "Remove" button, and the first one is pressed.
        .press("Remove")
        .assert_count("#rows tr", 1)
        .assert_value(&item(0, "description"), "Gamma")
        .assert_see_in("#subtotal", "40.00")
        .press("Add item")
        .fill(&item(1, "description"), "Delta")
        .fill(&item(1, "price"), "5")
        .press("Save draft")
        .assert_path_is("/invoices/1")
        .await;

    assert_eq!(
        saved(&invoices, 1).received["items"],
        json!({
            "0": { "description": "Gamma", "qty": "1", "unit": "h", "price": "40" },
            "1": { "description": "Delta", "qty": "1", "unit": "h", "price": "5" },
        }),
    );
}

#[laravel::test]
async fn press_skips_the_disabled_button_of_the_first_row(app: Application) {
    march(&app);
    let page = editor(&app, 3).await;
    for (index, description) in ["Alpha", "Beta", "Gamma"].into_iter().enumerate() {
        page.fill(&item(index, "description"), description).await;
    }
    let order = "[...document.querySelectorAll('#rows [name$=\"[description]\"]')].map((field) => `${field.name}=${field.value}`)";

    // The first row can't move up, so its button is disabled, and the second row's is the first to press.
    page.assert_button_disabled("Move up")
        .assert_button_enabled("Move down")
        .press("Move up")
        .assert_script(order, ["items[0][description]=Beta", "items[1][description]=Alpha", "items[2][description]=Gamma"])
        .press("Move down")
        .assert_script(order, ["items[0][description]=Alpha", "items[1][description]=Beta", "items[2][description]=Gamma"])
        .press("#rows tr:nth-child(3) [data-move=up]")
        .assert_script(order, ["items[0][description]=Alpha", "items[1][description]=Gamma", "items[2][description]=Beta"])
        .assert_button_disabled("#rows tr:nth-child(3) [data-move=down]")
        .assert_button_enabled("#rows tr:nth-child(2) [data-move=down]")
        .await;
}

#[laravel::test]
async fn a_failed_validation_brings_the_rows_back_with_their_errors(app: Application) {
    let invoices = march(&app);
    let page = editor(&app, 3).await;
    fill_basics(&page).await;
    fill_item(&page, 0, "Alpha", "2", "10").await;
    fill_item(&page, 1, "", "0", "20").await;
    fill_item(&page, 2, "Gamma", "1", "-5").await;

    page.select(&item(2, "unit"), "Days")
        .select("tags[]", ["urgent", "pro bono"])
        .radio(&named("payment[method]"), "cash")
        .press("Save draft")
        .assert_path_is("/invoices/new")
        .assert_see_in("#problems", "The invoice has 3 problems.")
        .assert_count("#rows tr", 3)
        .assert_count("#rows .error", 3)
        // Each error is next to its own row.
        .assert_dont_see_in("#rows tr:nth-child(1)", "field")
        .assert_see_in("#rows tr:nth-child(2)", "The description field is required.")
        .assert_see_in("#rows tr:nth-child(2)", "The quantity field must be at least 1.")
        .assert_see_in("#rows tr:nth-child(3)", "The price field must be at least 0.")
        .assert_dont_see_in("#rows tr:nth-child(3)", "required")
        // And each row has what was typed into it.
        .assert_value(&item(0, "description"), "Alpha")
        .assert_value(&item(0, "qty"), "2")
        .assert_value(&item(1, "description"), "")
        .assert_value(&item(1, "qty"), "0")
        .assert_value(&item(1, "price"), "20")
        .assert_value(&item(2, "price"), "-5")
        .assert_selected(&item(2, "unit"), "d")
        .assert_selected("tags[]", "pro bono")
        .assert_not_selected("tags[]", "recurring")
        .assert_radio_selected(&named("payment[method]"), "cash")
        .assert_value(&named("number[sequence]"), "0042")
        .assert_selected("currency", "EUR")
        .assert_button_enabled("Send")
        .await;
    assert!(invoices.all().is_empty());

    page.fill(&item(1, "description"), "Beta")
        .fill(&item(1, "qty"), "1")
        .fill(&item(2, "price"), "5")
        .assert_value("total", "55.35")
        .press("Send")
        .assert_path_is("/invoices/1")
        .assert_see_in("#total", "55.35")
        .await;
    assert_eq!(saved(&invoices, 1).received["items"]["1"]["description"], "Beta");
}
