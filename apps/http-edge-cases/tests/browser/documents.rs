//! Documents that aren't HTML pages, and pages whose bytes or headers are unusual: what the steps
//! see of the page that Chrome builds around each.

use crate::support::*;

#[laravel::test]
async fn a_json_document_is_text_in_a_pre(app: Application) {
    let page = app.visit("/api/v1/status.json").await;

    page.assert_see("\"status\":\"degraded\"")
        .assert_see_in(":is(pre)", "{\"name\":\"Webhooks\",\"state\":\"Degraded\"}")
        .assert_title("")
        .await;

    assert_eq!(page.script::<String>("document.contentType").await, "application/json");
    let json: serde_json::Value =
        serde_json::from_str(&page.text(":is(pre)").await).expect("the page shows the JSON as it came");
    assert_eq!(json["components"][2]["state"], "Degraded");
    assert!(page.content().await.starts_with("<html><head>"));
}

#[laravel::test]
async fn a_text_document_shows_its_angle_brackets(app: Application) {
    let page = app.visit("/api/v1/status.txt").await;

    page.assert_see("Webhooks: Degraded <retrying>")
        .assert_source_has("Degraded &lt;retrying&gt;")
        .assert_not_present(":is(retrying)")
        .await;

    assert_eq!(
        page.text(":is(pre)").await,
        "status: degraded\nAPI: Operational\nWebhooks: Degraded <retrying>\n"
    );
}

#[laravel::test]
#[should_panic(
    expected = "the browser step `visit(\"/api/v1/incidents.csv\")` failed: the page couldn't open: net::ERR_ABORTED"
)]
async fn a_visit_to_a_csv_fails_because_chrome_downloads_it(app: Application) {
    app.visit("/api/v1/incidents.csv").await;
}

#[laravel::test]
async fn an_xml_document_is_chromes_tree_view(app: Application) {
    let page = app.visit("/api/v1/status.xml").await;

    // The viewer's own notice counts as text of the page, and each tag is spelled out as text...
    page.assert_see("This XML file does not appear to have any style information associated with it.")
        .assert_see("<component name=\"Webhooks\">Degraded</component>")
        .assert_title("")
        .await;
    // The document itself is still in the page, hidden, with its elements...
    page.assert_present("#webkit-xml-viewer-source-xml")
        .assert_count("status > component", 2)
        .assert_attribute("status > component:last-child", "name", "Webhooks")
        .assert_source_has("<component name=\"Webhooks\">Degraded</component>")
        .await;
    assert_eq!(page.script::<String>("document.contentType").await, "application/xml");
    assert_eq!(page.text("status > component:last-child").await, "Degraded");
}

#[laravel::test]
async fn an_rss_feed_is_shown_as_plain_text(app: Application) {
    let page = app
        .visit("/explorer")
        .click("Changelog feed")
        .assert_path_is("/changelog.rss")
        .await;

    page.assert_see("<title>Webhooks retry for 3 days</title>")
        .assert_not_present(":is(item)")
        .assert_count(":is(a)", 0)
        .await;

    // Chrome doesn't render feeds, whatever their `Content-Type` says...
    assert_eq!(page.script::<String>("document.contentType").await, "text/plain");
    assert!(
        page.text(":is(pre)")
            .await
            .starts_with("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<rss version=\"2.0\">")
    );
}

#[laravel::test]
async fn an_svg_document_has_a_title_text_and_shapes_to_click(app: Application) {
    let page = app
        .visit("/explorer")
        .click("Logo as SVG")
        .assert_path_is("/logo.svg")
        .await;

    page.assert_title("Beacon logo")
        .assert_see("Beacon")
        .assert_see_in("#name", "Beacon")
        .assert_visible("#light")
        .click("#light")
        .assert_attribute("#light", "fill", "#d33")
        .await;

    assert_eq!(page.script::<String>("document.contentType").await, "image/svg+xml");
    assert!(
        page.content()
            .await
            .starts_with("<svg xmlns=\"http://www.w3.org/2000/svg\"")
    );
    page.back().assert_title("API explorer").await;
}

#[laravel::test]
async fn an_image_opened_directly_is_a_page_with_one_image(app: Application) {
    let page = app.visit("/logo.png").await;

    page.assert_title("logo.png (32×32)")
        .assert_count(":is(img)", 1)
        .assert_no_broken_images()
        .assert_attribute(":is(img)", "src", "http://localhost/logo.png")
        .assert_see_nothing_in(":is(body)")
        .assert_script("document.images[0].naturalWidth", 32)
        .await;
}

