//! Browser tests for an invoice editor whose fields have nested names: finding them, every step
//! and assertion that takes a field, groups by value, select boxes, typed values, the ways to
//! submit, and rows that the user adds, removes, and reorders.

mod finding;
mod groups;
mod nested;
mod rows;
mod selects;
mod submitting;
mod support;
mod values;
