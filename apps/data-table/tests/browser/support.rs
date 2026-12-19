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

/// The text the link at `selector` downloads.
pub async fn download(page: &Page, selector: &str) -> String {
    let value = page
        .script(&format!(
            "async () => {{ const response = await fetch(document.querySelector({selector:?}).href); return [response.headers.get('content-disposition'), await response.text()]; }}"
        ))
        .await;
    assert_eq!(value[0], "attachment; filename=\"orders.csv\"", "the export should download as orders.csv");
    value[1].as_str().expect("the CSV is text").to_owned()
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
