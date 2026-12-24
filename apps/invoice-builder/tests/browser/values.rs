//! What each kind of field takes: numbers, dates and times, limits, fields that can't be typed in,
//! and fields whose scripts change the value, the focus, or the element while a step types.

use crate::support::*;

#[laravel::test]
async fn a_number_input_takes_what_typing_would(app: Application) {
    march(&app);
    let (qty, price) = (item(0, "qty"), item(0, "price"));
    let message = format!("{}.validationMessage", element("items[0][price]"));

    editor(&app, 1)
        .await
        .fill(&price, "-3")
        .assert_value(&price, "-3")
        .assert_script(&message, "Value must be greater than or equal to 0.")
        .assert_value("total", "-3.69")
        .fill(&price, "19.999")
        .assert_value(&price, "19.999")
        .assert_script(&message, "Please enter a valid value. The two nearest valid values are 19.99 and 20.")
        .fill(&price, "1e2")
        .assert_value(&price, "1e2")
        .assert_script(&message, "")
        .assert_value("total", "123.00")
        // The arrow keys step by the input's `step`, and stop at its `max` and `min`.
        .fill("discount", "99.5")
        .keys("discount", ["ArrowUp", "ArrowUp"])
        .assert_value("discount", "100")
        .assert_value("total", "0.00")
        .fill("discount", "150")
        .assert_script("document.getElementById('discount').validity.rangeOverflow", true)
        .fill("discount", "0.5")
        .keys("discount", ["ArrowDown", "ArrowDown"])
        .assert_value("discount", "0")
        .keys(&qty, ["ArrowUp", "ArrowUp"])
        .assert_value(&qty, "3")
        .assert_see_in("#rows [data-line]", "300.00")
        .clear(&qty)
        .assert_value(&qty, "")
        .assert_value("total", "0.00")
        .await;
}

#[laravel::test]
#[should_panic(expected = "`1,5` isn't a valid value for an input of the type `number`")]
async fn a_decimal_comma_isnt_a_number(app: Application) {
    march(&app);

    editor(&app, 1).await.fill(&item(0, "price"), "1,5").await;
}

#[laravel::test]
async fn date_and_time_inputs_take_their_iso_values(app: Application) {
    let invoices = march(&app);
    let page = editor(&app, 1).await;
    fill_basics(&page).await;
    fill_item(&page, 0, "Design", "1", "100").await;
    let due = named("dates[due]");
    let time = named("reminder[time]");

    page.assert_value("Issued", "2027-03-01")
        .assert_value("Due", "2027-03-31")
        // A date before the input's `min` is a value, which only the browser's validation minds.
        .fill(&due, "2027-02-01")
        .assert_value(&due, "2027-02-01")
        .assert_script(&format!("{}.validationMessage", element("dates[due]")), "Value must be 03/01/2027 or later.")
        // Typed keys go through the input's own boxes: month, day, and year.
        .clear(&due)
        .assert_value(&due, "")
        .type_in_every(&due, "04152027", 5.milliseconds())
        .assert_value(&due, "2027-04-15")
        .fill(&named("period[month]"), "2027-02")
        .assert_value("Service month", "2027-02")
        // 2026 has 53 weeks.
        .fill(&named("period[week]"), "2026-W53")
        .assert_value("Service week", "2026-W53")
        .fill(&time, "09:30:15")
        .assert_value(&time, "09:30:15")
        .fill(&time, "09:30")
        .assert_value("Remind at", "09:30")
        // The browser takes a space between the date and the time, and writes a `T`.
        .fill("send_at", "2027-03-05 08:00")
        .assert_value("Send on", "2027-03-05T08:00")
        .press("Save draft")
        .assert_path_is("/invoices/1")
        .await;

    let received = saved(&invoices, 1).received;
    assert_eq!(received["dates"], json!({ "issued": "2027-03-01", "due": "2027-04-15" }));
    assert_eq!(received["period"], json!({ "month": "2027-02", "week": "2026-W53" }));
    assert_eq!(received["reminder"], json!({ "time": "09:30" }));
    assert_eq!(received["send_at"], "2027-03-05T08:00");
}

