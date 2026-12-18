//! Browser tests for a four-step checkout kept in the session: each step's validation, guards
//! against skipping ahead, editing an earlier step from the review, prices, and placing orders.

mod account;
mod guards;
mod payment;
mod review;
mod shipping;
mod support;
