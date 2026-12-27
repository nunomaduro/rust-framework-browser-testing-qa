//! Getting into an account and proving it's yours: email verification, password resets, a
//! one-time magic login link, and a signed unsubscribe link that tolerates tracking parameters.

use laravel::auth::{
    self, Auth, Authenticate, Authenticated, EmailVerification, InvalidResetToken, InvalidVerificationLink,
    MustVerifyEmail, Passwords, RedirectIfAuthenticated, RequireVerifiedEmail,
};
use laravel::cache;
use laravel::foundation::ApplicationBuilder;
use laravel::hash::Password;
use laravel::http::middleware::{Throttle, ValidateSignature};
use laravel::mail::{self, Mailable};
use laravel::model::{self, create, update};
use laravel::prelude::*;
use laravel::url::{self, InvalidSignature};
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
        .with_errors(|errors, _| {
            // A broken or expired signed link gets a page that says which, and how to get a new one...
            errors.render(|invalid: &InvalidSignature, _request, status| {
                let reason = if *invalid == InvalidSignature::Expired {
                    "This link has expired."
                } else {
                    "This link is invalid."
                };
                let page = view("errors.link", data! { reason });

                Some((status, page).into_response())
            });
        })
        .with_routing(|routing, _| {
            routing.web(routes);
        })
}

fn routes(route: &mut Router) {
    route.get("/", home);
    route
        .get("/unsubscribe/{user}", unsubscribe)
        .middleware(ValidateSignature::ignore(["utm_source", "utm_campaign"]));
    route
        .get("/magic/{user}", magic_login)
        .middleware(ValidateSignature);

    route.middleware(RedirectIfAuthenticated).group(|route| {
        route.get("/register", show_register);
        route.post("/register", register);
        route.get("/login", show_login);
        route.post("/login", login);
        route.get("/forgot-password", show_forgot_password);
        route
            .post("/forgot-password", send_reset_link)
            .middleware(Throttle::per_minute(5).bucket("forgot-password"));
        route.get("/reset-password/{token}", show_reset_password);
        route.post("/reset-password", reset_password);
        route.get("/magic-link", show_magic_link);
        route
            .post("/magic-link", send_magic_link)
            .middleware(Throttle::per_minute(3).bucket("magic-link"));
    });

    route.middleware(Authenticate).group(|route| {
        route.get("/dashboard", dashboard);
        route.post("/logout", logout);
        route.get("/verify-email", notice);
        route
            .post("/verify-email", resend)
            .middleware(Throttle::per_minute(2).bucket("verification-resend"));
        route
            .get("/verify-email/{id}/{hash}", verify)
            .middleware(Throttle::per_minute(6).bucket("verification-verify"));
        route.get("/settings/email", show_email);
        route.put("/settings/email", update_email);
        route.post("/newsletter", send_newsletter);
    });

    route
        .middleware(Authenticate)
        .middleware(RequireVerifiedEmail)
        .group(|route| {
            route.get("/billing", || async { view("billing", ()) });
            route.get("/api-keys", || async { view("api-keys", ()) });
        });
}

async fn home(auth: Auth<User>) -> laravel::Result<View> {
    let user = auth.user().await?;

    Ok(view("home", data! { user }))
}

