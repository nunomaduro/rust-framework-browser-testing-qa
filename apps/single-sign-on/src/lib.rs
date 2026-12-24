//! Workbench, a project tool that keeps nothing of its own about who a person is: Acme ID signs
//! people in, Acme Pay takes the payment on its own checkout page, and Acme Help serves the help
//! widget and the status API. Each of them is another server on another origin.

use laravel::container::Inject;
use laravel::foundation::ApplicationBuilder;
use laravel::http::middleware::{PreventRequestForgery, ValidateSignature};
use laravel::prelude::*;
use laravel::view::View;
use serde::{Deserialize, Serialize};

pub mod auth;
pub mod billing;
pub mod testing;

pub use auth::Member;
pub use billing::{Order, Orders};

pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .with_services(|services| {
            services.instance(Partners::default());
            services.instance(Orders::default());
        })
        .with_routing(|routing, _| {
            routing.web(routes).api(api);
        })
}

fn routes(route: &mut Router) {
    route.get("/", home);
    route.get("/login", auth::login);
    route.get("/auth/callback", auth::callback);
    // Acme ID's `form_post` answer comes from its own page, which has no token of ours...
    route.post("/auth/callback", auth::posted_callback).without_middleware::<PreventRequestForgery>();
    route.post("/auth/protected-callback", auth::posted_callback);
    route.post("/auth/popup", auth::popup_callback);
    route.post("/logout", auth::logout);
    route.get("/signed-out", || async { view("signed-out", ()) });

    route.get("/dashboard", dashboard);
    route.get("/team", team);
    route.get("/status", status);

    route.post("/billing/checkout", billing::checkout);
    route.get("/billing/return/{order}", billing::returned).middleware(ValidateSignature);
    route.get("/billing/cancelled/{order}", billing::cancelled);
    route.get("/billing/orders/{order}", billing::show);
}

/// Routes that other servers call, or that must answer before the browser sends the session cookie.
fn api(route: &mut Router) {
    route.post("/auth/relay", auth::relay);
    route.post("/webhooks/payments", billing::webhook);
}

/// Where the outside services are. The browser and the application don't always reach Acme ID at
/// the same address, as when the application runs next to it in a private network.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Partners {
    /// Acme ID, as the browser reaches it.
    pub identity: String,
    /// Acme ID, as the application reaches it, server to server.
    pub identity_internal: String,
    /// Acme Pay's hosted checkout.
    pub payments: String,
    /// Acme Help's widget and API.
    pub help: String,
    pub client_secret: String,
    pub webhook_secret: String,
}

impl Default for Partners {
    fn default() -> Self {
        Self {
            identity: "https://id.acme.test".to_owned(),
            identity_internal: "https://id.acme.test".to_owned(),
            payments: "https://pay.acme.test".to_owned(),
            help: "https://help.acme.test".to_owned(),
            client_secret: "workbench-secret".to_owned(),
            webhook_secret: "whsec_workbench".to_owned(),
        }
    }
}

async fn home(session: Session, partners: Inject<Partners>) -> View {
    let member: Option<Member> = session.get("member");

    view("home", data! { member, identity => &partners.identity })
}

async fn dashboard(session: Session, partners: Inject<Partners>, orders: Inject<Orders>) -> laravel::Result<Response> {
    let Some(member) = session.get::<Member>("member") else {
        return Ok(Redirect::to("/").with("problem", "Sign in to open your dashboard.").into_response());
    };
    let plan = if orders.has_paid(&member.id) { "Pro" } else { "Free" };

    Ok(view("dashboard", data! { member, partners => &*partners, plan }).into_response())
}

/// The names of the people on the team page, whose pictures Acme ID serves.
pub const TEAM: [&str; 30] = [
    "Ada Lovelace",
    "Grace Hopper",
    "Alan Turing",
    "Katherine Johnson",
    "Edsger Dijkstra",
    "Barbara Liskov",
    "Donald Knuth",
    "Margaret Hamilton",
    "Dennis Ritchie",
    "Frances Allen",
    "Ken Thompson",
    "Radia Perlman",
    "Tim Berners-Lee",
    "Hedy Lamarr",
    "Linus Torvalds",
    "Annie Easley",
    "John Backus",
    "Jean Bartik",
    "Niklaus Wirth",
    "Mary Jackson",
    "Claude Shannon",
    "Dorothy Vaughan",
    "Bjarne Stroustrup",
    "Evelyn Boyd Granville",
    "James Gosling",
    "Karen Jones",
    "Guido van Rossum",
    "Lynn Conway",
    "Brian Kernighan",
    "Sophie Wilson",
];

async fn team(partners: Inject<Partners>) -> View {
    let people: Vec<_> = TEAM.iter().enumerate().map(|(index, name)| data! { number => index + 1, name }).collect();

    view("team", data! { people, identity => &partners.identity })
}

async fn status(partners: Inject<Partners>) -> View {
    view("status", data! { help => &partners.help, identity => &partners.identity })
}
