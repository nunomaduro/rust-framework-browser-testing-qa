use laravel::model::model;
use laravel::time::Timestamp;

/// An order. `status` is `pending`, `paid`, `shipped`, or `cancelled`, and `placed_on` is a date
/// such as `2026-11-03`.
#[model]
pub struct Order {
    pub id: i64,
    pub number: String,
    pub customer: String,
    pub email: String,
    pub status: String,
    pub total_cents: i64,
    pub placed_on: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl Order {
    /// The total as dollars and cents, such as `$1,234.50`.
    pub fn total(&self) -> String {
        money(self.total_cents)
    }
}

pub fn money(cents: i64) -> String {
    let dollars = (cents / 100).to_string();
    let mut grouped = String::new();
    for (index, digit) in dollars.chars().enumerate() {
        if index > 0 && (dollars.len() - index) % 3 == 0 {
            grouped.push(',');
        }
        grouped.push(digit);
    }
    format!("${grouped}.{:02}", cents % 100)
}
