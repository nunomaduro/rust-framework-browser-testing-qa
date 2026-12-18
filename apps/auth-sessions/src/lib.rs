//! Accounts: registration, login with "remember me" and throttling, a protected dashboard,
//! profile and password changes, an admin area, and data kept in the session.

use laravel::auth::{self, Auth, Authenticate, Authenticated, RedirectIfAuthenticated};
use laravel::foundation::ApplicationBuilder;
use laravel::http::{Next, middleware};
use laravel::hash::Password;
use laravel::model::{self, create, update};
use laravel::prelude::*;
use laravel::rate_limit::Limit;
use laravel::view::View;

use crate::models::User;

pub mod models;
pub mod testing;

laravel::db::migrations!(fn migrations = "database/migrations");

pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .with_migrations(migrations())
        .with_auth(|auth, _| {
            auth.session::<model::Users<User>>();
        })
        .with_middleware(|middleware, _| {
            middleware.web(|web| {
                web.append(share_user);
            });
        })
        .with_routing(|routing, _| {
            routing.web(routes);
        })
}

/// Shares the signed-in user, or `none`, with every view as `auth_user`.
#[middleware]
async fn share_user(request: Request, next: Next) -> laravel::Result<Response> {
    let user: Option<User> = request.user().await?;
    laravel::view::share("auth_user", user);

    Ok(next.run(request).await)
}

fn routes(route: &mut Router) {
    route.get("/", home);
    route.get("/flash", flash);
    route.get("/notes", notes);
    route.post("/notes", add_note);
    route.post("/notes/clear", clear_notes);

    route.middleware(RedirectIfAuthenticated).group(|route| {
        route.get("/login", show_login);
        route.post("/login", login);
        route.get("/register", show_register);
        route.post("/register", register);
    });

    route.middleware(Authenticate).group(|route| {
        route.get("/dashboard", dashboard);
        route.get("/settings/profile", show_profile);
        route.post("/settings/profile", update_profile);
        route.get("/settings/password", show_password);
        route.post("/settings/password", update_password);
        route.get("/admin", admin);
        route.post("/logout", logout);
    });
}

async fn home(auth: Auth<User>) -> laravel::Result<View> {
    let user = auth.user().await?;

    Ok(view("home", data! { user }))
}

/// Flashes a message, which the home page shows once.
async fn flash() -> Redirect {
    Redirect::to("/").with("status", "This message shows once.")
}

#[auth::page(login)]
async fn show_login() -> View {
    view("auth.login", ())
}

#[laravel::input]
#[validate(anyone)]
pub struct Login {
    #[transform(lowercase)]
    #[validate(required, email)]
    email: String,
    #[validate(required)]
    password: Password,
    #[serde(default)]
    remember: bool,
}

async fn login(auth: Auth<User>, Valid(form): Valid<Login>) -> laravel::Result<Redirect> {
    auth.attempt(&form.email, &form.password)
        .remember(form.remember)
        .throttle(Limit::per_minute(5))
        .await?;

    Ok(Redirect::intended(dashboard, ()).with("status", "You're signed in."))
}

async fn show_register() -> View {
    view("auth.register", ())
}

#[laravel::input]
#[validate(anyone)]
pub struct Register {
    #[validate(required, max_length(50))]
    name: String,
    #[transform(lowercase)]
    #[validate(required, email, unique(User::email))]
    email: String,
    #[validate(required, password, confirmed)]
    password: Password,
}

async fn register(auth: Auth<User>, Valid(form): Valid<Register>) -> laravel::Result<Redirect> {
    let user = create!(User {
        name: &form.name,
        email: &form.email,
        password: &form.password,
    })
    .await?;
    auth.login(&user).await?;

    Ok(Redirect::to("/dashboard").with("status", format!("Welcome aboard, {}!", user.name)))
}

/// The user's home, which counts the visits of this session.
#[auth::page(home)]
async fn dashboard(user: Authenticated<User>, session: Session) -> View {
    let visits = session.get::<u64>("visits").unwrap_or(0) + 1;
    session.put("visits", visits);

    view("dashboard", data! { user => &*user, visits })
}

async fn show_profile(user: Authenticated<User>) -> View {
    view("settings.profile", data! { user => &*user })
}

#[laravel::input]
#[validate(authenticated)]
pub struct Profile {
    #[validate(required, min_length(2), max_length(50))]
    name: String,
}

async fn update_profile(Authenticated(mut user): Authenticated<User>, Valid(form): Valid<Profile>) -> laravel::Result<Redirect> {
    update!(user { name: &form.name }).await?;

    Ok(Redirect::back().with("status", "Profile saved."))
}

async fn show_password() -> View {
    view("settings.password", ())
}

#[laravel::input]
#[validate(authenticated)]
pub struct ChangePassword {
    #[validate(required, current_password)]
    current_password: Password,
    #[validate(required, password, confirmed)]
    password: Password,
}

async fn update_password(auth: Auth<User>, Valid(form): Valid<ChangePassword>) -> laravel::Result<Redirect> {
    auth.update_password(&form.password).await?;

    Ok(Redirect::back().with("status", "Password changed."))
}

async fn admin(user: Authenticated<User>) -> laravel::Result<View> {
    user.is_admin.then_some(()).or_abort(403)?;

    Ok(view("admin", data! { user => &*user }))
}

async fn logout(auth: Auth<User>) -> laravel::Result<Redirect> {
    auth.logout().await?;

    Ok(Redirect::to("/").with("status", "You're signed out."))
}

/// Notes kept in the session, not the database.
async fn notes(session: Session) -> View {
    let notes = session.get::<Vec<String>>("notes").unwrap_or_default();

    view("notes", data! { notes })
}

#[laravel::input]
#[validate(anyone)]
pub struct Note {
    #[validate(required, max_length(40))]
    note: String,
}

async fn add_note(session: Session, Valid(form): Valid<Note>) -> Redirect {
    let mut notes = session.get::<Vec<String>>("notes").unwrap_or_default();
    notes.push(form.note);
    session.put("notes", notes);

    Redirect::to("/notes").with("status", "Note added.")
}

async fn clear_notes(session: Session) -> Redirect {
    session.forget("notes");

    Redirect::to("/notes").with("status", "Notes cleared.")
}
