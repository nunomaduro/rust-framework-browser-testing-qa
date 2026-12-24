use std::collections::BTreeMap;

pub use app::account::{Customer, Customers};
pub use app::transfers::checksum;
pub use app::{AccessLog, Orders, PARTNER};
pub use laravel::testing::Page;
pub use laravel::testing::prelude::*;

pub fn ada() -> Customer {
    Customers::default().by_email("ada@example.com").expect("Ada is a customer")
}

pub fn grace() -> Customer {
    Customers::default().by_email("grace@example.com").expect("Grace is a customer")
}

/// The shop with one session for `shop.test` and `account.shop.test`.
pub fn shared_sessions() -> Application {
    app::testing::create_with_shared_sessions()
}

pub fn on_port_8443() -> Application {
    app::testing::at("https://shop.test:8443").create()
}

/// Chrome only ever opens a `.dev` host over HTTPS, whatever `APP_URL` says.
pub fn on_a_dev_host() -> Application {
    app::testing::at("http://shop.dev").create()
}

pub fn on_an_international_host() -> Application {
    app::testing::at("https://bücher.test").create()
}

pub fn on_an_ip_address() -> Application {
    app::testing::at("http://203.0.113.10:8080").create()
}

pub fn on_an_ipv6_address() -> Application {
    app::testing::at("http://[::1]:8000").create()
}

/// What the diagnostics page says the server saw, by the `id` of each value.
pub async fn seen(page: &Page) -> BTreeMap<String, String> {
    page.script("Object.fromEntries([...document.querySelectorAll('dd')].map((item) => [item.id, item.textContent]))")
        .await
}

/// The cookies that the page says came with its request, as `name=value`.
pub async fn carried(page: &Page) -> Vec<String> {
    page.script("[...document.querySelectorAll('#carried li')].map((item) => item.textContent)")
        .await
}

/// The requests that the log has for paths under `prefix`, as scheme and path.
pub fn schemes(log: &AccessLog, prefix: &str) -> Vec<(String, String)> {
    log.under(prefix).into_iter().map(|hit| (hit.scheme, hit.path)).collect()
}

/// A list for the wholesale form, with the line breaks that a browser submits.
pub fn wholesale_list(lines: usize) -> String {
    let lines: Vec<String> = (0..lines).map(|line| format!("{},{}", line % 40 + 1, line % 7 + 1)).collect();

    lines.join("\r\n")
}

/// The script that writes the same list into the form, which `fill` is too slow for.
pub fn write_wholesale_list(lines: usize) -> String {
    format!(
        "document.querySelector('textarea').value = Array.from({{ length: {lines} }}, (_, line) => `${{line % 40 + 1}},${{line % 7 + 1}}`).join('\\n')"
    )
}
