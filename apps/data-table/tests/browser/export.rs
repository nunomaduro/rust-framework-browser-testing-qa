//! The CSV export: every order the table's filters and sort find, on every page, in the visible
//! columns, or only the selected rows.

use std::time::Instant;

use crate::support::*;

#[laravel::test]
async fn the_export_has_every_order_and_column(app: Application) {
    app::seed(37).await.expect("the orders should be seeded");
    let page = app.visit("/orders").await;
    let (disposition, csv): (String, String) = page.script(&download_script("#download")).await;
    assert_eq!(disposition, "attachment; filename=\"orders.csv\"", "the export should download as orders.csv");
    let lines = csv.lines().collect::<Vec<_>>();

    assert_eq!(lines.len(), 38);
    assert_eq!(lines[0], "Order,Customer,Email,Status,Total,Placed");
    assert_eq!(lines[1], "A-1001,Donald Knuth,donald@example.com,paid,84.19,2026-11-12");
    assert_eq!(lines[37], "A-1037,Donald Knuth,donald@example.com,paid,435.03,2026-11-16");
}

#[laravel::test]
async fn the_export_follows_the_sort(app: Application) {
    app::seed(37).await.expect("the orders should be seeded");
    let page = app.visit("/orders")
        .click("#orders th[data-col=total] a")
        .click("#orders th[data-col=total] a")
        .await;
    let (disposition, csv): (String, String) = page.script(&download_script("#download")).await;
    assert_eq!(disposition, "attachment; filename=\"orders.csv\"", "the export should download as orders.csv");

    assert!(csv.lines().collect::<Vec<_>>()[1].starts_with("A-1025,"), "{csv}");
}

#[laravel::test]
async fn the_export_follows_the_filters(app: Application) {
    app::seed(37).await.expect("the orders should be seeded");
    let page = app.visit("/orders")
        .select("status", "pending")
        .fill("q", "Ada")
        .press("Search")
        .await;
    let (disposition, csv): (String, String) = page.script(&download_script("#download")).await;
    assert_eq!(disposition, "attachment; filename=\"orders.csv\"", "the export should download as orders.csv");

    assert_eq!(csv.lines().collect::<Vec<_>>(), ["Order,Customer,Email,Status,Total,Placed", "A-1012,Ada Lovelace,ada@example.com,pending,455.28,2026-10-21", "A-1024,Ada Lovelace,ada@example.com,pending,405.56,2026-10-13", "A-1036,Ada Lovelace,ada@example.com,pending,355.84,2026-10-05"]);
}

#[laravel::test]
async fn the_export_drops_hidden_columns(app: Application) {
    app::seed(37).await.expect("the orders should be seeded");
    let page = app.visit("/orders")
        .press("Columns")
        .uncheck("col-email")
        .uncheck("col-placed_on")
        .await;
    let (disposition, csv): (String, String) = page.script(&download_script("#download")).await;
    assert_eq!(disposition, "attachment; filename=\"orders.csv\"", "the export should download as orders.csv");

    assert_eq!(csv.lines().collect::<Vec<_>>()[0], "Order,Customer,Status,Total");
    assert_eq!(csv.lines().collect::<Vec<_>>()[1], "A-1001,Donald Knuth,paid,84.19");
}

#[laravel::test]
async fn the_link_names_the_columns_only_when_some_are_hidden(app: Application) {
    app::seed(37).await.expect("the orders should be seeded");
    app.visit("/orders")
        .assert_attribute_doesnt_contain("#download", "href", "columns=")
        .press("Columns")
        .uncheck("col-total")
        .assert_attribute_contains("#download", "href", "columns=number,customer,email,status,placed_on")
        .press("Show every column")
        .assert_attribute_doesnt_contain("#download", "href", "columns=")
        .await;
}

#[laravel::test]
async fn exporting_the_selection(app: Application) {
    app::seed(37).await.expect("the orders should be seeded");
    let page = app.visit("/orders")
        .check("[data-test=row-A-1002] .row-select")
        .check("[data-test=row-A-1005] .row-select")
        .await;
    let (disposition, csv): (String, String) = page.script(&download_script("#export-selected")).await;
    assert_eq!(disposition, "attachment; filename=\"orders.csv\"", "the export should download as orders.csv");

    assert_eq!(csv.lines().collect::<Vec<_>>().len(), 3);
    assert!(csv.lines().collect::<Vec<_>>()[1].starts_with("A-1002,Radia Perlman"), "{csv}");
    assert!(csv.lines().collect::<Vec<_>>()[2].starts_with("A-1005,Grace Hopper"), "{csv}");
}

#[laravel::test]
async fn an_edited_name_with_a_comma_is_quoted(app: Application) {
    app::seed(37).await.expect("the orders should be seeded");
    let page = app.visit("/orders")
        .click("[data-test=row-A-1001] .cell-edit")
        .fill("edit-customer", "Knuth, \"Don\"")
        .keys("edit-customer", "Enter")
        .assert_see_in("#toast", "Saved")
        .await;
    let (disposition, csv): (String, String) = page.script(&download_script("#download")).await;
    assert_eq!(disposition, "attachment; filename=\"orders.csv\"", "the export should download as orders.csv");

    assert_eq!(csv.lines().collect::<Vec<_>>()[1], "A-1001,\"Knuth, \"\"Don\"\"\",donald@example.com,paid,84.19,2026-11-12");
}

