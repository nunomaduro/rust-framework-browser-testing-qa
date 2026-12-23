//! Workspaces for several companies, each on its own subdomain with its own users and login, a main
//! site that leads to them, and a public page for each company on a second domain.

use laravel::auth::{self, Auth, Authenticate, Authenticated};
use laravel::cookie::Cookie;
use laravel::foundation::ApplicationBuilder;
use laravel::hash::{self, Password};
use laravel::http::middleware::ValidateSignature;
use laravel::http::{Next, middleware};
use laravel::model;
use laravel::prelude::*;
use laravel::validation::ValidRequest;
use laravel::view::View;

use crate::models::{Tenant, User};

pub mod models;
pub mod testing;

laravel::db::migrations!(fn migrations = "database/migrations");

pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .with_migrations(migrations())
        .with_auth(|auth, _| {
            auth.session::<model::Users<User>>();
        })
        .with_routing(|routing, _| {
            routing.web(routes);
        })
}

fn routes(route: &mut Router) {
    route.domain("status.app.localhost").group(|route| {
        route.get("/", || async { "Every workspace is up." });
    });

    route.domain("{account}.app.localhost").group(|route| {
        route.get("/badge", badge);
        route.post("/theme", set_theme);
        route.get("/enter/{user}", enter).middleware(ValidateSignature);
        route.middleware((Authenticate, only_members)).group(|route| {
            route.get("/", dashboard);
            route.get("/switch/{other}", switch);
            route.post("/logout", logout);
        });
    });

    route.domain("{account}.pages.test").group(|route| {
        route.get("/", public_page);
        route.get("/login", |Params(account): Params<String>| async move { Redirect::route(dashboard, account) });
    });

    route.get("/", home);
    route.post("/find", find);
    route.post("/language", set_language);
    // Each workspace's login page, on its own host...
    route.get("/login", show_login);
    route.post("/login", login);
}

/// The workspace on a request's host.
async fn tenant_of(host: &str) -> laravel::Result<Tenant> {
    let slug = host.split(['.', ':']).next().unwrap_or_default();

    Tenant::query().filter(Tenant::slug.eq(slug)).first_or_fail().await
}

/// Turns away a user of another workspace, whose session a shared `SESSION_DOMAIN` lets in.
#[middleware]
async fn only_members(user: Authenticated<User>, request: Request, next: Next) -> laravel::Result<Response> {
    let tenant = tenant_of(&request.host()).await?;
    laravel::abort_unless(user.tenant_id == tenant.id, 403)?;

    Ok(next.run(request).await)
}

async fn home(request: Request) -> laravel::Result<View> {
    let mut tenants = Vec::new();
    for tenant in Tenant::query().order_by(Tenant::name).get().await? {
        let url = laravel::url::route(dashboard, &tenant.slug)?;
        let badge = laravel::url::route(badge, &tenant.slug)?;
        tenants.push(data! { name => tenant.name, url, badge });
    }

    Ok(view("home", data! { tenants, language => language(&request) }))
}

#[laravel::input]
#[validate(anyone)]
pub struct Find {
    #[validate(required, exists(Tenant::slug))]
    workspace: String,
}

async fn find(Valid(form): Valid<Find>) -> Redirect {
    Redirect::route(dashboard, form.workspace)
}

fn language(request: &Request) -> String {
    request.cookie("language").unwrap_or_else(|| "English".to_owned())
}

#[laravel::input]
#[validate(anyone)]
pub struct Language {
    #[validate(required, one_of(["English", "Português"]))]
    language: String,
}

/// Remembers the language on the main site and in every workspace.
async fn set_language(Valid(form): Valid<Language>) -> Redirect {
    Redirect::back().with_cookie(Cookie::new("language", form.language).domain("app.localhost"))
}

#[laravel::input]
#[validate(anyone)]
pub struct Theme {
    #[validate(required, one_of(["light", "dark"]))]
    theme: String,
}

/// Remembers the theme in this workspace only.
async fn set_theme(Valid(form): Valid<Theme>) -> Redirect {
    Redirect::back().with_cookie(("theme", form.theme))
}

#[auth::page(login)]
async fn show_login(request: Request) -> laravel::Result<View> {
    let tenant = tenant_of(&request.host()).await?;

    Ok(view("login", data! { tenant, language => language(&request) }))
}

#[laravel::input]
#[validate(anyone)]
pub struct Login {
    #[validate(required, email)]
    email: String,
    #[validate(required)]
    password: Password,
}

async fn login(auth: Auth<User>, input: ValidRequest<Login>) -> laravel::Result<Redirect> {
    let (form, request) = input.into_parts();
    let tenant = tenant_of(&request.host()).await?;
    let user = User::query()
        .filter(User::tenant_id.eq(tenant.id) & User::email.eq(&form.email))
        .first()
        .await?;

    let Some(user) = user else {
        return Ok(Redirect::back().with("problem", "That login doesn't belong to this workspace."));
    };
    if !hash::check(&form.password, &user.password).await {
        return Ok(Redirect::back().with("problem", "That login doesn't belong to this workspace."));
    }
    auth.login(&user).await?;

    Ok(Redirect::intended(dashboard, tenant.slug))
}

async fn dashboard(Params(account): Params<String>, user: Authenticated<User>, request: Request) -> laravel::Result<View> {
    let tenant = tenant_of(&account).await?;
    let mut others = Vec::new();
    for user in User::query().filter(User::email.eq(&user.email) & User::id.ne(user.id)).get().await? {
        others.push(Tenant::find_or_fail(user.tenant_id).await?);
    }

    Ok(view(
        "dashboard",
        data! {
            tenant,
            user => &*user,
            others,
            language => language(&request),
            theme => request.cookie("theme").unwrap_or_else(|| "light".to_owned()),
        },
    ))
}

/// Takes the user to their account in another workspace, through a link that signs them in there.
async fn switch(Params((_, other)): Params<(String, String)>, user: Authenticated<User>) -> laravel::Result<Redirect> {
    let tenant = Tenant::query().filter(Tenant::slug.eq(&other)).first_or_fail().await?;
    let account = User::query()
        .filter(User::tenant_id.eq(tenant.id) & User::email.eq(&user.email))
        .first_or_fail()
        .await?;
    let url = laravel::url::temporary_signed_route(enter, 1.minute(), (other, account.id))?;

    Ok(Redirect::to(url))
}

pub async fn enter(Params((account, user)): Params<(String, i64)>, auth: Auth<User>) -> laravel::Result<Redirect> {
    auth.login(&User::find_or_fail(user).await?).await?;

    Ok(Redirect::route(dashboard, account))
}

async fn logout(auth: Auth<User>) -> laravel::Result<Redirect> {
    auth.logout().await?;

    Ok(Redirect::to("/login"))
}

/// A page that the main site frames. Browsers follow `frame-ancestors` over `X-Frame-Options`.
async fn badge(Params(account): Params<String>) -> laravel::Result<Response> {
    let tenant = tenant_of(&account).await?;

    Ok(view("badge", data! { tenant })
        .into_response()
        .with_header("content-security-policy", "frame-ancestors http://app.localhost:*"))
}

pub async fn public_page(Params(account): Params<String>) -> laravel::Result<View> {
    let tenant = tenant_of(&account).await?;
    let workspace = laravel::url::route(dashboard, &tenant.slug)?;

    Ok(view("public", data! { tenant, workspace }))
}
