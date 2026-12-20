pub use laravel::testing::Page;
pub use laravel::testing::prelude::*;

/// Seed the 37 orders, `A-1001` to `A-1037`, and open the table at `path`.
pub async fn orders(app: &Application, path: &str) -> Page {
    app::seed(37).await.expect("the orders should be seeded");
    app.visit(path).await
}

/// The order numbers in the table, top to bottom.
pub async fn numbers(page: &Page) -> Vec<String> {
    let value = page
        .script("[...document.querySelectorAll('#orders tbody td[data-col=number]')].map((cell) => cell.textContent.trim())")
        .await;
    serde_json::from_value(value).expect("the numbers are strings")
}

/// The CSV that clicking `selector` downloads, which the browser saves as `orders.csv`.
pub async fn download(page: &Page, selector: &str) -> String {
    let file = page.download(selector).await;
    assert_eq!(file.name, "orders.csv", "the export should download as orders.csv");
    file.text()
}

/// The selector of the checkbox that selects order `number`.
pub fn select_box(number: &str) -> String {
    format!("[data-test=row-{number}] .row-select")
}

/// Generate one test per row, each calling `$check` with the row's arguments.
macro_rules! cases {
    ($check:path { $($name:ident: ($($argument:expr),* $(,)?),)* }) => {
        $(
            #[laravel::test]
            async fn $name(app: Application) {
                $check(app, $($argument),*).await;
            }
        )*
    };
}
pub(crate) use cases;
