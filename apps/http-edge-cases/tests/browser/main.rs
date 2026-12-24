//! Browser tests for what HTTP does besides answering with a page: navigations that load nothing,
//! redirects of every kind, error pages, documents that aren't HTML, slow and streamed pages, the
//! browser's cache, audio through range requests, and what the application sees of each request.

mod caching;
mod contact;
mod documents;
mod errors;
mod inspector;
mod media;
mod redirects;
mod slow;
mod support;
mod uncommitted;
