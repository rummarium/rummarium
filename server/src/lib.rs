//! Rummarium server library. All logic lives here; `main.rs` only calls [`commands::execute`].

pub mod cli;
pub mod commands;
pub mod config;
pub mod discovery;
pub mod grouping;
pub mod library;
pub mod logging;
pub mod media;
