//! A pottery shop served over HTTPS: a catalogue, a cart in the session, a checkout that refuses plain
//! HTTP, receipts with a checksum, and an account area on a subdomain of its own.

use std::collections::BTreeMap;
use std::net::SocketAddr;
use std::sync::{Mutex, MutexGuard, PoisonError};

use laravel::axum::extract::ConnectInfo;
use laravel::container::Inject;
use laravel::cookie::EncryptCookies;
use laravel::foundation::ApplicationBuilder;
use laravel::http::middleware::ValidateSignature;
use laravel::http::{Next, middleware};
use laravel::prelude::*;
use serde::Serialize;
use url::Url;

use crate::account::{Customer, Customers};

pub mod account;
pub mod cookies;
pub mod diagnostics;
pub mod shop;
pub mod testing;
pub mod transfers;

/// Another company's site, which links to the shop and frames its rating widget.
pub const PARTNER: &str = "trusted-reviews.example";

pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .with_services(|services| {
            services.instance(Customers::default());
            services.instance(Orders::default());
            services.instance(AccessLog::default());
        })
        .with_auth(|auth, _| {
            auth.session::<Customers>();
        })
        .with_middleware(|middleware, _| {
            // The page's own script shows the currency, so it reads the cookie as it is...
            middleware.replace(EncryptCookies::except(["currency"]));
            middleware.append(log_access);
        })
        .with_routing(|routing, config| {
            // The parser writes a name such as `bücher.test` as browsers send it, and an IP address has no subdomains...
            let app_url = Url::parse(&config.app.url).ok();
            let account = app_url.as_ref().and_then(Url::domain).map(|domain| format!("account.{domain}"));
            routing.web(move |route| routes(route, account.as_deref()));
            // The partner's form posts from another site, without the shop's CSRF token...
            routing.api(|route| {
                route.post("/reviews", cookies::review);
            });
        })
}

fn routes(route: &mut Router, account: Option<&str>) {
    match account {
        Some(account) => route.domain(account).group(account_area),
        None => route.prefix("/account").group(account_area),
    };

    route.domain(PARTNER).group(|route| {
        route.get("/", cookies::partner);
    });

    route.get("/", shop::catalogue);
    route.get("/products/{product}", shop::product);
    route.get("/images/{file}", shop::image);
    route.get("/stock/{product}", shop::stock);
    route.get("/cart", shop::cart);
    route.post("/cart", shop::add_to_cart);
    route.post("/cart/coupon", shop::apply_coupon);
    route.middleware(require_https).group(|route| {
        route.get("/checkout", shop::checkout);
        route.post("/checkout", shop::place_order);
    });
    route.get("/orders/{order}/receipt", shop::receipt);
    route.get("/orders/{order}/packing", shop::packing);
    route.get("/orders/{order}/packing/feed", transfers::packing_feed);
    route.get("/track/{order}", shop::track).middleware(ValidateSignature);

    route.get("/preferences", cookies::preferences);
    route.post("/preferences", cookies::save_preferences);
    route.get("/widget", cookies::widget);

    route.get("/returns", transfers::returns);
    route.post("/returns", transfers::request_return);
    route.get("/wholesale", transfers::wholesale);
    route.post("/wholesale", transfers::quote);

    route.get("/press", diagnostics::press);
    route.get("/legacy/{file}", diagnostics::legacy);
    route.get("/diagnostics", diagnostics::show);
    route.get("/sw.js", || async {
        Response::new("self.addEventListener('activate', (event) => event.waitUntil(clients.claim()));")
            .with_header("content-type", "text/javascript")
    });
}

fn account_area(route: &mut Router) {
    route.get("/login", account::show_login);
    route.post("/login", account::login);
    route.middleware(laravel::auth::Authenticate).group(|route| {
        route.get("/", account::overview);
        route.get("/orders", account::orders);
        route.post("/logout", account::logout);
    });
}

/// The port that `APP_URL` names for HTTPS, with its colon, such as `:8443`.
fn secure_port() -> String {
    Url::parse(&laravel::config().app.url)
        .ok()
        .filter(|url| url.scheme() == "https")
        .and_then(|url| url.port())
        .map(|port| format!(":{port}"))
        .unwrap_or_default()
}

