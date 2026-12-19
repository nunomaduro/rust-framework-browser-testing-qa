//! The cookbook's recipes and comments, kept in memory, with two switches the tests flip to see
//! how the pages cope: a slow server and a failing one.

use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use serde::Serialize;

pub const PER_PAGE: usize = 5;

const TITLES: [&str; 12] = [
    "Tomato soup",
    "Lentil curry",
    "Lemon tart",
    "Mushroom risotto",
    "Pancakes",
    "Ramen",
    "Shakshuka",
    "Pad thai",
    "Banana bread",
    "Gazpacho",
    "Chili con carne",
    "Apple crumble",
];

#[derive(Clone, Debug, Serialize)]
pub struct Recipe {
    pub id: u64,
    pub title: String,
    pub likes: u64,
    pub saved: bool,
}

#[derive(Clone, Debug, Serialize)]
pub struct Comment {
    pub id: u64,
    pub recipe: u64,
    pub author: String,
    pub body: String,
}

struct State {
    recipes: Vec<Recipe>,
    comments: Vec<Comment>,
    next_comment: u64,
}

#[derive(Clone)]
pub struct Kitchen {
    state: Arc<Mutex<State>>,
    failing: Arc<AtomicBool>,
    delay: Arc<AtomicU64>,
}

impl Default for Kitchen {
    fn default() -> Self {
        let recipes = TITLES
            .iter()
            .zip(1..)
            .map(|(title, id)| Recipe { id, title: (*title).to_owned(), likes: 0, saved: false })
            .collect();
        Self {
            state: Arc::new(Mutex::new(State { recipes, comments: Vec::new(), next_comment: 0 })),
            failing: Arc::default(),
            delay: Arc::default(),
        }
    }
}

/// Why a change didn't happen.
#[derive(Debug, PartialEq, Eq)]
pub enum Refused {
    /// The failing switch is on.
    Busy,
    NotFound,
}

impl Kitchen {
    fn state(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Make every change fail, as a server that's down would.
    pub fn fail(&self, failing: bool) {
        self.failing.store(failing, Ordering::SeqCst);
    }

    /// Make every change wait this long first, so a page's pending state shows.
    pub fn slow_down(&self, milliseconds: u64) {
        self.delay.store(milliseconds, Ordering::SeqCst);
    }

    /// Wait out the delay, then refuse if the kitchen is failing.
    pub async fn ready(&self) -> Result<(), Refused> {
        let delay = self.delay.load(Ordering::SeqCst);
        if delay > 0 {
            tokio::time::sleep(Duration::from_millis(delay)).await;
        }
        if self.failing.load(Ordering::SeqCst) { Err(Refused::Busy) } else { Ok(()) }
    }

    /// The recipes whose titles contain `query`, ignoring case.
    pub fn search(&self, query: &str) -> Vec<Recipe> {
        let query = query.trim().to_lowercase();
        self.state()
            .recipes
            .iter()
            .filter(|recipe| recipe.title.to_lowercase().contains(&query))
            .cloned()
            .collect()
    }

    pub fn recipe(&self, id: u64) -> Option<Recipe> {
        self.state().recipes.iter().find(|recipe| recipe.id == id).cloned()
    }

    pub fn like(&self, id: u64) -> Result<Recipe, Refused> {
        let mut state = self.state();
        let recipe = state.recipes.iter_mut().find(|recipe| recipe.id == id).ok_or(Refused::NotFound)?;
        recipe.likes += 1;
        Ok(recipe.clone())
    }

    pub fn toggle_saved(&self, id: u64) -> Result<Recipe, Refused> {
        let mut state = self.state();
        let recipe = state.recipes.iter_mut().find(|recipe| recipe.id == id).ok_or(Refused::NotFound)?;
        recipe.saved = !recipe.saved;
        Ok(recipe.clone())
    }

    pub fn comments(&self, recipe: u64) -> Vec<Comment> {
        self.state().comments.iter().filter(|comment| comment.recipe == recipe).cloned().collect()
    }

    pub fn comment(&self, recipe: u64, author: &str, body: &str) -> Result<Comment, Refused> {
        let mut state = self.state();
        if !state.recipes.iter().any(|candidate| candidate.id == recipe) {
            return Err(Refused::NotFound);
        }
        state.next_comment += 1;
        let comment = Comment { id: state.next_comment, recipe, author: author.to_owned(), body: body.to_owned() };
        state.comments.push(comment.clone());
        Ok(comment)
    }

    pub fn delete_comment(&self, recipe: u64, id: u64) -> Result<(), Refused> {
        let mut state = self.state();
        let before = state.comments.len();
        state.comments.retain(|comment| !(comment.recipe == recipe && comment.id == id));
        if state.comments.len() == before { Err(Refused::NotFound) } else { Ok(()) }
    }
}
