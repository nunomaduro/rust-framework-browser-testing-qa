pub use app::models::{Tenant, User};
pub use laravel::model::create;
pub use laravel::testing::prelude::*;

pub const ACME: &str = "http://acme.app.localhost/";
pub const GLOBEX: &str = "http://globex.app.localhost/";
pub const PASSWORD: &str = "password";

/// Acme and Globex, where Ada has an account in both and Grace only in Globex.
pub struct People {
    pub ada: User,
    pub ada_at_globex: User,
    pub grace: User,
}

pub async fn people() -> People {
    let acme = tenant("acme", "Acme").await;
    let globex = tenant("globex", "Globex").await;

    People {
        ada: user(&acme, "Ada of Acme", "ada@example.com", PASSWORD).await,
        ada_at_globex: user(&globex, "Ada of Globex", "ada@example.com", "another-password").await,
        grace: user(&globex, "Grace", "grace@example.com", PASSWORD).await,
    }
}

async fn tenant(slug: &str, name: &str) -> Tenant {
    create!(Tenant { slug, name }).await.expect("the tenant should be created")
}

async fn user(tenant: &Tenant, name: &str, email: &str, password: &str) -> User {
    create!(User {
        tenant_id: tenant.id,
        name,
        email,
        password,
    })
    .await
    .expect("the user should be created")
}
