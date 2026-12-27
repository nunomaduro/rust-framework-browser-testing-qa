pub use app::models::User;
pub use app::{MagicLink, Newsletter};
pub use laravel::auth::{ResetPasswordEmail, VerificationEmail};
pub use laravel::mail;
pub use laravel::model::{create, update};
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

/// An email's HTML as a `data:` address. Navigating to it shows the email as a mail client would,
/// so its links are clicked rather than visited.
pub fn email_page(html: &str) -> String {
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
    format!("data:text/html;charset=utf-8,{encoded}")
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
