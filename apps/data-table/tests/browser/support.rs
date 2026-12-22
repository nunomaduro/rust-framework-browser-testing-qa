pub use laravel::testing::prelude::*;

/// A script that returns the order numbers in the table, top to bottom.
pub const NUMBERS: &str = "[...document.querySelectorAll('#orders tbody td[data-col=number]')].map((cell) => cell.textContent.trim())";

/// A script that returns the `Content-Disposition` header and the CSV of the link at `selector`.
/// The page fetches the link's `href`, since no step reads a file the browser saves.
pub fn download_script(selector: &str) -> String {
    format!(
        "async () => {{ const response = await fetch(document.querySelector({selector:?}).href); return [response.headers.get('content-disposition'), await response.text()]; }}"
    )
}

/// A script that returns the name and the CSV of the file that "Download this page" builds. It
/// catches the click on the link the page makes, so the browser saves nothing, and reads the
/// link's `Blob`.
pub const DOWNLOAD_PAGE: &str = "async () => { const click = HTMLAnchorElement.prototype.click; let link; HTMLAnchorElement.prototype.click = function () { link = this; }; try { document.getElementById('download-page').click(); } finally { HTMLAnchorElement.prototype.click = click; } return [link.download, await (await fetch(link.href)).text()]; }";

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
