//! The five benchmark scenarios, as ../php-app/tests/Pest.php writes them, repeated in
//! batches of six, as ../php-app/tests/Browser/BatchNNTest.php.

use laravel::testing::prelude::*;

/// A visit plus one assertion: the cost of a test.
async fn overhead(app: Application) {
    app.visit("/").await.assert_see("Welcome").await;
}

/// Fill every kind of field, submit, and check what the server received.
async fn form(app: Application) {
    app.visit("/form")
        .await
        .fill("name", "Taylor Otwell")
        .select("color", "blue")
        .check("terms")
        .fill("bio", "Builds Laravel")
        .press("Send")
        .assert_path_is("/form")
        .assert_see_in("#name", "Name: Taylor Otwell")
        .assert_see_in("#color", "Color: blue")
        .assert_see_in("#terms", "Terms: accepted")
        .assert_see_in("#bio", "Bio: Builds Laravel")
        .await;
}

/// Click links, then go back, forward, and refresh.
async fn navigation(app: Application) {
    let page = app
        .visit("/nav/1")
        .await
        .click("Next")
        .assert_path_is("/nav/2")
        .click("Next")
        .assert_path_is("/nav/3")
        .assert_see("Page 3")
        .back()
        .assert_path_is("/nav/2")
        .assert_see("Page 2")
        .forward()
        .assert_path_is("/nav/3")
        .await;

    page.script("window.marker = 1").await;

    page.refresh()
        .assert_path_is("/nav/3")
        .assert_see("Page 3")
        .assert_script("typeof window.marker", json!("undefined"))
        .await;
}

/// Content a script adds after 300 ms: how quickly an assertion retries.
async fn delayed(app: Application) {
    app.visit("/delayed").await.assert_see_in("#target", "Loaded late").await;
}

/// Start with no cookies, console messages or JavaScript errors, then leave all three behind.
async fn isolation(app: Application) {
    let page = app
        .visit("/clean")
        .await
        .assert_see("Leftover cookie: none")
        .assert_script("document.cookie.includes('leftover')", false)
        .assert_no_console_logs()
        .assert_no_javascript_errors()
        .await;

    page.navigate("/dirty")
        .assert_see("Dirty")
        .assert_script("document.cookie.includes('leftover')", true)
        .await;
}

macro_rules! batch {
    ($($batch:ident),*) => {$(
        mod $batch {
            use laravel::testing::prelude::*;

            #[laravel::test]
            async fn overhead_a(app: Application) { super::overhead(app).await }
            #[laravel::test]
            async fn overhead_b(app: Application) { super::overhead(app).await }
            #[laravel::test]
            async fn form(app: Application) { super::form(app).await }
            #[laravel::test]
            async fn navigation(app: Application) { super::navigation(app).await }
            #[laravel::test]
            async fn delayed(app: Application) { super::delayed(app).await }
            #[laravel::test]
            async fn isolation(app: Application) { super::isolation(app).await }
        }
    )*};
}

// 50 batches, 300 tests. ../bench.sh runs the first 10, as the PHP apps have; ../scale.sh more.
batch!(
    b01, b02, b03, b04, b05, b06, b07, b08, b09, b10, b11, b12, b13, b14, b15, b16, b17, b18, b19, b20, b21, b22, b23, b24, b25, b26, b27, b28, b29, b30, b31, b32, b33, b34, b35, b36, b37, b38, b39, b40, b41, b42, b43, b44, b45, b46, b47, b48, b49, b50
);