#[laravel::test]
async fn an_xhtml_document_takes_steps_like_html(app: Application) {
    let page = app.visit("/embed/badge.xhtml").await;

    page.assert_title("Beacon badge")
        .assert_see_in("#badge", "API status: degraded")
        .press("Refresh")
        .assert_see_in("#refresh", "Refreshed")
        .assert_no_javascript_errors()
        .await;

    assert_eq!(page.script::<String>("document.contentType").await, "application/xhtml+xml");
    // The page is serialized as XML, where an empty element closes itself...
    assert!(page.content().await.ends_with("<br /></body></html>"));
}

#[laravel::test]
async fn an_empty_answer_is_an_empty_page(app: Application) {
    let page = app
        .visit("/explorer")
        .click("Empty answer")
        .assert_path_is("/api/v1/empty")
        .await;

    page.assert_title("")
        .assert_see_nothing_in(":is(body)")
        .assert_dont_see("API explorer")
        .assert_count("body *", 0)
        .await;

    assert_eq!(page.content().await, "<html><head></head><body></body></html>");
    assert_eq!(page.script::<u16>("performance.getEntriesByType('navigation')[0].responseStatus").await, 200);
}

#[laravel::test]
async fn html_without_its_outer_tags_gets_them_from_the_browser(app: Application) {
    let page = app.visit("/embed/snippet").await;

    page.assert_title("Status snippet")
        .assert_count("head > title", 1)
        .press("Check again")
        .assert_see_in("#state", "Webhooks: checking")
        .await;

    assert!(
        page.content()
            .await
            .starts_with("<html><head><title>Status snippet</title></head><body><p id=\"state\">")
    );
}

#[laravel::test]
async fn a_3_mb_json_document_is_read_in_reasonable_time(app: Application) {
    // A test's first visit also waits for a free browser, so the clock starts on a page that is open.
    let page = app.visit("/").await;
    let (_, took) = timed(page.navigate("/api/v1/events.json")).await;
    assert!(took < Duration::from_secs(5), "the document took {took:?}");

    let (_, took) = timed(
        page.assert_see("\"last\":\"evt_30000_end\"")
            .assert_dont_see("evt_30001"),
    )
    .await;
    assert!(took < Duration::from_secs(3), "the two assertions took {took:?}");

    let (text, took) = timed(page.text(":is(pre)")).await;
    assert!(took < QUICK, "reading the text took {took:?}");
    assert!(
        text.len() > 3_000_000 && text.ends_with("\"last\":\"evt_30000_end\"}"),
        "{} bytes",
        text.len()
    );
    assert!(page.content().await.len() > text.len());
}

/// A page that isn't UTF-8 shows its letters, whether the header, a `<meta>` tag, or a byte-order mark names its encoding.
async fn is_decoded(app: Application, document: &str, encoding: &str, title: &str, selector: &str, text: &str) {
    let page = app.visit(format!("/legal/{document}")).await;

    page.assert_title(title)
        .assert_see_in(selector, text)
        .assert_see(text)
        .assert_script("document.characterSet", encoding)
        .await;

    assert_eq!(page.text(selector).await, text);
    assert!(page.content().await.contains(text));
}

cases!(is_decoded {
    a_page_in_iso_8859_1_by_its_header: (
        "imprint",
        "windows-1252",
        "Impressum",
        "#director",
        "Geschäftsführer: Jürgen Größe"
    ),
    // Shift_JIS writes 表 with the byte of a backslash...
    a_page_in_shift_jis_by_its_meta_tag: (
        "tokushoho",
        "Shift_JIS",
        "特定商取引法に基づく表記",
        "#seller",
        "販売業者: 株式会社ビーコン"
    ),
    // The byte-order mark wins over the header, and isn't part of the text...
    a_page_with_a_byte_order_mark_is_utf_8: (
        "notice",
        "UTF-8",
        "Mentions légales",
        "#publisher",
        "Éditeur : Beacon SARL, 8 rue de l’Évêché, Besançon"
    ),
});

#[laravel::test]
async fn html_sent_as_text_with_nosniff_is_shown_as_its_source(app: Application) {
    let page = app.visit("/legal/terms.txt").await;

    page.assert_see("<h1>Terms of service</h1>")
        .assert_see("<p>Use the API <em>fairly</em>.</p>")
        .assert_not_present(":is(h1)")
        .assert_not_present(":is(em)")
        .await;
    assert_eq!(page.script::<String>("document.contentType").await, "text/plain");
}

#[laravel::test]
#[should_panic(expected = "Refused to execute script from 'http://localhost/embed/widget.js'")]
async fn a_script_that_nosniff_refuses_is_in_the_console(app: Application) {
    let portal = app.swap(Portal::default());
    let page = app.visit("/embed/widget").wait_for_network_idle().await;

    // The script arrived and Chrome refused to run it, which it says in the console...
    assert_eq!(portal.statuses("/embed/widget.js"), [200]);
    page.assert_see_in("#widget", "Loading the widget.")
        .assert_dont_see("Widget loaded")
        .assert_no_javascript_errors()
        .assert_no_console_logs()
        .await;
}
