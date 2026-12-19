//! An admin table of orders: sortable columns, filters, pagination, bulk actions on selected rows,
//! cells edited in place, columns that can be hidden, and a CSV export of what the table shows.

use laravel::foundation::ApplicationBuilder;
use laravel::http::Download;
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::view::View;
use serde::Serialize;

use crate::models::{Order, money};

pub mod models;
pub mod testing;

laravel::db::migrations!(fn migrations = "database/migrations");

pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .with_migrations(migrations())
        .with_routing(|routing, _| {
            routing.web(routes);
        })
}

fn routes(route: &mut Router) {
    route.get("/", || async { Redirect::to("/orders") });
    route.get("/orders", index);
    route.get("/orders.csv", export);
    route.patch("/orders/{order}", update_order);
    route.post("/orders/bulk", bulk);
}

const CUSTOMERS: [&str; 12] = [
    "Ada Lovelace",
    "Grace Hopper",
    "Alan Turing",
    "Edsger Dijkstra",
    "Barbara Liskov",
    "Donald Knuth",
    "Frances Allen",
    "Ken Thompson",
    "Margaret Hamilton",
    "Niklaus Wirth",
    "Radia Perlman",
    "Tim Berners-Lee",
];

pub const STATUSES: [&str; 4] = ["pending", "paid", "shipped", "cancelled"];

/// The columns a user may sort by or hide, with their headings.
pub const COLUMNS: [(&str, &str); 6] = [
    ("number", "Order"),
    ("customer", "Customer"),
    ("email", "Email"),
    ("status", "Status"),
    ("total", "Total"),
    ("placed_on", "Placed"),
];

/// Seed `count` orders: `A-1001` and up, with customers, statuses, totals, and dates that follow
/// from the order's position.
pub async fn seed(count: i64) -> laravel::Result<()> {
    for i in 1..=count {
        let customer = CUSTOMERS[((i * 5) % 12) as usize];
        let email = format!(
            "{}@example.com",
            customer.split(' ').next().unwrap_or_default().to_lowercase()
        );
        create!(Order {
            number: &format!("A-{}", 1000 + i),
            customer,
            email: &email,
            status: STATUSES[(i % 4) as usize],
            total_cents: (i * 7919) % 50000 + 500,
            placed_on: &format!("2026-{}-{:02}", 10 + i % 2, (i * 11) % 28 + 1),
        })
        .await?;
    }

    Ok(())
}

#[laravel::query]
#[derive(Clone, Serialize)]
pub struct Filters {
    #[validate(max_length(50))]
    q: Option<String>,
    #[validate(one_of(["pending", "paid", "shipped", "cancelled"]))]
    status: Option<String>,
    #[validate(one_of(["number", "customer", "email", "status", "total", "placed_on"]))]
    sort: Option<String>,
    #[validate(one_of(["asc", "desc"]))]
    dir: Option<String>,
    #[validate(one_of(["10", "25", "50"]))]
    per: Option<u64>,
    page: Option<u64>,
}

impl Filters {
    fn sort(&self) -> &str {
        self.sort.as_deref().unwrap_or("number")
    }

    fn dir(&self) -> &str {
        self.dir.as_deref().unwrap_or("asc")
    }

    async fn orders(&self) -> laravel::Result<Vec<Order>> {
        let mut query = Order::query();
        if let Some(q) = self.q.as_deref().filter(|q| !q.is_empty()) {
            query = query.filter(laravel::db::any([Order::customer.contains(q), Order::number.contains(q)]));
        }
        if let Some(status) = self.status.as_deref().filter(|status| !status.is_empty()) {
            query = query.filter(Order::status.eq(status));
        }
        let desc = self.dir() == "desc";
        query = match (self.sort(), desc) {
            ("customer", false) => query.order_by(Order::customer),
            ("customer", true) => query.order_by(Order::customer.desc()),
            ("email", false) => query.order_by(Order::email),
            ("email", true) => query.order_by(Order::email.desc()),
            ("status", false) => query.order_by(Order::status),
            ("status", true) => query.order_by(Order::status.desc()),
            ("total", false) => query.order_by(Order::total_cents),
            ("total", true) => query.order_by(Order::total_cents.desc()),
            ("placed_on", false) => query.order_by(Order::placed_on),
            ("placed_on", true) => query.order_by(Order::placed_on.desc()),
            (_, false) => query.order_by(Order::number),
            (_, true) => query.order_by(Order::number.desc()),
        };

        query.order_by(Order::id).get().await
    }
}

