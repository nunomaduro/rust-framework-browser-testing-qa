//! Ledger, a budgeting grid: cells with numbers and formulas, ranges, a context menu, the clipboard,
//! undo and redo, and autosave, all of which work from the keyboard.

use std::collections::BTreeMap;
use std::sync::{Mutex, MutexGuard, PoisonError};

use laravel::container::Inject;
use laravel::foundation::ApplicationBuilder;
use laravel::prelude::*;
use laravel::view::View;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

pub mod testing;

/// The categories that the editor of column A suggests.
const CATEGORIES: [&str; 10] = [
    "Gifts",
    "Groceries",
    "Gym",
    "Insurance",
    "Internet",
    "Rent",
    "Savings",
    "Subscriptions",
    "Transport",
    "Utilities",
];

pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .with_services(|services| {
            services.instance(Ledger::default());
        })
        .with_routing(|routing, _| {
            routing.web(routes);
        })
}

fn routes(route: &mut Router) {
    route.get("/", show);
    route.put("/sheet", save);
    route.get("/categories", categories);
    route.get("/shortcuts", || async { view("shortcuts", ()) });
    route.get("/ledger.js", || async { script(include_str!("../resources/js/ledger.js")) });
    route.get("/events.js", || async { script(include_str!("../resources/js/events.js")) });
}

/// What the browser saves: each cell as it was typed, so a formula stays a formula.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Sheet {
    pub rows: Vec<Vec<String>>,
    pub notes: BTreeMap<String, String>,
    /// The width of each column, in pixels.
    pub widths: Vec<u32>,
    /// What a month may cost before the sheet flags it.
    pub limit: u32,
}

impl Default for Sheet {
    fn default() -> Self {
        Self::new(&[
            ["Category", "Jan", "Feb", "Mar", "Total"],
            ["Rent", "1200", "1200", "1250", "=SUM(B2:D2)"],
            ["Groceries", "310", "295", "340", "=SUM(B3:D3)"],
            ["Transport", "89", "120", "75", "=SUM(B4:D4)"],
            ["Utilities", "140", "155", "130", "=SUM(B5:D5)"],
            ["Total", "=SUM(B2:B5)", "=SUM(C2:C5)", "=SUM(D2:D5)", "=SUM(E2:E5)"],
            ["", "", "", "", ""],
            ["", "", "", "", ""],
        ])
        .with_note("C4", "Bus pass renewed in February")
    }
}

impl Sheet {
    pub fn new(rows: &[[&str; 5]]) -> Self {
        Self {
            rows: rows.iter().map(|row| row.map(str::to_owned).to_vec()).collect(),
            notes: BTreeMap::new(),
            widths: vec![120, 96, 96, 96, 96],
            limit: 1750,
        }
    }

    #[must_use]
    pub fn with_note(mut self, cell: &str, note: &str) -> Self {
        self.notes.insert(cell.to_owned(), note.to_owned());
        self
    }

    /// Return what was typed into a cell such as `B2`.
    pub fn cell(&self, name: &str) -> &str {
        let (column, row) = name.split_at(1);
        let column = usize::from(column.as_bytes()[0] - b'A');
        let row: usize = row.parse().expect("a cell's name ends with its row");

        &self.rows[row - 1][column]
    }
}

/// The one sheet everybody works on, and what the server saw of it.
#[derive(Debug, Default)]
pub struct Ledger(Mutex<Saved>);

#[derive(Debug, Default)]
pub struct Saved {
    pub sheet: Sheet,
    /// How many times a browser saved the sheet.
    pub saves: u32,
    /// Each text the category editor asked suggestions for, in order.
    pub searches: Vec<String>,
}

impl Ledger {
    pub fn new(sheet: Sheet) -> Self {
        Self(Mutex::new(Saved {
            sheet,
            ..Saved::default()
        }))
    }

    pub fn saved(&self) -> MutexGuard<'_, Saved> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

async fn show(ledger: Inject<Ledger>) -> View {
    let sheet = ledger.saved().sheet.clone();

    view("sheet", data! { sheet })
}

/// The body is read as it was sent, since the input middleware would trim a cell and turn an empty one into `null`.
async fn save(ledger: Inject<Ledger>, request: Request) -> laravel::Result<Json<Value>> {
    let sheet = request.content().and_then(|body| serde_json::from_slice::<Sheet>(body).ok());
    let Some(sheet) = sheet.filter(|sheet| sheet.rows.iter().all(|row| row.len() == 5) && sheet.widths.len() == 5)
    else {
        laravel::abort!(422);
    };

    let mut saved = ledger.saved();
    saved.sheet = sheet;
    saved.saves += 1;

    Ok(Json(json!({ "saves": saved.saves })))
}

#[laravel::query]
pub struct Search {
    #[default]
    q: String,
}

async fn categories(ledger: Inject<Ledger>, Query(search): Query<Search>) -> Json<Vec<&'static str>> {
    ledger.saved().searches.push(search.q.clone());
    let found = CATEGORIES
        .into_iter()
        .filter(|name| name.to_lowercase().starts_with(&search.q.to_lowercase()));

    Json(found.collect())
}

fn script(source: &'static str) -> Response {
    Response::new(source).with_header("content-type", "text/javascript")
}