#[laravel::test]
#[should_panic(expected = "`2027-W53` isn't a valid value for an input of the type `week`")]
async fn a_week_that_its_year_doesnt_have_isnt_a_value(app: Application) {
    march(&app);

    // 2027 has 52 weeks.
    editor(&app, 0).await.fill(&named("period[week]"), "2027-W53").await;
}

#[laravel::test]
async fn a_text_field_cuts_at_its_maxlength_and_only_marks_a_pattern(app: Application) {
    march(&app);
    let message = format!("{}.validationMessage", element("client[vat]"));

    // A VAT number is two capitals and nine digits.
    editor(&app, 0)
        .await
        .fill("vat", "pt9999999990000")
        .assert_value("vat", "pt999999999")
        .assert_script(&message, "Please match the requested format.")
        .append("vat", "1")
        .assert_value("vat", "pt999999999")
        .fill("@vat", "PT999999999")
        .assert_script(&message, "")
        // A field with suggestions takes any text, and its list doesn't cover the next click.
        .assert_attribute(&named("client[address][country]"), "list", "countries")
        .fill("Country", "Por")
        .assert_value(&named("client[address][country]"), "Por")
        .press("Add item")
        .assert_count("#rows tr", 1)
        .assert_dont_see("Portugal")
        .await;
}

#[laravel::test]
#[should_panic(expected = "the element matching `Amount due` isn't visible, enabled, and editable")]
async fn a_read_only_field_cant_be_filled(app: Application) {
    march(&app);

    editor(&app, 0)
        .await
        .assert_enabled("Amount due")
        .assert_value("Amount due", "0.00")
        .fill("Amount due", "1")
        .await;
}

#[laravel::test]
#[should_panic(expected = "the element matching `[name='late_fee[after]']` isn't visible and enabled")]
async fn a_select_that_its_fieldset_disables_cant_be_used(app: Application) {
    march(&app);

    editor(&app, 0).await.select(&named("late_fee[after]"), "4").await;
}

#[laravel::test]
async fn a_field_that_reformats_itself_keeps_every_digit(app: Application) {
    let invoices = march(&app);
    let page = editor(&app, 1).await;
    fill_basics(&page).await;
    fill_item(&page, 0, "Design", "10", "2000").await;

    // The deposit groups its digits in thousands on every key.
    page.fill("deposit", "1234")
        .assert_value("deposit", "1,234")
        .assert_value("total", "23366.00")
        .append("deposit", "5")
        .assert_value("deposit", "12,345")
        .type_in_every("Deposit", "67", 5.milliseconds())
        .assert_value("deposit", "1,234,567")
        .fill("deposit", "2a4b6")
        .assert_value("deposit", "246")
        .clear("deposit")
        .assert_value("deposit", "")
        .type_in_every("deposit", "12345", 5.milliseconds())
        .assert_value("deposit", "12,345")
        .assert_value("total", "12255.00")
        .press("Save draft")
        .assert_path_is("/invoices/1")
        .assert_see_in("#total", "12255.00")
        .await;

    assert_eq!(saved(&invoices, 1).received["deposit"], "12,345");
}

#[laravel::test]
async fn typing_slowly_flows_through_the_boxes_of_the_invoice_number(app: Application) {
    march(&app);
    let (prefix, year, sequence) = (named("number[prefix]"), named("number[year]"), named("number[sequence]"));

    // A full box hands the focus to the next one.
    editor(&app, 0)
        .await
        .type_in_every(&prefix, "INV20270042", 5.milliseconds())
        .assert_value(&prefix, "INV")
        .assert_value(&year, "2027")
        .assert_value(&sequence, "0042")
        .assert_focused(&sequence)
        // An emptied box hands it back.
        .keys(&sequence, ["Backspace", "Backspace", "Backspace", "Backspace", "Backspace"])
        .assert_value(&sequence, "")
        .assert_value(&year, "202")
        .assert_focused(&year)
        // `fill` on the first box types what fits, and the rest is lost.
        .fill(&prefix, "ACME")
        .assert_value(&prefix, "ACM")
        .assert_focused(&year)
        .assert_value(&year, "202")
        .await;
}

