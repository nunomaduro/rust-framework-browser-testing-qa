use crate::support::*;

#[laravel::test]
async fn the_review_shows_every_answer(app: Application) {
    app.visit("/checkout/account")
        .fill("name", "Taylor")
        .fill("email", "taylor@example.com")
        .press("Continue")
        .assert_path_is("/checkout/shipping")
        .fill("address", "1 Main Street")
        .fill("postcode", "1000-001")
        .select("country", "pt")
        .radio("method", "standard")
        .press("Continue")
        .assert_path_is("/checkout/payment")
        .radio("pay_with", "card")
        .fill("card", "4242424242424242")
        .fill("expiry", "12/30")
        .press("Review order")
        .assert_path_is("/checkout/review")
        .assert_title("Step 4: Review")
        .assert_see_in("#review-account", "Taylor <taylor@example.com>")
        .assert_see_in("#review-shipping", "1 Main Street, 1000-001, PT")
        .assert_see_in("#method", "standard")
        .assert_see_in("#paying", "Card ending 4242")
        .assert_count("#progress li.done", 3)
        .assert_attribute("@step-review", "aria-current", "step")
        .await;
}

/// Delivery, country, and gift wrap decide the total; the subtotal is always €40.00.
async fn prices(app: Application, country: &str, method: &str, gift: bool, shipping: &str, wrap: &str, total: &str) {
    let page = app.visit("/checkout/account")
        .fill("name", "Taylor")
        .fill("email", "taylor@example.com")
        .press("Continue")
        .assert_path_is("/checkout/shipping")
        .fill("address", "1 Main Street")
        .fill("postcode", "1000-001")
        .select("country", country)
        .radio("method", method)
        .await;
    if gift {
        page.check("gift").await;
    }
    page.press("Continue")
        .assert_path_is("/checkout/payment")
        .radio("pay_with", "card")
        .fill("card", "4242424242424242")
        .fill("expiry", "12/30")
        .press("Review order")
        .assert_path_is("/checkout/review")
        .assert_see_in("#subtotal", "€40.00")
        .assert_see_in("#shipping-cost", shipping)
        .assert_see_in("#gift-cost", wrap)
        .assert_see_in("#total", total)
        .await;
}

cases!(prices {
    standard_to_portugal: ("pt", "standard", false, "€5.00", "€0.00", "€45.00"),
    standard_to_the_uk: ("uk", "standard", false, "€8.00", "€0.00", "€48.00"),
    standard_to_the_us: ("us", "standard", false, "€15.00", "€0.00", "€55.00"),
    standard_to_japan: ("jp", "standard", false, "€15.00", "€0.00", "€55.00"),
    express_to_portugal: ("pt", "express", false, "€15.00", "€0.00", "€55.00"),
    express_to_the_uk: ("uk", "express", false, "€18.00", "€0.00", "€58.00"),
    express_to_japan: ("jp", "express", false, "€25.00", "€0.00", "€65.00"),
    pickup_in_portugal: ("pt", "pickup", false, "€0.00", "€0.00", "€40.00"),
    pickup_in_the_us: ("us", "pickup", false, "€0.00", "€0.00", "€40.00"),
    gift_wrapped_standard_to_portugal: ("pt", "standard", true, "€5.00", "€3.50", "€48.50"),
    gift_wrapped_express_to_japan: ("jp", "express", true, "€25.00", "€3.50", "€68.50"),
    gift_wrapped_pickup: ("uk", "pickup", true, "€0.00", "€3.50", "€43.50"),
    express_to_the_us: ("us", "express", false, "€25.00", "€0.00", "€65.00"),
    pickup_in_the_uk: ("uk", "pickup", false, "€0.00", "€0.00", "€40.00"),
    pickup_in_japan: ("jp", "pickup", false, "€0.00", "€0.00", "€40.00"),
    gift_wrapped_standard_to_the_uk: ("uk", "standard", true, "€8.00", "€3.50", "€51.50"),
    gift_wrapped_standard_to_the_us: ("us", "standard", true, "€15.00", "€3.50", "€58.50"),
    gift_wrapped_standard_to_japan: ("jp", "standard", true, "€15.00", "€3.50", "€58.50"),
    gift_wrapped_express_to_portugal: ("pt", "express", true, "€15.00", "€3.50", "€58.50"),
    gift_wrapped_express_to_the_uk: ("uk", "express", true, "€18.00", "€3.50", "€61.50"),
    gift_wrapped_express_to_the_us: ("us", "express", true, "€25.00", "€3.50", "€68.50"),
    gift_wrapped_pickup_in_portugal: ("pt", "pickup", true, "€0.00", "€3.50", "€43.50"),
});

