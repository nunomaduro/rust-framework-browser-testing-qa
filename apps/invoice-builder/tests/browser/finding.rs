//! Finding a field by its id, its name, or the text of its label, and what doesn't count as one.

use crate::support::*;

#[laravel::test]
async fn a_label_finds_its_field_whether_it_wraps_it_or_points_at_it(app: Application) {
    march(&app);
    let page = editor(&app, 0).await;

    page.fill("Street", "Rua Augusta 12")
        .fill("VAT number", "PT999999999")
        .assert_value(&named("client[vat]"), "PT999999999")
        // The field has a second label, after it.
        .fill("Tax ID", "PT111111111")
        .fill("Notes", "Thanks for your business.")
        // What a text area or a select holds isn't part of the label around it.
        .assert_value("Internal memo", "Not shown to the client.")
        .fill("Internal memo", "Chase in April.")
        .select("Currency", "CHF")
        .check("Charge a late fee")
        .select("Charged after days", "28")
        .await;

    let names = ["client[address][street]", "client[vat]", "notes", "memo", "currency", "late_fee[after]"];
    let values: Vec<String> = page.script(&format!("{names:?}.map((name) => document.forms.invoice.elements[name].value)")).await;
    assert_eq!(values, ["Rua Augusta 12", "PT111111111", "Thanks for your business.", "Chase in April.", "CHF", "4"]);
}

#[laravel::test]
async fn a_hint_or_a_marker_inside_a_label_is_part_of_its_text(app: Application) {
    march(&app);

    editor(&app, 0)
        .await
        .assert_see("Billing email")
        .assert_count("Billing email", 0)
        .fill("Billing email We send the invoice here", "pay@acme.test")
        .assert_value(&named("client[email]"), "pay@acme.test")
        // The hint alone is the text of an element inside the label, which stands for the field too.
        .fill("We send the invoice here", "ap@acme.test")
        .assert_value(&named("client[email]"), "ap@acme.test")
        // The `*` of a required field makes the label CSS for anything inside `<client><name>`.
        .assert_see("Client name *")
        .assert_count("Client name *", 0)
        .assert_count("Client name", 0)
        .fill("client-name", "Acme")
        .assert_value(&named("client[name]"), "Acme")
        .await;
}

#[laravel::test]
async fn an_aria_label_a_placeholder_and_a_title_arent_labels(app: Application) {
    march(&app);

    editor(&app, 1)
        .await
        .assert_present("[aria-label='Search invoices'][placeholder='Search invoices']")
        .assert_count("Search invoices", 0)
        .assert_present("[title='Search by client or number']")
        .assert_count("Search by client or number", 0)
        .assert_present("[aria-label='Prefix'][placeholder='INV']")
        .assert_count("Prefix", 0)
        .assert_count("INV", 0)
        .assert_count("Price for one unit", 0)
        // `aria-labelledby` points at the column's heading, so the text finds the heading itself.
        .assert_attribute(&item(0, "qty"), "aria-labelledby", "qty-heading")
        .assert_count("Qty", 1)
        .assert_attribute("Qty", "id", "qty-heading")
        .await;
}

#[laravel::test]
async fn an_id_wins_over_another_fields_name(app: Application) {
    march(&app);

    // The billing email has the id `email`, and the copy has the name `email`.
    editor(&app, 0)
        .await
        .fill("email", "billing@acme.test")
        .assert_value(&named("client[email]"), "billing@acme.test")
        .assert_value("[name=email]", "")
        .fill("Copy to", "me@studio.test")
        .assert_value("[name=email]", "me@studio.test")
        .assert_value("email", "billing@acme.test")
        .assert_value_is_not("email", "me@studio.test")
        .await;
}

#[laravel::test]
async fn an_id_wins_over_a_links_text_even_for_press(app: Application) {
    march(&app);

    // The footer's link says "terms", and the payment terms are in `<fieldset id="terms">`.
    editor(&app, 0)
        .await
        .assert_see_link("terms")
        .press("terms")
        .assert_path_is("/invoices/new")
        .click("terms")
        .assert_path_is("/invoices/new")
        .press("footer a[href='/terms']")
        .assert_path_is("/terms")
        .await;
}

#[laravel::test]
#[ignore = "framework bug: an element with a label's text, such as a column's heading, takes the label's place in a field step; see README"]
async fn the_label_of_every_row_finds_the_first_row(app: Application) {
    march(&app);

    // Each row labels its fields "Description" and "Unit", as the column's headings do.
    editor(&app, 2)
        .await
        .fill("Description", "Design")
        .select("Unit", "Days")
        .assert_value(&item(0, "description"), "Design")
        .assert_selected(&item(0, "unit"), "d")
        .assert_value("Description", "Design")
        .assert_value(&item(1, "description"), "")
        .await;
}

#[laravel::test]
async fn css_tells_the_rows_with_one_label_apart(app: Application) {
    march(&app);

    editor(&app, 2)
        .await
        // The CSS finds the row's labels, and the first one that stands for a field to type in is used.
        .fill("#rows tr:nth-child(2) label", "Hosting")
        .select("#rows tr:nth-child(2) select", "Pieces")
        .fill("#rows tr:nth-child(1) [name$='[description]']", "Design")
        .assert_value(&item(1, "description"), "Hosting")
        .assert_selected(&item(1, "unit"), "pc")
        .assert_value(&item(0, "description"), "Design")
        .assert_selected(&item(0, "unit"), "h")
        .await;
}

#[laravel::test]
#[ignore = "framework bug: a step uses the first usable element of several, and an assertion reads the first one, even when it's hidden; see README"]
async fn an_assertion_reads_the_field_that_the_step_filled(app: Application) {
    march(&app);

    // The phone's search box comes first and is hidden on a wide screen. Both have the id `search`.
    let page = editor(&app, 0).await;
    page.fill("search", "acme").assert_value("search", "acme").await;

    assert_eq!(page.value("search").await, "acme");
}