#[laravel::test]
#[ignore = "framework bug: `fill` sends an `input` event with an empty value before it types, so a script that reacts to an empty field gets the text elsewhere; see README"]
async fn fill_types_into_a_box_that_hands_the_focus_back_when_its_emptied(app: Application) {
    march(&app);
    let (prefix, year) = (named("number[prefix]"), named("number[year]"));

    editor(&app, 0)
        .await
        .fill(&prefix, "INV")
        .fill(&year, "2027")
        .assert_value(&year, "2027")
        .assert_value(&prefix, "INV")
        .fill(&year, "2028")
        .assert_value(&year, "2028")
        .await;
}

#[laravel::test]
async fn the_total_follows_every_key(app: Application) {
    march(&app);
    let price = item(0, "price");

    editor(&app, 1)
        .await
        .execute("window.totals = []; document.forms.invoice.addEventListener('input', () => totals.push(document.forms.invoice.elements.total.value))")
        .type_in_every(&price, "125", 5.milliseconds())
        .assert_script("totals", ["1.23", "14.76", "153.75"])
        .assert_see_in("#subtotal", "125.00")
        .assert_see_in("#tax", "28.75")
        .execute("totals.length = 0")
        // A fill is one insertion, so the page never sees the total of a part of the price.
        .fill(&price, "80")
        .assert_script("totals.at(-1)", "98.40")
        .assert_script("totals.includes('9.84')", false)
        .execute("totals.length = 0")
        .append(&price, "0")
        .assert_script("totals.at(-1)", "984.00")
        .assert_script("totals.includes('9.84') || totals.includes('98.40')", false)
        .await;
}

#[laravel::test]
async fn a_row_that_draws_itself_again_on_every_key_keeps_what_is_typed(app: Application) {
    let invoices = march(&app);
    let page = editor(&app, 1).await;
    fill_basics(&page).await;
    fill_item(&page, 0, "Design", "1", "100").await;
    let field = |index: usize, name: &str| named(&format!("schedule[{index}][{name}]"));

    // Every `input` event replaces the installments' elements, and the script puts the caret back.
    page.assert_see_in("#unscheduled", "Paid in one go.")
        .press("Add installment")
        .press("Add installment")
        .assert_count("[data-installment]", 2)
        .fill(&field(0, "label"), "Deposit")
        .assert_value(&field(0, "label"), "Deposit")
        .type_in_every(&field(0, "label"), " now", 5.milliseconds())
        .assert_value(&field(0, "label"), "Deposit now")
        .assert_focused(&field(0, "label"))
        .append(&field(0, "label"), "!")
        .assert_value(&field(0, "label"), "Deposit now!")
        .fill(&field(0, "percent"), "40")
        .assert_see_in("#unscheduled", "60% left to schedule")
        .type_in_every(&field(1, "percent"), "60", 5.milliseconds())
        .assert_value(&field(1, "percent"), "60")
        .assert_see_in("#unscheduled", "0% left to schedule")
        .clear(&field(0, "label"))
        .assert_value(&field(0, "label"), "")
        // Both rows label the field "Installment", and the first one is filled.
        .fill("Installment", "First half")
        .fill(&field(1, "label"), "On delivery")
        .assert_value(&field(0, "label"), "First half")
        .press("Save draft")
        .assert_path_is("/invoices/1")
        .await;

    assert_eq!(
        saved(&invoices, 1).received["schedule"],
        json!({ "0": { "label": "First half", "percent": "40" }, "1": { "label": "On delivery", "percent": "60" } }),
    );
}

#[laravel::test]
async fn a_late_answer_fills_only_the_fields_left_empty(app: Application) {
    march(&app);

    // The registry takes a moment to answer, and the assertions wait for it.
    editor(&app, 0)
        .await
        .fill("City", "Porto")
        .fill("vat", "PT501234567")
        .assert_value("client-name", "Acme, Lda")
        .assert_see_in("#lookup", "Found Acme, Lda.")
        .assert_value(&named("client[address][street]"), "Rua Augusta 12")
        .assert_value("City", "Porto")
        .assert_value("Country", "Portugal")
        .assert_enabled("Reverse charge")
        // An answer to a number that was typed over never arrives on the page.
        .fill("vat", "ES123456789")
        .fill("vat", "PT000000000")
        .assert_see_in("#lookup", "Not a client yet.")
        .assert_value("client-name", "Acme, Lda")
        .assert_dont_see("El Viento")
        .await;
}