#[laravel::test]
async fn an_empty_export_has_only_the_headings(app: Application) {
    app::seed(37).await.expect("the orders should be seeded");
    let page = app.visit("/orders?q=nobody").await;
    let (disposition, csv): (String, String) = page.script(&download_script("#download")).await;
    assert_eq!(disposition, "attachment; filename=\"orders.csv\"", "the export should download as orders.csv");

    assert_eq!(csv, "Order,Customer,Email,Status,Total,Placed\n");
}

/// The link has a bare `download` attribute, so the browser saves the file and stays on the page,
/// and the click needn't wait for a navigation.
#[laravel::test]
async fn clicking_download_is_as_quick_as_any_click(app: Application) {
    app::seed(37).await.expect("the orders should be seeded");
    // The page opens before the clock starts, so only the click is timed.
    let page = app.visit("/orders").await;
    let started = Instant::now();
    page.click("Download CSV").await;

    assert!(started.elapsed().as_secs_f64() < 3.0, "the click took {:?}", started.elapsed());
    page.assert_path_is("/orders").assert_see("A-1001").await;
}

/// A plain link to the export downloads it, as its response is an attachment.
#[laravel::test]
async fn a_click_after_exporting_everything_is_quick(app: Application) {
    app::seed(37).await.expect("the orders should be seeded");
    let page = app.visit("/orders").click("Export everything").await;
    let started = Instant::now();
    page.press("Columns").await;

    assert!(started.elapsed().as_secs_f64() < 3.0, "the click took {:?}", started.elapsed());
    page.assert_visible("#column-menu").await;
}

#[laravel::test]
async fn the_download_link_names_the_file(app: Application) {
    app::seed(37).await.expect("the orders should be seeded");
    app.visit("/orders")
        .assert_attribute("#download", "download", "")
        .assert_attribute_contains("#download", "href", "/orders.csv?sort=number&dir=asc")
        .assert_attribute("#export-all", "href", "/orders.csv")
        .await;
}

#[laravel::test]
async fn downloading_the_page_saves_its_rows_as_shown(app: Application) {
    app::seed(37).await.expect("the orders should be seeded");
    let page = app.visit("/orders").await;
    let (name, csv): (String, String) = page.script(DOWNLOAD_PAGE).await;

    assert_eq!(name, "orders-page-1.csv");
    assert_eq!(csv.lines().collect::<Vec<_>>().len(), 11, "{csv}");
    assert_eq!(csv.lines().collect::<Vec<_>>()[0], "Order,Customer,Email,Status,Total,Placed");
    assert_eq!(
        csv.lines().collect::<Vec<_>>()[1],
        "A-1001,Donald Knuth,donald@example.com,paid,$84.19,2026-11-12"
    );
}

#[laravel::test]
async fn downloading_the_second_page_names_it(app: Application) {
    app::seed(37).await.expect("the orders should be seeded");
    let page = app.visit("/orders")
        .click("#pager a[rel=next]")
        .assert_see_in("#page-info", "Page 2")
        .await;
    let (name, csv): (String, String) = page.script(DOWNLOAD_PAGE).await;

    assert_eq!(name, "orders-page-2.csv");
    assert!(csv.lines().collect::<Vec<_>>()[1].starts_with("A-1011,"), "{csv}");
}

#[laravel::test]
async fn the_page_download_keeps_hidden_columns_out_and_status_edits_in(app: Application) {
    app::seed(37).await.expect("the orders should be seeded");
    let page = app.visit("/orders")
        .press("Columns")
        .uncheck("col-email")
        .select("[data-test=row-A-1001] .status-select", "shipped")
        .await;
    let (_, csv): (String, String) = page.script(DOWNLOAD_PAGE).await;

    assert_eq!(csv.lines().collect::<Vec<_>>()[0], "Order,Customer,Status,Total,Placed");
    assert_eq!(
        csv.lines().collect::<Vec<_>>()[1],
        "A-1001,Donald Knuth,shipped,$84.19,2026-11-12"
    );
}

#[laravel::test]
async fn a_page_download_quotes_a_name_with_a_comma(app: Application) {
    app::seed(37).await.expect("the orders should be seeded");
    let page = app.visit("/orders")
        .click("[data-test=row-A-1001] .cell-edit")
        .fill("edit-customer", "Knuth, \"Don\"")
        .keys("edit-customer", "Enter")
        .assert_see_in("#toast", "Saved")
        .await;
    let (_, csv): (String, String) = page.script(DOWNLOAD_PAGE).await;

    assert_eq!(
        csv.lines().collect::<Vec<_>>()[1],
        "A-1001,\"Knuth, \"\"Don\"\"\",donald@example.com,paid,$84.19,2026-11-12"
    );
}
