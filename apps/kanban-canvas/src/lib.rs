//! A board whose cards move with pointer events, a backlog of a thousand cards that renders only the
//! ones in view, and a canvas to sketch on.

use std::sync::{Mutex, MutexGuard, PoisonError};

use laravel::container::Inject;
use laravel::foundation::ApplicationBuilder;
use laravel::prelude::*;
use laravel::view::View;
use serde::Serialize;

pub mod testing;

pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .with_services(|services| {
            services.instance(Board::default());
        })
        .with_routing(|routing, _| {
            routing.web(routes);
        })
}

fn routes(route: &mut Router) {
    route.get("/", |board: Inject<Board>| async move { page("board", &board) });
    route.get("/backlog", || async { view("backlog", ()) });
    route.get("/sketch", || async { view("sketch", ()) });
    route.put("/cards/{card}", move_card);
    route.get("/kanban.js", || async {
        Response::new(include_str!("../resources/js/kanban.js")).with_header("content-type", "text/javascript")
    });
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Card {
    pub id: usize,
    pub title: String,
    pub column: String,
}

pub const COLUMNS: [&str; 6] = ["Ideas", "Next", "Doing", "Review", "Testing", "Done"];

/// The cards in their order, which the test reads as the server has them.
#[derive(Debug)]
pub struct Board(Mutex<Vec<Card>>);

impl Default for Board {
    fn default() -> Self {
        let cards = ["Write docs", "Fix login", "Add search", "Ship it"].iter().enumerate();
        let card = |(index, title): (usize, &&str)| Card {
            id: index + 1,
            title: (*title).to_owned(),
            column: if index == 3 { "Next" } else { "Ideas" }.to_owned(),
        };

        Self(Mutex::new(cards.map(card).collect()))
    }
}

impl Board {
    fn cards(&self) -> MutexGuard<'_, Vec<Card>> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// The titles in a column, from top to bottom.
    pub fn column(&self, column: &str) -> Vec<String> {
        self.cards().iter().filter(|card| card.column == column).map(|card| card.title.clone()).collect()
    }
}

fn page(name: &str, board: &Board) -> View {
    view(name, data! { cards => board.cards().clone(), columns => COLUMNS })
}

#[laravel::input]
#[validate(anyone)]
pub struct MoveCard {
    #[validate(required, max_length(100))]
    title: String,
    #[validate(required, one_of(COLUMNS))]
    column: String,
    /// The card that it goes before, or none for the end of the column.
    before: Option<usize>,
}

async fn move_card(Params(id): Params<usize>, board: Inject<Board>, Valid(form): Valid<MoveCard>) -> laravel::Result<StatusCode> {
    let mut cards = board.cards();
    let from = cards.iter().position(|card| card.id == id).or_abort(404)?;
    cards.remove(from);
    let to = cards.iter().position(|card| Some(card.id) == form.before).unwrap_or(cards.len());
    cards.insert(to, Card { id, title: form.title, column: form.column });

    Ok(StatusCode::NO_CONTENT)
}