#[derive(Serialize)]
struct Row {
    id: i64,
    number: String,
    customer: String,
    email: String,
    status: String,
    total: String,
    total_cents: i64,
    placed_on: String,
}

impl From<Order> for Row {
    fn from(order: Order) -> Self {
        Self {
            total: order.total(),
            id: order.id,
            number: order.number,
            customer: order.customer,
            email: order.email,
            status: order.status,
            total_cents: order.total_cents,
            placed_on: order.placed_on,
        }
    }
}

#[derive(Serialize)]
struct Heading {
    key: &'static str,
    label: &'static str,
    /// `ascending`, `descending`, or `none`, for `aria-sort`.
    sorted: &'static str,
    /// The query string that sorts by this column, the other way when it's already sorted.
    href: String,
}

async fn index(Query(filters): Query<Filters>) -> laravel::Result<View> {
    let per = filters.per.unwrap_or(10);
    let all = filters.orders().await?;
    let total = all.len() as u64;
    let pages = total.div_ceil(per).max(1);
    let page = filters.page.unwrap_or(1).clamp(1, pages);
    let rows: Vec<Row> = all
        .into_iter()
        .skip(((page - 1) * per) as usize)
        .take(per as usize)
        .map(Row::from)
        .collect();
    let page_total = money(rows.iter().map(|row| row.total_cents).sum());

    let query = |sort: &str, dir: &str, page: u64| {
        let mut pairs = vec![format!("sort={sort}"), format!("dir={dir}")];
        if let Some(q) = filters.q.as_deref().filter(|q| !q.is_empty()) {
            pairs.push(format!("q={}", encode(q)));
        }
        if let Some(status) = filters.status.as_deref().filter(|status| !status.is_empty()) {
            pairs.push(format!("status={status}"));
        }
        if per != 10 {
            pairs.push(format!("per={per}"));
        }
        if page > 1 {
            pairs.push(format!("page={page}"));
        }
        format!("?{}", pairs.join("&"))
    };
    let headings: Vec<Heading> = COLUMNS
        .iter()
        .map(|&(key, label)| {
            let current = filters.sort() == key;
            let sorted = match (current, filters.dir()) {
                (false, _) => "none",
                (true, "desc") => "descending",
                (true, _) => "ascending",
            };
            let dir = if current && filters.dir() == "asc" { "desc" } else { "asc" };
            Heading {
                key,
                label,
                sorted,
                href: query(key, dir, 1),
            }
        })
        .collect();
    let previous = (page > 1).then(|| query(filters.sort(), filters.dir(), page - 1));
    let next = (page < pages).then(|| query(filters.sort(), filters.dir(), page + 1));
    let export = query(filters.sort(), filters.dir(), 1);

    Ok(view(
        "orders",
        data! { rows, headings, filters, page, pages, total, per, previous, next, export, page_total, statuses => STATUSES },
    ))
}

