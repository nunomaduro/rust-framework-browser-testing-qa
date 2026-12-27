pub use app::account::Customers;
pub use app::transfers::checksum;
pub use app::{AccessLog, Orders, PARTNER};
pub use laravel::testing::Page;
pub use laravel::testing::prelude::*;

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

/// The script that writes a list of `lines` lines into the form, which `fill` is too slow for.
pub fn write_wholesale_list(lines: usize) -> String {
    format!(
        "document.querySelector('textarea').value = Array.from({{ length: {lines} }}, (_, line) => `${{line % 40 + 1}},${{line % 7 + 1}}`).join('\\n')"
    )
}
