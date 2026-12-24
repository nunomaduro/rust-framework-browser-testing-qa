//! The account area, which lives on `account.` before the shop's host and has the shop's only login.

use laravel::auth::{self, Auth, Authenticatable, Authenticated, UserProvider};
use laravel::container::Inject;
use laravel::hash::{self, Password, PasswordHash};
use laravel::prelude::*;
use laravel::validation::ValidRequest;
use laravel::view::View;
use serde::Serialize;

use crate::Orders;

#[derive(Debug, Clone, Serialize)]
pub struct Customer {
    pub id: u32,
    pub name: String,
    pub email: String,
    #[serde(skip)]
    pub password: PasswordHash,
}

impl Authenticatable for Customer {
    type Id = u32;

    fn auth_id(&self) -> u32 {
        self.id
    }

    fn auth_password(&self) -> Option<&PasswordHash> {
        Some(&self.password)
    }

    fn remember_token(&self) -> Option<&str> {
        None
    }
}

/// The shop's customers, who all chose `password` as their password.
#[derive(Debug)]
pub struct Customers(Vec<Customer>);

impl Default for Customers {
    fn default() -> Self {
        let customer = |id, name: &str, email: &str| Customer {
            id,
            name: name.to_owned(),
            email: email.to_owned(),
            password: PasswordHash::from("$2y$10$92IXUNpkjO0rOQ5byMi.Ye4oKoEa3Ro9llC/.og/at2.uheWG/igi".to_owned()),
        };

        Self(vec![
            customer(1, "Ada Lovelace", "ada@example.com"),
            customer(2, "Grace Hopper", "grace@example.com"),
        ])
    }
}

impl Customers {
    pub fn by_email(&self, email: &str) -> Option<Customer> {
        self.0.iter().find(|customer| customer.email == email).cloned()
    }
}

impl UserProvider for Customers {
    type User = Customer;

    async fn find(&self, id: &u32) -> laravel::Result<Option<Customer>> {
        Ok(self.0.iter().find(|customer| customer.id == *id).cloned())
    }

    async fn find_for_login(&self, email: &str) -> laravel::Result<Option<Customer>> {
        Ok(self.by_email(email))
    }

    async fn update_password(&self, _: &Customer, _: &PasswordHash) -> laravel::Result<()> {
        Ok(())
    }

    async fn update_remember_token(&self, _: &Customer, _: &str) -> laravel::Result<()> {
        Ok(())
    }
}

#[auth::page(login)]
pub async fn show_login() -> View {
    view("login", data! { shop => crate::home() })
}

#[laravel::input]
#[validate(anyone)]
pub struct Login {
    #[validate(required, email)]
    email: String,
    #[validate(required)]
    password: Password,
}

pub async fn login(auth: Auth<Customer>, customers: Inject<Customers>, input: ValidRequest<Login>) -> laravel::Result<Redirect> {
    let (form, request) = input.into_parts();
    let refused = || {
        Redirect::back()
            .with("problem", "That email and password don't match.")
            .with_input(&request)
    };
    let Some(customer) = customers.by_email(&form.email) else {
        return Ok(refused());
    };
    if !hash::check(&form.password, &customer.password).await {
        return Ok(refused());
    }
    auth.login(&customer).await?;

    Ok(Redirect::intended(overview, ()))
}

#[auth::page(home)]
pub async fn overview(customer: Authenticated<Customer>, orders: Inject<Orders>) -> View {
    let placed = orders.all().values().filter(|order| order.email == customer.email).count();

    view("account", data! { customer => &*customer, placed, shop => crate::home() })
}

pub async fn orders(customer: Authenticated<Customer>, orders: Inject<Orders>) -> View {
    let orders: Vec<_> = orders
        .all()
        .values()
        .filter(|order| order.email == customer.email)
        .cloned()
        .collect();
    // A link written for this request would stay on the account's host, so these name the shop's...
    let orders: Vec<_> = orders
        .into_iter()
        .map(|order| data! { id => order.id, total => crate::money(order.total), receipt => format!("{}/orders/{}/receipt", crate::home(), order.id) })
        .collect();

    view("orders", data! { customer => &*customer, orders })
}

pub async fn logout(auth: Auth<Customer>) -> laravel::Result<Redirect> {
    auth.logout().await?;

    Ok(Redirect::route(show_login, ()))
}
