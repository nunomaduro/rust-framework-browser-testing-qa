pub use app::{Booking, Bookings};
pub use laravel::testing::prelude::*;
pub use laravel::time::civil::date;

/// A stay in February that someone else booked.
pub fn taken(id: u32, arrival: i8, departure: i8) -> Booking {
    Booking {
        id,
        name: "Grace".to_owned(),
        arrival: date(2027, 2, arrival),
        departure: date(2027, 2, departure),
        adults: 2,
        children: 1,
        status: "Confirmed",
    }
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
