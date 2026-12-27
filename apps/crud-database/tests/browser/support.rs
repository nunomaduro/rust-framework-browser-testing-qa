pub use app::models::{Author, Book, Genre};
pub use laravel::model::create;
pub use laravel::testing::prelude::*;

pub async fn book(author: &Author, title: &str, genre: Genre, year: i64, pages: i64) -> Book {
    create!(Book {
        author_id: author.id,
        title,
        genre,
        year,
        pages,
    })
    .await
    .expect("the book should be created")
}

/// Six books by three authors, with distinct years and page counts.
pub async fn catalogue() -> Vec<Book> {
    let christie = create!(Author { name: "Agatha Christie" }).await.expect("the author should be created");
    let sagan = create!(Author { name: "Carl Sagan" }).await.expect("the author should be created");
    let woolf = create!(Author { name: "Virginia Woolf" }).await.expect("the author should be created");

    vec![
        book(&christie, "Murder on the Orient Express", Genre::Mystery, 1934, 256).await,
        book(&christie, "And Then There Were None", Genre::Mystery, 1939, 272).await,
        book(&sagan, "Cosmos", Genre::Science, 1980, 396).await,
        book(&sagan, "Pale Blue Dot", Genre::Science, 1994, 429).await,
        book(&woolf, "Mrs Dalloway", Genre::Fiction, 1925, 194).await,
        book(&woolf, "Orlando", Genre::Fiction, 1928, 333).await,
    ]
}

/// `count` books titled `Book 01`, `Book 02`, and so on, by one author.
pub async fn numbered(count: usize) -> Vec<Book> {
    let writer = create!(Author { name: "Prolific Writer" }).await.expect("the author should be created");
    let mut books = Vec::new();
    for n in 1..=count {
        books.push(book(&writer, &format!("Book {n:02}"), Genre::Fiction, 1900 + n as i64, 100 + n as i64).await);
    }
    books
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
