//! The connection under load: many images, many fetches, an upload, a stream, a large form, and many pages.

use std::collections::BTreeSet;

use crate::support::*;

#[laravel::test]
async fn forty_images_load_on_the_catalogue(app: Application) {
    let log = app.swap(AccessLog::default());

    app.visit("/").assert_count("#products img", 40).assert_no_broken_images().await;

    let images = log.under("/images/");
    assert_eq!(images.len(), 40);
    assert!(images.iter().all(|hit| hit.scheme == "https" && hit.host == "shop.test"));
}

#[laravel::test]
async fn forty_stock_checks_run_at_once(app: Application) {
    let log = app.swap(AccessLog::default());

    app.visit("/")
        .press("Check stock")
        .wait_for_network_idle()
        .assert_count(".stock.known", 40)
        .assert_see_in("[data-test=product-23] .stock", "Sold out")
        .assert_see_in("[data-test=product-40] .stock", "4 left")
        .assert_see_in("#stock-summary", "450 pieces in the warehouse")
        .await;

    let checks = log.under("/stock/");
    let connections: BTreeSet<u16> = checks.iter().map(|hit| hit.connection).collect();
    assert_eq!(checks.len(), 40);
    assert!(
        connections.len() > 1,
        "the checks should share several connections, not queue on one"
    );
}

#[laravel::test]
async fn a_five_megabyte_photo_uploads_intact(app: Application) {
    let photo: Vec<u8> = (0..5_000_000_u32)
        .map(|byte| (byte.wrapping_mul(2_654_435_761) >> 24) as u8)
        .collect();
    let path = std::env::temp_dir().join(format!("https-storefront-{}-chipped-teapot.jpg", std::process::id()));
    std::fs::write(&path, &photo).expect("the photo should be written");

    app.visit("/returns")
        .fill("order", "1001")
        .attach("photo", path.to_str().expect("the path is text"))
        .press("Request a return")
        .assert_see("Return requested for order 1001")
        .assert_see_in("#file", "chipped-teapot.jpg")
        .assert_see_in("#size", "5000000")
        .assert_see_in("#checksum", &checksum(&photo))
        .await;

    let _ = std::fs::remove_file(path);
}

#[laravel::test]
async fn a_packing_feed_arrives_line_by_line(app: Application) {
    let orders = app.swap(Orders::default());
    let order = orders.place("Ada Lovelace".to_owned(), "ada@example.com".to_owned(), Vec::new(), 0);

    let page = app
        .visit(format!("/orders/{}/packing", order.id))
        .assert_see_in("#steps", "Order 1001: Picked from the shelf")
        // The first line is on the page while the rest are still to come...
        .assert_see_in("#state", "Packing")
        .assert_see_in("#state", "Packed and gone")
        .assert_count("#steps li", 5)
        .assert_see_in("#steps li:last-child", "Order 1001: Handed to the courier")
        .await;

    // The feed takes a second and a half, in pieces: an answer that waited for its end would come as one...
    let (chunks, took): (u32, u32) = page.script("[Number(steps.dataset.chunks), Number(steps.dataset.took)]").await;
    assert!(chunks >= 3, "the feed came in {chunks} pieces");
    assert!(took >= 1200, "the feed took {took} ms");

    // A visit to the feed itself waits for its end, so the last line is there at once...
    page.navigate("/orders/1001/packing/feed").await;
    let text: String = page.script("document.body.innerText").await;
    assert_eq!(text.lines().count(), 5);
    assert_eq!(text.lines().last(), Some("Order 1001: Handed to the courier"));
}

#[laravel::test]
async fn a_two_megabyte_order_list_posts_intact(app: Application) {
    let list = wholesale_list(150_000);

    app.visit("/wholesale")
        .execute(&write_wholesale_list(150_000))
        .press("Ask for a quote")
        .assert_see_in("#quote", "A quote for 150000 lines and 599994 pieces is on its way.")
        .assert_see_in("#size", &list.len().to_string())
        .assert_see_in("#checksum", &checksum(list.as_bytes()))
        .await;
}

#[laravel::test]
#[ignore = "framework bug: `fill` takes seconds for a text area's value of a few thousand lines, and Chrome gives up at about 4,000; see README"]
async fn a_list_of_four_thousand_lines_fills_a_text_area(app: Application) {
    let list = wholesale_list(4_000).replace("\r\n", "\n");

    let page = app.visit("/wholesale").fill("lines", &list).await;

    assert_eq!(page.value("lines").await, list);
}

#[laravel::test]
async fn thirty_page_views_share_their_connections(app: Application) {
    let log = app.swap(AccessLog::default());
    let page = app.visit("/diagnostics").await;

    for view in 2..=30 {
        page.navigate("/diagnostics").await;
        assert_eq!(seen(&page).await["visits"], view.to_string());
    }

    // The page and its service worker's script may each hold a connection, and no view opens another...
    let connections: BTreeSet<u16> = log.under("/diagnostics").iter().map(|hit| hit.connection).collect();
    assert!(connections.len() <= 2, "thirty views used {} connections", connections.len());
}
