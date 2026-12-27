pub use laravel::testing::prelude::*;

pub const HOME: &str = "/docs/2.1";
pub const INSTALL: &str = "/docs/2.1/install";
pub const DASHBOARDS: &str = "/docs/2.1/dashboards";
pub const WRITING: &str = "/docs/2.1/writing";
pub const LOCALIZATION: &str = "/docs/2.1/localization";
pub const GLOSSARY: &str = "/docs/2.1/glossary";
pub const CONTACT: &str = "/docs/2.1/contact";
pub const WHATS_NEW: &str = "/docs/2.1/whats-new";
pub const UPGRADING: &str = "/docs/2.1/upgrading";
pub const CHANGELOG: &str = "/docs/2.1/changelog";

/// The link to a section in the table of contents, since a click on its label finds the heading first.
pub fn contents_link(id: &str) -> String {
    format!("#toc a[href='#{id}']")
}

/// The link to an article in the site's navigation.
pub fn site_link(slug: &str) -> String {
    format!("#site a[href='/docs/2.1/{slug}']")
}