/// Editing a step from the review returns straight to the review with the new answer.
async fn edits(app: Application, link: &str, field: &str, value: &str, shown_in: &str) {
    app.visit("/checkout/account")
        .fill("name", "Taylor")
        .fill("email", "taylor@example.com")
        .press("Continue")
        .assert_path_is("/checkout/shipping")
        .fill("address", "1 Main Street")
        .fill("postcode", "1000-001")
        .select("country", "pt")
        .radio("method", "standard")
        .press("Continue")
        .assert_path_is("/checkout/payment")
        .radio("pay_with", "card")
        .fill("card", "4242424242424242")
        .fill("expiry", "12/30")
        .press("Review order")
        .assert_path_is("/checkout/review")
        .click(link)
        .fill(field, value)
        .press(if link == "Edit payment" { "Review order" } else { "Continue" })
        .assert_path_is("/checkout/review")
        .assert_see_in(shown_in, value)
        .await;
}

cases!(edits {
    editing_the_name: ("Edit account", "name", "Abigail", "#review-account"),
    editing_the_address: ("Edit shipping", "address", "22 Acacia Avenue", "#review-shipping"),
    editing_the_postcode: ("Edit shipping", "postcode", "SW1A 1AA", "#review-shipping"),
});

#[laravel::test]
async fn editing_the_card_changes_its_last_digits(app: Application) {
    app.visit("/checkout/account")
        .fill("name", "Taylor")
        .fill("email", "taylor@example.com")
        .press("Continue")
        .assert_path_is("/checkout/shipping")
        .fill("address", "1 Main Street")
        .fill("postcode", "1000-001")
        .select("country", "pt")
        .radio("method", "standard")
        .press("Continue")
        .assert_path_is("/checkout/payment")
        .radio("pay_with", "card")
        .fill("card", "4242424242424242")
        .fill("expiry", "12/30")
        .press("Review order")
        .assert_path_is("/checkout/review")
        .click("Edit payment")
        .assert_value("card", "4242424242424242")
        .fill("card", "5555555555554444")
        .press("Review order")
        .assert_see_in("#paying", "Card ending 4444")
        .await;
}

#[laravel::test]
async fn changing_the_delivery_changes_the_total(app: Application) {
    app.visit("/checkout/account")
        .fill("name", "Taylor")
        .fill("email", "taylor@example.com")
        .press("Continue")
        .assert_path_is("/checkout/shipping")
        .fill("address", "1 Main Street")
        .fill("postcode", "1000-001")
        .select("country", "pt")
        .radio("method", "standard")
        .press("Continue")
        .assert_path_is("/checkout/payment")
        .radio("pay_with", "card")
        .fill("card", "4242424242424242")
        .fill("expiry", "12/30")
        .press("Review order")
        .assert_path_is("/checkout/review")
        .assert_see_in("#total", "€45.00")
        .click("Edit shipping")
        .radio("method", "express")
        .check("gift")
        .press("Continue")
        .assert_see_in("#total", "€58.50")
        .assert_see_in("#method", "express, gift wrapped")
        .await;
}

