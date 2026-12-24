//! The posts, comments, and settings of the feed, which live in memory.

use std::collections::HashMap;
use std::sync::{Mutex, MutexGuard, PoisonError};

use serde::Serialize;

const AUTHORS: [&str; 6] = ["ada", "bashir", "chen", "dalia", "emeka", "freya"];
const PLACES: [&str; 10] =
    ["dunes", "reef", "harbor", "alpine", "market", "canyon", "lagoon", "orchard", "glacier", "meadow"];

#[derive(Debug, Clone, Serialize)]
pub struct Post {
    pub id: u32,
    pub author: String,
    /// The file name of the photo, which is empty while an upload is still being processed.
    pub photo: String,
    pub caption: String,
    pub likes: u32,
}

impl Post {
    pub fn new(id: u32, author: &str, photo: &str, caption: &str) -> Self {
        Self { id, author: author.to_owned(), photo: photo.to_owned(), caption: caption.to_owned(), likes: 0 }
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct Comment {
    pub id: u32,
    pub post: u32,
    pub author: String,
    pub body: String,
    pub likes: u32,
}

/// What the page reported with `navigator.sendBeacon`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Beacon {
    pub event: String,
    pub post: u32,
    pub value: u32,
}

#[derive(Debug, Clone)]
pub struct Settings {
    pub page_size: usize,
    /// How often the feed asks for new photos and likes. Zero turns the poller off.
    pub poll_every_ms: u64,
    /// Whether the feed loads the next page by itself when the reader reaches the end.
    pub loads_on_scroll: bool,
    /// A script that the site's owner adds to every page, such as a tracker's.
    pub snippet: String,
}

#[derive(Debug)]
struct State {
    posts: Vec<Post>,
    comments: Vec<Comment>,
    saved: Vec<u32>,
    beacons: Vec<Beacon>,
    events: Vec<String>,
    settings: Settings,
    delays: HashMap<&'static str, u64>,
    outages: HashMap<&'static str, u32>,
    served: Vec<String>,
}

#[derive(Debug)]
pub struct Feed(Mutex<State>);

impl Default for Feed {
    fn default() -> Self {
        Self::with_posts(30)
    }
}

impl Feed {
    /// A feed of `count` posts, where the newest has the highest ID, and each has 3 comments.
    pub fn with_posts(count: u32) -> Self {
        let posts: Vec<Post> = (1..=count)
            .map(|id| {
                let place = PLACES[id as usize % PLACES.len()];
                let author = AUTHORS[id as usize % AUTHORS.len()];

                Post::new(id, author, &format!("{place}-{id}.svg"), &format!("Morning at the {place}, no. {id}"))
            })
            .collect();
        let feed = Self(Mutex::new(State {
            posts,
            comments: Vec::new(),
            saved: Vec::new(),
            beacons: Vec::new(),
            events: Vec::new(),
            settings: Settings { page_size: 6, poll_every_ms: 15_000, loads_on_scroll: true, snippet: String::new() },
            delays: HashMap::new(),
            outages: HashMap::new(),
            served: Vec::new(),
        }));
        for id in 1..=count {
            feed.discuss(id, 3);
        }

        feed
    }

    fn state(&self) -> MutexGuard<'_, State> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub fn settings(&self) -> Settings {
        self.state().settings.clone()
    }

    pub fn configure(&self, change: impl FnOnce(&mut Settings)) {
        change(&mut self.state().settings);
    }

    /// Make the routes named `route` take this long, such as `posts`, `likes`, or `comments`.
    pub fn slow_down(&self, route: &'static str, milliseconds: u64) {
        self.state().delays.insert(route, milliseconds);
    }

    /// Make the next `times` requests to the routes named `route` fail.
    pub fn fail(&self, route: &'static str, times: u32) {
        self.state().outages.insert(route, times);
    }

    /// Wait as long as the route was slowed down, and return whether it should fail this time.
    pub(crate) async fn handle(&self, route: &'static str) -> bool {
        let delay = self.state().delays.get(route).copied().unwrap_or(0);
        if delay > 0 {
            laravel::task::sleep(laravel::time::Span::new().milliseconds(delay as i64)).await;
        }

        match self.state().outages.get_mut(route) {
            Some(left) if *left > 0 => {
                *left -= 1;
                true
            }
            _ => false,
        }
    }

    pub(crate) fn delay_of(&self, route: &'static str) -> u64 {
        self.state().delays.get(route).copied().unwrap_or(0)
    }

    /// Record that a route answered, once its work is done.
    pub(crate) fn serve(&self, what: impl Into<String>) {
        self.state().served.push(what.into());
    }

