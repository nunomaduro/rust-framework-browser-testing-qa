//! A bank whose pages allow only what they need: scripts and styles with a nonce, markup from a Trusted
//! Types policy, no framing, isolation from other sites, and statements and messages in sandboxes.

use std::sync::{Mutex, MutexGuard, PoisonError};

use laravel::container::Inject;
use laravel::foundation::ApplicationBuilder;
use laravel::http::{Next, middleware};
use laravel::prelude::*;
use laravel::view::{self, View};
use serde_json::Value;

pub mod testing;

pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .with_services(|services| {
            services.instance(Violations::default());
        })
        .with_middleware(|middleware, _| {
            middleware
                .web(|web| {
                    web.append(secure);
                })
                .api(|api| {
                    api.append(secure);
                });
        })
        .with_routing(|routing, _| {
            routing.web(routes);
            routing.api(|route| {
                route.post("/violations", report);
                // A page in a sandbox posts as another site would, so its form can't use the session...
                route.post("/statement", |Valid(form): Valid<Note>| async move { view("statement", data! { note => form.note }) });
            });
        })
}

fn routes(route: &mut Router) {
    route.get("/", || async { view("login", ()) });
    route.post("/login", login);
    route.get("/transfer", transfer_form);
    route.post("/transfer", transfer);
    route.get("/receipt", receipt);
    route.get("/statement", statement);
    route.get("/messages", || async { view("messages", ()) });
    route.get("/careless", || async { view("careless", ()) });
    route.get("/app.js", || async {
        Response::new(include_str!("../resources/js/app.js")).with_header("content-type", "text/javascript")
    });
}

/// What browsers report that the policy stopped.
#[derive(Debug, Default)]
pub struct Violations(Mutex<Vec<String>>);

impl Violations {
    pub fn all(&self) -> MutexGuard<'_, Vec<String>> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

/// The browser posts `{ "csp-report": { "effective-directive": "script-src-elem", .. } }`.
async fn report(violations: Inject<Violations>, body: String) -> laravel::Result<StatusCode> {
    let report: Value = serde_json::from_str(&body)?;
    let directive = report["csp-report"]["effective-directive"].as_str().or_abort(422)?;
    violations.all().push(directive.to_owned());

    Ok(StatusCode::NO_CONTENT)
}

#[middleware]
async fn secure(request: Request, next: Next) -> Response {
    let nonce = laravel::str::random(32);
    view::use_csp_nonce(&nonce);
    // The statement comes from another system, so its page has an origin of its own, without cookies or storage...
    let sandbox = if request.path().ends_with("/statement") { "sandbox allow-scripts allow-forms;" } else { "" };
    let policy = format!(
        "default-src 'none'; script-src 'nonce-{nonce}' 'strict-dynamic'; style-src 'nonce-{nonce}'; connect-src 'self'; \
         frame-src 'self'; form-action 'self'; frame-ancestors 'none'; base-uri 'none'; \
         require-trusted-types-for 'script'; trusted-types bank; report-uri /api/violations; {sandbox}"
    );

    next.run(request)
        .await
        .with_header("content-security-policy", policy)
        .with_header("cross-origin-opener-policy", "same-origin")
        .with_header("cross-origin-embedder-policy", "require-corp")
        .with_header("cross-origin-resource-policy", "same-origin")
        .with_header("permissions-policy", "clipboard-read=(), clipboard-write=(self), geolocation=()")
        .with_header("referrer-policy", "no-referrer")
}

#[laravel::input]
#[validate(anyone)]
pub struct Login {
    #[validate(required, max_length(50))]
    name: String,
}

async fn login(session: Session, Valid(form): Valid<Login>) -> Redirect {
    session.put("name", form.name);

    Redirect::to("/transfer")
}

fn name(session: &Session) -> laravel::Result<String> {
    session.get::<String>("name").or_abort(401)
}

async fn transfer_form(session: Session) -> laravel::Result<View> {
    Ok(view("transfer", data! { name => name(&session)? }))
}

#[laravel::input]
#[validate(anyone)]
pub struct Transfer {
    #[validate(required, one_of(["Rent", "Savings"]))]
    to: String,
    #[validate(between(1, 1000))]
    amount: u32,
}

async fn transfer(session: Session, Valid(form): Valid<Transfer>) -> laravel::Result<Redirect> {
    let summary = format!("{} sent €{} to {}", name(&session)?, form.amount, form.to);

    Ok(Redirect::to("/receipt").with("summary", summary))
}

async fn receipt(session: Session) -> laravel::Result<View> {
    Ok(view("receipt", data! { name => name(&session)? }))
}

#[laravel::input]
#[validate(anyone)]
pub struct Note {
    #[validate(required)]
    note: String,
}

async fn statement() -> View {
    view("statement", data! { note => "" })
}
