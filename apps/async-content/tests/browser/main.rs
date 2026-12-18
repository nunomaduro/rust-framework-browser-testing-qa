//! Browser tests for content that arrives late: slow pages and redirects, fetched data, polling,
//! server-sent events, timers, a debounced search, and a retry after a failed request. Every
//! delay stays under the 5-second wait of the browser steps.

mod feed;
mod flaky;
mod poll;
mod search;
mod slow;
mod stream;
mod support;
mod timers;