#[laravel::test]
async fn the_terms_must_be_accepted(app: Application) {
    app.visit("/checkout/account")
        .fill("name", "Taylor")
        .fill("email", "taylor@example.com")
        .press("Continue")
        .assert_path_is("/checkout/shipping")
        .fill("address", "1 Main Street")
        .fill("postcode", "1000-001")
        .select("country", "pt")
        .radio("method", "standard")
        .press("Continue")
        .assert_path_is("/checkout/payment")
        .radio("pay_with", "card")
        .fill("card", "4242424242424242")
        .fill("expiry", "12/30")
        .press("Review order")
        .assert_path_is("/checkout/review")
        .press("Place order")
        .assert_path_is("/checkout/review")
        .assert_see_in("#terms-error", "must be accepted")
        .await;
}

#[laravel::test]
async fn placing_the_order_thanks_the_user(app: Application) {
    app.visit("/checkout/account")
        .fill("name", "Taylor")
        .fill("email", "taylor@example.com")
        .press("Continue")
        .assert_path_is("/checkout/shipping")
        .fill("address", "1 Main Street")
        .fill("postcode", "1000-001")
        .select("country", "pt")
        .radio("method", "standard")
        .press("Continue")
        .assert_path_is("/checkout/payment")
        .radio("pay_with", "card")
        .fill("card", "4242424242424242")
        .fill("expiry", "12/30")
        .press("Review order")
        .assert_path_is("/checkout/review")
        .check("terms")
        .press("Place order")
        .assert_path_is("/orders/1001")
        .assert_title("Order 1001")
        .assert_see_in("[role=status]", "Thank you for your order!")
        .assert_see_in("#thanks", "We'll email taylor@example.com.")
        .assert_not_present("#progress")
        .await;
}

#[laravel::test]
async fn placing_an_order_clears_the_checkout(app: Application) {
    app.visit("/checkout/account")
        .fill("name", "Taylor")
        .fill("email", "taylor@example.com")
        .press("Continue")
        .assert_path_is("/checkout/shipping")
        .fill("address", "1 Main Street")
        .fill("postcode", "1000-001")
        .select("country", "pt")
        .radio("method", "standard")
        .press("Continue")
        .assert_path_is("/checkout/payment")
        .radio("pay_with", "card")
        .fill("card", "4242424242424242")
        .fill("expiry", "12/30")
        .press("Review order")
        .assert_path_is("/checkout/review")
        .check("terms")
        .press("Place order")
        .click("Shop again")
        .assert_value("name", "")
        .navigate("/checkout/review")
        .assert_path_is("/checkout/account")
        .await;
}

#[laravel::test]
async fn a_second_order_gets_the_next_number(app: Application) {
    let page = app.visit("/checkout/account")
        .fill("name", "Taylor")
        .fill("email", "taylor@example.com")
        .press("Continue")
        .assert_path_is("/checkout/shipping")
        .fill("address", "1 Main Street")
        .fill("postcode", "1000-001")
        .select("country", "pt")
        .radio("method", "standard")
        .press("Continue")
        .assert_path_is("/checkout/payment")
        .radio("pay_with", "card")
        .fill("card", "4242424242424242")
        .fill("expiry", "12/30")
        .press("Review order")
        .assert_path_is("/checkout/review")
        .check("terms")
        .press("Place order")
        .assert_see("Order #1001")
        .await;

    page.navigate("/checkout/account")
        .fill("name", "Taylor")
        .fill("email", "taylor@example.com")
        .press("Continue")
        .assert_path_is("/checkout/shipping")
        .fill("address", "2 Side Street")
        .fill("postcode", "90210")
        .select("country", "us")
        .press("Continue")
        .fill("card", "4242424242424242")
        .fill("expiry", "01/29")
        .press("Review order")
        .check("terms")
        .press("Place order")
        .assert_see("Order #1002")
        .navigate("/orders/1001")
        .assert_see("Order #1001")
        .await;
}

#[laravel::test]
async fn going_back_after_placing_reloads_as_a_fresh_checkout(app: Application) {
    app.visit("/checkout/account")
        .fill("name", "Taylor")
        .fill("email", "taylor@example.com")
        .press("Continue")
        .assert_path_is("/checkout/shipping")
        .fill("address", "1 Main Street")
        .fill("postcode", "1000-001")
        .select("country", "pt")
        .radio("method", "standard")
        .press("Continue")
        .assert_path_is("/checkout/payment")
        .radio("pay_with", "card")
        .fill("card", "4242424242424242")
        .fill("expiry", "12/30")
        .press("Review order")
        .assert_path_is("/checkout/review")
        .check("terms")
        .press("Place order")
        .assert_path_is("/orders/1001")
        .back()
        .refresh()
        .assert_path_is("/checkout/account")
        .await;
}

