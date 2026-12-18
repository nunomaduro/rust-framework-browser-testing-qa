//! A library catalogue: books and their authors in SQLite, with search, filters, sorting,
//! pagination, and forms to add, edit, lend, and delete books.

use laravel::foundation::ApplicationBuilder;
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::view::View;
use serde::Serialize;

use crate::models::{Author, Book, Genre};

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
    route.get("/", || async { Redirect::to("/books") });
    route.get("/books", index);
    route.get("/books/create", create_form);
    route.post("/books", store);
    route.get("/books/{book}", show);
    route.get("/books/{book}/edit", edit);
    route.put("/books/{book}", update_book);
    route.delete("/books/{book}", destroy);
    route.post("/books/{book}/lend", lend);
    route.get("/authors", authors);
    route.post("/authors", store_author);
}

/// Every genre, for the filter and the forms.
const GENRES: [(&str, &str); 5] = [
    ("fiction", "Fiction"),
    ("mystery", "Mystery"),
    ("science", "Science"),
    ("history", "History"),
    ("poetry", "Poetry"),
];

#[laravel::query]
#[derive(Serialize)]
pub struct Filters {
    #[validate(max_length(100))]
    q: Option<String>,
    genre: Option<Genre>,
    #[validate(one_of(["title", "newest", "oldest", "longest"]))]
    sort: Option<String>,
    available: Option<bool>,
}

async fn index(Query(filters): Query<Filters>) -> laravel::Result<View> {
    let mut query = Book::query().with(Book::author);
    if let Some(q) = filters.q.as_deref().filter(|q| !q.is_empty()) {
        query = query.filter(Book::title.contains(q));
    }
    if let Some(genre) = filters.genre {
        query = query.filter(Book::genre.eq(genre));
    }
    if filters.available == Some(true) {
        query = query.filter(Book::available.eq(true));
    }
    query = match filters.sort.as_deref() {
        Some("newest") => query.order_by(Book::year.desc()),
        Some("oldest") => query.order_by(Book::year),
        Some("longest") => query.order_by(Book::pages.desc()),
        _ => query.order_by(Book::title),
    };
    let books = query.order_by(Book::id).paginate(10).await?.appends(&filters);
    let total = Book::query().count().await?;

    Ok(view("books.index", data! { books, filters, total, genres => GENRES }))
}

async fn create_form() -> laravel::Result<View> {
    let authors = Author::query().order_by(Author::name).get().await?;

    Ok(view("books.form", data! { authors, genres => GENRES, book => () }))
}

#[laravel::input(fills = Book)]
#[validate(anyone)]
pub struct StoreBook {
    #[validate(required, max_length(100), unique(Book::title))]
    title: String,
    #[validate(required, exists(Author::id))]
    author_id: i64,
    #[validate(required)]
    genre: Genre,
    #[validate(required, between(1450, 2026))]
    year: i64,
    #[validate(required, min_value(1), max_value(5000))]
    pages: i64,
}

async fn store(Valid(input): Valid<StoreBook>) -> laravel::Result<Redirect> {
    let book = create!(Book { ..input }).await?;

    Ok(redirect!(show, &book).with("status", format!("“{}” was added.", book.title)))
}

async fn show(book: Book) -> laravel::Result<View> {
    let author = Author::find(book.author_id).await?;

    Ok(view("books.show", data! { book, author }))
}

async fn edit(book: Book) -> laravel::Result<View> {
    let authors = Author::query().order_by(Author::name).get().await?;

    Ok(view("books.form", data! { authors, genres => GENRES, book }))
}

#[laravel::input(fills = Book)]
#[validate(anyone)]
pub struct UpdateBook {
    #[validate(required, max_length(100), unique(Book::title, ignore = route("book")))]
    title: String,
    #[validate(required, exists(Author::id))]
    author_id: i64,
    #[validate(required)]
    genre: Genre,
    #[validate(required, between(1450, 2026))]
    year: i64,
    #[validate(required, min_value(1), max_value(5000))]
    pages: i64,
}

async fn update_book(mut book: Book, Valid(input): Valid<UpdateBook>) -> laravel::Result<Redirect> {
    update!(book { ..input }).await?;

    Ok(redirect!(show, &book).with("status", "Changes saved."))
}

async fn destroy(book: Book) -> laravel::Result<Redirect> {
    let title = book.title.clone();
    book.delete().await?;

    Ok(Redirect::to("/books").with("status", format!("“{title}” was deleted.")))
}

/// Lends an available book, or returns a lent one.
async fn lend(mut book: Book) -> laravel::Result<Redirect> {
    let available = !book.available;
    update!(book { available }).await?;
    let status = if available { "Returned." } else { "Lent out." };

    Ok(Redirect::back().with("status", status))
}

#[derive(Serialize)]
struct AuthorRow {
    id: i64,
    name: String,
    books: usize,
}

async fn authors() -> laravel::Result<View> {
    let authors: Vec<AuthorRow> = Author::query()
        .with_count(Author::books)
        .order_by(Author::name)
        .get()
        .await?
        .into_iter()
        .map(|author| AuthorRow {
            id: author.id,
            books: author.books.count() as usize,
            name: author.name,
        })
        .collect();

    Ok(view("authors", data! { authors }))
}

#[laravel::input(fills = Author)]
#[validate(anyone)]
pub struct StoreAuthor {
    #[validate(required, max_length(60), unique(Author::name))]
    name: String,
}

async fn store_author(Valid(input): Valid<StoreAuthor>) -> laravel::Result<Redirect> {
    let author = create!(Author { ..input }).await?;

    Ok(Redirect::to("/authors").with("status", format!("{} was added.", author.name)))
}
