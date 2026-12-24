//! Browser tests for a shop at `https://shop.test`: what HTTPS, plain HTTP, other hosts, other ports,
//! and other `APP_URL`s do to its pages, cookies, sessions, and links, and how the connection holds
//! under load.

mod addresses;
mod cookies;
mod hosts;
mod load;
mod other_addresses;
mod schemes;
mod secure_context;
mod support;