#[laravel::test]
async fn the_progress_links_reach_every_finished_step(app: Application) {
    app.visit("/checkout/account")
        .fill("name", "Taylor")
        .fill("email", "taylor@example.com")
        .press("Continue")
        .assert_path_is("/checkout/shipping")
        .fill("address", "1 Main Street")
        .fill("postcode", "1000-001")
        .select("country", "pt")
        .radio("method", "standard")
        .press("Continue")
        .assert_path_is("/checkout/payment")
        .radio("pay_with", "card")
        .fill("card", "4242424242424242")
        .fill("expiry", "12/30")
        .press("Review order")
        .assert_path_is("/checkout/review")
        .click("#progress a[href='/checkout/account']")
        .assert_path_is("/checkout/account")
        .click("#progress a[href='/checkout/payment']")
        .assert_path_is("/checkout/payment")
        .assert_see_link("Account")
        .assert_see_link("Payment")
        .assert_dont_see_link("Review")
        .await;
}

#[laravel::test]
async fn the_review_lists_the_country_code(app: Application) {
    app.visit("/checkout/account")
        .fill("name", "Taylor")
        .fill("email", "taylor@example.com")
        .press("Continue")
        .assert_path_is("/checkout/shipping")
        .fill("address", "1 Main Street")
        .fill("postcode", "1000-001")
        .select("country", "jp")
        .radio("method", "express")
        .press("Continue")
        .assert_path_is("/checkout/payment")
        .radio("pay_with", "card")
        .fill("card", "4242424242424242")
        .fill("expiry", "12/30")
        .press("Review order")
        .assert_path_is("/checkout/review")
        .assert_see_in("#review-shipping", "JP")
        .await;
}

/// Each kind of order is placed and thanks the user.
async fn places(app: Application, country: &str, method: &str, gift: bool) {
    let page = app.visit("/checkout/account")
        .fill("name", "Taylor")
        .fill("email", "taylor@example.com")
        .press("Continue")
        .assert_path_is("/checkout/shipping")
        .fill("address", "1 Main Street")
        .fill("postcode", "1000-001")
        .select("country", country)
        .radio("method", method)
        .await;
    if gift {
        page.check("gift").await;
    }
    page.press("Continue")
        .assert_path_is("/checkout/payment")
        .radio("pay_with", "card")
        .fill("card", "4242424242424242")
        .fill("expiry", "12/30")
        .press("Review order")
        .assert_path_is("/checkout/review")
        .check("terms")
        .press("Place order")
        .assert_path_is("/orders/1001")
        .assert_see_in("#number", "Order #1001")
        .await;
}

cases!(places {
    places_standard_to_portugal: ("pt", "standard", false),
    places_express_to_the_uk: ("uk", "express", false),
    places_pickup_in_the_us: ("us", "pickup", true),
    places_gift_wrapped_express_to_japan: ("jp", "express", true),
});

#[laravel::test]
async fn an_order_can_be_reopened_later(app: Application) {
    app.visit("/checkout/account")
        .fill("name", "Taylor")
        .fill("email", "taylor@example.com")
        .press("Continue")
        .assert_path_is("/checkout/shipping")
        .fill("address", "1 Main Street")
        .fill("postcode", "1000-001")
        .select("country", "pt")
        .radio("method", "standard")
        .press("Continue")
        .assert_path_is("/checkout/payment")
        .radio("pay_with", "card")
        .fill("card", "4242424242424242")
        .fill("expiry", "12/30")
        .press("Review order")
        .assert_path_is("/checkout/review")
        .check("terms")
        .press("Place order")
        .navigate("/")
        .navigate("/orders/1001")
        .assert_title("Order 1001")
        .assert_dont_see("Thank you for your order!")
        .await;
}
