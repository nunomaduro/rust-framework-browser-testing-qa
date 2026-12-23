use std::sync::Arc;

pub use app::{Booking, Bookings};
pub use laravel::testing::prelude::*;
use laravel::time::civil::{Date, date};

/// Move the test to 9 February 2027 and give it bookings of its own.
pub fn february(app: &Application) -> Arc<Bookings> {
    app.travel_to(date(2027, 2, 9).at(12, 0, 0, 0).in_tz("UTC").expect("the date exists"));

    app.swap(Bookings::default())
}

/// A stay in February that someone else booked.
pub fn taken(id: u32, arrival: i8, departure: i8) -> Booking {
    Booking {
        id,
        name: "Grace".to_owned(),
        arrival: february_day(arrival),
        departure: february_day(departure),
        adults: 2,
        children: 1,
        status: "Confirmed",
    }
}

fn february_day(day: i8) -> Date {
    date(2027, 2, day)
}

pub fn day(date: &str) -> String {
    format!("[data-date='{date}']")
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