async fn show_register() -> View {
    view("register", ())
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

async fn register(
    auth: Auth<User>,
    verification: EmailVerification<User>,
    Valid(form): Valid<Register>,
) -> laravel::Result<Redirect> {
    let user = create!(User {
        name: &form.name,
        email: &form.email,
        password: &form.password,
    })
    .await?;
    auth.login(&user).await?;
    verification.send_link(&user).await?;

    Ok(redirect!(notice).with("status", "Check your inbox to verify your email."))
}

#[auth::page(login)]
async fn show_login() -> View {
    view("login", ())
}

#[laravel::input]
#[validate(anyone)]
pub struct Login {
    #[transform(lowercase)]
    #[validate(required, email)]
    email: String,
    #[validate(required)]
    password: Password,
}

async fn login(auth: Auth<User>, Valid(form): Valid<Login>) -> laravel::Result<Redirect> {
    auth.attempt(&form.email, &form.password).await?;

    Ok(Redirect::intended(dashboard, ()))
}

async fn logout(auth: Auth<User>) -> laravel::Result<Redirect> {
    auth.logout().await?;

    Ok(Redirect::to("/").with("status", "You're signed out."))
}

#[auth::page(home)]
async fn dashboard(user: Authenticated<User>) -> View {
    let verified = user.has_verified_email();

    view("dashboard", data! { user => &*user, verified })
}

#[auth::page(verification_notice)]
async fn notice(user: Authenticated<User>) -> Response {
    if user.has_verified_email() {
        return Redirect::intended(dashboard, ()).into_response();
    }

    view("verify-email", data! { email => &user.email }).into_response()
}

async fn resend(user: Authenticated<User>, verification: EmailVerification<User>) -> laravel::Result<Redirect> {
    if user.has_verified_email() {
        return Ok(Redirect::intended(dashboard, ()));
    }
    verification.send_link(&user).await?;

    Ok(Redirect::back().with("status", "We've sent you a new verification link."))
}

#[auth::page(verify_email)]
async fn verify(verification: EmailVerification<User>) -> laravel::Result<Redirect> {
    if let Err(error) = verification.verify().await {
        let message = if error.downcast_ref::<InvalidSignature>() == Some(&InvalidSignature::Expired) {
            "That verification link has expired. Ask for a new one below."
        } else if error.is::<InvalidSignature>() {
            "That verification link is broken. Ask for a new one below."
        } else if error.is::<InvalidVerificationLink>() {
            "That verification link is for another account or an old address."
        } else {
            return Err(error);
        };

        return Ok(redirect!(notice).with("status", message));
    }

    Ok(Redirect::intended(dashboard, ()).with("status", "Your email is verified."))
}

async fn show_email(user: Authenticated<User>) -> View {
    view("settings-email", data! { user => &*user })
}

#[laravel::input]
#[validate(authenticated)]
pub struct UpdateEmail {
    #[transform(lowercase)]
    #[validate(required, email, unique(User::email))]
    email: String,
}

async fn update_email(
    Authenticated(mut user): Authenticated<User>,
    verification: EmailVerification<User>,
    Valid(form): Valid<UpdateEmail>,
) -> laravel::Result<Redirect> {
    update!(user {
        email: &form.email,
        email_verified_at: None,
    })
    .await?;
    verification.send_link(&user).await?;

    Ok(redirect!(notice).with("status", "We've sent a link to your new address."))
}

async fn show_forgot_password() -> View {
    view("forgot-password", ())
}

#[laravel::input]
#[validate(anyone)]
pub struct ForgotPassword {
    #[transform(lowercase)]
    #[validate(required, email)]
    email: String,
}

async fn send_reset_link(passwords: Passwords<User>, Valid(form): Valid<ForgotPassword>) -> laravel::Result<Redirect> {
    passwords.send_reset_link(&form.email).await?;

    Ok(Redirect::back().with("status", "If that email has an account, we've sent it a reset link."))
}

#[laravel::query]
pub struct ResetLink {
    #[default]
    email: String,
}

#[auth::page(reset_password)]
async fn show_reset_password(
    passwords: Passwords<User>,
    Params(token): Params<String>,
    Query(ResetLink { email }): Query<ResetLink>,
) -> laravel::Result<View> {
    if let Err(error) = passwords.validate(&email, &token).await {
        if error.is::<InvalidResetToken>() {
            return Ok(view("reset-expired", ()));
        }

        return Err(error);
    }

    Ok(view("reset-password", data! { token, email }))
}

#[laravel::input]
#[validate(anyone)]
pub struct ResetPassword {
    #[validate(required)]
    token: String,
    #[transform(lowercase)]
    #[validate(required, email)]
    email: String,
    #[validate(required, password, confirmed)]
    password: Password,
}

async fn reset_password(passwords: Passwords<User>, Valid(form): Valid<ResetPassword>) -> laravel::Result<Redirect> {
    passwords.reset(&form.email, &form.token, &form.password).await?;

    Ok(redirect!(show_login).with("status", "Your password has been reset."))
}

/// A link that signs its user in once, within 15 minutes.
#[derive(Mailable)]
#[mail(subject = "Your sign-in link")]
pub struct MagicLink {
    pub name: String,
    pub url: String,
}

async fn show_magic_link() -> View {
    view("magic-link", ())
}

async fn send_magic_link(Valid(form): Valid<ForgotPassword>) -> laravel::Result<Redirect> {
    if let Some(user) = User::first_where(User::email.eq(&form.email)).await? {
        let url = url::temporary_signed_route(magic_login, 15.minutes(), user.id)?;
        mail::to(&user)
            .queue(MagicLink {
                name: user.name.clone(),
                url,
            })
            .await?;
    }

    Ok(Redirect::back().with("status", "If that email has an account, we've sent it a sign-in link."))
}

#[laravel::query]
pub struct Signature {
    signature: String,
}

/// Signs the user in, once: the link's signature is spent on its first use.
async fn magic_login(
    auth: Auth<User>,
    user: User,
    Query(Signature { signature }): Query<Signature>,
) -> laravel::Result<Response> {
    if !cache::add(&format!("magic:{signature}"), true, 20.minutes()).await? {
        let page = view("errors.link", data! { reason => "This sign-in link was already used." });
        return Ok((StatusCode::GONE, page).into_response());
    }
    auth.login(&user).await?;

    Ok(redirect!(dashboard).with("status", format!("Signed in with your link, {}.", user.name)).into_response())
}

/// The newsletter, whose unsubscribe link needs no login.
#[derive(Mailable)]
#[mail(subject = "This month's news")]
pub struct Newsletter {
    pub name: String,
    pub unsubscribe: String,
}

async fn send_newsletter(Authenticated(user): Authenticated<User>) -> laravel::Result<Redirect> {
    let unsubscribe = url::signed_route(unsubscribe, user.id)?;
    mail::to(&user)
        .queue(Newsletter {
            name: user.name.clone(),
            unsubscribe,
        })
        .await?;

    Ok(Redirect::back().with("status", "The newsletter is on its way."))
}

async fn unsubscribe(mut user: User) -> laravel::Result<View> {
    update!(user { newsletter: false }).await?;

    Ok(view("unsubscribed", data! { name => &user.name }))
}