    /// How many times the route `what` has answered, such as `posts` or `like:3`.
    pub fn served(&self, what: &str) -> usize {
        self.state().served.iter().filter(|served| *served == what).count()
    }

    pub fn posts(&self) -> Vec<Post> {
        self.state().posts.clone()
    }

    pub fn post(&self, id: u32) -> Option<Post> {
        self.state().posts.iter().find(|post| post.id == id).cloned()
    }

    pub fn newest(&self) -> u32 {
        self.state().posts.iter().map(|post| post.id).max().unwrap_or(0)
    }

    /// The posts older than `before`, newest first, and the ID to ask for the page after them.
    pub fn page(&self, before: Option<u32>) -> (Vec<Post>, Option<u32>) {
        let state = self.state();
        let mut older: Vec<Post> =
            state.posts.iter().filter(|post| before.is_none_or(|before| post.id < before)).cloned().collect();
        older.sort_by_key(|post| std::cmp::Reverse(post.id));
        let has_more = older.len() > state.settings.page_size;
        older.truncate(state.settings.page_size);
        let next = older.last().map(|post| post.id).filter(|_| has_more);

        (older, next)
    }

    /// The posts newer than `after`, newest first.
    pub fn newer(&self, after: u32) -> Vec<Post> {
        let mut newer: Vec<Post> = self.state().posts.iter().filter(|post| post.id > after).cloned().collect();
        newer.sort_by_key(|post| std::cmp::Reverse(post.id));

        newer
    }

    /// Add a post as the newest one, and return its ID.
    pub fn publish(&self, author: &str, photo: &str, caption: &str) -> u32 {
        let mut state = self.state();
        let id = state.posts.iter().map(|post| post.id).max().unwrap_or(0) + 1;
        state.posts.push(Post::new(id, author, photo, caption));

        id
    }

    /// Change a post, such as to give it a photo that fails to load.
    pub fn edit(&self, id: u32, change: impl FnOnce(&mut Post)) {
        if let Some(post) = self.state().posts.iter_mut().find(|post| post.id == id) {
            change(post);
        }
    }

    pub fn likes(&self, id: u32) -> u32 {
        self.post(id).map_or(0, |post| post.likes)
    }

    pub fn total_likes(&self) -> u32 {
        self.state().posts.iter().map(|post| post.likes).sum()
    }

    pub(crate) fn like(&self, id: u32, liked: bool) -> Option<u32> {
        let mut state = self.state();
        let post = state.posts.iter_mut().find(|post| post.id == id)?;
        post.likes = if liked { post.likes + 1 } else { post.likes.saturating_sub(1) };

        Some(post.likes)
    }

    pub(crate) fn like_counts(&self) -> HashMap<u32, u32> {
        self.state().posts.iter().map(|post| (post.id, post.likes)).collect()
    }

    pub(crate) fn save(&self, id: u32) {
        self.state().saved.push(id);
    }

    pub fn saved(&self) -> Vec<u32> {
        self.state().saved.clone()
    }

    /// Add `count` comments to a post.
    pub fn discuss(&self, post: u32, count: u32) {
        let mut state = self.state();
        for _ in 0..count {
            let id = state.comments.len() as u32 + 1;
            let author = AUTHORS[(id as usize + post as usize) % AUTHORS.len()];
            state.comments.push(Comment {
                id,
                post,
                author: author.to_owned(),
                body: format!("What a view, {author} here. Reply {id}."),
                likes: 0,
            });
        }
    }

    pub fn comments(&self, post: u32) -> Vec<Comment> {
        self.state().comments.iter().filter(|comment| comment.post == post).cloned().collect()
    }

    pub fn comment(&self, id: u32) -> Option<Comment> {
        self.state().comments.iter().find(|comment| comment.id == id).cloned()
    }

    pub(crate) fn like_comment(&self, id: u32) -> Option<u32> {
        let mut state = self.state();
        let comment = state.comments.iter_mut().find(|comment| comment.id == id)?;
        comment.likes += 1;

        Some(comment.likes)
    }

    pub(crate) fn record(&self, beacon: Beacon) {
        self.state().beacons.push(beacon);
    }

    /// The beacons received for an event, such as `scroll` or `lightbox`.
    pub fn beacons(&self, event: &str) -> Vec<Beacon> {
        self.state().beacons.iter().filter(|beacon| beacon.event == event).cloned().collect()
    }

    pub(crate) fn track(&self, event: String) {
        self.state().events.push(event);
    }

    /// The events that the statistics subdomain received.
    pub fn events(&self) -> Vec<String> {
        self.state().events.clone()
    }
}