/// The orders the table shows, on every page, as CSV, with only the columns asked for.
async fn export(Query(filters): Query<Filters>, Query(columns): Query<Columns>) -> laravel::Result<Download> {
    let wanted: Vec<(&str, &str)> = match columns.columns.as_deref().filter(|columns| !columns.is_empty()) {
        Some(list) => COLUMNS
            .iter()
            .copied()
            .filter(|(key, _)| list.split(',').any(|wanted| wanted == *key))
            .collect(),
        None => COLUMNS.to_vec(),
    };
    let ids: Option<Vec<i64>> = columns
        .ids
        .as_deref()
        .filter(|ids| !ids.is_empty())
        .map(|ids| ids.split(',').filter_map(|id| id.parse().ok()).collect());

    let mut csv = wanted.iter().map(|(_, label)| *label).collect::<Vec<_>>().join(",");
    csv.push('\n');
    for order in filters.orders().await? {
        if ids.as_ref().is_some_and(|ids| !ids.contains(&order.id)) {
            continue;
        }
        let cells: Vec<String> = wanted
            .iter()
            .map(|(key, _)| {
                let value = match *key {
                    "number" => order.number.clone(),
                    "customer" => order.customer.clone(),
                    "email" => order.email.clone(),
                    "status" => order.status.clone(),
                    "total" => format!("{}.{:02}", order.total_cents / 100, order.total_cents % 100),
                    _ => order.placed_on.clone(),
                };
                if value.contains([',', '"', '\n']) {
                    format!("\"{}\"", value.replace('"', "\"\""))
                } else {
                    value
                }
            })
            .collect();
        csv.push_str(&cells.join(","));
        csv.push('\n');
    }

    Ok(Download::new("orders.csv", csv))
}

/// Percent-encode a query string value.
fn encode(value: &str) -> String {
    value
        .bytes()
        .map(|byte| match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => (byte as char).to_string(),
            _ => format!("%{byte:02X}"),
        })
        .collect()
}

#[laravel::query]
pub struct Columns {
    columns: Option<String>,
    ids: Option<String>,
}

#[laravel::input]
#[validate(anyone)]
pub struct OrderChange {
    #[validate(min_length(2), max_length(40))]
    customer: Option<String>,
    #[validate(one_of(["pending", "paid", "shipped", "cancelled"]))]
    status: Option<String>,
}

#[derive(Serialize)]
struct Saved {
    message: String,
    customer: String,
    status: String,
}

async fn update_order(mut order: Order, Valid(change): Valid<OrderChange>) -> laravel::Result<Json<Saved>> {
    if let Some(customer) = change.customer.as_deref() {
        update!(order { customer: customer.trim() }).await?;
    }
    if let Some(status) = change.status.as_deref() {
        if order.status == "cancelled" && status != "cancelled" {
            laravel::validation::invalid!(status => "A cancelled order can't be reopened.");
        }
        update!(order { status: status }).await?;
    }

    Ok(Json(Saved {
        message: format!("Saved {}.", order.number),
        customer: order.customer,
        status: order.status,
    }))
}

#[laravel::input]
#[validate(anyone)]
pub struct Bulk {
    #[validate(required, one_of(["ship", "cancel"]))]
    action: String,
    #[validate(required, min_items(1))]
    ids: Vec<i64>,
}

/// Ships or cancels the selected orders. A shipped order can't be cancelled, and a cancelled one
/// can't be shipped, so those are skipped and counted.
async fn bulk(Valid(form): Valid<Bulk>) -> laravel::Result<Redirect> {
    let (status, verb, blocked) = if form.action == "ship" {
        ("shipped", "shipped", "cancelled")
    } else {
        ("cancelled", "cancelled", "shipped")
    };
    let mut changed = 0;
    let mut skipped = 0;
    for id in &form.ids {
        let Some(mut order) = Order::find(*id).await? else {
            continue;
        };
        if order.status == blocked {
            skipped += 1;
            continue;
        }
        update!(order { status: status }).await?;
        changed += 1;
    }
    let plural = |count: usize| if count == 1 { "order" } else { "orders" };
    let mut message = format!("Marked {changed} {} as {verb}.", plural(changed));
    if skipped > 0 {
        message.push_str(&format!(" Skipped {skipped} {} already {blocked}.", plural(skipped)));
    }

    Ok(Redirect::back().with("status", message))
}
