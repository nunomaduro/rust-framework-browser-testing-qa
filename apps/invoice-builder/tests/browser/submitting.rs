//! The ways to submit the editor: its buttons with `formaction`, a button outside the form, an
//! image button, Enter, and what the browser's own validation stops.

use crate::support::*;

async fn ready(app: &Application) -> Page {
    let page = editor(app, 1).await;
    fill_basics(&page).await;
    fill_item(&page, 0, "Design", "3", "100").await;

    page
}

#[laravel::test]
async fn submit_presses_the_first_submit_button_of_the_page(app: Application) {
    let invoices = app.swap(Invoices::default());
    invoices.all().push(draft(1));
    let page = ready(&app).await;

    // The header's search form comes before the editor, in a hidden copy for phones and a shown one.
    page.fill("search", "acme")
        .assert_script("[...document.querySelectorAll('#search')].map((search) => search.value)", ["", "acme"])
        .submit()
        .assert_path_is("/invoices")
        .assert_query_string_has("q", "acme")
        .assert_see_in("#searched", "acme")
        .assert_see_in("@invoice-1", "Acme")
        .await;

    assert_eq!(invoices.all().len(), 1);
}

#[laravel::test]
async fn each_button_posts_the_form_to_its_own_address(app: Application) {
    let invoices = app.swap(Invoices::default());

    ready(&app)
        .await
        .press("Save draft")
        .assert_path_is("/invoices/1")
        .assert_see("Invoice saved as draft.")
        .assert_see_in("#status", "Draft")
        .await;
    ready(&app)
        .await
        .press("Send")
        .assert_path_is("/invoices/2")
        .assert_see("Invoice saved as sent.")
        .assert_see_in("#status", "Sent")
        .await;

    let invoices = invoices.all();
    let (draft, sent) = (&invoices[0], &invoices[1]);
    assert_eq!((draft.posted_to, &draft.received["intent"]), ("/invoices/draft", &json!("draft")));
    assert_eq!((sent.posted_to, &sent.received["intent"]), ("/invoices/send", &json!("send")));
}

#[laravel::test]
async fn a_button_outside_the_form_submits_it_as_a_get(app: Application) {
    let invoices = app.swap(Invoices::default());
    let page = editor(&app, 1).await;

    // The toolbar's button has `form`, `formmethod`, and `formnovalidate`, so an unfinished invoice goes too.
    page.fill("client-name", "Acme & Sons")
        .fill("City", "Vila Nova de Gaia")
        .fill("items[0][description]", "Design")
        .check(("taxes[]", "city tax"))
        .press("Print preview")
        .assert_path_is("/invoices/preview")
        .assert_query_string_has("intent", "preview")
        .assert_query_string_has("client[name]", "Acme & Sons")
        .assert_query_string_has("client[address][city]", "Vila Nova de Gaia")
        .assert_query_string_has("items[0][description]", "Design")
        .assert_query_string_has("items[0][unit]", "h")
        // A name that the form sends twice has its first value.
        .assert_query_string_has("taxes[]", "vat")
        .assert_query_string_present("number[prefix]")
        .assert_query_string_missing("late_fee[percent]")
        .assert_see_in("#preview", "Vila Nova de Gaia")
        .await;

    assert!(invoices.all().is_empty());
}

#[laravel::test]
async fn enter_in_a_field_presses_the_forms_first_button(app: Application) {
    let invoices = app.swap(Invoices::default());

    ready(&app)
        .await
        .keys("client[address][city]", ["P", "o", "r", "t", "o", "Enter"])
        .assert_path_is("/invoices/1")
        .assert_see_in("#status", "Draft")
        .assert_see_in("#city", "Porto")
        .await;

    let invoice = &invoices.all()[0];
    assert_eq!((invoice.posted_to, &invoice.received["intent"]), ("/invoices/draft", &json!("draft")));
}

#[laravel::test]
async fn an_image_button_sends_where_it_was_clicked(app: Application) {
    let invoices = app.swap(Invoices::default());

    ready(&app)
        .await
        // An image button's `alt` isn't its text, so only CSS, an id, or a name finds it.
        .assert_count("Send by post", 0)
        .assert_button_enabled("post")
        .click_at("#post", 7, 11)
        .assert_path_is("/invoices/1")
        .assert_see_in("#status", "Sent")
        .await;
    ready(&app).await.press("post").assert_path_is("/invoices/2").await;

    let invoices = invoices.all();
    let (first, second) = (&invoices[0], &invoices[1]);
    assert_eq!((&first.received["post.x"], &first.received["post.y"]), (&json!("7"), &json!("11")));
    assert_eq!(first.received.get("intent"), None);
    // A press clicks the middle of the image, which is 40 by 28 pixels.
    assert_eq!((&second.received["post.x"], &second.received["post.y"]), (&json!("20"), &json!("14")));
}

#[laravel::test]
async fn the_browsers_validation_stops_send_and_says_why(app: Application) {
    let invoices = app.swap(Invoices::default());
    let page = editor(&app, 1).await;
    let invalid = "[...document.forms.invoice.querySelectorAll('input:invalid, select:invalid')].map((field) => field.name)";

    page.press("Send")
        .assert_path_is("/invoices/new")
        .assert_script(invalid, ["client[name]", "currency", "items[0][description]"])
        .assert_script("document.forms.invoice.elements['client[name]'].validationMessage", "Please fill out this field.")
        .assert_focused("client-name")
        .await;
    fill_basics(&page).await;
    fill_item(&page, 0, "Design", "0", "100").await;

    page.fill("email", "ada")
        .press("Send")
        .assert_path_is("/invoices/new")
        .assert_script(invalid, ["client[email]", "items[0][qty]"])
        .assert_script("document.forms.invoice.elements['client[email]'].validationMessage", "Please include an '@' in the email address. 'ada' is missing an '@'.")
        .assert_script("document.forms.invoice.elements['items[0][qty]'].validationMessage", "Value must be greater than or equal to 1.")
        .assert_focused("email")
        .assert_dont_see("The invoice has")
        .await;
    assert!(invoices.all().is_empty());

    page.fill("email", "ada@acme.test")
        .fill("items[0][qty]", "2")
        .assert_script(invalid, Vec::<String>::new())
        .press("Send")
        .assert_path_is("/invoices/1")
        .await;
    assert_eq!(invoices.all()[0].received["client"]["email"], "ada@acme.test");
}

#[laravel::test]
async fn a_draft_skips_the_browsers_validation_and_meets_the_servers(app: Application) {
    let invoices = app.swap(Invoices::default());

    // "Save draft" has `formnovalidate`, so the empty required fields reach the server.
    editor(&app, 0)
        .await
        .fill("City", "Lisbon")
        .radio("terms", "net15")
        .uncheck(("taxes[]", "vat"))
        .check(("taxes[]", "eco \"green\" levy"))
        .press("Save draft")
        .assert_path_is("/invoices/new")
        .assert_see_in("#problems", "The invoice has")
        .assert_see_in("[data-error='client.name']", "The client name field is required.")
        .assert_see_in("[data-error='number.prefix']", "The prefix field is required.")
        .assert_see_in("[data-error='currency']", "The currency field is required.")
        .assert_see_in("[data-error='items']", "The items field is required.")
        // What was typed and chosen is back.
        .assert_value("client[address][city]", "Lisbon")
        .assert_radio_selected("terms", "net15")
        .assert_not_checked(("taxes[]", "vat"))
        .assert_checked(("taxes[]", "eco \"green\" levy"))
        .assert_button_disabled("Send")
        .await;

    assert!(invoices.all().is_empty());
}
