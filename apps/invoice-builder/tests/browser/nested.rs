//! Nested names, such as `items[0][qty]`, in every step and assertion that takes a field.

use crate::support::*;

#[laravel::test]
async fn a_nested_name_is_read_as_css_that_matches_nothing(app: Application) {
    march(&app);

    editor(&app, 0)
        .await
        .assert_present(&named("client[address][city]"))
        .assert_visible(&named("client[address][city]"))
        // The name is CSS for a `<client>` with the attributes `address` and `city`, so these pass.
        .assert_not_present("client[address][city]")
        .assert_missing("client[address][city]")
        .assert_count("client[address][city]", 0)
        // A name that ends in `[]` is a name.
        .assert_count("taxes[]", 5)
        .assert_count("tags[]", 1)
        .assert_enabled("tags[]")
        .await;
}

#[laravel::test]
#[should_panic(expected = "`items[0][qty]` isn't a valid CSS selector")]
async fn a_nested_name_with_an_index_isnt_a_selector(app: Application) {
    march(&app);

    editor(&app, 1).await.fill("items[0][qty]", "2").await;
}

#[laravel::test]
async fn the_typing_steps_take_a_nested_name_as_css(app: Application) {
    march(&app);
    let city = named("client[address][city]");
    let qty = item(0, "qty");

    let page = editor(&app, 1).await;
    page.fill(&city, "Por")
        .append(&city, "to")
        .assert_value(&city, "Porto")
        .type_in(&city, "Lisbon")
        .assert_value(&city, "Lisbon")
        .assert_value_is_not(&city, "Porto")
        .clear(&city)
        .assert_value(&city, "")
        .type_in_slowly(&city, "Faro")
        .assert_value(&city, "Faro")
        .assert_focused(&city)
        .keys(&city, ["Backspace", "Backspace", "t", "i", "m", "a"])
        .assert_value(&city, "Fatima")
        .keys(&city, "Tab")
        .assert_not_focused(&city)
        .assert_focused(&named("client[address][country]"))
        .keys(&qty, ["ArrowUp", "ArrowUp"])
        .assert_value(&qty, "3")
        .assert_focused(&qty)
        .await;

    assert_eq!(page.value(&city).await, "Fatima");
    assert_eq!(page.attribute(&qty, "name").await.as_deref(), Some("items[0][qty]"));
}

#[laravel::test]
async fn the_choosing_steps_take_a_nested_name_as_css(app: Application) {
    march(&app);
    let unit = item(0, "unit");
    let late = named("late_fee[enabled]");
    let method = named("payment[method]");

    let page = editor(&app, 1).await;
    page.assert_selected(&unit, "h")
        .select(&unit, "Days")
        .assert_selected(&unit, "d")
        .assert_not_selected(&unit, "h")
        .assert_not_checked(&late)
        .assert_disabled(&named("late_fee[percent]"))
        .check(&late)
        .assert_checked(&late)
        .assert_enabled(&named("late_fee[percent]"))
        .uncheck(&late)
        .assert_not_checked(&late)
        .assert_radio_selected(&method, "bank")
        .radio(&method, "card")
        .assert_radio_selected(&method, "card")
        .assert_radio_not_selected((method.as_str(), "bank"))
        .await;

    assert_eq!(page.value(&unit).await, "d");
}

#[laravel::test]
async fn nested_fields_reach_the_server_as_a_tree(app: Application) {
    let invoices = march(&app);
    let page = editor(&app, 2).await;
    fill_basics(&page).await;
    fill_item(&page, 0, "Design", "3", "100").await;
    fill_item(&page, 1, "Hosting", "1", "20").await;

    page.fill("Street", "Rua Augusta 12")
        .fill("City", "Lisbon")
        .select(&item(1, "unit"), "Pieces")
        .check(("taxes[]", "city tax"))
        .select("tags[]", ["urgent", "retainer"])
        .check("Charge a late fee")
        .fill(&named("late_fee[percent]"), "2.5")
        .assert_value("total", "400.00")
        .press("Send")
        .assert_path_is("/invoices/1")
        .assert_see_in("#status", "Sent")
        .assert_see_in("#city", "Lisbon")
        .assert_see_in("#total", "400.00")
        .assert_count("#lines tbody tr", 2)
        .await;

    let invoice = saved(&invoices, 1);
    assert_eq!(invoice.number, "INV-2027-0042");
    assert_eq!(invoice.received["number"], json!({ "prefix": "INV", "year": "2027", "sequence": "0042" }));
    assert_eq!(
        invoice.received["client"],
        json!({ "name": "Acme", "email": null, "vat": null, "address": { "street": "Rua Augusta 12", "city": "Lisbon", "country": null } }),
    );
    // Without a type to read them into, the rows stay a map from each row's index to its fields.
    assert_eq!(
        invoice.received["items"],
        json!({
            "0": { "description": "Design", "qty": "3", "unit": "h", "price": "100" },
            "1": { "description": "Hosting", "qty": "1", "unit": "pc", "price": "20" },
        }),
    );
    assert_eq!(invoice.received["taxes"], json!(["vat", "city tax"]));
    assert_eq!(invoice.received["tags"], json!(["urgent", "retainer"]));
    assert_eq!(invoice.received["late_fee"], json!({ "enabled": "1", "percent": "2.5", "after": "2" }));
    assert_eq!(invoice.received["payment"], json!({ "method": "bank" }));
    // The script's total, which the form sends in a read-only field, is the server's.
    assert_eq!(invoice.received["total"], invoice.total);
}

#[laravel::test]
async fn attach_takes_a_nested_name_as_css_a_label_an_id_or_a_test_name(app: Application) {
    let invoices = march(&app);
    invoices.all().push(draft(1));
    let label = named("attachment[label]");

    app.visit("/invoices/1")
        .attach(&named("attachment[file]"), "tests/fixtures/timesheet.csv")
        .assert_script("document.getElementById('receipt').files[0].name", "timesheet.csv")
        .attach("Receipt", "tests/fixtures/receipt.pdf")
        .assert_value("receipt", "C:\\fakepath\\receipt.pdf")
        // The form has `novalidate`, so the server is the one to ask for the label.
        .press("Attach")
        .assert_see_in("#label-error", "The label field is required.")
        .assert_script("document.querySelector(\"[name='attachment[label]']\").matches(':invalid')", true)
        .attach("@receipt", "tests/fixtures/timesheet.csv")
        .attach("receipt", "tests/fixtures/receipt.pdf")
        .fill(&label, "Taxi")
        .press("Attach")
        .assert_see_in("#attachments", "Taxi: receipt.pdf (49 bytes)")
        .await;

    let attachments = saved(&invoices, 1).attachments;
    assert_eq!(attachments.len(), 1);
    assert_eq!((attachments[0].label.as_str(), attachments[0].name.as_str(), attachments[0].size), ("Taxi", "receipt.pdf", 49));
}
