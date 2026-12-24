//! The cookies a shop sets: preferences with every attribute, and what another site's page gets of them.

use laravel::cookie::{Cookie, SameSite};
use laravel::prelude::*;
use laravel::view::View;

use crate::diagnostics::carried;

pub async fn preferences(request: Request) -> View {
    let currency = request.cookie("currency").unwrap_or_else(|| "EUR".to_owned());

    view("preferences", data! { currency, carried => carried(&request) })
}

#[laravel::input]
#[validate(anyone)]
pub struct Preferences {
    #[validate(required, one_of(["EUR", "USD", "GBP"]))]
    currency: String,
    #[validate(one_of(["weekly", "never"]))]
    newsletter: Option<String>,
}

pub async fn save_preferences(input: laravel::validation::ValidRequest<Preferences>) -> Redirect {
    let (form, request) = input.into_parts();
    let newsletter = form.newsletter.unwrap_or_else(|| "never".to_owned());

    Redirect::back()
        .with("status", "Preferences saved.")
        // The page's script reads this one, on HTTP and HTTPS alike, for a month...
        .with_cookie(
            Cookie::new("currency", form.currency)
                .http_only(false)
                .secure(false)
                .max_age(30.days()),
        )
        .with_cookie(Cookie::new("__Host-device", "kiln-7").secure(true).path("/"))
        .with_cookie(
            Cookie::new("__Secure-newsletter", newsletter)
                .secure(true)
                .same_site(SameSite::Strict),
        )
        // The rating widget shows in other sites' frames...
        .with_cookie(Cookie::new("widget_theme", "dark").secure(true).same_site(SameSite::None))
        // The account area ships to the same region as the shop...
        .with_cookie(
            Cookie::new("region", "eu")
                .secure(false)
                .domain(request.host().trim_start_matches("account.").to_owned()),
        )
}

/// The shop's rating, which other sites show in a frame. It lists the cookies that came with the request.
pub async fn widget(request: Request) -> Response {
    // Browsers follow `frame-ancestors` over the `X-Frame-Options` that every page gets...
    view(
        "widget",
        data! { carried => carried(&request), theme => request.cookie("widget_theme") },
    )
    .into_response()
    .with_header("content-security-policy", "frame-ancestors https:")
}

/// Another company's page about the shop: a link to it, its widget in a frame, and a form that posts to it.
pub async fn partner() -> View {
    let shop = crate::home();

    view("partner", data! { shop })
}

/// A review that the partner's form posts across sites.
pub async fn review(request: Request) -> View {
    view(
        "widget",
        data! { carried => carried(&request), theme => request.cookie("widget_theme") },
    )
}
