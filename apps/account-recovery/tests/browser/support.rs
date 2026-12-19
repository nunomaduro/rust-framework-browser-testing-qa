pub use app::models::User;
pub use app::{MagicLink, Newsletter};
pub use laravel::auth::{ResetPasswordEmail, VerificationEmail};
pub use laravel::mail::{self, MailFake};
pub use laravel::model::{create, update};
pub use laravel::testing::Page;
pub use laravel::testing::prelude::*;

/// A user whose password is `password`, verified or not.
pub async fn user(name: &str, email: &str, verified: bool) -> User {
    let user = create!(User {
        name,
        email,
        password: "password",
    })
    .await
    .expect("the user should be created");
    if !verified {
        return user;
    }
    let mut user = user;
    update!(user { email_verified_at: Some(laravel::now().timestamp()) })
        .await
        .expect("the user should be verified");
    user
}

/// The link in the latest verification email.
pub fn verification_link(mail: &MailFake) -> String {
    let emails = mail.queued::<VerificationEmail>();
    emails.last().expect("a verification email should be queued").mailable().url.clone()
}

/// The link in the latest password reset email.
pub fn reset_link(mail: &MailFake) -> String {
    let emails = mail.queued::<ResetPasswordEmail>();
    emails.last().expect("a reset email should be queued").mailable().url.clone()
}

pub fn magic_link(mail: &MailFake) -> String {
    let emails = mail.queued::<MagicLink>();
    emails.last().expect("a sign-in email should be queued").mailable().url.clone()
}

pub fn unsubscribe_link(mail: &MailFake) -> String {
    let emails = mail.queued::<Newsletter>();
    emails.last().expect("a newsletter should be queued").mailable().unsubscribe.clone()
}

/// The latest email of type `M`, as its HTML.
pub fn latest_html<M: laravel::mail::Mailable>(mail: &MailFake) -> String {
    let emails = mail.queued::<M>();
    emails.last().expect("an email should be queued").html().expect("the email has HTML").to_owned()
}

/// Open an email's HTML in the browser as a `data:` page, as a mail client would show it, so
/// its links are clicked rather than visited.
pub fn open_email(page: Page, html: &str) -> Page {
    let encoded: String = html
        .bytes()
        .map(|byte| {
            if byte.is_ascii_alphanumeric() {
                (byte as char).to_string()
            } else {
                format!("%{byte:02X}")
            }
        })
        .collect();
    page.navigate(&format!("data:text/html;charset=utf-8,{encoded}"))
}

/// The link with one query parameter replaced, or added.
pub fn with_query(link: &str, name: &str, value: &str) -> String {
    let (base, query) = link.split_once('?').unwrap_or((link, ""));
    let mut pairs: Vec<String> = query
        .split('&')
        .filter(|pair| !pair.is_empty() && pair.split('=').next() != Some(name))
        .map(str::to_owned)
        .collect();
    pairs.push(format!("{name}={value}"));
    format!("{base}?{}", pairs.join("&"))
}

/// The link's path and query, without its origin.
pub fn path_of(link: &str) -> String {
    let without_scheme = link.split_once("://").map_or(link, |(_, rest)| rest);
    without_scheme.find('/').map_or("/".to_owned(), |slash| without_scheme[slash..].to_owned())
}

/// Sign in through the form.
pub fn sign_in(page: Page, email: &str, password: &str) -> Page {
    page.navigate("/login")
        .fill("email", email)
        .fill("password", password)
        .press("Sign in")
}

/// Generate one test per row, each calling `$check` with the row's arguments.
macro_rules! cases {
    ($check:path { $($name:ident: ($($argument:expr),* $(,)?),)* }) => {
        $(
            #[laravel::test]
            async fn $name(app: Application) {
                $check(app, $($argument),*).await;
            }
        )*
    };
}
pub(crate) use cases;