/// Sends a request over plain HTTP to the same page over HTTPS, and tells the browser to stay there.
#[middleware]
async fn require_https(request: Request, next: Next) -> Response {
    if request.is_secure() {
        return next.run(request).await.with_header("strict-transport-security", "max-age=31536000");
    }

    let path = request.uri().path_and_query().map_or("/", |path| path.as_str());

    Redirect::to(format!("https://{}{}{path}", request.host(), secure_port()))
        .status(301)
        .into_response()
}

/// One request, as the server saw it arrive.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Hit {
    pub scheme: String,
    /// The host with its port, when the request named one.
    pub host: String,
    pub path: String,
    pub address: String,
    /// The port of the connection that carried the request, which a kept-alive connection keeps.
    pub connection: u16,
    /// The names of the cookies that came with the request, apart from the session's.
    pub cookies: Vec<String>,
    /// Whether the session's cookie came with the request.
    pub has_session: bool,
}

impl Hit {
    pub fn of(request: &Request) -> Self {
        let origin = request.origin();
        let (scheme, host) = origin.split_once("://").unwrap_or(("", &origin));
        let peer = request.extension::<ConnectInfo<SocketAddr>>();

        Self {
            scheme: scheme.to_owned(),
            host: host.to_owned(),
            path: request.path().to_owned(),
            address: request.ip().to_string(),
            connection: peer.map_or(0, |peer| peer.0.port()),
            cookies: diagnostics::cookie_names(request),
            has_session: request.cookie(&laravel::config().session.cookie).is_some(),
        }
    }
}

/// Every request the shop answered, in order.
#[derive(Debug, Default)]
pub struct AccessLog(Mutex<Vec<Hit>>);

impl AccessLog {
    pub fn all(&self) -> MutexGuard<'_, Vec<Hit>> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// The requests for paths that start with `prefix`.
    pub fn under(&self, prefix: &str) -> Vec<Hit> {
        self.all().iter().filter(|hit| hit.path.starts_with(prefix)).cloned().collect()
    }
}

#[middleware]
async fn log_access(log: Inject<AccessLog>, request: Request, next: Next) -> Response {
    log.all().push(Hit::of(&request));

    next.run(request).await
}

#[derive(Debug, Clone, Serialize)]
pub struct Line {
    pub name: String,
    pub quantity: u32,
    /// In cents.
    pub price: u32,
}

#[derive(Debug, Clone, Serialize)]
pub struct Order {
    pub id: u32,
    pub name: String,
    pub email: String,
    pub lines: Vec<Line>,
    /// In cents, after the coupon.
    pub total: u32,
}

impl Order {
    /// The receipt as text, which the receipt page shows and checksums.
    pub fn receipt(&self) -> String {
        let mut receipt = format!("Clay & Kiln receipt #{}\nFor {} <{}>\n", self.id, self.name, self.email);
        for line in &self.lines {
            receipt.push_str(&format!("{} x {} @ {}\n", line.quantity, line.name, money(line.price)));
        }
        receipt.push_str(&format!("Total {}", money(self.total)));

        receipt
    }
}

#[derive(Debug, Default)]
pub struct Orders(Mutex<BTreeMap<u32, Order>>);

impl Orders {
    pub fn all(&self) -> MutexGuard<'_, BTreeMap<u32, Order>> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub fn place(&self, name: String, email: String, lines: Vec<Line>, total: u32) -> Order {
        let mut all = self.all();
        let id = all.len() as u32 + 1001;
        let order = Order {
            id,
            name,
            email,
            lines,
            total,
        };
        all.insert(id, order.clone());

        order
    }

    pub fn find(&self, id: u32) -> laravel::Result<Order> {
        self.all().get(&id).cloned().or_abort(404)
    }
}

/// The shop's front page, from wherever a request arrived.
pub fn home() -> String {
    laravel::config().app.url.trim_end_matches('/').to_owned()
}

pub fn money(cents: u32) -> String {
    format!("€{}.{:02}", cents / 100, cents % 100)
}

/// The customer's name for the page header, or `None` for a guest.
pub async fn signed_in(auth: &laravel::auth::Auth<Customer>) -> laravel::Result<Option<String>> {
    Ok(auth.user().await?.map(|customer| customer.name))
}
