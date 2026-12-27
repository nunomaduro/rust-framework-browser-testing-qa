//! Nested names, such as `items[0][qty]`, in every step and assertion that takes a field.

use crate::support::*;

#[laravel::test]
async fn a_nested_name_finds_its_field(app: Application) {
    editor(&app, 0)
        .await
        // The name is also CSS for a `<client>` with the attributes `address` and `city`, which matches nothing.
        .assert_present("client[address][city]")
        .assert_visible("client[address][city]")
        .assert_count("client[address][city]", 1)
        .assert_not_present("client[address][planet]")
        // A name that ends in `[]` is a name.
        .assert_count("taxes[]", 5)
        .assert_count("tags[]", 1)
        .assert_enabled("tags[]")
        .await;
}

#[laravel::test]
async fn a_nested_name_with_an_index_finds_its_field(app: Application) {
    editor(&app, 2)
        .await
        .fill("items[1][qty]", "2")
        .assert_value("[name='items[1][qty]']", "2")
        .assert_value_is_not("[name='items[0][qty]']", "2")
        .await;
}

#[laravel::test]
async fn the_typing_steps_take_a_nested_name(app: Application) {
    let page = editor(&app, 1).await;
    page.fill("client[address][city]", "Por")
        .append("client[address][city]", "to")
        .assert_value("client[address][city]", "Porto")
        .type_in("client[address][city]", "Lisbon")
        .assert_value("client[address][city]", "Lisbon")
        .assert_value_is_not("client[address][city]", "Porto")
        .clear("client[address][city]")
        .assert_value("client[address][city]", "")
        .type_in_slowly("client[address][city]", "Faro")
        .assert_value("client[address][city]", "Faro")
        .assert_focused("client[address][city]")
        .keys("client[address][city]", ["Backspace", "Backspace", "t", "i", "m", "a"])
        .assert_value("client[address][city]", "Fatima")
        .keys("client[address][city]", "Tab")
        .assert_not_focused("client[address][city]")
        .assert_focused("client[address][country]")
        .keys("items[0][qty]", ["ArrowUp", "ArrowUp"])
        .assert_value("items[0][qty]", "3")
        .assert_focused("items[0][qty]")
        .await;

    assert_eq!(page.value("client[address][city]").await, "Fatima");
    assert_eq!(page.attribute("items[0][qty]", "name").await.as_deref(), Some("items[0][qty]"));
}

#[laravel::test]
async fn the_choosing_steps_take_a_nested_name(app: Application) {
    let page = editor(&app, 1).await;
    page.assert_selected("items[0][unit]", "h")
        .select("items[0][unit]", "Days")
        .assert_selected("items[0][unit]", "d")
        .assert_not_selected("items[0][unit]", "h")
        .assert_not_checked("late_fee[enabled]")
        .assert_disabled("late_fee[percent]")
        .check("late_fee[enabled]")
        .assert_checked("late_fee[enabled]")
        .assert_enabled("late_fee[percent]")
        .uncheck("late_fee[enabled]")
        .assert_not_checked("late_fee[enabled]")
        .assert_radio_selected("payment[method]", "bank")
        .radio("payment[method]", "card")
        .assert_radio_selected("payment[method]", "card")
        .assert_radio_not_selected(("payment[method]", "bank"))
        .await;

    assert_eq!(page.value("items[0][unit]").await, "d");
}

#[laravel::test]
async fn nested_fields_reach_the_server_as_a_tree(app: Application) {
    let invoices = app.swap(Invoices::default());
    let page = editor(&app, 2).await;
    fill_basics(&page).await;
    fill_item(&page, 0, "Design", "3", "100").await;
    fill_item(&page, 1, "Hosting", "1", "20").await;

    page.fill("Street", "Rua Augusta 12")
        .fill("City", "Lisbon")
        .select("items[1][unit]", "Pieces")
        .check(("taxes[]", "city tax"))
        .select("tags[]", ["urgent", "retainer"])
        .check("Charge a late fee")
        .fill("late_fee[percent]", "2.5")
        .assert_value("total", "400.00")
        .press("Send")
        .assert_path_is("/invoices/1")
        .assert_see_in("#status", "Sent")
        .assert_see_in("#city", "Lisbon")
        .assert_see_in("#total", "400.00")
        .assert_count("#lines tbody tr", 2)
        .await;

    let invoice = &invoices.all()[0];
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
async fn attach_takes_a_nested_name_a_label_an_id_or_a_test_name(app: Application) {
    let invoices = app.swap(Invoices::default());
    invoices.all().push(draft(1));

    app.visit("/invoices/1")
        .attach("attachment[file]", "tests/fixtures/timesheet.csv")
        .assert_script("document.getElementById('receipt').files[0].name", "timesheet.csv")
        .attach("Receipt", "tests/fixtures/receipt.pdf")
        .assert_value("receipt", "C:\\fakepath\\receipt.pdf")
        // The form has `novalidate`, so the server is the one to ask for the label.
        .press("Attach")
        .assert_see_in("#label-error", "The label field is required.")
        .assert_script("document.querySelector(\"[name='attachment[label]']\").matches(':invalid')", true)
        .attach("@receipt", "tests/fixtures/timesheet.csv")
        .attach("receipt", "tests/fixtures/receipt.pdf")
        .fill("attachment[label]", "Taxi")
        .press("Attach")
        .assert_see_in("#attachments", "Taxi: receipt.pdf (49 bytes)")
        .await;

    let attachments = &invoices.all()[0].attachments;
    assert_eq!(attachments.len(), 1);
    assert_eq!((attachments[0].label.as_str(), attachments[0].name.as_str(), attachments[0].size), ("Taxi", "receipt.pdf", 49));
}
